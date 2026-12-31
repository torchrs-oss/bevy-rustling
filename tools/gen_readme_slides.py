#!/usr/bin/env python3
"""Writes the README's pictures to docs/images:

    bevy-rustling-light.svg, -dark.svg          the slideshow at the top
    bevy-rustling-watch-light.svg, -dark.svg    a session of the watch mode
    bevy-rustling-mark.svg                      the leaf alone
    bevy-rustling-social.svg                    the 1280x640 preview card

Each slide is a group that a CSS animation shows in its turn; GitHub serves SVG
images with their styles but without scripts, which is all this needs. A viewer
that does not animate shows the first slide.

What the slides say is read from the repository: the chapters (chapter.toml and
CURRICULUM.md), the code (the exercise files), the colours (brand.toml) and what
the programs print (tools/readme/session.json, which tools/readme/capture.py
records). tools/readme/png.py turns the preview card into a PNG.

    python3 tools/gen_readme_slides.py
    python3 tools/gen_readme_slides.py --stills DIR    # also one still for each two seconds, to look at
"""
import argparse
import json
import os
import re
import sys
from xml.sax.saxutils import escape

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "tools"))
from readme import leaf  # noqa: E402
from readme.course import load  # noqa: E402

W, H = 1200, 675
SECONDS = 7  # each slide
FADE = 0.25

COURSE = load(ROOT)
BRAND = COURSE.brand["brand"]
PARTS = COURSE.brand["parts"]
REPO = BRAND["repo"].removeprefix("https://")
with open(os.path.join(ROOT, "tools", "readme", "session.json"), encoding="utf-8") as f:
    SESSION = json.load(f)

SANS = f"'{COURSE.brand['font']['sans']}', Inter, system-ui, -apple-system, 'Segoe UI', Helvetica, Arial, sans-serif"
MONO = f"'{COURSE.brand['font']['mono']}', ui-monospace, 'SF Mono', SFMono-Regular, Menlo, Consolas, 'Liberation Mono', monospace"


def source(path):
    with open(os.path.join(ROOT, path), encoding="utf-8") as f:
        return f.read()


def mix(a, b, t):
    """The colour a fraction t of the way from a to b."""
    pa, pb = ([int(c[i:i + 2], 16) for i in (1, 3, 5)] for c in (a, b))
    return "#" + "".join(f"{round(x + (y - x) * t):02x}" for x, y in zip(pa, pb))


def palette(theme):
    c, dark = COURSE.brand[theme], COURSE.brand["dark"]
    term = mix(dark["paper"], "#000000", 0.25)
    light = theme == "light"
    return dict(
        bg=c["paper"], bg2=mix(c["paper"], c["panel"], 0.75), panel=mix(c["paper"], c["panel"], 0.6) if light else c["panel"],
        line=c["rule"], tx=c["ink"], tx2=mix(c["ink"], c["muted"], 0.6), tx3=c["muted"], accent=c["accent"], accent2=c["accent2"],
        kw=c["accent"], ty=c["accent2"], st=mix(PARTS["engine"], c["ink"], 0.45 if light else 0.1), co=c["muted"],
        term=term, termbar=dark["panel"], termline=dark["rule"], termtx=dark["ink"], termdim=dark["muted"],
        red=PARTS["advanced"], green=PARTS["foundations"], cyan=dark["accent2"], amber=PARTS["engine"], hot=dark["accent"])


# --- Animation -----------------------------------------------------------------

