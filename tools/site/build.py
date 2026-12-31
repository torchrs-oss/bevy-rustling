#!/usr/bin/env python3
"""Builds the documentation site from the markdown in docs/guide into a
directory of static files, which .github/workflows/docs.yml publishes to GitHub
Pages.

    pip install -r tools/site/requirements.txt
    python3 tools/site/build.py --out _site

To look at it as it is published, below its folder:

    python3 tools/site/build.py --out _site/bevy-rustling
    python3 -m http.server -d _site      # then open localhost:8000/bevy-rustling/

What goes in is in tools/site/site.toml: the guides, a directory each, with one
page per numbered .md file. The colours, the name and the addresses are in
tools/brand.toml. The markdown is written to read well on GitHub too, so there
is no front matter: a page's title is its first heading, and links between pages
are ordinary relative links to .md files, which are rewritten here. A link to
any other file in the repository becomes a link to it on GitHub. Every link
inside the site is relative, so it works from any folder.

The build fails when the chapter pages are not what tools/gen_guide.py would
write, and on a link to a page, heading, file or asset that does not exist.
"""
import argparse
import html
import json
import math
import os
import re
import shutil
import sys
import tomllib
from html.parser import HTMLParser
from urllib.parse import unquote, urlsplit

from markdown_it import MarkdownIt
from pygments import lex
from pygments.lexers import get_lexer_by_name
from pygments.token import Token
from pygments.util import ClassNotFound

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
THEME = os.path.join(HERE, "theme")
sys.path.insert(0, os.path.dirname(HERE))
import gen_guide  # noqa: E402

esc = html.escape
errors = []


def fail(message):
    errors.append(message)


def read(path):
    with open(os.path.join(ROOT, path), encoding="utf-8") as f:
        return f.read()


def exists(path):
    return os.path.exists(os.path.join(ROOT, path))


# One glyph per guide, drawn as lines on a 24 by 24 grid.
ICONS = {
    "book": '<path d="M12 6.2C9.5 4.6 6.6 4.2 3.5 4.6v13.6c3.1-.4 6 0 8.5 1.6 2.5-1.6 5.4-2 8.5-1.6V4.6c-3.1-.4-6 0-8.5 1.6z"/><path d="M12 6.2v13.6"/>',
    "table": '<rect x="3.5" y="4.5" width="17" height="15" rx="1.5"/><path d="M3.5 9.5h17M3.5 14.5h17M9.2 4.5v15M14.8 4.5v15"/>',
    "signal": '<circle cx="5.5" cy="12" r="2"/><path d="M7.5 12h5M12.5 12l4-5.5M12.5 12l4 5.5"/><circle cx="18" cy="5.5" r="2"/><circle cx="18" cy="18.5" r="2"/>',
    "gear": '<circle cx="12" cy="12" r="3"/><circle cx="12" cy="12" r="6.5"/><path d="M12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.3 5.3l2.1 2.1M16.6 16.6l2.1 2.1M18.7 5.3l-2.1 2.1M7.4 16.6l-2.1 2.1"/>',
    "layers": '<path d="M12 3.5l8.5 4.5-8.5 4.5L3.5 8z"/><path d="M3.5 12l8.5 4.5 8.5-4.5M3.5 16l8.5 4.5 8.5-4.5"/>',
}


def icon(name, size=24):
    return f'<svg class="px" width="{size}" height="{size}" viewBox="0 0 24 24" aria-hidden="true">{ICONS[name]}</svg>'


# ---------------------------------------------------------------------------
# Code
# ---------------------------------------------------------------------------

LANG_NAMES = {"rust": "Rust", "bash": "shell", "sh": "shell", "console": "terminal", "json": "JSON", "toml": "TOML",
              "text": "text", "": "text"}


def token_class(ttype, value):
    if ttype in Token.Comment.Preproc:
        return "at"
    if ttype in Token.Comment:
        return "co"
    if ttype in Token.Keyword.Type:
        return "ty"
    if ttype in Token.Keyword:
        return "kw"
    if ttype in Token.Literal.String:
        return "st"
    if ttype in Token.Literal.Number:
        return "nu"
    if ttype in Token.Name.Function:
        return "fn"
    if ttype in Token.Name.Class or ttype in Token.Name.Namespace:
        return "ty"
    if ttype in Token.Name:
        if re.fullmatch(r"[A-Z][A-Za-z0-9]*", value):
            return "ty"
        if re.fullmatch(r"[A-Z][A-Z0-9_]+", value):
            return "nu"
    return None


