#!/usr/bin/env python3
"""Turns docs/images/bevy-rustling-social.svg into the PNG that GitHub's social
preview setting takes. Needs `resvg` on the PATH (cargo install resvg) and the
Python packages fonttools and brotli, which unpack the site's fonts for it.

    python3 tools/readme/png.py [--fonts tools/site/theme/fonts] [SVG PNG]...
"""
import argparse
import os
import subprocess
import tempfile

from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def static_fonts(source, out):
    """One file for each weight, because resvg does not vary a variable font."""
    for stem, family in (("Geist", "Geist"), ("GeistMono", "Geist Mono")):
        for weight in (400, 700, 800):
            font = instantiateVariableFont(TTFont(os.path.join(source, stem + ".woff2")), {"wght": weight})
            font.flavor = None
            font["OS/2"].usWeightClass = weight
            for record in font["name"].names:
                if record.nameID in (1, 16):
                    record.string = family
            font.save(os.path.join(out, f"{stem}-{weight}.ttf"))


def main():
    args = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    args.add_argument("--fonts", default=os.path.join(ROOT, "tools", "site", "theme", "fonts"))
    args.add_argument("files", nargs="*", help="pairs of an SVG and the PNG to write")
    args = args.parse_args()
    social = os.path.join(ROOT, "docs", "images", "bevy-rustling-social")
    files = args.files or [social + ".svg", social + ".png"]
    with tempfile.TemporaryDirectory() as fonts:
        static_fonts(args.fonts, fonts)
        for svg, png in zip(files[::2], files[1::2]):
            subprocess.run(["resvg", "--skip-system-fonts", "--use-fonts-dir", fonts, svg, png], check=True)
            print(png, os.path.getsize(png), "bytes")


if __name__ == "__main__":
    main()