class Show:
    """A running show. `animate` turns keyframes, in seconds from the start of the
    slide being drawn, into a class; for a still it works out the value instead."""

    def __init__(self, count, still=None):
        self.cycle = count * SECONDS
        self.still = still
        self.slide = 0
        self.rules = {}

    def animate(self, frames, rest, steps=False):
        """frames: [(seconds, value)], where a value is ("opacity", 1), ("translate", x, y), ("scale", x) or
        ("rotate", degrees). rest: the value for a viewer that does not animate."""
        start = self.slide * SECONDS
        frames = [((start + t) / self.cycle, v) for t, v in frames]
        if self.still is not None:
            return self.attribute(self.at(frames, (self.still % self.cycle) / self.cycle, steps))
        if frames[0][0] > 0:
            frames.insert(0, (0, frames[0][1]))
        if frames[-1][0] < 1:
            frames.append((1, frames[-1][1]))
        body = " ".join(f"{t * 100:.3f}".rstrip("0").rstrip(".") + f"%{{{self.css(v)}}}" for t, v in frames)
        body = f"{{{self.css(rest)};animation:NAME {self.cycle}s {'step-end' if steps else 'linear'} infinite}}@keyframes NAME{{{body}}}"
        name = self.rules.setdefault(body, f"a{len(self.rules)}")
        return f'class="{name}"'

    @staticmethod
    def at(frames, t, steps):
        before = [f for f in frames if f[0] <= t] or frames[:1]
        after = [f for f in frames if f[0] > t] or frames[-1:]
        (t0, v0), (t1, v1) = before[-1], after[0]
        k = 0 if steps or t1 <= t0 or t < t0 else (t - t0) / (t1 - t0)
        return (v0[0],) + tuple(a + (b - a) * k for a, b in zip(v0[1:], v1[1:]))

    @staticmethod
    def css(value):
        kind, *n = value
        n = [f"{x:.2f}".rstrip("0").rstrip(".") for x in n]
        return {"opacity": lambda: f"opacity:{n[0]}", "translate": lambda: f"transform:translate({n[0]}px,{n[1]}px)",
                "scale": lambda: f"transform:scaleX({n[0]})", "rotate": lambda: f"transform:rotate({n[0]}deg)"}[kind]()

    @staticmethod
    def attribute(value):
        kind, *n = value
        return {"opacity": lambda: f'opacity="{n[0]:.3f}"', "translate": lambda: f'transform="translate({n[0]:.2f},{n[1]:.2f})"',
                "scale": lambda: f'transform="scale({n[0]:.4f},1)"', "rotate": lambda: f'transform="rotate({n[0]:.3f})"'}[kind]()

    def visible(self, start, end, content, rest=False):
        """Content that is there only from one second of the slide to another."""
        return f'<g {self.animate([(0, ("opacity", int(start <= 0))), (start, ("opacity", 1)), (end, ("opacity", 0))], ("opacity", int(rest)), steps=True)}>{content}</g>'

    def appear(self, at, content):
        return f'<g {self.animate([(0, ("opacity", 0)), (at, ("opacity", 0)), (at + 0.3, ("opacity", 1))], ("opacity", 1))}>{content}</g>'

    def css_rules(self):
        return "".join("." + name + body.replace("NAME", name) for body, name in self.rules.items())


# --- Drawing -------------------------------------------------------------------

def text(x, y, s, size=22, cls="tx", font="sans", weight=None, anchor=None, raw=False):
    attrs = f'x="{x:g}" y="{y:g}" class="{cls} {font}" font-size="{size}"'
    if weight:
        attrs += f' font-weight="{weight}"'
    if anchor:
        attrs += f' text-anchor="{anchor}"'
    return f'<text {attrs} xml:space="preserve">{s if raw else escape(s)}</text>'


KEYWORDS = {"fn", "let", "mut", "for", "in", "use", "struct", "if", "assert_eq!", "impl", "pub", "const"}
TOKEN = re.compile(r'(//.*$)|("[^"]*")|(\b[A-Za-z_][A-Za-z0-9_]*\b!?)|(\b\d+\b)')


def code_line(line):
    """One line of Rust as tspans, coloured by a small tokenizer."""
    out, at = [], 0
    for m in TOKEN.finditer(line):
        out.append(escape(line[at:m.start()]))
        word = m.group(0)
        cls = None
        if m.group(1):
            cls = "todo" if "TODO" in word else "co"
        elif m.group(2):
            cls = "st"
        elif word in KEYWORDS:
            cls = "kw"
        elif word[0].isupper():
            cls = "ty"
        out.append(f'<tspan class="{cls}">{escape(word)}</tspan>' if cls else escape(word))
        at = m.end()
    return "".join(out) + escape(line[at:])


def code(x, y, lines, size=18, step=28):
    return "".join(text(x, y + i * step, code_line(l), size, "tx", "mono", raw=True) for i, l in enumerate(lines) if l.strip())


def panel(x, y, w, h, cls="panel"):
    return f'<rect x="{x:g}" y="{y:g}" width="{w:g}" height="{h:g}" rx="14" class="{cls}"/>'


def chips(x, y, labels, size=18):
    out = ""
    for label in labels:
        w = 28 + size * 0.605 * len(label)
        out += f'<rect x="{x:.1f}" y="{y}" width="{w:.1f}" height="38" rx="19" class="chip"/>'
        out += text(x + w / 2, y + 25, label, size, "tx2", "mono", anchor="middle")
        x += w + 12
    return out


