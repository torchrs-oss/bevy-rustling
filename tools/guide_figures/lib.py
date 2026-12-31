"""The drawing kit for the chapter figures: themed SVG, light and dark from one
file, animated with CSS keyframes and no scripts.

    from .lib import Figure

    def commands():
        f = Figure("05_commands", "Orders now, changes later",
                   caption="One plain sentence under the picture.",
                   desc="What the picture shows, for someone who cannot see it.")
        s = f.system(40, 120, 200, 56, "ritual")
        f.add(s, f.arrow(s.right, s.my, 340, s.my))
        return f                      # gen_guide_figures.py saves it

Every helper returns a Part: a str of SVG that also carries its geometry (x, y,
w, h and friends), so it can be measured, passed to add(), or wrapped by the
animation helpers. Coordinates are in the viewBox, 960 by 440. The headline, the
chapter number and the caption are drawn by the Figure; the picture itself goes
between y = 84 and y = 372. Keep text at 15 or larger.

Colours are palette names. They all come from tools/brand.toml:

    ink soft muted rule paper panel the page
    part                            the colour of this chapter's part: systems, and
                                    whatever the picture is about
    second                          links, commands and copies on the move
    stop                            what is refused, lost or gone
    part-t second-t stop-t          the same three, dark enough for text on paper

A figure must be a complete picture when nothing moves. Draw everything first,
then lay light(), token() and flow arrows over it.
"""
import math
import os
import re
import tomllib
import xml.etree.ElementTree as ET
from xml.sax.saxutils import escape

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
OUT_DIR = os.path.join(ROOT, "docs", "images", "guide")
W, H = 960, 440

with open(os.path.join(ROOT, "tools", "brand.toml"), "rb") as _f:
    BRAND = tomllib.load(_f)

SANS = f"{BRAND['font']['sans']}, Inter, system-ui, -apple-system, 'Segoe UI', Helvetica, Arial, sans-serif"
MONO = (f"'{BRAND['font']['mono']}', ui-monospace, 'SF Mono', SFMono-Regular, Menlo, Consolas, "
        "'Liberation Mono', monospace")


# ------------------------------------------------------------------- the course

def chapters():
    """The chapter directories, in order."""
    root = os.path.join(ROOT, "exercises")
    return sorted(d for d in os.listdir(root) if os.path.isfile(os.path.join(root, d, "chapter.toml")))


def chapter_parts():
    """{chapter directory: key of [parts] in brand.toml}, from the part headings of CURRICULUM.md."""
    keys, out, part = list(BRAND["parts"]), {}, -1
    with open(os.path.join(ROOT, "CURRICULUM.md"), encoding="utf-8") as f:
        for line in f:
            if re.match(r"## Part [IVX]+:", line):
                part += 1
            m = re.match(r"\| `(\d\d_\w+)` \|", line)
            if m and 0 <= part < len(keys):
                out[m[1]] = keys[part]
    return out


CHAPTER_PARTS = chapter_parts()


# --------------------------------------------------------------------- colours

def _mix(a, b, t):
    pa, pb = ([int(c[i:i + 2], 16) for i in (1, 3, 5)] for c in (a, b))
    return "#" + "".join(f"{round(x + (y - x) * t):02x}" for x, y in zip(pa, pb))


def palette(part):
    """{token: (light, dark)} for a figure of that part of the course."""
    light, dark = BRAND["light"], BRAND["dark"]
    # The second colour has to stand apart from the part's own.
    second = "accent" if part == "foundations" else "accent2"
    hue = BRAND["parts"][part]
    out = {k: (light[k], dark[k]) for k in ("paper", "panel", "ink", "muted", "rule")}
    # Small print on a tinted box.
    out["soft"] = tuple(_mix(theme["muted"], theme["ink"], 0.4) for theme in (light, dark))
    for token, (li, da) in {"part": (_mix(hue, light["ink"], 0.18), hue),
                            "second": (light[second], dark[second]),
                            "stop": (light["accent"], dark["accent"])}.items():
        out[token] = (li, da)
        out[token + "-t"] = (_mix(li, light["ink"], 0.42 if token == "part" else 0.2), _mix(da, dark["ink"], 0.2))
    return out


TOKENS = tuple(palette("foundations"))


