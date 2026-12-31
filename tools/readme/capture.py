#!/usr/bin/env python3
"""Records the programs that the README's pictures show, in tools/readme/session.json.

It copies the course to a temporary folder, marks every exercise before
`commands2` as done, and runs the real watch mode there on a pseudo-terminal:
the exercise as it ships, the same file with the reference solution saved over
it, then the key `n`. It also records the output of the Game of Life and the
dungeon. The working copy is not changed. Bevy is compiled once in the copy,
which takes a few minutes, unless --target-dir names a folder to reuse.

    python3 tools/readme/capture.py [--target-dir DIR]

Run it when the runner's output or one of these exercises changes, then run
tools/gen_readme_slides.py.
"""
import argparse
import codecs
import fcntl
import json
import os
import pty
import re
import select
import shutil
import struct
import subprocess
import sys
import tempfile
import termios
import time

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(ROOT, "tools"))
from readme.course import load  # noqa: E402

EXERCISE = "commands2"
COLUMNS, ROWS = 104, 60
SGR = re.compile(r"\x1b\[([0-9;]*)m")
OTHER = re.compile(r"\x1b\[[0-9;?]*[A-Za-ln-z]|\x1b\][^\x07\x1b]*(?:\x07|\x1b\\)|\x1b\(B")


class Watch:
    """The watch mode on a pseudo-terminal, read until a piece of text shows up."""

    def __init__(self, cwd, env):
        self.pid, self.fd = pty.fork()
        if self.pid == 0:
            os.chdir(cwd)
            os.execvpe("cargo", ["cargo", "run", "-q", "-p", "bevy-rustling"], env)
        fcntl.ioctl(self.fd, termios.TIOCSWINSZ, struct.pack("HHHH", ROWS, COLUMNS, 0, 0))
        self.decode = codecs.getincrementaldecoder("utf-8")("replace").decode

    def until(self, needle, seconds=1800):
        seen, end = "", time.time() + seconds
        while needle not in SGR.sub("", seen):
            if time.time() > end:
                raise SystemExit(f"timed out waiting for {needle!r}; the output so far:\n{seen}")
            if select.select([self.fd], [], [], 0.2)[0]:
                seen += self.decode(os.read(self.fd, 65536))
        return seen

    def press(self, key):
        os.write(self.fd, key.encode())


def styled(raw):
    """The last screen as lines of [style, text] runs; a style is '' or an SGR code such as '1;31'."""
    raw = raw.split("\x1b[2J")[-1]
    lines, style = [], ""
    for line in OTHER.sub("", raw).replace("\r\n", "\n").split("\n"):
        line = line.split("\r")[-1]  # cargo redraws its progress bar over itself
        runs, at = [], 0
        for m in list(SGR.finditer(line)) + [None]:
            text = line[at:m.start() if m else None]
            if text:
                runs.append([style, text])
            if m:
                style, at = "" if m.group(1) in ("", "0") else m.group(1), m.end()
        if "".join(t for _, t in runs).lstrip().startswith(("Compiling", "Finished", "Blocking", "Building")):
            continue  # how long the build took differs from one run to the next
        lines.append(runs)
    return lines


def main():
    args = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    args.add_argument("--target-dir")
    args = args.parse_args()
    course = load(ROOT)
    order = [(c.dir, e) for c in course.chapters for e in c.exercises]
    at = [e for _, e in order].index(EXERCISE)
    with tempfile.TemporaryDirectory() as tmp:
        for name in ("Cargo.toml", "Cargo.lock", "runner", "support", "exercises", "solutions"):
            source = os.path.join(ROOT, name)
            (shutil.copytree if os.path.isdir(source) else shutil.copy)(source, os.path.join(tmp, name))
        with open(os.path.join(tmp, ".bevy-rustling-state.toml"), "w") as f:
            f.write("done = " + json.dumps([e for _, e in order[:at]]) + "\n")
        env = dict(os.environ, TERM="xterm-256color", CARGO_TARGET_DIR=os.path.abspath(args.target_dir or os.path.join(tmp, "target")))
        env.pop("NO_COLOR", None)
        path = os.path.join(order[at][0], EXERCISE + ".rs")

        # A reused target folder would otherwise take the program from an earlier recording.
        os.utime(os.path.join(tmp, "exercises", path))
        watch = Watch(tmp, env)
        session = {"exercise": EXERCISE, "file": "exercises/" + path}
        session["fail"] = styled(watch.until("re-checks)"))
        shutil.copyfile(os.path.join(tmp, "solutions", path), os.path.join(tmp, "exercises", path))
        session["pass"] = styled(watch.until("re-checks)"))
        watch.press("n")
        session["next"] = styled(watch.until("re-checks)"))
        watch.press("q")
        os.waitpid(watch.pid, 0)
        for screen, verdict in (("fail", "NOT YET"), ("pass", "PASSED"), ("next", "NOT YET")):
            if not any(text.startswith(verdict) for line in session[screen] for _, text in line):
                raise SystemExit(f"the {screen!r} screen does not say {verdict}")

        for name in ("life4", "dungeon5"):
            chapter = next(d for d, e in order if e == name)
            session[name] = subprocess.run(["cargo", "run", "-q", "-p", "ch" + chapter, "--bin", name + "_sol"], cwd=tmp,
                                           env=env, check=True, capture_output=True, text=True).stdout
    out = os.path.join(ROOT, "tools", "readme", "session.json")
    with open(out, "w") as f:
        json.dump(session, f, indent=0, ensure_ascii=False)
        f.write("\n")
    print(out)


if __name__ == "__main__":
    main()