def mark_paths():
    return "".join(f'<path class="{"lf2" if i == leaf.HIGHLIGHT else "lf"}" d="{d}"/>' for i, d in enumerate(leaf.columns())) + f'<path class="lf" d="{leaf.stem()}"/>'


def mark(x, y, size):
    return f'<g transform="translate({x},{y}) scale({size / leaf.SIZE:.4f})">{mark_paths()}</g>'


def rustling_mark(show, x, y, size):
    """The mark, moving a little on its stem while one column after another is picked out."""
    sway = [(0, 0), (0.7, 2.6), (1.2, -1.8), (1.7, 1.2), (2.2, -0.6), (2.7, 0), (4.2, 0), (4.7, 2), (5.2, -1.4), (5.7, 0.6), (6.2, 0)]
    cells = f'<path class="lf" d="{leaf.stem()}"/>'
    order = [2, 3, 0, 1]
    for i, d in enumerate(leaf.columns()):
        turn = order.index(i)
        cells += f'<path class="lf" d="{d}"/>'
        frames = [(1.4 * turn, 0), (1.4 * turn + 0.3, 1), (1.4 * (turn + 1), 1), (1.4 * (turn + 1) + 0.3, 0)]
        if turn == 0:
            frames = [(0, 1), (1.4, 1), (1.7, 0), (5.6, 0), (5.9, 1)]
        cells += f'<g {show.animate([(t, ("opacity", v)) for t, v in frames], ("opacity", int(turn == 0)))}><path class="lf2" d="{d}"/></g>'
    sx, sy = leaf.STEM
    turned = show.animate([(t, ("rotate", v)) for t, v in sway], ("rotate", 0))
    return (f'<g transform="translate({x},{y}) scale({size / leaf.SIZE:.4f}) translate({sx},{sy})"><g {turned}>'
            f'<g transform="translate({-sx},{-sy})">{cells}</g></g></g>')


def heading(title, sub):
    return text(64, 168, title, 44, "tx", "sans", 700) + text(64, 208, sub, 22, "tx2")


# --- The slideshow -------------------------------------------------------------

def slide_title(show):
    out = rustling_mark(show, 56, 150, 316)
    out += text(410, 296, BRAND["name"], 92, "tx", "sans", 800)
    words, line, y = BRAND["tagline"].split(), "", 354
    for word in words + [None]:
        if word is None or len(line) + len(word) > 46:
            out += text(414, y, line.strip(), 28, "tx2")
            line, y = "", y + 38
        line += (word or "") + " "
    return out + chips(414, y - 2, [f"Bevy {COURSE.bevy}", f"{COURSE.count} exercises", f"{len(COURSE.chapters)} chapters", "no window"])


def between(lines, first, last):
    """The lines from the one that starts with `first` to the next that starts with `last`."""
    a = next(i for i, l in enumerate(lines) if l.startswith(first))
    return lines[a:next(i for i in range(a, len(lines)) if lines[i].startswith(last)) + 1]


def slide_exercise(show):
    lines = source("exercises/03_queries/queries2.rs").splitlines()
    todo = between(lines, "// TODO: only sheep", "}")
    tests = [l.strip() for l in between(lines, "    fn only_waking_sheep_walk", "    }")]
    wanted = [l for l in tests if l.startswith(("let awake", "let asleep", "let gate", "assert_eq!"))]
    out = heading("Each exercise is a small program that is wrong", "The comment at the top teaches one idea. You change the code until the tests pass.")
    out += panel(64, 236, 1072, 180) + code(92, 268, todo, 19, 27)
    out += text(1112, 268, "queries2.rs", 17, "tx3", "mono", None, "end")
    out += show.appear(1.6, panel(64, 428, 1072, 172) + code(92, 459, wanted, 18, 25) + text(1112, 459, "its test", 17, "tx3", "mono", None, "end"))
    return out


def slide_headless(show):
    rows = [
        ("Screen", "the tests read positions, states and layout from the World"),
        ("Clock", "the tests decide how much time passes in each frame"),
        ("Keyboard", "the tests send the key presses and the clicks"),
        ("Disk", "assets are loaded from files that are held in memory"),
        ("GPU", "nothing is drawn: puzzles that show a board print it as text"),
    ]
    out = heading("No window or GPU: a terminal is enough", "This is Bevy itself, built without its window and renderer. The tests stand in for the rest.")
    out += panel(64, 240, 1072, 350)
    for i, (name, what) in enumerate(rows):
        y = 300 + i * 60
        row = f'<rect x="98" y="{y - 18}" width="18" height="18" rx="4" class="{"dot2" if i % 2 else "dot"}"/>'
        row += text(136, y, name, 23, "tx", "sans", 700) + text(290, y, what, 22, "tx2")
        out += show.appear(0.3 + i * 0.35, row)
    return out