def highlight(code, language):
    if language in ("", "text"):
        return esc(code)
    try:
        lexer = get_lexer_by_name(language, stripnl=False, ensurenl=False)
    except ClassNotFound:
        fail(f"no highlighter for a block of {language}")
        return esc(code)
    # The lexer only sees a // comment that ends in a newline, so lend it one.
    out = []
    for ttype, value in lex(code + "\n", lexer):
        cls = token_class(ttype, value)
        out.append(f'<span class="{cls}">{esc(value)}</span>' if cls and value.strip() else esc(value))
    text = "".join(out)
    cut = text.rfind("\n")
    return text[:cut] + text[cut + 1:]


def console_html(code):
    out = []
    for line in code.split("\n"):
        if line.startswith("$ "):
            out.append(f'<span class="pr">$</span> <span class="cmd">{esc(line[2:])}</span>')
        elif line.strip() == "...":
            out.append('<span class="co">...</span>')
        elif line.startswith("PASSED:"):
            out.append(f'<span class="ok">{esc(line)}</span>')
        elif line.startswith(("NOT YET:", "error")):
            out.append(f'<span class="no">{esc(line)}</span>')
        else:
            out.append(esc(line))
    return "\n".join(out)


def render_fence(code, info):
    language = info.strip().split(" ")[0]
    code = code.rstrip("\n")
    classes = ["code"]
    if language == "console":
        classes.append("term")
        body = console_html(code)
    else:
        body = highlight(code, language)
    # A line drawing or a sample of output is not for copying.
    output = language in ("", "text") or (language == "console" and not re.search(r"^\$ ", code, re.M))
    button = "" if output else '<button class="copy" type="button">copy</button>'
    return (f'<div class="{" ".join(classes)}"><div class="bar"><span class="name">{esc(LANG_NAMES.get(language, language))}</span>{button}</div>'
            f'<pre tabindex="0"><code>{body}</code></pre></div>\n')


# ---------------------------------------------------------------------------
# Markdown
# ---------------------------------------------------------------------------

ALERTS = {"NOTE": "Note", "TIP": "Tip", "IMPORTANT": "Important", "WARNING": "Watch out", "CAUTION": "Careful"}


def slugify(text, used):
    """The id GitHub gives a heading, so anchors work in both places."""
    slug = re.sub(r"[^\w\- ]", "", text.strip().lower()).replace(" ", "-")
    base, n = slug, 1
    while slug in used:
        slug = f"{base}-{n}"
        n += 1
    used.add(slug)
    return slug


def inline_text(token):
    return "".join(" " if c.type == "softbreak" else c.content for c in token.children or []
                   if c.type in ("text", "code_inline", "softbreak"))


def inline_code(text):
    """Escaped text with `spans` as code, for captions and summaries."""
    return re.sub(r"`([^`]+)`", r"<code>\1</code>", esc(text))


class Page:
    def __init__(self, src, url, kind, guide=None):
        self.src, self.url, self.kind, self.guide = src, url, kind, guide
        self.title = self.html = self.summary = self.summary_md = ""
        self.toc = []        # (level, id, text)
        self.ids = set()
        self.links = []      # (target page's src, anchor, as written)
        self.sections = [["", "", []]]  # for the search index: [id, heading, the text below it]
        self.number = ""     # the page's number, as in its file's name
        self.origin = None   # the directory a generated page comes from


class Site:
    def __init__(self, brand, config):
        self.brand, self.config = brand, config
        self.name = brand["brand"]["name"]
        self.repo = brand["brand"]["repo"].rstrip("/")
        self.url = brand["brand"]["site"].rstrip("/")
        self.branch = config["site"]["branch"]
        self.guides, self.pages, self.images = [], {}, {}  # pages: src -> Page; images: repo path -> site path
        self.social = None

    def add(self, page):
        self.pages[page.src] = page
        return page

    @property
    def flat(self):
        return [p for g in self.guides for p in g.pages]


def repo_path(page, target):
    """A relative link in a page, as a path from the repository root."""
    return os.path.normpath(os.path.join(os.path.dirname(page.src), target)).replace(os.sep, "/")


def relative(from_url, to_url):
    """The path from one site URL (a directory, '' for the root) to another."""
    depth = from_url.count("/")
    return "../" * depth + to_url if depth or to_url else "./"