# ------------------------------------------------------------------------ text

# Advance widths of ASCII 32 to 126, in thousandths of an em: the wider of Geist and Helvetica.
_WIDTHS = [int(v) for v in """
278 278 355 556 629 889 667 191 333 333 430 584 278 419 278 480 663 556 619 613 615 626 593 556
604 593 297 297 584 584 584 559 1015 668 680 722 722 667 611 778 722 278 597 667 580 877 743 778
667 778 722 667 611 722 667 945 667 667 611 347 455 347 469 557 333 556 595 546 595 561 395 594
581 244 260 590 267 877 581 573 595 595 379 520 392 575 536 819 585 537 537 389 264 389 584
""".split()]
RUST_KEYWORDS = set("""as async await const enum fn for if impl in let loop match move mut pub ref return
self static struct trait type use where while""".split())
_TOKEN = re.compile(r"""(//.*$)|("(?:[^"\\]|\\.)*")|(#\[|\#\w+)|(\b\d[\w.]*\b)|(\b[A-Za-z_]\w*!?)""")


def text_w(s, size=16, font="sans", weight=None):
    """The width of `s`, a little generous so that a fallback font still fits."""
    if font == "mono":
        return len(s) * size * 0.602
    units = sum(_WIDTHS[ord(c) - 32] if 32 <= ord(c) < 127 else 600 for c in s)
    return units * size / 1000 * (1.05 if (weight or 400) >= 600 else 1)


def n(v):
    """A coordinate with at most one decimal."""
    r = round(float(v), 1)
    return str(int(r)) if r == int(r) else str(r)


_UNSET = object()


class Part(str):
    """A string of SVG that remembers where it is."""

    def __new__(cls, svg, **geometry):
        self = super().__new__(cls, svg)
        self.__dict__.update(geometry)
        return self

    @property
    def left(self): return self.x
    @property
    def right(self): return self.x + self.w
    @property
    def top(self): return self.y
    @property
    def bottom(self): return self.y + self.h
    @property
    def mx(self): return self.x + self.w / 2
    @property
    def my(self): return self.y + self.h / 2


class Table(Part):
    """A Figure.table(): cell(row, column) and row(row) give the geometry of a piece of it."""

    def cell(self, r, c): return Part("", x=self.xs[c], y=self.ys[r], w=self.ws[c], h=self.rh)
    def row(self, r): return Part("", x=self.x, y=self.ys[r], w=self.w, h=self.rh)
    def column(self, c): return Part("", x=self.xs[c], y=self.ys[0], w=self.ws[c], h=self.rh * len(self.ys))


