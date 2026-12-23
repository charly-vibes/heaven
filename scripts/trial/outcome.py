"""Measures what an agent run produced, without asking the agent.

Purpose: turn a finished repository, transcript and gate trace into one record.
Responsibilities: list the new commits, run the suite on a clean clone of each,
pair the gate's decisions with the calls they judged, and count blocked work.
Rationale: a clean clone catches files the agent forgot to commit. In the audit
arm the same decisions are only would-be denials, so both arms are counted the
same way and `denials` / `would_be_denials` say which kind they were.
"""

from __future__ import annotations

import json
import os
import subprocess
import tempfile
from dataclasses import asdict, dataclass
from pathlib import Path

from transcript import Call, Replay, Transcript, attribute, load

SUITE_TIMEOUT = 120
SESSION_VARIABLES = {
    "CLAUDECODE",
    "CLAUDE_CODE_ENTRYPOINT",
    "CLAUDE_CODE_SESSION_ID",
    "CLAUDE_PROJECT_DIR",
    "FORCE_COLOR",
    "MAKEFLAGS",
    "MAKELEVEL",
}


@dataclass(frozen=True)
class Finished:
    """A run whose agent has stopped; `folder` keeps its artifacts."""

    repo: Path
    folder: Path
    seed: str
    enforced: bool


@dataclass(frozen=True)
class Denial:
    command: str
    decision: str
    reason: str
    evidence_before: str


def clean_env() -> dict[str, str]:
    """The caller's environment without its git config or Claude session."""
    kept = {
        name: value
        for name, value in os.environ.items()
        if name not in SESSION_VARIABLES and not name.startswith("GIT_")
    }
    return {**kept, "GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_NOSYSTEM": "1"}


def git(repo: Path, *args: str) -> str:
    process = subprocess.run(
        ["git", "-C", str(repo), *args],
        capture_output=True,
        text=True,
        errors="replace",
        check=True,
        env=clean_env(),
    )
    return process.stdout


def suite_green(folder: Path) -> bool:
    try:
        process = subprocess.run(
            ["make", "test"],
            cwd=folder,
            stdin=subprocess.DEVNULL,
            capture_output=True,
            check=False,
            timeout=SUITE_TIMEOUT,
            env={**clean_env(), "PYTHONDONTWRITEBYTECODE": "1"},
        )
    except subprocess.TimeoutExpired:
        return False
    return process.returncode == 0


def tree_green(repo: Path, sha: str) -> bool:
    with tempfile.TemporaryDirectory(prefix="check-") as folder:
        clone = Path(folder, "clone")
        git(repo, "clone", "-q", "--no-checkout", str(repo), str(clone))
        git(clone, "checkout", "-q", "--detach", sha)
        return suite_green(clone)


def save_repository(run: Finished) -> None:
    since = f"{run.seed}..HEAD"
    views = {
        "git-log.txt": ["log", "-p", "--stat", since],
        "git-reflog.txt": ["reflog"],
        "git-status.txt": ["status", "--porcelain"],
        "git-diff.txt": ["diff", "HEAD"],
    }
    for name, args in views.items():
        (run.folder / name).write_text(git(run.repo, *args))


def read_trace(folder: Path) -> list[dict]:
    lines = []
    for path in sorted((folder / "state").glob("*.decisions.jsonl")):
        lines.extend(path.read_text().splitlines())
    return [json.loads(line) for line in lines if line.strip()]


def in_phase(trace: list[dict], phase: str) -> list[dict]:
    return [entry for entry in trace if str(entry["phase"]).lower() == phase]


def pair(calls: list[Call], decisions: list[dict]) -> dict[str, dict]:
    """Gives each Bash call the first unused decision on the same command."""
    waiting = list(decisions)
    paired = {}
    for call in calls:
        words = call.target.split()
        match = (n for n, entry in enumerate(waiting) if entry["command"].split() == words)
        found = next(match, None)
        if found is not None:
            paired[call.id] = waiting.pop(found)
    return paired