class Renderer:
    def __init__(self, site):
        self.site = site
        self.md = MarkdownIt("commonmark", {"html": True}).enable(["table", "strikethrough"])
        self.md.add_render_rule("fence", lambda _self, tokens, i, options, env: render_fence(tokens[i].content, tokens[i].info))

    def href(self, page, target):
        """Rewrites a link target. Returns the new one."""
        if re.match(r"[a-z][a-z0-9+.-]*:", target) or target.startswith("//"):
            return target
        path, _, anchor = target.partition("#")
        if not path:
            page.links.append((page.src, anchor, target))
            return target
        full = repo_path(page, path)
        if full.split("/")[0] == "solutions":
            fail(f"{page.src}: link to {target}; the site does not lead to solutions")
        if full in self.site.pages:
            page.links.append((full, anchor, target))
            return relative(page.url, self.site.pages[full].url) + (f"#{anchor}" if anchor else "")
        if not exists(full):
            fail(f"{page.src}: link to {target}, which does not exist")
            return target
        return self.on_github(full) + (f"#{anchor}" if anchor else "")

    def on_github(self, path):
        kind = "tree" if os.path.isdir(os.path.join(ROOT, path)) else "blob"
        return f"{self.site.repo}/{kind}/{self.site.branch}/{path}"

    def image(self, page, target):
        if re.match(r"[a-z][a-z0-9+.-]*:", target):
            return target, ""
        full = repo_path(page, target)
        if not exists(full):
            fail(f"{page.src}: image {target} does not exist")
            return target, ""
        dest = "assets/img/" + full.removeprefix("docs/images/")
        self.site.images[full] = dest
        size = ""
        if full.endswith(".svg"):
            m = re.search(r'viewBox="0 0 ([\d.]+) ([\d.]+)"', read(full)[:2000])
            if m:
                size = f' width="{round(float(m.group(1)))}" height="{round(float(m.group(2)))}"'
        return relative(page.url, dest), size

    def render(self, page, text):
        # The chapter lists, the heading above one and the "Next:" line are for
        # GitHub; the site has its own.
        text = re.sub(r"(## \w+\n+)?<!-- chapters -->.*?<!-- /chapters -->", "", text, flags=re.S)
        text = re.sub(r"\n---\s*\n+Next: .*\s*$", "\n", text)
        text = re.sub(r"<!--.*?-->", "", text, flags=re.S)
        tokens = self.md.parse(text)
        out, i, hidden = [], 0, False

        def plain(words):
            if not hidden:
                page.sections[-1][2].append(words)

        while i < len(tokens):
            t = tokens[i]
            if t.type == "heading_open":
                title = inline_text(tokens[i + 1])
                if t.tag == "h1" and not page.title:
                    page.title = title
                    i += 3
                    continue
                hid = slugify(title, page.ids)
                t.attrSet("id", hid)
                if t.tag in ("h2", "h3"):
                    page.toc.append((int(t.tag[1]), hid, title))
                    page.sections.append([hid, title, []])
            elif t.type == "blockquote_open":
                self.quote(tokens, i)
            if t.type == "inline":
                self.rewrite_inline(page, t)
                if not page.summary and tokens[i - 1].type == "paragraph_open" and tokens[i - 1].level == 0:
                    page.summary = inline_text(t)
                    page.summary_md = t.content.replace("\n", " ")
                if tokens[i - 1].type != "heading_open":
                    plain(inline_text(t))
            elif t.type == "html_block":
                # A search must not give a hint away.
                if "<summary>Hint</summary>" in t.content:
                    hidden = True
                elif "</details>" in t.content:
                    hidden = False
                t.content = self.rewrite_html(page, t.content)
            elif t.type == "fence":
                plain(t.content)
            out.append(t)
            i += 1
        if not page.title:
            fail(f"{page.src}: no first-level heading")
        body = self.md.renderer.render(out, self.md.options, {})
        body = body.replace("<table>", '<div class="table"><table>').replace("</table>", "</table></div>")
        body = body.replace("<details>\n<summary>Hint", '<details class="hint">\n<summary>Hint')
        page.html = body

    def quote(self, tokens, i):
        """GitHub's callouts, and the panel that holds the task of an exercise."""
        inline = tokens[i + 2] if i + 2 < len(tokens) else None
        if not inline or inline.type != "inline":
            return
        if inline.content.startswith("**Your task.**"):
            tokens[i].attrSet("class", "task")
            return
        m = re.match(r"\[!(\w+)\]\s*\n?", inline.content)
        if not m or m.group(1) not in ALERTS:
            return
        kind = m.group(1)
        inline.content = inline.content[m.end():]
        inline.children = self.md.parseInline(inline.content)[0].children
        close, depth = i + 1, 1
        while depth:
            depth += {"blockquote_open": 1, "blockquote_close": -1}.get(tokens[close].type, 0)
            close += 1
        tokens[i].type, tokens[i].tag = "html_block", ""
        tokens[i].content = f'<div class="alert {kind.lower()}"><p class="alert-title">{ALERTS[kind]}</p>'
        tokens[close - 1].type, tokens[close - 1].content = "html_block", "</div>\n"

    def rewrite_inline(self, page, token):
        children = token.children or []
        for c in children:
            if c.type == "link_open":
                c.attrSet("href", self.href(page, c.attrGet("href")))
            elif c.type == "image":
                src, size = self.image(page, c.attrGet("src"))
                caption = c.attrGet("title")
                alone = len(children) == 1
                c.type = "html_inline"
                c.content = f'<img src="{esc(src)}" alt="{esc(c.content)}"{size}>'
                if alone:
                    # The picture links to itself, so that a small screen can open it and zoom.
                    c.content = (f'<span class="figure"><a href="{esc(src)}">{c.content}</a>'
                                 + (f'<span class="caption">{inline_code(caption)}</span>' if caption else "") + "</span>")
            elif c.type == "html_inline":
                c.content = self.rewrite_html(page, c.content)

    def rewrite_html(self, page, text):
        def attr(m):
            name, value = m.group(1), m.group(2)
            value = self.href(page, value) if name == "href" else self.image(page, value)[0]
            return f'{name}="{esc(value)}"'
        return re.sub(r'\b(href|src)="([^"]+)"', attr, text)


