"""What the README and its pictures say about the course, read from the repository.

Chapters, titles and exercises come from exercises/*/chapter.toml. The parts and
the chapters in each come from the headings and tables of CURRICULUM.md. Colours,
fonts and names come from tools/brand.toml.
"""
import os
import re
import tomllib
from dataclasses import dataclass, field


@dataclass
class Chapter:
    dir: str
    title: str
    exercises: list

    @property
    def number(self):
        return self.dir[:2]


@dataclass
class Part:
    key: str      # its name under [parts] in brand.toml
    heading: str  # "Part I: Foundations"
    chapters: list = field(default_factory=list)

    @property
    def numeral(self):
        return self.heading.split(":")[0]

    @property
    def name(self):
        return self.heading.split(": ", 1)[1]

    @property
    def count(self):
        return sum(len(c.exercises) for c in self.chapters)


@dataclass
class Course:
    brand: dict
    parts: list
    bevy: str  # "0.20"

    @property
    def chapters(self):
        return [c for p in self.parts for c in p.chapters]

    @property
    def count(self):
        return sum(p.count for p in self.parts)


def read_toml(*path):
    with open(os.path.join(*path), "rb") as f:
        return tomllib.load(f)


def sentence_case(heading):
    """`Part II: Control Flow and Communication` as `Part II: Control flow and communication`."""
    numeral, name = heading.split(": ", 1)
    words = name.split(" ")
    return numeral + ": " + " ".join([words[0]] + [w if w.isupper() else w.lower() for w in words[1:]])


def load(root):
    brand = read_toml(root, "tools", "brand.toml")
    chapters = {}
    for name in sorted(os.listdir(os.path.join(root, "exercises"))):
        if os.path.exists(os.path.join(root, "exercises", name, "chapter.toml")):
            meta = read_toml(root, "exercises", name, "chapter.toml")
            chapters[name] = Chapter(name, meta["title"], [e["name"] for e in meta["exercise"]])
    with open(os.path.join(root, "CURRICULUM.md"), encoding="utf-8") as f:
        curriculum = f.read()
    parts, listed = [], []
    keys = list(brand["parts"])
    for section in re.split(r"^## ", curriculum, flags=re.M):
        heading = section.split("\n", 1)[0].strip()
        if not heading.startswith("Part "):
            continue
        dirs = re.findall(r"^\| `(\d\d_\w+)` \|", section, flags=re.M)
        parts.append(Part(keys[len(parts)], sentence_case(heading), [chapters[d] for d in dirs]))
        listed += dirs
    if listed != sorted(chapters):
        raise SystemExit("CURRICULUM.md and exercises/ disagree about: " + ", ".join(sorted(set(listed) ^ set(chapters))))
    version = read_toml(root, "Cargo.toml")["workspace"]["dependencies"]["bevy"]["version"]
    return Course(brand, parts, ".".join(version.split(".")[:2]))