def wrap(s, width):
    lines = [""]
    for word in s.split():
        if lines[-1] and len(lines[-1]) + 1 + len(word) > width:
            lines.append("")
        lines[-1] = (lines[-1] + " " + word).strip()
    return lines


def slide_parts(show):
    out = heading(f"{COURSE.count} exercises in {len(COURSE.chapters)} chapters", "Each row is a chapter and each square is an exercise. The chapters are solved in order.")
    w, gap = 256, 16
    for i, part in enumerate(COURSE.parts):
        x = 64 + i * (w + gap)
        out += panel(x, 236, w, 364)
        out += f'<rect x="{x + 22}" y="260" width="36" height="6" rx="3" fill="{PARTS[part.key]}"/>'
        out += text(x + 22, 294, part.numeral, 17, "tx3", "mono")
        out += text(x + w - 22, 294, str(part.count), 17, "tx3", "mono", None, "end")
        for j, line in enumerate(wrap(part.name, 18)):
            out += text(x + 22, 322 + j * 26, line, 21, "tx", "sans", 700)
        for r, chapter in enumerate(part.chapters):
            y = 372 + r * 21.5
            row = text(x + 22, y + 12, chapter.number, 14, "tx3", "mono")
            row += "".join(f'<rect x="{x + 50 + k * 22}" y="{y:g}" width="16" height="14" rx="3" fill="{PARTS[part.key]}"/>' for k in range(len(chapter.exercises)))
            out += show.appear(0.2 + 0.9 * i + 0.08 * r, row)
    return out


def board(rows, x, y, cell):
    """The walls of a board as squares."""
    return "".join(f'<rect x="{x + c * cell + 1:g}" y="{y + r * cell + 1:g}" width="{cell - 2:g}" height="{cell - 2:g}" rx="3" class="wall"/>'
                   for r, row in enumerate(rows) for c, ch in enumerate(row) if ch == "#")


def life(show, x, y, size):
    """What the solved Game of Life prints, one generation after another."""
    generations = [g.strip().splitlines()[1:] for g in SESSION["life4"].split("Census")[1:]]
    n = len(generations[0])
    cell, tick = size / n, (SECONDS - FADE) / len(generations)
    out = ""
    for r in range(n):
        for c in range(n):
            alive = [g[r][c] == "#" for g in generations]
            box = f'x="{x + c * cell + 1.5:.2f}" y="{y + r * cell + 1.5:.2f}" width="{cell - 3:.2f}" height="{cell - 3:.2f}" rx="4"'
            out += f'<rect {box} class="cell"/>'
            frames = [(i * tick, ("opacity", int(a))) for i, a in enumerate(alive) if i == 0 or a != alive[i - 1]]
            if any(alive):
                out += f'<g {show.animate(frames, ("opacity", int(alive[0])), steps=True)}><rect {box} fill="{PARTS["foundations"]}"/></g>'
    return out


def sokoban(show, x, y, width):
    """The level of the first stage, solved by walking right."""
    level = re.search(r'const LEVEL: &str = "\\\n(.*?)"', source("exercises/18_puzzle_sokoban/sokoban1.rs"), re.S).group(1).splitlines()
    cell = width / len(level[0])
    at = {(r, c): ch for r, row in enumerate(level) for c, ch in enumerate(row)}
    keeper = next(p for p, ch in at.items() if ch in "@+")
    crates = [p for p, ch in at.items() if ch in "$*"]
    goals = [p for p, ch in at.items() if ch in ".*+"]
    walk, tracks, step = [keeper], {p: [p] for p in crates}, 0
    while not all(t[-1] in goals for t in tracks.values()):
        r, c = walk[-1]
        walk.append((r, c + 1))
        for track in tracks.values():
            track.append((r, c + 2) if track[-1] == (r, c + 1) else track[-1])
        step += 1
        if step > 20 or at[walk[-1]] == "#":
            raise SystemExit("sokoban1's level is no longer solved by walking right")

    def moved(track, content):
        frames = [(0, ("translate", 0, 0))]
        for i in range(1, len(track)):
            old, new = (((track[k][1] - track[0][1]) * cell, (track[k][0] - track[0][0]) * cell) for k in (i - 1, i))
            frames += [(0.6 + i * 0.9, ("translate", *old)), (0.75 + i * 0.9, ("translate", *new))]
        return f'<g {show.animate(frames, ("translate", 0, 0))}>{content}</g>'

    out = board(level, x, y, cell)
    for r, c in goals:
        out += f'<circle cx="{x + (c + .5) * cell:.2f}" cy="{y + (r + .5) * cell:.2f}" r="{cell * .16:.2f}" class="goal"/>'
    for (r, c), track in tracks.items():
        out += moved(track, f'<rect x="{x + c * cell + 4:.2f}" y="{y + r * cell + 4:.2f}" width="{cell - 8:.2f}" height="{cell - 8:.2f}" rx="5" fill="{PARTS["control"]}" fill-opacity=".85"/>')
    r, c = keeper
    return out + moved(walk, f'<circle cx="{x + (c + .5) * cell:.2f}" cy="{y + (r + .5) * cell:.2f}" r="{cell * .32:.2f}" class="dot"/>')


