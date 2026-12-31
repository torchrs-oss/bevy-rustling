#!/usr/bin/env python3
"""Writes one figure per chapter to docs/images/guide/<chapter directory>.svg.

Every module tools/guide_figures/figs_*.py lists what it draws:

  FIGURES = {"05_commands": fn}   fn() returns a Figure

Run from anywhere:

  python3 tools/gen_guide_figures.py                      all of them
  python3 tools/gen_guide_figures.py --only 05_commands   one of them (repeatable)
  python3 tools/gen_guide_figures.py --check              write nothing; fail if a file is
                                                          missing, stale or left over

Each run also checks that every chapter has a figure, that the output is
well-formed XML, and that no label overlaps another, leaves the card or is
crossed by a line. Colours and fonts come from tools/brand.toml, the parts of
the course from CURRICULUM.md. Needs Python 3.11, standard library only.
"""
import argparse
import glob
import importlib
import os
import sys

sys.dont_write_bytecode = True  # no __pycache__ in the source tree
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from guide_figures.lib import OUT_DIR, ROOT, chapters, lint  # noqa: E402


def main():
    parser = argparse.ArgumentParser(description="Writes the chapter figures to docs/images/guide.")
    parser.add_argument("--only", action="append", default=[], metavar="CHAPTER", help="only this one (repeatable)")
    parser.add_argument("--check", action="store_true", help="compare with the files on disk and write nothing")
    args = parser.parse_args()

    figures = {}
    for path in sorted(glob.glob(os.path.join(HERE, "guide_figures", "figs_*.py"))):
        figures.update(importlib.import_module("guide_figures." + os.path.basename(path)[:-3]).FIGURES)

    problems = [f"{name}: the chapter has no figure" for name in chapters() if name not in figures]
    problems += [f"{name}: no such chapter" for name in [*figures, *args.only] if name not in chapters()]
    wanted = [name for name in sorted(figures) if not args.only or name in args.only]
    os.makedirs(OUT_DIR, exist_ok=True)
    for name in wanted:
        path = os.path.join(OUT_DIR, name + ".svg")
        shown = os.path.relpath(path, ROOT)
        svg = figures[name]().svg()
        problems += [f"{name}: {p}" for p in lint(svg)]  # parses it too: malformed XML raises
        if args.check:
            current = open(path, encoding="utf-8").read() if os.path.exists(path) else None
            if current != svg:
                problems.append(f"{shown} is {'missing' if current is None else 'stale'}: "
                                "run python3 tools/gen_guide_figures.py")
        else:
            with open(path, "w", encoding="utf-8") as f:
                f.write(svg)
            print(shown, len(svg.encode()), "bytes")
    if not args.only:
        for path in glob.glob(os.path.join(OUT_DIR, "*")):
            if os.path.basename(path) not in {name + ".svg" for name in figures}:
                problems.append(f"{os.path.relpath(path, ROOT)} belongs to no figure")
    for problem in problems:
        print("gen_guide_figures:", problem, file=sys.stderr)
    if args.check and not problems:
        print(f"{len(wanted)} figures are up to date")
    sys.exit(1 if problems else 0)


if __name__ == "__main__":
    main()