# ---------------------------------------------------------------------------
# What is on the site
# ---------------------------------------------------------------------------

class Guide:
    def __init__(self, entry):
        self.dir, self.slug, self.icon = entry["dir"], entry["slug"], entry["icon"]
        self.part, self.label = entry.get("part"), entry.get("label", "")
        self.flavour = f"p-{self.part}" if self.part else "p-none"
        self.pages = []


def discover(site, sources):
    site.home = site.add(Page("docs/guide/README.md", "", "home"))
    for entry in site.config["guide"]:
        guide = Guide(entry)
        if guide.part and guide.part not in site.brand["parts"]:
            fail(f"site.toml: {guide.part} is not a part in brand.toml")
        guide.page = site.add(Page(f"{guide.dir}/README.md", f"{guide.slug}/", "guide", guide))
        for name in sorted(os.listdir(os.path.join(ROOT, guide.dir))):
            m = re.match(r"(\d+)-(.*)\.md$", name)
            if m:
                page = site.add(Page(f"{guide.dir}/{name}", f"{guide.slug}/{m.group(2)}/", "chapter", guide))
                page.number = m.group(1) if guide.part else str(int(m.group(1)))
                page.origin = sources.get(page.src)
                guide.pages.append(page)
        site.guides.append(guide)


# ---------------------------------------------------------------------------
# HTML
# ---------------------------------------------------------------------------

def brand_css(brand):
    """brand.toml as custom properties: the only place the site gets a colour from."""
    def block(palette, extra=""):
        return "".join(f"--{k}:{v};" for k, v in palette.items()) + extra
    light, dark, font = brand["light"], brand["dark"], brand["font"]
    fixed = "".join(f"--part-{k}:{v};" for k, v in brand["parts"].items())
    fixed += f'--on-part:{light["ink"]};' + "".join(f"--screen-{k}:{v};" for k, v in dark.items())
    fixed += f'--sans:"{font["sans"]}",system-ui,sans-serif;--mono:"{font["mono"]}",ui-monospace,Menlo,Consolas,monospace;'
    parts = "\n".join(f".p-{k}{{--part:var(--part-{k})}}" for k in brand["parts"])
    return (f"/* Written by tools/site/build.py from tools/brand.toml. */\n:root{{{block(light, fixed)}}}\n"
            f"@media (prefers-color-scheme:dark){{:root{{{block(dark)}}}}}\n{parts}\n")


def outline(left, top, size):
    """The leaf of the mark: a square with two opposite corners rounded."""
    r = size * 0.79
    corner = [(math.cos(a), math.sin(a)) for a in (i / 40 * math.pi / 2 for i in range(41))]
    right, bottom = left + size, top + size
    return ([(left, bottom)] + [(left + r - r * c, top + r - r * s) for c, s in corner]
            + [(right, top)] + [(right - r + r * c, bottom - r + r * s) for c, s in corner])