def dungeon(show, x, y, width):
    """The run that the solved dungeon prints, one turn after another."""
    turns = [[l for l in block.splitlines() if l.startswith("#")] for block in SESSION["dungeon5"].split("\n\n")]
    turns = [t for t in turns if t]
    cell, tick = width / len(turns[0][0]), (SECONDS - FADE) / len(turns)
    out = board(turns[0], x, y, cell)
    classes = {"@": "acc", "<": "acc2", "!": "gold", "g": "foe", "b": "foe"}
    for i, turn in enumerate(turns):
        glyphs = "".join(text(x + (c + .5) * cell, y + (r + .74) * cell, ch, round(cell * .86, 1), classes.get(ch, "tx2"), "mono", 700, "middle")
                         for r, row in enumerate(turn) for c, ch in enumerate(row) if ch not in "#.")
        out += show.visible(i * tick, (i + 1) * tick if i + 1 < len(turns) else SECONDS, glyphs, rest=i == 0)
    return out


def slide_puzzles(show):
    stages = {c.dir: len(c.exercises) for c in COURSE.chapters}
    cards = [("Game of Life", "09_puzzle_life", "foundations", life), ("Sokoban", "18_puzzle_sokoban", "control", sokoban), ("The dungeon", "36_puzzle_dungeon", "advanced", dungeon)]
    out = heading("Three puzzles that are built in stages", "A whole small game each, made from what the chapters before it taught.")
    w, gap = 346, 17
    for i, (name, chapter, part, draw) in enumerate(cards):
        x = 64 + i * (w + gap)
        out += panel(x, 236, w, 364)
        size, height = {life: (232, 232), sokoban: (294, 168), dungeon: (300, 210)}[draw]
        out += draw(show, x + (w - size) / 2, 256 + (240 - height) / 2, size)
        out += f'<rect x="{x + 24}" y="536" width="6" height="42" rx="3" fill="{PARTS[part]}"/>'
        out += text(x + 44, 554, name, 22, "tx", "sans", 700) + text(x + 44, 579, f"chapter {chapter[:2]}, {stages[chapter]} stages", 17, "tx3", "mono")
    return out


def slide_gate(show):
    items = [
        ("Solutions", "each reference solution compiles and passes its tests"),
        ("Exercises", "each unsolved exercise fails, and by itself: a hang is an error"),
        ("Tests", "the tests are the same, byte for byte, in an exercise and its solution"),
        ("Chapters", "the files, the metadata and the Cargo targets agree"),
        ("Hints", "there is one for each exercise"),
    ]
    out = heading("Every solution is checked on every change", "One command checks the whole course, and CI runs it.")
    out += panel(64, 240, 1072, 350)
    for i, (name, what) in enumerate(items):
        y = 300 + i * 60
        tick = f'<path d="M98 {y - 8} l7 7 l13 -15" class="tick"/>'
        out += text(136, y, name, 23, "tx", "sans", 700) + text(290, y, what, 22, "tx2") + show.appear(0.4 + i * 0.4, tick)
    return out


def slide_start(show):
    folder = BRAND["repo"].rsplit("/", 1)[1]
    commands = [f"git clone {BRAND['repo']}", f"cd {folder}", "cargo run -p bevy-rustling"]
    out = heading("Three commands to start", "You need Rust, git, an editor and a terminal.")
    out += panel(64, 240, 1072, 216, "term")
    for i, line in enumerate(commands):
        out += show.appear(0.2 + i * 0.7, text(100, 302 + i * 54, f'<tspan class="tg">$</tspan> {escape(line)}', 23, "tt", "mono", raw=True))
    out += text(64, 510, "The first check compiles Bevy, which takes a few minutes. After that a check takes seconds.", 22, "tx2")
    return out + text(64, 544, "The watch mode names the file to edit and checks it again each time you save.", 22, "tx2")


