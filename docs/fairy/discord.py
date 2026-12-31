# /// script
# dependencies = ["pillow"]
# ///
"""Draws the picture Discord shows for each theme, into docs/fairy/discord/.

Upload them at discord.com/developers, Fairy, Rich Presence, Art Assets, keeping
the file names: src/fairy/discord.rs asks for them by name.
"""

import re
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[2]
ART = ROOT / "assets/fairy"
OUT = ROOT / "docs/fairy/discord"
SIDE = 1024

rust = (ROOT / "src/fairy/theme.rs").read_text()
blue = re.search(r"const BLUE: u32 = 0x(\w{6})", rust)[1]
dyes = re.findall(r"Self::(\w+) => \([^()]*?(BLUE|0x\w{6}), 0x(\w{6})\)", rust)
assert len(dyes) == 8, dyes


def color(text):
    return tuple(int(text[at : at + 2], 16) for at in (0, 2, 4))


def shade(of, by):
    return tuple(round(part * by) for part in of)


def picture(name, fill, pop):
    glow = Image.radial_gradient("L").resize((SIDE, SIDE), Image.LANCZOS)
    page = Image.composite(
        Image.new("RGB", (SIDE, SIDE), shade(fill, 0.09)),
        Image.new("RGB", (SIDE, SIDE), shade(fill, 0.62)),
        glow.point(lambda part: min(255, round(part * 1.25))),
    )
    # The hazard tape of her panels, in two corners.
    tape = Image.new("L", (SIDE, SIDE))
    draw = ImageDraw.Draw(tape)
    for at in range(-SIDE, SIDE * 2, 72):
        draw.polygon([(at, 0), (at + 36, 0), (at + 36 - SIDE, SIDE), (at - SIDE, SIDE)], 255)
    corners = Image.new("L", (SIDE, SIDE))
    draw = ImageDraw.Draw(corners)
    draw.rectangle([SIDE * 0.62, 56, SIDE, 92], 255)
    draw.rectangle([0, SIDE - 92, SIDE * 0.38, SIDE - 56], 255)
    page.paste(pop, mask=ImageChops.multiply(tape, corners))

    key = name if name in ("jinni", "youkai", "ghost") else ""
    part = lambda what: Image.open(ART / f"{key}{'-' * bool(key)}{what}.png").convert("RGBA")
    eye = round(SIDE * 0.76)
    iris = round(eye * 0.514)  # as in `eye` in eridu.rs
    halo = Image.new("L", (SIDE, SIDE))
    edge = (SIDE - eye) // 2
    ImageDraw.Draw(halo).ellipse([edge - 14, edge - 14, SIDE - edge + 14, SIDE - edge + 14], 190)
    page.paste(pop, mask=halo.filter(ImageFilter.GaussianBlur(26)))
    for what, size in (("eye", eye), ("iris", iris)):
        layer = part(what).resize((size, size), Image.LANCZOS)
        page.paste(layer, ((SIDE - size) // 2,) * 2, layer)
    page.save(OUT / f"{name}.png", optimize=True)


for theme, fill, pop in dyes:
    name = re.sub(r"(?<!^)(?=[A-Z])", "_", theme).lower()
    picture(name, color(blue if fill == "BLUE" else fill[2:]), color(pop))