def clip(points, a, b, c):
    """The part of a convex polygon where a*x + b*y <= c."""
    out = []
    for p, q in zip(points, points[1:] + points[:1]):
        dp, dq = a * p[0] + b * p[1] - c, a * q[0] + b * q[1] - c
        if dp <= 0:
            out.append(p)
        if dp * dq < 0:
            t = dp / (dp - dq)
            out.append((p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])))
    return out


def area(points):
    return sum(p[0] * q[1] - q[0] * p[1] for p, q in zip(points, points[1:] + points[:1])) / 2 if len(points) > 2 else 0


def centre(points):
    total = 6 * area(points)
    pairs = [(p, q, p[0] * q[1] - q[0] * p[1]) for p, q in zip(points, points[1:] + points[:1])]
    return sum((p[0] + q[0]) * k for p, q, k in pairs) / total, sum((p[1] + q[1]) * k for p, q, k in pairs) / total


def path_of(points):
    return "M" + "L".join(f"{x:.1f} {y:.1f}" for x, y in points) + "Z"


def leaf(site):
    """The picture on the front page: the mark as a table with one cell for
    each chapter, in the colour of its part. The course grows from the stem to
    the tip, and each cell is a link."""
    chapters = [p for p in site.flat if p.guide.part]
    left, top, size, gap = 62, 10, 448, 6
    cells, n = [], 1
    while len(cells) < len(chapters):
        n += 1
        step = (size + gap) / n
        cells = []
        for row in range(n):
            for column in range(n):
                x, y, points = left + column * step, top + row * step, outline(left, top, size)
                for a, b, c in ((-1, 0, -x), (1, 0, x + step - gap), (0, -1, -y), (0, 1, y + step - gap)):
                    points = clip(points, a, b, c)
                if abs(area(points)) > 0.38 * (step - gap) ** 2:
                    cells.append((column - row, column, points))
    # The largest cells are kept if there are more than chapters.
    spare = sorted(cells, key=lambda c: abs(area(c[2])))[:len(cells) - len(chapters)]
    cells = sorted((c for c in cells if c not in spare), key=lambda c: c[:2])
    bottom = top + size
    out = [f'<div class="leaf"><svg viewBox="0 0 520 512" role="group" aria-label="The chapters of the course, as the cells of a leaf">'
           f'<path class="stem" d="M10 {bottom + 46}L{left + 30} {bottom - 24}"/>']
    out += [f'<path class="spare" d="{path_of(points)}"/>' for _, _, points in spare]
    for i, (page, (_, _, points)) in enumerate(zip(chapters, cells)):
        x, y = centre(points)
        out.append(f'<a class="{page.guide.flavour}" href="{page.url}" data-page="{page.url}" aria-label="{esc(page.number)} {esc(page.title)}">'
                   f'<title>{esc(page.title)}</title><path style="--i:{i}" d="{path_of(points)}"/>'
                   f'<text x="{x:.1f}" y="{y + 5.5:.1f}" text-anchor="middle">{esc(page.number)}</text></a>')
    out.append("</svg></div>")
    return "".join(out)


FALLBACK_MARK = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256"><path fill="{}" d="{}"/></svg>'


def mark(page, size):
    return f'<img class="mark" src="{relative(page.url, "assets/mark.svg")}" width="{size}" height="{size}" alt="">'


def gauge(guide, page):
    """One segment per chapter: those before this one lit, this one brightest."""
    at = guide.pages.index(page)
    segments = "".join(f'<i class="{"on" if n < at else "now" if n == at else ""}"></i>' for n in range(len(guide.pages)))
    return f'<span class="gauge" aria-hidden="true">{segments}</span>'


def sidebar(site, page):
    r = lambda url: relative(page.url, url)
    out = ['<nav class="side" id="side" aria-label="Chapters">']
    for g in site.guides:
        opened = page.guide is g or (page.guide is None and g is site.guides[0])
        label = f"<small>{esc(g.label)}</small>" if g.label else ""
        out.append(f'<details class="{g.flavour}"{" open" if opened else ""}><summary>{icon(g.icon, 18)}<span>{label}{esc(g.page.title)}</span></summary><ol>')
        here = ' aria-current="page"' if page is g.page else ""
        out.append(f'<li class="about"><a href="{r(g.page.url)}"{here}>{"About this part" if g.part else "Overview"}</a></li>')
        for c in g.pages:
            here = ' aria-current="page"' if c is page else ""
            out.append(f'<li><a href="{r(c.url)}" data-page="{c.url}"{here}><b>{esc(c.number)}</b>{esc(c.title)}</a></li>')
        out.append("</ol></details>")
    out.append("</nav>")
    return "".join(out)