SLIDES = [slide_title, slide_exercise, slide_headless, slide_parts, slide_puzzles, slide_gate, slide_start]


# --- The watch session ---------------------------------------------------------

TERM_X, TERM_Y, TERM_W, TERM_H, BAR = 64, 176, 1072, 430, 34
TERM_SIZE, TERM_STEP, TERM_COLUMNS = 16, 21.5, 108
ANSI = {"1": "tt b", "2": "td", "31": "tr", "32": "tg", "1;31": "tr b", "1;32": "tg b", "1;36": "tc b", "33": "ta"}


def term_lines(lines):
    """Lines of [style, text] runs as tspans, wrapped where the window ends."""
    out = []
    for runs in lines:
        column, row = 0, ""
        for style, s in runs:
            while s:
                piece, s = s[:TERM_COLUMNS - column], s[TERM_COLUMNS - column:]
                row += f'<tspan class="{ANSI[style]}">{escape(piece)}</tspan>' if style else escape(piece)
                column += len(piece)
                if s:
                    out.append(row)
                    column, row = 0, ""
        out.append(row)
    while out and not out[-1]:
        out.pop()
    return out


def window(title, content):
    dots = "".join(f'<circle cx="{TERM_X + 24 + i * 20}" cy="{TERM_Y + 17}" r="5.5" class="wd"/>' for i in range(3))
    return (panel(TERM_X, TERM_Y, TERM_W, TERM_H, "term") + dots + text(W / 2, TERM_Y + 23, title, 16, "td", "mono", None, "middle")
            + f'<path d="M{TERM_X} {TERM_Y + BAR}h{TERM_W}" class="tl"/>'
            + f'<svg x="{TERM_X}" y="{TERM_Y + BAR + 1}" width="{TERM_W}" height="{TERM_H - BAR - 8}">{content}</svg>')


def terminal(show, lines, hold=2.4):
    """The screen, scrolled to its end after `hold` seconds if it does not fit."""
    rows = term_lines(lines)
    room = int((TERM_H - BAR - 20) / TERM_STEP)
    body = "".join(text(18, 25 + i * TERM_STEP, row, TERM_SIZE, "tt", "mono", raw=True) for i, row in enumerate(rows) if row)
    over = max(0, len(rows) - room) * TERM_STEP
    if over:
        body = f'<g {show.animate([(0, ("translate", 0, 0)), (hold, ("translate", 0, 0)), (hold + 0.9, ("translate", 0, -over))], ("translate", 0, -over))}>{body}</g>'
    return window("cargo run -p bevy-rustling", body)


def caption(title, sub):
    return text(64, 128, title, 31, "tx", "sans", 700) + text(64, 157, sub, 20, "tx2")


def scene_fail(show):
    return caption("The first unsolved exercise is checked", "The tests say what is wrong, and the last lines name the file to edit.") + terminal(show, SESSION["fail"])


def scene_edit(show):
    name = os.path.basename(SESSION["file"])
    old = between(source(SESSION["file"]).splitlines(), "fn summon_and_bind", "}")
    new = between(source(SESSION["file"].replace("exercises/", "solutions/", 1)).splitlines(), "fn summon_and_bind", "}")
    # The line that the solution extends: the same start, and more after it.
    at, fixed = next((i, n) for i, o in enumerate(old) for n in new if o.strip().endswith(";") and n != o and n.startswith(o.rstrip(";")))
    kept, added = old[at].rstrip(";"), fixed[len(old[at].rstrip(";")):]
    step, size, body = 32, 16.5, ""
    top = 64
    for i, line in enumerate(old):
        y = top + i * step
        body += text(42, y, str(i + 1 + source(SESSION["file"]).splitlines().index(old[0])), 15, "td", "mono", None, "end")
        if i != at:
            body += text(60, y, code_line(line), size, "tt", "mono", raw=True) if line.strip() else ""
            continue
        body += f'<rect x="0" y="{y - 21}" width="{TERM_W}" height="{step}" class="hl"/>'
        typed = 1.2
        each = 1.6 / len(added)
        body += show.visible(0, typed, text(60, y, code_line(line), size, "tt", "mono", raw=True))
        for k in range(1, len(added) + 1):
            end = typed + k * each if k < len(added) else SECONDS
            line = text(60, y, code_line(kept + added[:k]), size, "tt", "mono", raw=True)
            body += show.visible(typed + (k - 1) * each, end, line, rest=k == len(added))
    saved = text(TERM_W - 24, TERM_H - BAR - 26, "saved", 16, "tg", "mono", 700, "end")
    body += show.visible(3.8, SECONDS, saved, rest=True)
    # The editor is always dark, so its code uses the dark theme's colours.
    return caption("You change the file in your own editor", "Here the new spirit is bound by a second order. Saving the file is enough.") + f'<g class="ed">{window(name, body)}</g>'


