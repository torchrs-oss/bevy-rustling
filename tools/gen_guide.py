#!/usr/bin/env python3
"""Writes the chapter pages of docs/guide from the exercises themselves.

    python3 tools/gen_guide.py            # write what is out of date
    python3 tools/gen_guide.py --check    # write nothing, fail if anything is

Every chapter under exercises/ gets one page in the guide of its part. The
title, the introduction, the order of the exercises and the hints come from
chapter.toml. The lesson of an exercise is the `//!` comment at the top of its
file. The one-sentence summaries and the parts are in tools/site/site.toml. The
chapter lists between the `<!-- chapters -->` markers of the README files are
written too. Only that comment is read from an exercise, and nothing at all from
solutions/.

A chapter with a figure at docs/images/guide/<chapter directory>.svg shows it
below its introduction. The figure's <desc>, or else its <title>, becomes the
description, so run this again after adding or changing one.
"""
import argparse
import html
import os
import re
import sys
import tomllib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
START = "docs/guide/0-course/01-start-here.md"


def full(path):
    return os.path.join(ROOT, path)


def read(path):
    with open(full(path), encoding="utf-8") as f:
        return f.read()


def load_toml(path):
    with open(full(path), "rb") as f:
        return tomllib.load(f)


def link(from_file, to_file):
    return os.path.relpath(full(to_file), os.path.dirname(full(from_file))).replace(os.sep, "/")


# ---------------------------------------------------------------------------
# Comments to markdown
# ---------------------------------------------------------------------------

LIST_ITEM = re.compile(r"\s*([*-]|\d+[.)]) ")


def header(path):
    """The `//!` comment at the top of an exercise, as lines."""
    lines = []
    for line in read(path).split("\n"):
        if not line.startswith("//!"):
            break
        lines.append(line[4:].rstrip())
    return lines


def looks_like_rust(lines):
    return any(re.search(r";|#\[|\{", line) for line in lines)


def blocks(lines):
    """Splits a comment into ("text", lines) and ("code", language, lines). A
    fence marked `ignore` is Rust that rustdoc should not compile. An indented
    block has no language, so its punctuation decides."""
    out, i = [], 0

    def text(line):
        if not out or out[-1][0] != "text":
            out.append(("text", []))
        out[-1][1].append(line)

    in_list = False
    while i < len(lines):
        line = lines[i]
        fence = re.match(r"```(\w*)", line)
        after_blank = i == 0 or not lines[i - 1]
        if fence:
            end = next(k for k in range(i + 1, len(lines)) if lines[k].startswith("```"))
            language = fence.group(1)
            out.append(("code", "rust" if language in ("", "ignore", "rust") else language, lines[i + 1:end]))
            i = end + 1
            continue
        if line.startswith("    ") and after_blank and not in_list:
            end = i
            while end < len(lines) and (lines[end].startswith("    ") or not lines[end]):
                end += 1
            body = [l[4:] for l in lines[i:end]]
            while not body[-1]:
                body.pop()
            out.append(("code", "rust" if looks_like_rust(body) else "text", body))
            text("")
            i = end
            continue
        if line:
            in_list = bool(LIST_ITEM.match(line)) or (in_list and line.startswith(" "))
        text(line)
        i += 1
    return out


def prose(lines):
    """Text from a comment or from chapter.toml, as markdown that GitHub and the
    site read alike: type names in angle brackets are not HTML, an address is
    a link, and columns lined up with spaces are not."""
    fixed = []
    for line in lines:
        indent = re.match(r"\s*", line).group(0)
        line = indent + re.sub(r"(?<=\S) {2,}", " ", line.strip()) if "|" not in line else line
        line = re.sub(r"^(\s*[*-] .*?) -- ", r"\1: ", line)      # * `World` -- the big box
        line = re.sub(r"^(\d+): ", r"\1. ", line)                # 1: `Has<Oiled>` or ...
        fixed.append(line)
    text = "\n".join(fixed).strip("\n")
    parts = re.split(r"(`[^`]+`)", text)                          # odd ones are code
    for i in range(0, len(parts), 2):
        part = parts[i].replace(" -- ", " \N{EN DASH} ")
        part = re.sub(r"<(?=[A-Za-z/!])", r"\\<", part)
        parts[i] = re.sub(r"(?<!\()https?://[^\s)]*[^\s).,]", r"<\g<0>>", part)
    return "".join(parts)


def markdown(lines):
    out = []
    for kind, *rest in blocks(lines):
        if kind == "code":
            language, body = rest
            out.append(f"```{language}\n" + "\n".join(body) + "\n```")
        elif any(rest[0]):
            out.append(prose(rest[0]))
    return re.sub(r"\n{3,}", "\n\n", "\n\n".join(out)).strip()