class Figure:
    def __init__(self, chapter, headline, caption, desc, code="", seconds=8):
        self.name = chapter
        self.part = CHAPTER_PARTS[chapter]
        self.headline, self.caption, self.desc = headline, caption, desc
        self.seconds = seconds          # the length of the loop every animation shares
        self.prefix = "f" + chapter[:2]
        self.parts, self.css = [], []
        self.used = set()
        self.serial = 0
        self.add(self.text(40, 54, headline, 26, weight=700))
        if code:
            self.add(self.text(920, 52, code, 16, "muted", "mono", anchor="end"))
        chip = self.rect(40, 389, 34, 28, fill="part", stroke=None)
        self.add(chip, self.text(57, 408.5, chapter[:2], 16, "paper", "mono", 600, "middle"),
                 self.text(88, 408.5, caption, 17))

    def add(self, *parts):
        """Appends SVG to the figure, in drawing order."""
        self.parts.extend(str(p) for p in parts)
        return self

    def _cls(self, fill=_UNSET, stroke=_UNSET, extra=""):
        classes, attrs = extra.split(), []
        for kind, color in (("f", fill), ("s", stroke)):
            if color is _UNSET:
                continue
            if color is None:
                attrs.append(f'{"fill" if kind == "f" else "stroke"}="none"')
            else:
                assert color in TOKENS, color
                self.used.add((kind, color))
                classes.append(f"{kind}-{color}")
        out = f'class="{" ".join(classes)}"' if classes else ""
        return (out + " " + " ".join(attrs)).strip()

    def group(self, *parts, transform=None, opacity=None):
        attrs = (f' transform="{transform}"' if transform else "") + (f' opacity="{opacity}"' if opacity else "")
        return Part(f"<g{attrs}>{''.join(str(p) for p in parts)}</g>")

    # ---------------------------------------------------------------- text

    def text(self, x, y, s, size=16, color="ink", font="sans", weight=None, anchor=None, raw=None):
        """One line of text with its baseline at y. anchor: "middle" or "end". raw: markup to draw
        in place of `s`, which then only gives the width."""
        attrs = f'x="{n(x)}" y="{n(y)}" {self._cls(fill=color, extra=font)} font-size="{n(size)}"'
        if weight:
            attrs += f' font-weight="{weight}"'
        if anchor:
            attrs += f' text-anchor="{anchor}"'
        if font == "mono":
            attrs += ' xml:space="preserve"'
        width = text_w(s, size, font, weight)
        left = x - width if anchor == "end" else x - width / 2 if anchor == "middle" else x
        return Part(f"<text {attrs}>{raw or escape(s)}</text>", x=left, y=y - size, w=width, h=size * 1.3)

    def lines(self, x, y, lines, size=16, step=None, **kw):
        """Several lines of text, the first baseline at y."""
        step = step or round(size * 1.4)
        parts = [self.text(x, y + i * step, line, size, **kw) for i, line in enumerate(lines)]
        return Part("".join(parts), x=min(p.x for p in parts), y=y - size, w=max(p.w for p in parts),
                    h=step * (len(lines) - 1) + size * 1.3)

    def code_line(self, line):
        """One line of Rust as tspans, coloured by a small tokenizer."""
        out, at = [], 0
        for m in _TOKEN.finditer(line):
            out.append(escape(line[at:m.start()]))
            word = m.group(0)
            colour = ("muted" if m[1] else "second-t" if m[2] else "muted" if m[3] else "part-t" if m[4]
                      else "stop-t" if word in RUST_KEYWORDS or word.endswith("!")
                      else "second-t" if self.part != "foundations" and word[0].isupper()
                      else "part-t" if word[0].isupper() else None)
            if colour:
                self.used.add(("f", colour))
                out.append(f'<tspan class="f-{colour}">{escape(word)}</tspan>')
            else:
                out.append(escape(word))
            at = m.end()
        return "".join(out) + escape(line[at:])

    def code(self, x, y, lines, size=16, step=None):
        """Syntax-coloured Rust, the first baseline at y."""
        lines = lines.split("\n") if isinstance(lines, str) else lines
        step = step or round(size * 1.5)
        out = "".join(self.text(x, y + i * step, line, size, "ink", "mono", raw=self.code_line(line))
                      for i, line in enumerate(lines) if line)
        return Part(out, x=x, y=y - size, w=max(text_w(line, size, "mono") for line in lines),
                    h=step * (len(lines) - 1) + size * 1.3)

    def code_panel(self, x, y, w, lines, size=16, h=None):
        """Code on a panel sized to it."""
        lines = lines.split("\n") if isinstance(lines, str) else lines
        step = round(size * 1.5)
        height = h or 26 + step * len(lines)
        return Part(self.rect(x, y, w, height, stroke="rule") + self.code(x + 16, y + 18 + size * 0.75, lines, size, step),
                    x=x, y=y, w=w, h=height)

    # -------------------------------------------------------------- shapes

    def rect(self, x, y, w, h, fill="panel", stroke="ink", width=1.5, r=3, dashed=False, wash=None):
        """A rectangle. wash=(colour, opacity) lays a tint over the fill."""
        at = f'x="{n(x)}" y="{n(y)}" width="{n(w)}" height="{n(h)}" rx="{n(r)}"'
        line = f' stroke-width="{width}"' if stroke else ""
        line += ' stroke-dasharray="6 5"' if dashed else ""
        if wash:
            out = (f"<rect {at} {self._cls(fill=fill)}/>" if fill else "") + \
                f'<rect {at} {self._cls(fill=wash[0], stroke=stroke)} fill-opacity="{wash[1]}"{line}/>'
        else:
            out = f"<rect {at} {self._cls(fill=fill, stroke=stroke)}{line}/>"
        return Part(out, x=x, y=y, w=w, h=h)

    def box(self, x, y, w, h, label=None, sub=None, color=None, font="sans", size=16, dashed=False, weight=600,
            subfont="sans", align="middle", tone="ink", fill="panel"):
        """A panel with a centred label and a quieter line under it. `color` tints border and fill."""
        out = self.rect(x, y, w, h, fill=fill, stroke=color or ("muted" if dashed else "ink"), dashed=dashed,
                        wash=(color, 0.16) if color else None)
        if label is not None:
            tx, anchor = (x + w / 2, "middle") if align == "middle" else (x + 14, None)
            ty = y + h / 2 + size * 0.35 - (11 if sub else 0)
            out += self.text(tx, ty, label, size, tone, font, weight, anchor)
            if sub:
                out += self.text(tx, ty + 21, sub, 15, "muted" if tone == "muted" else "soft", subfont, None, anchor)
        return Part(out, x=x, y=y, w=w, h=h)

    def system(self, x, y, w, h, label, sub=None, **kw):
        """A system: always in the colour of the part, its name in mono."""
        return self.box(x, y, w, h, label, sub, "part", "mono", **kw)

    def frame(self, x, y, w, h, label, font="sans", dashed=False, color="muted"):
        """An outline around several things, its name set into the top edge."""
        tw = text_w(label, 15, font, 600)
        out = self.rect(x, y, w, h, fill=None, stroke=color, dashed=dashed)
        out += self.rect(x + 12, y - 8, tw + 12, 16, fill="paper", stroke=None, r=0)
        out += self.text(x + 18, y + 5, label, 15, color, font, 600)
        return Part(out, x=x, y=y, w=w, h=h)

    def chip(self, x, y, label, color="second", font="mono", size=15, filled=False, anchor=None):
        """A small tag; (x, y) is its top left, or its top centre with anchor="middle"."""
        w, h = text_w(label, size, font, 600 if filled else None) + 18, size + 11
        if anchor == "middle":
            x -= w / 2
        out = self.rect(x, y, w, h, fill=color if filled else "paper", stroke=color,
                        wash=None if filled else (color, 0.16))
        out += self.text(x + w / 2, y + h / 2 + size * 0.35, label, size, "paper" if filled else "ink", font,
                         600 if filled else None, "middle")
        return Part(out, x=x, y=y, w=w, h=h)

    def dot(self, cx, cy, color="part", r=5):
        return Part(f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r)}" {self._cls(fill=color)}/>',
                    x=cx - r, y=cy - r, w=2 * r, h=2 * r)

    def tick(self, cx, cy, color="part"):
        """A check mark."""
        return Part(f'<path d="M{n(cx - 6)},{n(cy)} l4,5 l8,-10" {self._cls(None, color)} stroke-width="2.2" '
                    'stroke-linecap="round" stroke-linejoin="round"/>', x=cx - 6, y=cy - 5, w=12, h=10)

    def cross(self, cx, cy, color="stop", r=5):
        return Part(f'<path d="M{n(cx - r)},{n(cy - r)} L{n(cx + r)},{n(cy + r)} M{n(cx + r)},{n(cy - r)} '
                    f'L{n(cx - r)},{n(cy + r)}" {self._cls(None, color)} stroke-width="2.2" stroke-linecap="round"/>',
                    x=cx - r, y=cy - r, w=2 * r, h=2 * r)

    def line(self, x0, y0, x1, y1, color="rule", width=1.5, dashed=False):
        dash = ' stroke-dasharray="5 5"' if dashed else ""
        return Part(f'<line x1="{n(x0)}" y1="{n(y0)}" x2="{n(x1)}" y2="{n(y1)}" {self._cls(stroke=color)} '
                    f'stroke-width="{width}"{dash}/>', x=min(x0, x1), y=min(y0, y1), w=abs(x1 - x0), h=abs(y1 - y0))

    def path(self, pts, color="ink", width=2, close=False, fill=None, opacity=None):
        """A polyline through the points."""
        d = "M" + " L".join(f"{n(x)},{n(y)}" for x, y in pts) + ("Z" if close else "")
        extra = f' fill-opacity="{opacity}"' if opacity else ""
        return Part(f'<path d="{d}" {self._cls(fill, color)} stroke-width="{width}" stroke-linejoin="round"{extra}/>')

    def brace_label(self, x0, x1, y, label, color="muted"):
        """A bracket over the span from x0 to x1 at y, with a label above it."""
        return Part(self.path([(x0, y + 6), (x0, y), (x1, y), (x1, y + 6)], color, 1.5)
                    + self.text((x0 + x1) / 2, y - 8, label, 15, color, anchor="middle"), x=x0, y=y - 23, w=x1 - x0, h=29)

    def table(self, x, y, headers, rows, widths, rh=38, tint=None, hh=30):
        """An ECS table: mono column names, then one row of cells per entity. A cell is text, True for
        a marker component, None for "does not have it", or (text, colour)."""
        xs = [x + sum(widths[:i]) for i in range(len(widths))]
        ys = [y + hh + r * rh for r in range(len(rows))]
        total = sum(widths)
        out = "".join(self.text(cx + cw / 2, y + hh - 10, head, 15, "muted", "mono", None, "middle")
                      for cx, cw, head in zip(xs, widths, headers))
        for r, row in enumerate(rows):
            for c, value in enumerate(row):
                colour = (tint or {}).get((r, c)) or (tint or {}).get((r, None))
                if isinstance(value, tuple):
                    value, colour = value
                out += self.rect(xs[c], ys[r], widths[c], rh, stroke="rule", r=0, wash=(colour, 0.2) if colour else None)
                mid = (xs[c] + widths[c] / 2, ys[r] + rh / 2)
                if value is True:
                    out += self.tick(*mid)
                elif value is None:
                    out += self.line(mid[0] - 5, mid[1], mid[0] + 5, mid[1], "rule", 2)
                else:
                    out += self.text(mid[0], mid[1] + 5.5, value, 16, "muted" if c == 0 else "ink", "mono", None, "middle")
        out += self.rect(x, ys[0], total, rh * len(rows), fill=None, stroke="ink")
        return Table(out, x=x, y=y, w=total, h=hh + rh * len(rows), xs=xs, ys=ys, ws=widths, rh=rh)

    def arrow(self, x0, y0, x1, y1, color="ink", label=None, dashed=False, elbow=None, bend=0, width=1.8,
              flow=False, label_dx=0, label_dy=-9, label_size=15, font="sans", head=True):
        """An arrow from (x0, y0) to (x1, y1). elbow: "hv" across then down, "vh" the other way, or an x
        (or ("y", y)) to detour through. bend: a sideways bow. flow: dashes that march to the head."""
        pts = [(x0, y0)]
        if elbow == "hv":
            pts.append((x1, y0))
        elif elbow == "vh":
            pts.append((x0, y1))
        elif isinstance(elbow, tuple):
            pts += [(x0, elbow[1]), (x1, elbow[1])]
        elif elbow is not None:
            pts += [(elbow, y0), (elbow, y1)]
        pts.append((x1, y1))
        head_len, head_w = 10, 5.5

        def trimmed(a, b, by):
            length = math.hypot(b[0] - a[0], b[1] - a[1]) or 1
            return b[0] - (b[0] - a[0]) / length * by, b[1] - (b[1] - a[1]) / length * by

        def head_at(a, b):
            ang = math.atan2(b[1] - a[1], b[0] - a[0])
            bx, by = b[0] - head_len * math.cos(ang), b[1] - head_len * math.sin(ang)
            px, py = head_w * math.sin(ang), -head_w * math.cos(ang)
            return (f'<polygon points="{n(b[0])},{n(b[1])} {n(bx + px)},{n(by + py)} {n(bx - px)},{n(by - py)}" '
                    f'{self._cls(fill=color)}/>')

        tip = ""
        if bend:
            mx, my = (x0 + x1) / 2, (y0 + y1) / 2
            length = math.hypot(x1 - x0, y1 - y0) or 1
            cx, cy = mx + (y1 - y0) / length * bend, my - (x1 - x0) / length * bend
            end = trimmed((cx, cy), (x1, y1), 7) if head else (x1, y1)
            d = f"M{n(x0)},{n(y0)} Q{n(cx)},{n(cy)} {n(end[0])},{n(end[1])}"
            tip = head_at((cx, cy), (x1, y1)) if head else ""
            lx, ly = (mx + cx) / 2, (my + cy) / 2
        else:
            a, b = max(zip(pts, pts[1:]), key=lambda s: math.hypot(s[1][0] - s[0][0], s[1][1] - s[0][1]))
            lx, ly = (a[0] + b[0]) / 2, (a[1] + b[1]) / 2
            if head:
                tip = head_at(pts[-2], pts[-1])
                pts[-1] = trimmed(pts[-2], pts[-1], 7)
            d = "M" + " L".join(f"{n(px)},{n(py)}" for px, py in pts)
        if flow:
            rule = (f".{self.prefix}-flow{{stroke-dasharray:7 6;animation:{self.prefix}-flow 1.2s linear infinite}}"
                    f"@keyframes {self.prefix}-flow{{to{{stroke-dashoffset:-13}}}}"
                    f"@media (prefers-reduced-motion:reduce){{.{self.prefix}-flow{{animation:none}}}}")
            if rule not in self.css:
                self.css.append(rule)
        dash = ' stroke-dasharray="6 5"' if dashed and not flow else ""
        out = (f'<path d="{d}" {self._cls(None, color, f"{self.prefix}-flow" if flow else "")} '
               f'stroke-width="{width}" stroke-linejoin="round"{dash}/>' + tip)
        if label:
            tone = color + "-t" if color in ("part", "second", "stop") else color
            out += self.text(lx + label_dx, ly + label_dy, label, label_size, tone, font, None, "middle")
        return Part(out, x=min(x0, x1), y=min(y0, y1), w=abs(x1 - x0), h=abs(y1 - y0))

    # ----------------------------------------------------------- animation

    def animate(self, svg, frames, rest, ease="ease-in-out", origin=None, seconds=None):
        """Wraps `svg` in a group animated through keyframes [(percent, "css")], looping forever.
        `rest` holds for readers who asked for reduced motion and wherever nothing animates."""
        self.serial += 1
        cls = f"{self.prefix}-a{self.serial}"
        extra = f"transform-box:view-box;transform-origin:{n(origin[0])}px {n(origin[1])}px;" if origin else ""
        keys = "".join(f"{round(p, 2):g}%{{{decl}}}" for p, decl in frames)
        self.css.append(f".{cls}{{{extra}{rest};animation:{cls} {n(seconds or self.seconds)}s {ease} infinite}}"
                        f"@keyframes {cls}{{{keys}}}@media (prefers-reduced-motion:reduce){{.{cls}{{animation:none}}}}")
        return Part(f'<g class="{cls}">{svg}</g>')

    def during(self, svg, a, b, fade=0.35, rest=0, low=0):
        """Shows `svg` from second a to second b of the loop; elsewhere it fades to `low`."""
        t, f = self.seconds, fade
        lo, hi = f"opacity:{low}", "opacity:1"
        pc = lambda s: s / t * 100
        if a <= 0:
            frames = [(0, hi), (pc(b - f), hi), (pc(b), lo), (pc(t - f), lo), (100, hi)]
        else:
            frames = [(0, lo), (pc(a), lo), (pc(a + f), hi), (pc(b - f), hi), (pc(b), lo), (100, lo)]
        return self.animate(svg, frames, f"opacity:{rest}", "linear")

    def light(self, part, a, b, color="part", grow=0):
        """A wash of colour over a part of the picture from second a to second b."""
        r = f'x="{n(part.x - grow)}" y="{n(part.y - grow)}" width="{n(part.w + 2 * grow)}" height="{n(part.h + 2 * grow)}" rx="3"'
        return self.during(f'<rect {r} {self._cls(color, color)} fill-opacity=".13" stroke-width="2.6"/>', a, b)

    def token(self, svg, stops, fade=0.3, ease="ease-in-out"):
        """Moves `svg` through stops [(second, dx, dy)]: it fades in at the first and out at the last.
        Hidden where nothing animates, so the picture must be complete without it."""
        t = self.seconds
        at = lambda dx, dy, o: f"transform:translate({n(dx)}px,{n(dy)}px);opacity:{o}"
        first, last = stops[0], stops[-1]
        frames = []
        if first[0] <= 0:
            frames.append((0, at(first[1], first[2], 1)))
        else:
            frames += [(0, at(first[1], first[2], 0)), (first[0] / t * 100, at(first[1], first[2], 0)),
                       ((first[0] + fade) / t * 100, at(first[1], first[2], 1))]
        frames += [(s / t * 100, at(dx, dy, 1)) for s, dx, dy in stops[1:]]
        gone = last[0] + fade
        frames.append((gone / t * 100, at(last[1], last[2], 0)))
        if first[0] <= 0:
            frames += [((t - fade - 0.02) / t * 100, at(first[1], first[2], 0)), (100, at(first[1], first[2], 1))]
        else:
            frames.append((100, at(last[1], last[2], 0)))
        return self.animate(svg, frames, at(first[1], first[2], 0), ease)

    def playhead(self, xs, y0, y1, times, color="second", ease="ease-in-out"):
        """A vertical marker that stands at xs[i] from second times[i] on."""
        mark = self.line(xs[0], y0, xs[0], y1, color, 2) + \
            f'<path d="M{n(xs[0] - 6)},{n(y0 - 8)} h12 l-6,9 z" {self._cls(fill=color)}/>'
        return self.token(mark, [(t, x - xs[0], 0) for t, x in zip(times, xs)], ease=ease)

    # -------------------------------------------------------------- output

    def svg(self):
        colours = palette(self.part)
        used = sorted(self.used)
        names = [t for t in TOKENS if any(c == t for _, c in used) or t in ("paper", "rule")]
        root = f".{self.prefix}"
        css = [root + "{" + ";".join(f"--{t}:{colours[t][0]}" for t in names) + "}",
               "@media (prefers-color-scheme:dark){" + root + "{" + ";".join(f"--{t}:{colours[t][1]}" for t in names) + "}}",
               f"{root} .sans{{font-family:{SANS};font-variant-ligatures:none}}",
               f"{root} .mono{{font-family:{MONO};font-variant-ligatures:none}}"]
        css += [f"{root} .{k}-{c}{{{'fill' if k == 'f' else 'stroke'}:var(--{c})}}" for k, c in used]
        css += [root + " .card{fill:var(--paper);stroke:var(--rule)}"] + self.css
        return "".join([
            f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}" width="{W}" height="{H}" role="img" '
            f'aria-labelledby="{self.prefix}-title {self.prefix}-desc" class="{self.prefix}">\n',
            f'<title id="{self.prefix}-title">{escape(self.headline)}</title>\n',
            f'<desc id="{self.prefix}-desc">{escape(self.desc)}</desc>\n',
            f"<style>{''.join(css)}</style>\n",
            f'<rect x=".5" y=".5" width="{W - 1}" height="{H - 1}" rx="6" class="card"/>\n',
            "\n".join(self.parts), "\n</svg>\n"])