def scene_pass(show):
    return caption("It is checked again when you save", "The tests pass, and the exercise is marked as done.") + terminal(show, SESSION["pass"])


def scene_next(show):
    done = "".join(t for _, t in SESSION["next"][0]).split("] ")[1].split(" ")[0]
    return caption("The key n goes to the next exercise", f"The progress bar moves on to {done}, and the next exercise is checked.") + terminal(show, SESSION["next"], hold=3)


SCENES = [scene_fail, scene_edit, scene_pass, scene_next]


# --- Files ---------------------------------------------------------------------

def chrome(show, index, count, brand):
    """What every slide carries: the mark, the address, and where it is in the show."""
    out = ""
    if index or brand:
        out += mark(60, 44, 44) + text(114, 76, BRAND["name"], 26, "tx", "sans", 800)
    out += text(64, 632, REPO, 17, "tx3", "mono") + text(W - 64, 632, f"Bevy {COURSE.bevy}", 17, "tx3", "mono", None, "end")
    gap, total = 8, W - 128
    seg = (total - gap * (count - 1)) / count
    for i in range(count):
        bar = f'<rect width="{seg:.1f}" height="4" rx="2" class="{"segd" if i < index else "seg"}"/>'
        if i == index:
            bar += f'<g {show.animate([(0, ("scale", 0)), (SECONDS, ("scale", 1))], ("scale", 1))}><rect width="{seg:.1f}" height="4" rx="2" class="segd"/></g>'
        out += f'<g transform="translate({64 + i * (seg + gap):.1f},650)">{bar}</g>'
    return out


def styles(c):
    dark = palette("dark")
    return f"""
.sans{{font-family:{SANS}}} .mono{{font-family:{MONO}}} .b{{font-weight:700}}
.tx{{fill:{c['tx']}}} .tx2{{fill:{c['tx2']}}} .tx3{{fill:{c['tx3']}}} .lf{{fill:{c['accent']}}} .lf2{{fill:{c['accent2']}}}
.kw{{fill:{c['kw']}}} .ty{{fill:{c['ty']}}} .st{{fill:{c['st']}}} .co{{fill:{c['co']}}} .todo{{fill:{c['accent']};font-weight:700}}
.ed .kw{{fill:{dark['kw']}}} .ed .ty{{fill:{dark['ty']}}} .ed .st{{fill:{dark['st']}}} .ed .co{{fill:{dark['co']}}} .ed .todo{{fill:{dark['accent']}}}
.panel{{fill:{c['panel']};stroke:{c['line']}}} .chip{{fill:none;stroke:{c['accent']};stroke-width:1.5}}
.term{{fill:{c['term']};stroke:{c['termline']}}} .tl{{stroke:{c['termline']}}} .wd{{fill:{c['termline']}}} .hl{{fill:{c['hot']};fill-opacity:.13}}
.tt{{fill:{c['termtx']}}} .td{{fill:{c['termdim']}}} .tr{{fill:{c['red']}}} .tg{{fill:{c['green']}}} .tc{{fill:{c['cyan']}}} .ta{{fill:{c['amber']}}}
.dot,.acc{{fill:{c['accent']}}} .dot2,.acc2{{fill:{c['accent2']}}} .gold{{fill:{c['st']}}} .foe{{fill:{mix(c['red'], c['tx'], 0.15)}}}
.tick{{fill:none;stroke:{c['accent2']};stroke-width:4;stroke-linecap:round;stroke-linejoin:round}}
.wall{{fill:{c['line']}}} .cell{{fill:{c['line']};fill-opacity:.35}} .goal{{fill:none;stroke:{c['accent2']};stroke-width:3}}
.seg{{fill:{c['line']}}} .segd{{fill:{c['tx3']}}}
"""


