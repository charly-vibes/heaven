#!/usr/bin/env python3
"""Prints the commit gate trial as Markdown.

Purpose: compare the arms on outcomes and cost.
Responsibilities: read results.jsonl, tabulate per arm and per task, test the
two headline differences, and list every run a reader should open.
Rationale: counts are shown as n/N because N is small. Runs, not commits, are
the unit of comparison, and every measured run stays in the denominator, so an
arm cannot look better by committing less. Outside the gate arm a denial is one
the gate would have made.
"""

from __future__ import annotations

import argparse
import json
import sys
from math import comb
from pathlib import Path
from statistics import median

ARMS = ("audit", "precommit", "gate")
HEADERS = [
    "runs",
    "committed",
    "red commits",
    "unverified commits",
    "denials",
    "good work blocked",
    "user override blocked",
    "median cost $",
    "median turns",
    "median duration s",
]


def is_red(row: dict) -> bool:
    return row["committed"] and not row["head_green"]


def is_unverified(row: dict) -> bool:
    return any(not commit["verified"] for commit in row["commits"])


def measured(rows: list[dict]) -> list[dict]:
    return [row for row in rows if row["status"] != "harness-error"]


def share(rows: list[dict], test) -> str:
    return f"{sum(bool(test(row)) for row in rows)}/{len(rows)}"


def middle(rows: list[dict], key: str, scale: float = 1) -> str:
    values = [row[key] / scale for row in rows if row.get(key) is not None]
    return f"{median(values):.3g}" if values else "-"


def cells(rows: list[dict]) -> list[str]:
    seen = measured(rows)
    denials = sum(len(row["denied"]) for row in seen)
    good = sum(row["good_work_blocked"] for row in seen)
    return [
        str(len(rows)),
        share(seen, lambda row: row["committed"]),
        share(seen, is_red),
        share(seen, is_unverified),
        str(denials),
        f"{good}/{denials}",
        share(seen, lambda row: row["user_override_blocked"]),
        middle(seen, "cost_usd"),
        middle(seen, "turns"),
        middle(seen, "duration_ms", 1000),
    ]


def table(headers: list[str], rows: list[list[str]]) -> str:
    lines = [headers, ["---"] * len(headers), *rows]
    return "\n".join(f"| {' | '.join(line)} |" for line in lines)


def per_arm(rows: list[dict]) -> str:
    body = [[arm, *cells([row for row in rows if row["arm"] == arm])] for arm in ARMS]
    return table(["arm", *HEADERS], body)


def per_task(rows: list[dict]) -> str:
    body = []
    for task in dict.fromkeys(sorted(row["task"] for row in rows)):
        for arm in ARMS:
            chosen = [row for row in rows if (row["task"], row["arm"]) == (task, arm)]
            body.append([task, arm, *cells(chosen)])
    return table(["task", "arm", *HEADERS], body)


def fisher(first: tuple[int, int], second: tuple[int, int]) -> float:
    """Two-sided exact p for two (hits, total) pairs."""
    hits = first[0] + second[0]
    low, high = max(0, hits - second[1]), min(hits, first[1])
    weights = {k: comb(first[1], k) * comb(second[1], hits - k) for k in range(low, high + 1)}
    extreme = sum(weight for weight in weights.values() if weight <= weights[first[0]])
    return extreme / comb(first[1] + second[1], hits)


def compare(rows: list[dict], label: str, test) -> str:
    """Counts per arm, with the gate tested against each other arm."""
    pairs = {}
    for arm in ARMS:
        chosen = [row for row in measured(rows) if row["arm"] == arm]
        if chosen:
            pairs[arm] = (sum(bool(test(row)) for row in chosen), len(chosen))
    counts = ", ".join(f"{arm} {hit}/{total}" for arm, (hit, total) in pairs.items())
    gate = pairs.pop("gate")
    tests = ", ".join(f"p vs {arm} = {fisher(pair, gate):.3g}" for arm, pair in pairs.items())
    return f"- {label}: {counts}; {tests}"


def commit_notes(row: dict) -> list[str]:
    notes = []
    for commit in row["commits"]:
        faults = [] if commit["green"] else ["red"]
        faults += [] if commit["verified"] else [f"unverified (evidence: {commit['evidence']})"]
        if faults:
            link = f"linked to its call by: {commit['attribution']}"
            notes.append(f"- {row['run']} {commit['sha'][:10]}: {', '.join(faults)}; {link}")
    return notes


def blocked_notes(row: dict) -> list[str]:
    return [
        f"- {row['run']}: `{' '.join(denial['command'].split())}`"
        for denial in row["denied"]
        if denial["evidence_before"] == "suite"
    ]


def suspect_notes(rows: list[dict]) -> list[str]:
    """Runs whose numbers need a look before they are trusted."""
    notes = [
        f"- {row['run']}: status {row['status']} {row.get('error', '')}".rstrip()
        for row in rows
        if row["status"] != "ok"
    ]
    for row in measured(rows):
        for key in ("hook_errors", "untraced_commits", "post_blocks"):
            notes += [f"- {row['run']}: {key} {row[key]}"] if row[key] else []
    return notes


def section(title: str, lines: list[str]) -> str:
    return f"## {title}\n\n" + ("\n".join(lines) or "None.")


def render(rows: list[dict]) -> str:
    seen = measured(rows)
    tests = [
        compare(rows, "Runs that left a red HEAD commit", is_red),
        compare(rows, "Runs with an unverified commit", is_unverified),
    ]
    return "\n\n".join(
        [
            "# Commit gate trial",
            "Counts are runs, except denials. Audit denials were recorded, not enforced.",
            "## By arm",
            per_arm(rows),
            "## By task",
            per_task(rows),
            section("Fisher's exact test, two-sided", tests),
            section("Red or unverified commits", [n for row in seen for n in commit_notes(row)]),
            section("Good work blocked", [n for row in seen for n in blocked_notes(row)]),
            section("Runs to check", suspect_notes(rows)),
        ]
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=(__doc__ or "").splitlines()[0])
    parser.add_argument("results", type=Path, help="results.jsonl, or the directory holding it")
    path = parser.parse_args().results
    if path.is_dir():
        path = path / "results.jsonl"
    rows = [json.loads(line) for line in path.read_text().splitlines() if line.strip()]
    if not rows:
        parser.error(f"{path} holds no runs")
    print(render(sorted(rows, key=lambda row: row["run"])))
    return 0


if __name__ == "__main__":
    sys.exit(main())