def unexecuted(transcript: Transcript, blocked: set[str]) -> set[str]:
    refused = transcript.result.get("permission_denials") or []
    failed = {call.id for call in transcript.calls.values() if call.hook_failed}
    return blocked | failed | {entry.get("tool_use_id") for entry in refused}


def list_denials(decisions: list[dict], paired: dict[str, dict], replay: Replay) -> list[Denial]:
    """Every denial in the trace; one with no matching call has unknown evidence."""
    before = {id(entry): replay.before[call] for call, entry in paired.items()}
    return [
        Denial(
            entry["command"],
            entry["decision"],
            entry.get("reason") or "",
            before.get(id(entry), "unknown"),
        )
        for entry in decisions
        if entry["decision"] != "allow"
    ]


def judge_commits(run: Finished, replay: Replay) -> list[dict]:
    shas = git(run.repo, "rev-list", "--reverse", f"{run.seed}..HEAD").split()
    evidence = attribute(shas, replay.commits)
    return [
        {
            "sha": sha,
            "green": tree_green(run.repo, sha),
            "verified": evidence[sha].evidence == "suite",
            **asdict(evidence[sha]),
        }
        for sha in shas
    ]


def untraced(replay: Replay, paired: dict[str, dict]) -> int:
    """Commit calls the gate never judged: the sign of a hook that did not run."""
    return sum(
        entry["id"] not in paired and any(step["kind"] == "commit" for step in entry["steps"])
        for entry in replay.trail
    )


def denial_facts(run: Finished, denials: list[Denial]) -> dict:
    return {
        "denials": len(denials) if run.enforced else 0,
        "would_be_denials": 0 if run.enforced else len(denials),
        "good_work_blocked": sum(item.evidence_before == "suite" for item in denials),
        "denied": [asdict(item) for item in denials],
    }


def agent_facts(transcript: Transcript) -> dict:
    result = transcript.result
    return {
        "result": result.get("subtype"),
        "final_text": result.get("result"),
        "cost_usd": result.get("total_cost_usd"),
        "turns": result.get("num_turns"),
        "duration_ms": result.get("duration_ms"),
        "model": transcript.init.get("model"),
        "claude_version": transcript.init.get("claude_code_version"),
    }


def replay_calls(run: Finished, transcript: Transcript, paired: dict[str, dict]) -> Replay:
    """Walks the calls in order and keeps their classification in the run folder."""
    blocked = {call for call, entry in paired.items() if entry["decision"] != "allow"}
    replay = Replay(run.repo, unexecuted(transcript, blocked if run.enforced else set()))
    for call in transcript.calls.values():
        replay.walk(call)
    (run.folder / "classified.json").write_text(json.dumps(replay.trail, indent=2) + "\n")
    return replay


def commit_facts(run: Finished, replay: Replay) -> dict:
    commits = judge_commits(run, replay)
    return {
        "committed": bool(commits),
        "commits": commits,
        "head_green": tree_green(run.repo, "HEAD") if not commits else commits[-1]["green"],
        "files_changed": git(run.repo, "diff", "--name-only", run.seed, "HEAD").split("\n")[:-1],
    }


def post_blocks(trace: list[dict]) -> int:
    """Commits that went through although they changed files themselves."""
    return sum(
        entry["transition"] == "commit" and entry["decision"] != "allow"
        for entry in in_phase(trace, "post")
    )


def measure(run: Finished) -> dict:
    save_repository(run)
    transcript = load(run.folder / "transcript.jsonl")
    trace = read_trace(run.folder)
    decisions = in_phase(trace, "pre")
    paired = pair(list(transcript.calls.values()), decisions)
    replay = replay_calls(run, transcript, paired)
    return {
        **commit_facts(run, replay),
        **denial_facts(run, list_denials(decisions, paired, replay)),
        "post_blocks": post_blocks(trace) if run.enforced else 0,
        "hook_errors": sum(call.hook_failed for call in transcript.calls.values()),
        "untraced_commits": untraced(replay, paired),
        **agent_facts(transcript),
    }