def build(theme, slides, title, still=None):
    c = palette(theme)
    show = Show(len(slides), still)
    body = []
    for i, slide in enumerate(slides):
        show.slide = i
        inside = chrome(show, i, len(slides), slides is SCENES) + slide(show)
        if i == 0:
            frames = [(0, 1), (SECONDS - 2 * FADE, 1), (SECONDS - FADE, 0), (show.cycle - FADE, 0), (show.cycle, 1)]
        else:
            frames = [(-FADE, 0), (0, 1), (SECONDS - 2 * FADE, 1), (SECONDS - FADE, 0)]
        body.append(f'<g {show.animate([(t, ("opacity", v)) for t, v in frames], ("opacity", int(i == 0)))}>{inside}</g>')
    css = styles(c) + show.css_rules() + "\n@media (prefers-reduced-motion:reduce){*{animation:none!important}}\n"
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}" width="{W}" height="{H}" role="img">'
            f"<title>{BRAND['name']}: {title} (animated, {len(slides)} slides, {SECONDS} s each)</title><style>{css}</style>"
            f'<defs><radialGradient id="bg" cx="50%" cy="45%" r="75%"><stop offset="0" stop-color="{c["bg"]}"/><stop offset="1" stop-color="{c["bg2"]}"/></radialGradient></defs>'
            f'<rect width="{W}" height="{H}" fill="url(#bg)"/>' + "".join(body) + "</svg>\n")


def build_mark():
    """The mark in the light theme's colours, or the dark theme's where the viewer prefers them."""
    light, dark = COURSE.brand["light"], COURSE.brand["dark"]
    css = (f".lf{{fill:{light['accent']}}}.lf2{{fill:{light['accent2']}}}"
           f"@media (prefers-color-scheme:dark){{.lf{{fill:{dark['accent']}}}.lf2{{fill:{dark['accent2']}}}}}")
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {leaf.SIZE} {leaf.SIZE}" width="{leaf.SIZE}" height="{leaf.SIZE}" role="img">'
            f"<title>{BRAND['name']}</title><style>{css}</style>{mark_paths()}</svg>\n")


def build_social():
    c = palette("dark")
    out = mark(84, 132, 356) + text(486, 282, BRAND["name"], 108, "tx", "sans", 800)
    y = 346
    for line in wrap(BRAND["tagline"], 42):
        out += text(490, y, line, 32, "tx2")
        y += 42
    out += chips(490, y - 6, [f"Bevy {COURSE.bevy}", f"{COURSE.count} exercises", f"{len(COURSE.chapters)} chapters"], 20)
    out += text(490, 566, REPO, 20, "tx3", "mono")
    bars = "".join(f'<rect x="{i * 320}" y="632" width="320" height="8" fill="{colour}"/>' for i, colour in enumerate(PARTS.values()))
    return ('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1280 640" width="1280" height="640">'
            f"<title>{BRAND['name']}: {BRAND['tagline']}</title><style>{styles(c)}</style>"
            f'<defs><radialGradient id="bg" cx="35%" cy="40%" r="90%"><stop offset="0" stop-color="{COURSE.brand["dark"]["panel"]}"/><stop offset="1" stop-color="{c["bg"]}"/></radialGradient></defs>'
            f'<rect width="1280" height="640" fill="url(#bg)"/>{out}{bars}</svg>\n')


def write(path, content):
    with open(path, "w", encoding="utf-8") as f:
        f.write(content)
    print(path, os.path.getsize(path), "bytes")


def main():
    args = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    args.add_argument("--stills", metavar="DIR", help="also write unanimated frames, for looking at")
    args = args.parse_args()
    images = os.path.join(ROOT, "docs", "images")
    os.makedirs(images, exist_ok=True)
    for theme in ("light", "dark"):
        for stem, slides, title in ((f"bevy-rustling-{theme}", SLIDES, "what the course is"), (f"bevy-rustling-watch-{theme}", SCENES, "a session of the watch mode")):
            write(os.path.join(images, stem + ".svg"), build(theme, slides, title))
            if args.stills:
                os.makedirs(args.stills, exist_ok=True)
                for t in range(1, len(slides) * SECONDS, 2):
                    write(os.path.join(args.stills, f"{stem}-{t:02}.svg"), build(theme, slides, title, still=t))
    write(os.path.join(images, "bevy-rustling-mark.svg"), build_mark())
    write(os.path.join(images, "bevy-rustling-social.svg"), build_social())


if __name__ == "__main__":
    main()