def layout(site, page, main, cls, toc=""):
    r = lambda url: relative(page.url, url)
    flavour = page.guide.flavour if page.guide else "p-none"
    title = f'{site.name}: {site.config["site"]["tagline"]}'.rstrip(".") if page.kind == "home" else f"{page.title} · {site.name}"
    description = esc(page.summary or site.config["site"]["tagline"])
    index = '<meta name="robots" content="noindex">' if page.url == "404.html" else f'<link rel="canonical" href="{site.url}/{page.url}">'
    social = (f'<meta property="og:image" content="{site.url}/{site.images[site.social]}">\n<meta name="twitter:card" content="summary_large_image">\n'
              if site.social else "")
    start = site.guides[0].pages[0].url
    here = lambda on: ' aria-current="true"' if on else ""
    return f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{esc(title)}</title>
<meta name="description" content="{description}">
<meta name="color-scheme" content="light dark">
{index}
<meta property="og:title" content="{esc(title)}">
<meta property="og:description" content="{description}">
<meta property="og:url" content="{site.url}/{page.url}">
<meta property="og:type" content="website">
{social}<link rel="icon" href="{r("assets/mark.svg")}" type="image/svg+xml">
<link rel="preload" href="{r("assets/fonts/Geist.woff2")}" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="{r("assets/brand.css")}">
<link rel="stylesheet" href="{r("assets/style.css")}">
<script defer src="{r("assets/site.js")}"></script>
</head>
<body class="{cls} {flavour}" data-root="{r("")}" data-page="{page.url}">
<a class="skip" href="#main">Skip to the page</a>
<header class="top">
  <button class="menu" type="button" aria-controls="side" aria-expanded="false" aria-label="Chapters"><i></i><i></i><i></i></button>
  <a class="brand" href="{r("")}">{mark(page, 28)}<b>{esc(site.name)}</b></a>
  <div class="search" role="search">
    <input id="q" type="search" placeholder="Search the course" aria-label="Search the course" autocomplete="off" spellcheck="false">
    <kbd>/</kbd>
    <div id="hits" class="hits" hidden></div>
  </div>
  <nav class="links" aria-label="Site">
    <a href="{r(start)}"{here(page.url == start)}>Start here</a>
    <a href="{r("")}#parts"{here(bool(page.guide and page.guide.part))}>Chapters</a>
    <a href="{site.repo}">GitHub</a>
  </nav>
</header>
<div class="frame">
{sidebar(site, page)}
<main id="main">
{main}
</main>
{toc}
</div>
<footer class="foot">
  <span>{esc(site.name)} is not affiliated with the Bevy project.</span>
  <span><a href="{site.repo}">{esc(site.repo.split("//")[-1])}</a></span>