def reading_label(url):
    """What an official page is about, from its address."""
    example = re.search(r"/bevy/(?:blob|tree)/[^/]+/(examples/.*)", url)
    if example:
        return f"`{example.group(1)}`"
    path, _, anchor = url.partition("#")
    item = re.search(r"/(?:struct|trait|enum|fn|macro|derive|type|attr|constant)\.(\w+)\.html$", path)
    name = item.group(1) if item else ""
    if not name and "docs.rs" in url:
        name = path.removesuffix("index.html").rstrip("/").rsplit("/", 1)[-1]
    if name:
        member = re.match(r"(?:ty)?method\.(\w+)", anchor)
        return f"`{name}{'::' + member.group(1) if member else ''}` in the Bevy API"
    error = re.search(r"/errors/(b\d+)", url)
    if error:
        return f"Bevy's page on error {error.group(1).upper()}"
    return url.split("//")[-1]


def split_lesson(lines):
    """(title, lesson, task, reading) of a header comment."""
    first = re.match(r'\w+ -- "(.*)"$', lines[0])
    if not first:
        return None
    body = lines[1:]
    reading = []
    at = next((i for i, l in enumerate(body) if l.startswith("Further reading:")), None)
    if at is not None:
        reading = re.findall(r"https?://[^\s)]*[^\s).,]", "\n".join(body[at:]))
        body = body[:at]
    at = next((i for i, l in enumerate(body) if l.startswith("Your mission:")), None)
    task = ["Make the tests in the file pass, following the rules above."]
    if at is not None:
        task = body[at:]
        words = task[0].removeprefix("Your mission:").strip()
        task[0] = words[:1].upper() + words[1:]
        body = body[:at]
    return first.group(1), body, task, reading


# ---------------------------------------------------------------------------
# Pages
# ---------------------------------------------------------------------------

class Chapter:
    def __init__(self, directory, guide, summary):
        self.dir, self.guide, self.summary = directory, guide, summary
        number, _, stem = directory.partition("_")
        self.number = number
        self.source = f"exercises/{directory}"
        self.meta = load_toml(f"{self.source}/chapter.toml")
        self.title = self.meta["title"]
        self.page = f"{guide['dir']}/{number}-{stem.replace('_', '-')}.md"


def figure(chapter):
    path = f"docs/images/guide/{chapter.dir}.svg"
    if not os.path.exists(full(path)):
        return ""
    text = read(path)

    def element(name):
        m = re.search(rf"<{name}[^>]*>(.*?)</{name}>", text, re.S)
        return re.sub(r"\s+", " ", html.unescape(m.group(1))).strip() if m else ""

    alt = (element("desc") or element("title") or f"A figure for {chapter.title}").replace("[", "(").replace("]", ")")
    return f"![{alt}]({link(chapter.page, path)})\n\n"


def exercise_section(chapter, exercise, errors):
    name = exercise["name"]
    path = f"{chapter.source}/{name}.rs"
    lines = header(path)
    parts = split_lesson(lines) if lines else None
    if not parts:
        errors.append(f'{path}: the first line is not `//! {name} -- "Title"`')
        return ""
    title, lesson, task, reading = parts
    quoted = "\n".join(("> " + l).rstrip() for l in ("**Your task.** " + markdown(task)).split("\n"))
    out = [f"## {name}: {title}", markdown(lesson), quoted,
           f"Open [`{path}`]({link(chapter.page, path)}), and check it with:",
           f"```console\n$ bevy-rustling run {name}\n```",
           "<details>\n<summary>Hint</summary>\n\n" + markdown(exercise["hint"].strip("\n").split("\n")) + "\n\n</details>"]
    if reading:
        out.append("Further reading: " + ", ".join(f"[{reading_label(u)}]({u})" for u in reading) + ".")
    return "\n\n".join(out)


def chapter_page(chapter, following, errors):
    sections = [exercise_section(chapter, e, errors) for e in chapter.meta["exercise"]]
    title, target = following
    return (f"<!-- Written by tools/gen_guide.py from {chapter.source}. Change the exercises, not this file. -->\n\n"
            f"# {chapter.title}\n\n{chapter.summary}\n\n"
            f"{markdown(chapter.meta['intro'].strip(chr(10)).split(chr(10)))}\n\n"
            f"{figure(chapter)}"
            f"Run the commands below from the course folder. [Start here]({link(chapter.page, START)}) shows how to install `bevy-rustling`.\n\n"
            + "\n\n".join(sections)
            + f"\n\n---\n\nNext: [{title}]({link(chapter.page, target)})\n")