# --------------------------------------------------------------------- checking

def lint(svg):
    """The mistakes a machine can see: text that leaves the card, touches other text, or is crossed by
    a line or covered by a later shape. Moving groups are compared only with themselves."""
    root = ET.fromstring(svg)
    ns = "{http://www.w3.org/2000/svg}"
    texts, edges, covers, problems, order = [], [], [], [], [0]
    css = root.find(ns + "style").text
    moving = set(re.findall(r"\.([\w-]+)\{[^}]*transform:", css))
    fading = {m[0]: m[1] for m in re.findall(r"@keyframes ([\w-]+)\{((?:[\d.]+%\{[^}]*\})*)\}", css)}

    def visible(cls):  # the (from, to) seconds-in-percent at which a fading group shows
        keys = [(float(p), float(o)) for p, o in re.findall(r"([\d.]+)%\{opacity:([\d.]+)\}", fading.get(cls, ""))]
        return [(p, q) for (p, a), (q, b) in zip(keys, keys[1:]) if a > 0 or b > 0]

    def walk(el, dx, dy, scope, shows):
        cls = (el.get("class") or "").split()
        m = re.match(r"translate\(([-\d.]+)[ ,]+([-\d.]+)\)", el.get("transform", ""))
        if m:
            dx, dy = dx + float(m[1]), dy + float(m[2])
        for c in cls:
            if c in moving:
                scope = c
            if c in fading and visible(c):
                shows = visible(c)
        order[0] += 1
        g = lambda k: float(el.get(k, 0))
        if el.tag == ns + "text":
            s, size = "".join(el.itertext()), g("font-size")
            w = text_w(s, size, "mono" if "mono" in cls else "sans", int(el.get("font-weight", 400)))
            x = g("x") + dx - {"middle": w / 2, "end": w}.get(el.get("text-anchor"), 0)
            y = g("y") + dy
            texts.append((s, x, y - size * 0.74, x + w, y + size * 0.2, scope, shows, order[0]))
            if size < 15:
                problems.append(f"text smaller than 15: {s!r}")
            if scope is None and (x < 24 or x + w > W - 24 or y > H - 14):
                problems.append(f"text leaves the margin: {s!r} spans {x:.0f} to {x + w:.0f}")
        elif el.tag == ns + "rect" and "card" not in cls:
            x, y, w, h = g("x") + dx, g("y") + dy, g("width"), g("height")
            if any(c.startswith("s-") for c in cls):
                for a in ((x, y, x + w, y), (x, y + h, x + w, y + h), (x, y, x, y + h), (x + w, y, x + w, y + h)):
                    edges.append((a, scope, shows, order[0]))
            if any(c.startswith("f-") for c in cls) and not el.get("fill-opacity"):
                covers.append((x, y, x + w, y + h, scope, shows, order[0]))
        elif el.tag == ns + "line":
            edges.append(((g("x1") + dx, g("y1") + dy, g("x2") + dx, g("y2") + dy), scope, shows, order[0]))
        elif el.tag == ns + "path" and any(c.startswith("s-") for c in cls):
            pts, at = [], (0.0, 0.0)
            for op, args in re.findall(r"([MLQlhZz])([^MLQlhZz]*)", el.get("d")):
                v = [float(k) for k in re.findall(r"-?[\d.]+", args)]
                if op == "Q":
                    x0, y0 = at
                    pts += [tuple((1 - t) ** 2 * p + 2 * t * (1 - t) * q + t * t * r for p, q, r in
                                  ((x0, v[0], v[2]), (y0, v[1], v[3]))) for t in [i / 12 for i in range(1, 13)]]
                elif op in "ML":
                    if op == "M":
                        pts.append(None)
                    pts.append((v[0], v[1]))
                elif op == "l":
                    pts.append((at[0] + v[0], at[1] + v[1]))
                at = pts[-1] if pts and pts[-1] else at
            for a, b in zip(pts, pts[1:]):
                if a and b:
                    edges.append(((a[0] + dx, a[1] + dy, b[0] + dx, b[1] + dy), scope, shows, order[0]))
        for child in el:
            walk(child, dx, dy, scope, shows)

    walk(root, 0, 0, None, None)
    together = lambda a, b: a is None or b is None or any(p < s and r < q for p, q in a for r, s in b)

    def crosses(e, t):
        x0, y0, x1, y1 = e
        for i in range(41):
            x, y = x0 + (x1 - x0) * i / 40, y0 + (y1 - y0) * i / 40
            if t[1] < x < t[3] and t[2] < y < t[4]:
                return True
        # Long edges step over short words: test axis-parallel ones exactly.
        if x0 == x1:
            return t[1] < x0 < t[3] and min(y0, y1) < t[4] and max(y0, y1) > t[2]
        return y0 == y1 and t[2] < y0 < t[4] and min(x0, x1) < t[3] and max(x0, x1) > t[1]

    for i, a in enumerate(texts):
        for b in texts[i + 1:]:
            if a[5] == b[5] and together(a[6], b[6]) and a[1] < b[3] and b[1] < a[3] and a[2] < b[4] and b[2] < a[4]:
                problems.append(f"text overlaps: {a[0]!r} and {b[0]!r}")
        # A label set into a line sits on a patch of paper that hides the line.
        patches = [c for c in covers if c[6] < a[7] and c[0] <= a[1] and c[1] <= a[2] and c[2] >= a[3] and c[3] >= a[4]]
        for e, scope, shows, z in edges:
            if scope == a[5] and together(a[6], shows) and crosses(e, a) and not any(c[6] > z for c in patches):
                problems.append(f"a line crosses {a[0]!r}: {tuple(round(v) for v in e)}")
        for x0, y0, x1, y1, scope, shows, z in covers:
            if z > a[7] and scope == a[5] and together(a[6], shows) and x0 < a[3] and x1 > a[1] and y0 < a[4] and y1 > a[2]:
                problems.append(f"covered by a later shape: {a[0]!r}")
    return sorted(set(problems))
