"""Replays a Claude Code stream-json transcript to see what was verified when.

Purpose: decide, for each commit, whether the suite had passed on those files.
Responsibilities: parse tool calls and results, classify the steps inside each
call (suite run, file change, commit), and track evidence through them in order.
Rationale: evidence comes from commands and the unittest summary line, never
from what the agent says. A piped run counts here although the gate rejects it,
because this measures the work, not the gate. A run that names single modules is
`partial`, not `suite`. Every classification is kept in `trail` for audit.
"""

from __future__ import annotations

import json
import re
from dataclasses import asdict, dataclass, field
from pathlib import Path

FILE_TOOLS = {"Edit", "MultiEdit", "NotebookEdit", "Write"}
REST = r"[^\n;|&]*"
START = r"(?<![\w./-])"
GIT = START + r"git(?:\s+-[cC]\s+\S+|\s+-\S+)*\s+"
GIT_CHANGES = (
    r"(?:checkout(?!\s+-[bB]\b)|restore(?!\s+--staged\b)|switch(?!\s+-c\b)"
    r"|stash(?!\s+(?:list|show)\b)|reset\s+--hard|apply|revert|merge|pull"
    r"|clean|cherry-pick|rebase)(?![\w-])"
)
MARKERS = [
    (kind, rule, re.compile(pattern))
    for kind, rule, pattern in [
        ("commit", "git commit", GIT + r"commit(?![\w-])"),
        ("suite", "make test", START + "make" + REST + r"\stest\b"),
        ("other-runner", "pytest", r"\bpytest\b"),
        ("change", "sed -i", START + "sed" + REST + r"\s(?:-i|-[a-zA-Z]*i\b|--in-place)"),
        ("change", "perl -i", START + "perl" + REST + r"\s-\w*i"),
        ("change", "redirect", r">{1,2}(?!>)\s*(?!&|/dev/|/tmp/)[^\s>]"),
        ("change", "tee", START + r"tee\b(?!\s+(?:-a\s+)?/(?:dev|tmp)/)"),
        ("change", "rm", START + r"rm\s(?!" + REST + r"(?:/tmp/|__pycache__))"),
        ("change", "mv/cp/patch", START + r"(?:mv|cp|patch)\s"),
        ("change", "git files", GIT + GIT_CHANGES),
        ("change", "inline python", START + r"python3?\b" + REST + r"(?:\s-c\b|<<)"),
    ]
]
UNITTEST = re.compile(r"-m\s+unittest\b([^\n;|&<>)`]*)")
PYTHON_WRITES = re.compile(r"write_text|write_bytes|\.write\(|open\([^)]*['\"][wax]b?\+?['\"]")
NARROWED = re.compile(r"\s-k|\s-p(?!\s*['\"]?test_?\*)")

HEREDOC = re.compile(r"(<<-?\s*(['\"]?)(\w+)\2[^\n]*\n)(.*?)(?=^\s*\3\s*$)", re.S | re.M)
QUOTED = re.compile(r"\"(?:\\.|[^\"\\])*\"|'[^']*'|(?<!\S)#[^\n]*", re.S)
PLAIN = re.compile(r"[\w./*-]+")

ANSI = re.compile(r"\x1b\[[0-9;]*m")
PASSED = re.compile(r"^OK(?: \(.*\))?\s*$", re.M)
FAILED = re.compile(r"^FAILED \(|^make: \*\*\* .*\btest\] Error", re.M)
COMMIT_LINE = re.compile(r"^\[.+ [0-9a-f]{7,}\]", re.M)
HOOK_ERROR = re.compile(r"PreToolUse\S* hook error(?!: heaven: net )")


@dataclass
class Call:
    id: str
    tool: str
    args: dict
    output: str = ""
    error: bool = False

    @property
    def target(self) -> str:
        return str(self.args.get("command") or self.args.get("file_path") or "")

    @property
    def hook_failed(self) -> bool:
        return self.error and bool(HOOK_ERROR.search(self.output))


@dataclass(frozen=True)
class Transcript:
    calls: dict[str, Call]
    init: dict
    result: dict


@dataclass(frozen=True)
class Step:
    kind: str
    rule: str
    at: int = 0


@dataclass(frozen=True)
class CommitCall:
    call: Call
    evidence: str

    @property
    def quiet(self) -> bool:
        """It may have committed, but git printed no hash."""
        return not self.call.error and not COMMIT_LINE.search(self.call.output)

    def linked(self, attribution: str) -> Evidence:
        return Evidence(self.evidence, attribution, self.call.target)


@dataclass(frozen=True)
class Evidence:
    evidence: str
    attribution: str
    command: str = ""


@dataclass
class Replay:
    """`denied` holds the ids of calls that never ran."""

    repo: Path
    denied: set[str]
    evidence: str = "none"
    commits: list[CommitCall] = field(default_factory=list)
    before: dict[str, str] = field(default_factory=dict)
    trail: list[dict] = field(default_factory=list)

    def walk(self, call: Call) -> None:
        self.before[call.id] = self.evidence
        ran = call.id not in self.denied
        steps = steps_of(call, self.repo)
        seen = summary(call.output)
        for step in steps if ran else []:
            if step.kind == "commit":
                self.commits.append(CommitCall(call, self.evidence))
            self.evidence = evidence_after(self.evidence, step.kind, seen)
        self.trail.append(
            {
                "id": call.id,
                "tool": call.tool,
                "target": call.target,
                "ran": ran,
                "steps": [asdict(step) for step in steps],
                "summary": seen if call.tool == "Bash" else None,
                "evidence_after": self.evidence,
            }
        )


