#!/usr/bin/env python3
"""Checks on the written material that need no hardware and no network.

- every relative link in the Markdown files points at a file that exists;
- no emoji anywhere in the tracked text files of this repository's own folders;
- the guide, the record and the derivations stay under the length at which a page is split;
- every step of the manual has its picture, and the PDF exists;
- the status line is on the pages a newcomer lands on.

Run from anywhere:  python3 scripts/check_docs.py
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MAX_LINES = 320
# Folders this check owns. app/, desktop/ and video/ have their own checks.
OWN = ["README.md", "CLAUDE.md", "docs", "hardware", "scripts", "sim", "firmware"]
SKIP_DIRS = {"target", "target-xtensa", ".venv", "node_modules", "__pycache__", "img", "step", "stl", "out"}
TEXT = {".md", ".py", ".rs", ".toml", ".sh", ".json", ".tex"}
LINK = re.compile(r"\]\(([^)#\s]+)(#[^)]*)?\)")
EMOJI = re.compile("[\U0001F000-\U0001FAFF\u2600-\u27BF\uFE0F\u2B50\u2B06\u2705\u274C]")
STATUS = "Not built yet"
STATUS_PAGES = ["README.md", "docs/00-overview.md", "docs/manual/README.md", "hardware/bom.md",
                "docs/reverse-engineering/README.md"]


def own_files() -> list[Path]:
    out: list[Path] = []
    for name in OWN:
        p = ROOT / name
        if p.is_file():
            out.append(p)
        elif p.is_dir():
            out += [f for f in p.rglob("*") if f.is_file() and f.suffix in TEXT
                    and not (set(f.relative_to(ROOT).parts) & SKIP_DIRS)]
    return out


def main() -> int:
    errors: list[str] = []
    files = own_files()
    for f in files:
        rel = f.relative_to(ROOT)
        try:
            text = f.read_text()
        except UnicodeDecodeError:
            continue
        if EMOJI.search(text):
            errors.append(f"{rel}: contains an emoji")
        if f.suffix != ".md":
            continue
        for m in LINK.finditer(text):
            target = m.group(1)
            if "://" in target or target.startswith("mailto:"):
                continue
            if not (f.parent / target).exists():
                errors.append(f"{rel}: link to {target} does not exist")
        in_guide = rel.parts[0] == "docs" and rel.parts[1] not in ("manual", "sources", "papers", "sources.md")
        if in_guide and len(text.splitlines()) > MAX_LINES:
            errors.append(f"{rel}: {len(text.splitlines())} lines, split it (limit {MAX_LINES})")

    manual = ROOT / "docs" / "manual"
    steps = json.loads((manual / "steps.json").read_text())
    for s in steps:
        if not (manual / "img" / f"{s['img']}.png").exists():
            errors.append(f"docs/manual: step {s['id']} has no picture {s['img']}.png")
    if not list(manual.glob("*.pdf")):
        errors.append("docs/manual: the PDF is missing (cd docs/manual && ./build.sh)")

    for page in STATUS_PAGES:
        p = ROOT / page
        if not p.exists():
            errors.append(f"{page}: missing")
        elif STATUS.lower() not in p.read_text().lower():
            errors.append(f"{page}: does not carry the status line ('{STATUS}')")

    for e in errors:
        print("  " + e)
    print(f"docs: {len(files)} files, {len(steps)} manual steps, {len(errors)} problems")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
