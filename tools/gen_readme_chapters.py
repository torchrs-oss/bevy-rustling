#!/usr/bin/env python3
"""Writes the chapter list in README.md, between the CHAPTERS markers.

Titles and counts come from exercises/*/chapter.toml, the parts from CURRICULUM.md.

    python3 tools/gen_readme_chapters.py            # rewrite the list
    python3 tools/gen_readme_chapters.py --check    # exit 1 if the list is out of date
"""
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "tools"))
from readme.course import load  # noqa: E402


def chapters(course):
    out = [f"{course.count} exercises in {len(course.chapters)} chapters, meant to be solved in order. "
           "Three chapters are larger staged puzzles that pull a whole part together.", ""]
    for part in course.parts:
        out += [f"### {part.heading}", "", "| # | Chapter | Exercises |", "| --- | --- | ---: |"]
        out += [f"| {c.number} | [{c.title}](exercises/{c.dir}) | {len(c.exercises)} |" for c in part.chapters]
        out.append("")
    out.append("The full map of what each chapter teaches is in [CURRICULUM.md](CURRICULUM.md).")
    return "\n".join(out)


def main():
    path = os.path.join(ROOT, "README.md")
    with open(path, encoding="utf-8") as f:
        old = f.read()
    block = f"<!-- CHAPTERS -->\n{chapters(load(ROOT))}\n<!-- /CHAPTERS -->"
    new, found = re.subn(r"<!-- CHAPTERS -->.*?<!-- /CHAPTERS -->", lambda _: block, old, flags=re.S)
    if found != 1:
        raise SystemExit("README.md must have one pair of CHAPTERS markers")
    if "--check" in sys.argv[1:]:
        if new != old:
            raise SystemExit("the chapter list in README.md is out of date: run python3 tools/gen_readme_chapters.py")
    elif new != old:
        with open(path, "w", encoding="utf-8") as f:
            f.write(new)


if __name__ == "__main__":
    main()
