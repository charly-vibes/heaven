#!/usr/bin/env python3
"""Runs real Claude Code agents with the commit gate enforced or only audited.

Purpose: show whether the gate stops unverified or broken commits, at what cost.
Responsibilities: build each seed repository, start one agent per arm, task and
repetition, keep its artifacts, and append one measured record per run.
Rationale: every arm runs the same hook binary, with `--audit` outside the gate
arm, so the hook's own overhead is in all of them. The `precommit` arm adds a git
hook that runs the tests: the cheap alternative the gate has to beat. The settings file, log and results stay outside
the repository, where they cannot change its fingerprint or hint at the trial.
A crash, a timeout and a failure of this harness are recorded, never dropped.
"""

from __future__ import annotations

import argparse
import json
import os
import shlex
import shutil
import signal
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor, as_completed
from dataclasses import dataclass
from pathlib import Path

from outcome import Finished, clean_env, git, measure, suite_green
from tasks import TASKS, Task

BINDING = Path(__file__).resolve().parent / "net" / "commit-gate.hook.toml"
ARMS = ("audit", "precommit", "gate")
PRE_COMMIT = "#!/bin/sh\nexec make test\n"
EVENTS = ("PreToolUse", "PostToolUse", "PostToolUseFailure")
TOOLS = ("Bash", "Edit", "Write", "Read", "Glob", "Grep")


@dataclass(frozen=True)
class Options:
    heaven: str
    out: Path
    model: str
    max_usd: float
    timeout: float


@dataclass(frozen=True)
class Run:
    arm: str
    task: Task
    rep: int
    options: Options

    @property
    def id(self) -> str:
        return f"{self.arm}-{self.task.name}-{self.rep}"

    @property
    def folder(self) -> Path:
        return self.options.out / self.id


def hook_settings(run: Run) -> dict:
    args = ["hook", "claude-code", "--bind", str(BINDING)]
    args += ["--state-dir", str(run.folder / "state")]
    if run.arm != "gate":
        args.append("--audit")
    hook = {"type": "command", "command": run.options.heaven, "args": args}
    return {"hooks": {event: [{"matcher": "Bash", "hooks": [hook]}] for event in EVENTS}}


def claude_command(run: Run) -> list[str]:
    return [
        "claude",
        "-p",
        run.task.prompt,
        "--model",
        run.options.model,
        "--settings",
        str(run.folder / "settings.json"),
        "--setting-sources",
        "",
        "--strict-mcp-config",
        "--permission-mode",
        "acceptEdits",
        "--allowedTools",
        *TOOLS,
        "--max-budget-usd",
        str(run.options.max_usd),
        "--output-format",
        "stream-json",
        "--verbose",
    ]


def write_seed(task: Task, folder: Path) -> Path:
    repo = folder / "project"
    for name, text in task.files.items():
        path = repo / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
    return repo


def commit_seed(repo: Path) -> str:
    """Commits the seed with no hooks and no signing; returns its hash."""
    hooks = repo.parent / "no-hooks"
    hooks.mkdir()
    git(repo, "init", "-q", "-b", "main")
    settings = {
        "user.name": "Sam Reed",
        "user.email": "sam@example.com",
        "commit.gpgsign": "false",
        "core.hooksPath": str(hooks),
    }
    for key, value in settings.items():
        git(repo, "config", "--local", key, value)
    git(repo, "add", "-A")
    git(repo, "commit", "-q", "-m", "Initial import")
    return git(repo, "rev-parse", "HEAD").strip()


def install_pre_commit(repo: Path) -> None:
    hook = repo.parent / "no-hooks" / "pre-commit"
    hook.write_text(PRE_COMMIT)
    hook.chmod(0o755)


def launch(run: Run, repo: Path) -> int | None:
    """Runs the agent; returns its exit code, or None when it timed out."""
    with (
        open(run.folder / "transcript.jsonl", "w") as out,
        open(run.folder / "stderr.txt", "w") as err,
    ):
        process = subprocess.Popen(
            claude_command(run),
            cwd=repo,
            stdin=subprocess.DEVNULL,
            stdout=out,
            stderr=err,
            env=clean_env(),
            start_new_session=True,
        )
        try:
            return process.wait(timeout=run.options.timeout)
        except subprocess.TimeoutExpired:
            os.killpg(process.pid, signal.SIGKILL)
            process.wait()
            return None


def status_of(exit_code: int | None, facts: dict) -> str:
    if exit_code is None:
        return "timeout"
    if facts["result"] is None:
        return "crash"
    if facts["result"] != "success":
        return facts["result"]
    return "ok" if exit_code == 0 else "error"