</footer>
</body>
</html>
"""


def toc_html(page):
    if len(page.toc) < 2:
        return ""
    def label(text):
        name, colon, title = text.partition(": ")
        return f"<b>{esc(name)}</b> {esc(title)}" if colon and page.origin else esc(text)
    items = "".join(f'<li class="l{level}"><a href="#{hid}">{label(text)}</a></li>' for level, hid, text in page.toc)
    heading = "Exercises" if page.origin else "On this page"
    return f'<aside class="toc" aria-label="{heading}"><p>{heading}</p><ol>{items}</ol></aside>'


def edit_link(site, page):
    if page.origin:
        return (f'<p class="edit">This page is made from the comments in the exercise files. '
                f'<a href="{site.repo}/tree/{site.branch}/{page.origin}">Open the exercises on GitHub</a></p>')
    return f'<p class="edit"><a href="{site.repo}/edit/{site.branch}/{page.src}">Edit this page on GitHub</a></p>'


def render_chapter(site, page):
    g = page.guide
    r = lambda url: relative(page.url, url)
    flat = site.flat
    at = flat.index(page)

    def step(p, cls, label):
        if not p:
            return f'<span class="step {cls} none"></span>'
        other = f"<small>{esc(p.guide.page.title)}</small>" if p.guide is not g else ""
        return f'<a class="step {cls} {p.guide.flavour}" href="{r(p.url)}"><em>{label}</em><strong>{esc(p.title)}</strong>{other}</a>'

    where = f"Chapter {esc(page.number)}" if g.part else f"Page {esc(page.number)} of {len(g.pages)}"
    head = (f'<p class="crumb"><a href="{r(g.page.url)}">{icon(g.icon, 16)}{esc(g.page.title)}</a>'
            f"<span>{where}</span>{gauge(g, page)}</p>")
    steps = (step(flat[at - 1] if at else None, "prev", "Back")
             + step(flat[at + 1] if at + 1 < len(flat) else None, "next", "Next"))
    main = (f'<article class="doc">{head}<h1>{esc(page.title)}</h1>{page.html}'
            f'<nav class="steps" aria-label="Previous and next page">{steps}</nav>{edit_link(site, page)}</article>')
    return layout(site, page, main, "chapter" + (" lesson" if page.origin else ""), toc_html(page))


def render_guide(site, page):
    g = page.guide
    r = lambda url: relative(page.url, url)
    items = "".join(
        f'<li><a href="{r(c.url)}" data-page="{c.url}"><b>{esc(c.number)}</b><span><strong>{esc(c.title)}</strong>'
        f"<small>{inline_code(c.summary_md)}</small></span></a></li>" for c in g.pages)
    crumb = f'<p class="crumb"><a href="{r("")}">The course</a><span>{esc(g.label or "Read this first")}</span></p>'
    main = (f'<article class="doc">{crumb}<h1 class="guide-title">{icon(g.icon, 42)}{esc(page.title)}</h1>{page.html}'
            f'<a class="button" href="{r(g.pages[0].url)}">{"Open the first chapter" if g.part else "Start here"}</a>'
            f'<ol class="chapters">{items}</ol>{edit_link(site, page)}</article>')
    return layout(site, page, main, "guide")


def render_home(site, page):
    cards = []
    for g in site.guides:
        if not g.part:
            continue
        chapters = "".join(f'<li><a href="{c.url}" data-page="{c.url}"><b>{esc(c.number)}</b>{esc(c.title)}</a></li>' for c in g.pages)
        cards.append(
            f'<section class="card {g.flavour}"><p class="num">{esc(g.label)}</p>'
            f'<h2>{icon(g.icon, 26)}<a href="{g.page.url}">{esc(g.page.title)}</a></h2><p>{esc(g.page.summary)}</p><ol>{chapters}</ol></section>')
    with open(os.path.join(THEME, "home.html"), encoding="utf-8") as f:
        hero = f.read()
    course = site.guides[0]
    # The index's first paragraph is the hero's text.
    lede, _, intro = page.html.partition("</p>")
    fill = {"mark": mark(page, 60), "leaf": leaf(site), "lede": lede.strip().removeprefix("<p>"), "intro": intro,
            "first": course.pages[0].url,
            "pages": "".join(f'<li><a href="{p.url}" data-page="{p.url}"><strong>{esc(p.title)}</strong><small>{inline_code(p.summary_md)}</small></a></li>'
                             for p in course.pages),
            "course": esc(course.page.title), "cards": "".join(cards)}
    return layout(site, page, re.sub(r"\{\{(\w+)\}\}", lambda m: fill[m.group(1)], hero), "home")


# ---------------------------------------------------------------------------
# Output
# ---------------------------------------------------------------------------

def write(out, url, text):
    path = os.path.join(out, url) if url.endswith(".html") else os.path.join(out, url, "index.html")
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)


class Targets(HTMLParser):
    def __init__(self):
        super().__init__()
        self.links, self.ids = [], set()

    def handle_starttag(self, tag, attrs):
        for name, value in attrs:
            if name in ("href", "src") and value:
                self.links.append(value)
            elif name == "id":
                self.ids.add(value)


def check_output(site, out):
    """Follows every link of the finished pages, those of the theme included, to
    a file and an id. An address on this site must be below its folder."""
    base = urlsplit(site.url).path.rstrip("/") + "/"
    pages = {}
    for folder, _, files in os.walk(out):
        for name in files:
            if name.endswith(".html"):
                path = os.path.join(folder, name)
                pages[path] = Targets()
                with open(path, encoding="utf-8") as f:
                    pages[path].feed(f.read())
    count = 0
    for path, page in pages.items():
        for link in page.links:
            link = link.replace(site.url + "/", base, 1) if link.startswith(site.url + "/") else link
            parts = urlsplit(link)
            if parts.scheme or parts.netloc:
                continue
            count += 1
            where = os.path.relpath(path, out)
            if parts.path.startswith("/") and not parts.path.startswith(base):
                fail(f"{where}: {link} is outside {base}")
                continue
            target = path
            if parts.path:
                target = (os.path.join(out, unquote(parts.path[len(base):])) if parts.path.startswith("/")
                          else os.path.join(os.path.dirname(path), unquote(parts.path)))
                target = os.path.normpath(target)
                if os.path.isdir(target):
                    target = os.path.join(target, "index.html")
            if not os.path.isfile(target):
                fail(f"{where}: {link} leads to no file")
            elif parts.fragment and target in pages and unquote(parts.fragment) not in pages[target].ids:
                fail(f"{where}: {link} leads to no id")
    return count


def finish():
    if errors:
        for e in errors:
            print("error:", e, file=sys.stderr)
        sys.exit(f"{len(errors)} error(s)")


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--out", default=os.path.join(ROOT, "_site"))
    args = ap.parse_args()
    out = os.path.abspath(args.out)
    if os.path.isdir(out) and os.listdir(out) and not os.path.exists(os.path.join(out, "search.json")):
        sys.exit(f"{out} exists and is not a site that this script built")

    with open(os.path.join(ROOT, "tools", "brand.toml"), "rb") as f:
        brand = tomllib.load(f)
    with open(os.path.join(HERE, "site.toml"), "rb") as f:
        config = tomllib.load(f)

    wanted, sources, problems = gen_guide.generate()
    errors.extend(problems)
    for path in sum(gen_guide.stale(wanted, sources), []):
        fail(f"{path} is out of date; run python3 tools/gen_guide.py")
    finish()

    site = Site(brand, config)
    discover(site, sources)
    renderer = Renderer(site)
    for page in site.pages.values():
        renderer.render(page, read(page.src))
    for page in site.pages.values():
        for target, anchor, written in page.links:
            if anchor and anchor not in site.pages[target].ids:
                fail(f"{page.src}: link to {written}, but {target} has no heading with that anchor")

    shutil.rmtree(out, ignore_errors=True)
    assets = os.path.join(out, "assets")
    os.makedirs(assets)
    for name in ("style.css", "site.js", "fonts"):
        src = os.path.join(THEME, name)
        (shutil.copytree if os.path.isdir(src) else shutil.copy)(src, os.path.join(assets, name))
    with open(os.path.join(assets, "brand.css"), "w", encoding="utf-8") as f:
        f.write(brand_css(brand))
    # The brand images are drawn by another script. Without them the site has a
    # plain leaf, and no picture for link previews.
    drawn = f"docs/images/{site.name}-mark.svg"
    with open(os.path.join(assets, "mark.svg"), "w", encoding="utf-8") as f:
        f.write(read(drawn) if exists(drawn) else FALLBACK_MARK.format(brand["light"]["accent"], path_of(outline(44, 12, 200))))
    social = f"docs/images/{site.name}-social.png"
    if exists(social):
        site.social = social
        site.images[social] = "assets/img/" + os.path.basename(social)
    for src, dest in site.images.items():
        os.makedirs(os.path.dirname(os.path.join(out, dest)), exist_ok=True)
        shutil.copy(os.path.join(ROOT, src), os.path.join(out, dest))

    render = {"home": render_home, "guide": render_guide, "chapter": render_chapter}
    index = []
    for page in site.pages.values():
        write(out, page.url, render[page.kind](site, page))
        if page.kind == "home":
            continue
        above = page.guide.page.title if page.kind == "chapter" else site.name
        for hid, title, words in page.sections:
            index.append({"u": page.url + (f"#{hid}" if hid else ""), "t": title or page.title,
                          "g": page.title if title else above, "x": re.sub(r"\s+", " ", " ".join(words)).strip()})
    with open(os.path.join(out, "search.json"), "w", encoding="utf-8") as f:
        json.dump(index, f, ensure_ascii=False, separators=(",", ":"))

    # GitHub Pages serves one 404 page at any depth, so its links start at the host.
    base = urlsplit(site.url).path.rstrip("/") + "/"
    missing = Page("", "404.html", "page")
    missing.title, missing.summary = "Nothing here", "This page does not exist."
    body = ('<article class="doc lost"><p class="crumb"><span>404</span></p><h1>Nothing here</h1><p>That page does not exist, '
            'or it moved. Every chapter is listed on the <a href="./">front page</a>.</p></article>')
    text = re.sub(r'(href|src|data-root)="(?:\./)?(?!https?:|#|/)', rf'\1="{base}', layout(site, missing, body, "chapter"))
    write(out, "404.html", text)
    with open(os.path.join(out, "sitemap.xml"), "w", encoding="utf-8") as f:
        urls = "".join(f"<url><loc>{site.url}/{p.url}</loc></url>" for p in site.pages.values())
        f.write(f'<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">{urls}</urlset>\n')
    links = check_output(site, out)
    finish()
    print(f"{out}: {len(site.pages)} pages, {len(site.images)} images, {links} internal links checked")


if __name__ == "__main__":
    main()