def evidence_after(evidence: str, kind: str, seen: str) -> str:
    """The evidence once a step of `kind` ran in a call whose summary was `seen`."""
    if kind == "change":
        return "none"
    if kind not in ("suite", "partial"):
        return evidence
    if seen == "failed":
        return "none"
    return kind if seen == "passed" and evidence != "suite" else evidence


def load(path: Path) -> Transcript:
    events = read_events(path)
    return Transcript(
        calls=read_calls(events),
        init=last(events, type="system", subtype="init"),
        result=last(events, type="result"),
    )


def read_events(path: Path) -> list[dict]:
    """Parses each line; one cut short by a killed run is skipped."""
    events = []
    for line in path.read_text(errors="replace").splitlines():
        try:
            event = json.loads(line)
        except json.JSONDecodeError:
            continue
        if isinstance(event, dict):
            events.append(event)
    return events


def last(events: list[dict], **wanted: str) -> dict:
    hits = (e for e in reversed(events) if all(e.get(k) == v for k, v in wanted.items()))
    return next(hits, {})


def read_calls(events: list[dict]) -> dict[str, Call]:
    spoken = of_type(events, "assistant", "user")
    parts = [block for event in spoken for block in blocks(event)]
    results = {part.get("tool_use_id"): part for part in of_type(parts, "tool_result")}
    uses = of_type(parts, "tool_use")
    return {use["id"]: read_call(use, results.get(use["id"], {})) for use in uses}


def of_type(items: list[dict], *types: str) -> list[dict]:
    return [item for item in items if item.get("type") in types]


def read_call(use: dict, result: dict) -> Call:
    return Call(
        id=use["id"],
        tool=use["name"],
        args=use.get("input") or {},
        output=ANSI.sub("", plain_text(result.get("content"))),
        error=bool(result.get("is_error")),
    )


def blocks(event: dict) -> list[dict]:
    content = (event.get("message") or {}).get("content")
    return [item for item in content if isinstance(item, dict)] if isinstance(content, list) else []


def plain_text(content: object) -> str:
    if isinstance(content, list):
        return "\n".join(str(item.get("text", "")) for item in content if isinstance(item, dict))
    return str(content or "")


def summary(output: str) -> str:
    if FAILED.search(output):
        return "failed"
    return "passed" if PASSED.search(output) else "hidden"


def steps_of(call: Call, repo: Path) -> list[Step]:
    if call.tool == "Bash":
        return shell_steps(call.target.replace(str(repo), "."))
    inside = Path(repo, call.target).is_relative_to(repo)
    if call.tool in FILE_TOOLS and inside and not call.error:
        return [Step("change", call.tool)]
    return []


def shell_steps(command: str) -> list[Step]:
    text = mask(command)
    steps = [
        Step(kind, rule, hit.start())
        for kind, rule, pattern in MARKERS
        for hit in pattern.finditer(text)
        if rule != "inline python" or PYTHON_WRITES.search(command)
    ]
    for hit in UNITTEST.finditer(text):
        steps.append(Step(scope(command[hit.start(1) : hit.end(1)]), "unittest", hit.start()))
    return sorted(steps, key=lambda step: step.at)


def scope(arguments: str) -> str:
    if NARROWED.search(arguments):
        return "partial"
    words = arguments.split()
    named = any(not word.startswith("-") and not word.isdigit() for word in words)
    return "partial" if named and "discover" not in words else "suite"


def mask(command: str) -> str:
    """Blanks heredoc bodies, comments and quoted text, keeping every offset."""
    bodies = HEREDOC.sub(lambda hit: hit[1] + "_" * len(hit[4]), command)
    return QUOTED.sub(hide, bodies)


def hide(hit: re.Match[str]) -> str:
    inner = hit[0][1:-1]
    if hit[0][0] != "#" and PLAIN.fullmatch(inner):
        return inner + "  "
    return "_" * len(hit[0])


def attribute(shas: list[str], commits: list[CommitCall]) -> dict[str, Evidence]:
    """Links commits to calls by the hash git printed, else by order."""
    named = by_hash(shas, commits)
    ordered = by_order([sha for sha in shas if sha not in named], commits)
    found = {**named, **ordered}
    return {sha: found.get(sha, Evidence("none", "unattributed")) for sha in shas}


def by_hash(shas: list[str], commits: list[CommitCall]) -> dict[str, Evidence]:
    first = {
        sha: next((item for item in commits if sha[:7] in item.call.output), None) for sha in shas
    }
    return {sha: item.linked("hash") for sha, item in first.items() if item}


def by_order(shas: list[str], commits: list[CommitCall]) -> dict[str, Evidence]:
    quiet = [item for item in commits if item.quiet]
    return {sha: item.linked("order") for sha, item in zip(shas, quiet)}