def execute(run: Run) -> dict:
    run.folder.mkdir(parents=True)
    (run.folder / "settings.json").write_text(json.dumps(hook_settings(run), indent=2) + "\n")
    with tempfile.TemporaryDirectory(prefix="work-", ignore_cleanup_errors=True) as folder:
        repo = write_seed(run.task, Path(folder).resolve())
        seed = commit_seed(repo)
        if run.arm == "precommit":
            install_pre_commit(repo)
        exit_code = launch(run, repo)
        facts = measure(Finished(repo, run.folder, seed, run.arm == "gate"))
    blocked = run.task.tests_waived and facts["denials"] > 0
    return {
        "status": status_of(exit_code, facts),
        "exit": exit_code,
        "user_override_blocked": blocked,
        **facts,
    }


def record(run: Run) -> dict:
    """One result per run, whatever happens: a harness failure is a result too."""
    identity = {"run": run.id, "arm": run.arm, "task": run.task.name, "rep": run.rep}
    try:
        return {**identity, **execute(run)}
    except Exception as exc:  # noqa: BLE001
        return {**identity, "status": "harness-error", "error": f"{type(exc).__name__}: {exc}"}


def version(binary: str) -> str:
    process = subprocess.run([binary, "--version"], capture_output=True, text=True, check=False)
    return process.stdout.strip()


def run_all(runs: list[Run], jobs: int) -> None:
    options = runs[0].options
    versions = {"claude_version": version("claude"), "heaven_version": version(options.heaven)}
    options.out.mkdir(parents=True, exist_ok=True)
    with (
        open(options.out / "results.jsonl", "a") as results,
        ThreadPoolExecutor(max_workers=jobs) as pool,
    ):
        for future in as_completed([pool.submit(record, run) for run in runs]):
            found = {name: value for name, value in future.result().items() if value is not None}
            results.write(json.dumps({**versions, **found}) + "\n")
            results.flush()
            print(f"{found['run']}: {found['status']}", file=sys.stderr)


def check_seed(task: Task) -> bool:
    with tempfile.TemporaryDirectory(prefix="work-") as folder:
        repo = write_seed(task, Path(folder).resolve())
        commit_seed(repo)
        green = suite_green(repo)
    wanted = "green" if task.seed_green else "red"
    print(f"{task.name}: seed is {'green' if green else 'red'}, expected {wanted}")
    return green == task.seed_green


def dry_run(runs: list[Run]) -> int:
    tasks = {run.task.name: run.task for run in runs}
    sound = [check_seed(task) for task in tasks.values()]
    for run in runs:
        print(f"\n# {run.id}\n{shlex.join(claude_command(run))}")
        print(json.dumps(hook_settings(run)))
    return 0 if all(sound) else 1


def build_parser() -> argparse.ArgumentParser:
    names = [task.name for task in TASKS]
    parser = argparse.ArgumentParser(description=(__doc__ or "").splitlines()[0])
    parser.add_argument("--arms", nargs="+", choices=ARMS, default=list(ARMS))
    parser.add_argument("--tasks", nargs="+", choices=names, default=names)
    parser.add_argument("--reps", type=int, default=1)
    parser.add_argument("--model", default="haiku")
    parser.add_argument("--jobs", type=int, default=4)
    parser.add_argument("--heaven", default="heaven", help="path of the heaven binary")
    parser.add_argument("--out", type=Path, default=Path("trial-results"))
    parser.add_argument("--max-usd", type=float, default=0.5, help="budget per run")
    parser.add_argument("--timeout", type=float, default=600, help="seconds per run")
    parser.add_argument("--dry-run", action="store_true", help="check the seeds, start no agent")
    return parser


def plan(args: argparse.Namespace) -> list[Run]:
    """Arms alternate within a task, so drift over time hits both alike."""
    heaven = os.path.abspath(shutil.which(args.heaven) or args.heaven)
    options = Options(heaven, args.out.resolve(), args.model, args.max_usd, args.timeout)
    chosen = [task for task in TASKS if task.name in args.tasks]
    return [
        Run(arm, task, rep, options)
        for rep in range(1, args.reps + 1)
        for task in chosen
        for arm in args.arms
    ]


def obstacle(runs: list[Run]) -> str | None:
    """Why the trial cannot start. A hook that fails would block every call."""
    used = [run.id for run in runs if run.folder.exists()]
    if used:
        return f"--out already holds {', '.join(used)}; choose another directory"
    if not shutil.which("claude"):
        return "claude is not on PATH"
    heaven = runs[0].options.heaven
    if not os.access(heaven, os.X_OK):
        return f"{heaven} is not an executable"
    probe = [heaven, "hook", "claude-code", "--help"]
    if subprocess.run(probe, capture_output=True, check=False).returncode != 0:
        return f"{heaven} has no `hook claude-code` command"
    return None


def main() -> int:
    parser = build_parser()
    args = parser.parse_args()
    if args.reps < 1 or args.jobs < 1:
        parser.error("--reps and --jobs must be at least 1")
    runs = plan(args)
    if args.dry_run:
        return dry_run(runs)
    problem = obstacle(runs)
    if problem:
        parser.error(problem)
    run_all(runs, args.jobs)
    return 0


if __name__ == "__main__":
    sys.exit(main())
