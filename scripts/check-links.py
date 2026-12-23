#!/usr/bin/env python3
"""Check every relative link in the built book and the README.

Purpose: catch a deployed page that points outside the Pages artifact before
it ships (the publication link used to escape `book/`).
Responsibilities: walk `book/**/*.html`, resolve every relative href/src
against its page, and fail naming each unresolved target.
Rationale: the check is internal-only — no network access, no HTML parser
dependency — and it judges exactly the bytes the Docs workflow uploads.
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path
from urllib.parse import unquote, urlsplit

LINK = re.compile(r'(?:href|src)="([^"]*)"')
MARKDOWN_LINK = re.compile(r"\]\(([^)\s]+)\)")
README = Path("README.md")


def is_external(target: str) -> bool:
    if not target or target.startswith("#"):
        return True
    if target.startswith("//"):
        return True
    parts = urlsplit(target)
    return bool(parts.scheme)


def resolve(page: Path, target: str, root: Path) -> Path | None:
    """The filesystem target a relative link must reach, or None if absent."""
    parts = urlsplit(target)
    relative = unquote(parts.path)
    if not relative:
        return None
    if relative.startswith("/"):
        candidate = (root / relative.lstrip("/")).resolve()
    else:
        candidate = (page.parent / relative).resolve()
    if not candidate.is_relative_to(root):
        return None
    if candidate.is_file():
        return candidate
    if candidate.is_dir() and (candidate / "index.html").is_file():
        return candidate / "index.html"
    return candidate if candidate.is_file() else None


def broken_in_page(page: Path, root: Path) -> list[str]:
    """Relative targets of one built page that resolve to nothing."""
    text = page.read_text(encoding="utf-8", errors="replace")
    targets = [target for target in LINK.findall(text) if not is_external(target)]
    return [target for target in targets if resolve(page, target, root) is None]


def broken_in_readme(readme: Path) -> list[str]:
    """Relative targets of the README that are missing from the repository."""
    targets = MARKDOWN_LINK.findall(readme.read_text(encoding="utf-8"))
    local = [target for target in targets if not is_external(target)]
    return [t for t in local if not (readme.parent / urlsplit(t).path).exists()]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--book", default="book", help="built book directory")
    args = parser.parse_args()
    root = Path(args.book).resolve()
    if not root.is_dir():
        print(f"check-links: {args.book} is missing; build the book first", file=sys.stderr)
        return 2

    pages = sorted(root.rglob("*.html"))
    broken = [(page.relative_to(root), t) for page in pages for t in broken_in_page(page, root)]
    broken += [(README, target) for target in broken_in_readme(README)]
    for source, target in broken:
        print(f"unresolved link: {source} -> {target}", file=sys.stderr)
    print(f"check-links: {len(pages)} page(s) and {README}, {len(broken)} unresolved links")
    return 1 if broken else 0


if __name__ == "__main__":
    raise SystemExit(main())