def heading(path):
    m = re.search(r"^# (.*)$", read(path), re.M)
    return m.group(1) if m else path


def opening(path):
    """The first paragraph below the title: a page's summary."""
    body = re.split(r"^# .*$", read(path), maxsplit=1, flags=re.M)[-1].strip()
    return body.split("\n\n")[0].replace("\n", " ")


def set_list(path, body, wanted, errors):
    text = read(path)
    if "<!-- chapters -->" not in text:
        errors.append(f"{path}: no <!-- chapters --> ... <!-- /chapters --> markers for the generated chapter list")
        return
    wanted[path] = re.sub(r"<!-- chapters -->.*?<!-- /chapters -->",
                          lambda _: f"<!-- chapters -->\n{body}\n<!-- /chapters -->", text, flags=re.S)


def generate():
    """({path: text} for everything this script writes, {page: the directory it
    comes from}, errors)."""
    config = load_toml("tools/site/site.toml")
    summaries = config["summaries"]
    errors, wanted, sources = [], {}, {}
    found = sorted(d for d in os.listdir(full("exercises")) if os.path.exists(full(f"exercises/{d}/chapter.toml")))
    for name in summaries:
        if name not in found:
            errors.append(f"tools/site/site.toml: a summary for {name}, which is not a chapter")
    chapters = []
    for name in found:
        number = int(name.split("_")[0])
        guide = next((g for g in config["guide"] if "chapters" in g and g["chapters"][0] <= number <= g["chapters"][1]), None)
        if guide is None or name not in summaries:
            errors.append(f"tools/site/site.toml: {name} has no " + ("part" if guide is None else "summary"))
            continue
        if len(summaries[name]) >= 150:
            errors.append(f"tools/site/site.toml: the summary of {name} is too long")
        chapters.append(Chapter(name, guide, summaries[name]))

    for i, chapter in enumerate(chapters):
        after = chapters[i + 1] if i + 1 < len(chapters) else None
        if after is None:
            page = "docs/guide/0-course/04-beyond-the-terminal.md"
            following = (heading(page), page)
        elif after.guide is not chapter.guide:
            page = f"{after.guide['dir']}/README.md"
            following = (heading(page), page)
        else:
            following = (after.title, after.page)
        wanted[chapter.page] = chapter_page(chapter, following, errors)
        sources[chapter.page] = chapter.source

    index = []
    for guide in config["guide"]:
        readme = f"{guide['dir']}/README.md"
        if "chapters" in guide:
            rows = [(c.number, c.title, c.page, c.summary) for c in chapters if c.guide is guide]
        else:
            pages = sorted(f for f in os.listdir(full(guide["dir"])) if re.match(r"\d+-.*\.md$", f))
            rows = [(f[:2], heading(p), p, opening(p)) for f in pages for p in [f"{guide['dir']}/{f}"]]

        def table(where):
            lines = ["| | Chapter | What you will do |" if "chapters" in guide else "| | Page | What it covers |", "| --- | --- | --- |"]
            return "\n".join(lines + [f"| {n} | [{t}]({link(where, p)}) | {s} |" for n, t, p, s in rows])

        set_list(readme, table(readme), wanted, errors)
        index.append(f"### [{heading(readme)}]({link('docs/guide/README.md', readme)})\n\n{opening(readme)}\n\n"
                     + table("docs/guide/README.md"))
    set_list("docs/guide/README.md", "\n\n".join(index), wanted, errors)
    return wanted, sources, errors


def stale(wanted, sources):
    """(files that differ from what they should be, pages of chapters that are gone)"""
    changed = [p for p, text in wanted.items() if not os.path.exists(full(p)) or read(p) != text]
    gone = [f"{d}/{f}" for d in sorted({os.path.dirname(p) for p in sources}) for f in sorted(os.listdir(full(d)))
            if re.match(r"\d+-.*\.md$", f) and f"{d}/{f}" not in sources]
    return changed, gone


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--check", action="store_true", help="write nothing; fail if a page is out of date")
    args = ap.parse_args()
    wanted, sources, errors = generate()
    for e in errors:
        print("error:", e, file=sys.stderr)
    if errors:
        sys.exit(1)
    changed, gone = stale(wanted, sources)
    if args.check:
        for path in changed + gone:
            print(f"out of date: {path}", file=sys.stderr)
        if changed or gone:
            sys.exit("run python3 tools/gen_guide.py and commit the result")
    else:
        for path in changed:
            with open(full(path), "w", encoding="utf-8", newline="\n") as f:
                f.write(wanted[path])
            print("wrote", path)
        for path in gone:
            os.remove(full(path))
            print("removed", path)
    print(f"{len(sources)} chapters, all up to date")


if __name__ == "__main__":
    main()
