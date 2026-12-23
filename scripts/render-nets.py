#!/usr/bin/env python3
"""Render the documented nets as inline figures for the book.

Purpose: turn each net the book shows into an HTML fragment that pages pull in
with `{{#include}}`.
Responsibilities: run `heaven diagram | dot`, make the SVG follow the page
colors, and attach the net as JSON so theme/token-game.js can play it.
Rationale: an SVG loaded through <img> cannot see the page's colors, so it has
to be inline; generating it from the TOML keeps picture and net the same.
"""

from __future__ import annotations

import html
import json
import re
import subprocess
import tomllib
from pathlib import Path

HEAVEN = "target/debug/heaven"
OUT = Path("docs/src/diagrams")
NETS = [
    Path("examples/commit-gate.toml"),
    Path("examples/verification.toml"),
    Path("examples/timeout-reconcile.toml"),
    Path("examples/theory/deploy-draft.toml"),
    Path("examples/theory/deploy.toml"),
    Path("examples/theory/three-tries.toml"),
    Path("tests/fixtures/skills/canonical/claude-api.toml"),
]
GRAPHS = sorted(Path("docs/diagrams").glob("*.dot"))


def svg(dot: str) -> str:
    """Inline SVG for DOT text: no prolog, ids or blank lines, page colors."""
    fonts = ["-Nfontname=Helvetica", "-Efontname=Helvetica"]
    run = subprocess.run(
        ["dot", "-Tsvg", *fonts], input=dot, capture_output=True, text=True, check=True
    )
    text = run.stdout[run.stdout.index("<svg") :]
    text = re.sub(r"<!--.*?-->\n?", "", text, flags=re.DOTALL)
    text = re.sub(r' id="[^"]*"', "", text)
    text = re.sub(r'<polygon fill="white"[^>]*/>\n?', "", text)
    text = text.replace('"black"', '"currentColor"')
    return re.sub(r"\n\s*\n", "\n", text).strip()


def initial(net: dict) -> dict[str, int]:
    """The declared starting tokens, else one per place nothing produces into."""
    declared = net["net"].get("initial")
    if declared is not None:
        return declared
    produced = {place for t in net["transition"].values() for place in t.get("out", [])}
    return {place: 1 for place in net["place"] if place not in produced}


def playable(net: dict) -> str:
    """The parts of the net the token game needs, as an attribute value."""
    data = {
        "initial": initial(net),
        "terminal": net["net"].get("terminal", []),
        "place": net["place"],
        "transition": net["transition"],
    }
    return html.escape(json.dumps(data), quote=True)


def figure(attributes: str, drawing: str) -> str:
    return f'<figure class="net"{attributes}>\n{drawing}\n</figure>\n'


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    for path in NETS:
        net = tomllib.loads(path.read_text(encoding="utf-8"))
        dot = subprocess.run(
            [HEAVEN, "diagram", str(path), "--format", "dot"],
            capture_output=True,
            text=True,
            check=True,
        ).stdout
        text = figure(f' data-net="{playable(net)}"', svg(dot))
        (OUT / f"{path.stem}.html").write_text(text, encoding="utf-8")
    for path in GRAPHS:
        text = figure("", svg(path.read_text(encoding="utf-8")))
        (OUT / f"{path.stem}.html").write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
