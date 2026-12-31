# /// script
# dependencies = ["pillow"]
# ///
"""Draws the moving picture Discord shows for each theme, into docs/fairy/discord/.

Discord plays them only from a web address, so they live on her website, in
public/discord/: src/fairy/discord.rs asks for them there by theme. (1.0.1 asks
for still ones, kept under Art Assets in Discord's Developer Portal.)
"""

import math
import re
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[2]
ART = ROOT / "assets/fairy"
OUT = ROOT / "docs/fairy/discord"
SIDE = 256
DRAWN = SIDE * 2  # drawn at twice the size, so she moves by half pixels
STEP = 40  # milliseconds a frame

# Where she looks next, as parts of her reach, and how long she stays, in
# milliseconds. `None` is a blink. It ends where it starts.
LOOKS = [
    ((-0.9, -0.2), 900), ((-0.6, 0.5), 500), (None, 700), ((0.85, 0.35), 1100),
    ((0.95, -0.3), 400), ((0.1, -0.9), 800), (None, 300), ((-0.7, -0.6), 600),
    ((0.5, 0.75), 1000), ((0.0, 0.0), 1300), (None, 1500),
]


def color(text):
    return tuple(int(text[at : at + 2], 16) for at in (0, 2, 4))


def shade(of, by):
    return tuple(min(255, round(part * by)) for part in of)


def moves():
    """Each frame's look, squint and time."""
    at, frames = (0.0, 0.0), []
    for look, stay in LOOKS:
        if look is None:
            frames += [(at, 1 - 0.3 * math.sin(math.pi * n / 6), STEP) for n in range(1, 6)]
        else:
            for n in range(1, 8):  # quick to leave, soft to arrive
                part = 1 - (1 - n / 7) ** 3
                frames.append((tuple(a + (b - a) * part for a, b in zip(at, look)), 1, STEP))
            at = look
        frames.append((at, 1, stay))
    return frames


def picture(theme, fill, pop):
    name = re.sub(r"(?<!^)(?=[A-Z])", "_", theme).lower()
    size = (DRAWN, DRAWN)
    page = Image.composite(
        Image.new("RGB", size, shade(fill, 0.42)),
        Image.new("RGB", size, shade(fill, 1.0)),
        Image.radial_gradient("L").resize(size, Image.LANCZOS),
    )
    # The hazard tape of her panels, in two corners.
    tape, corners = Image.new("L", size), Image.new("L", size)
    draw = ImageDraw.Draw(tape)
    for at in range(-DRAWN, DRAWN * 2, 48):
        draw.polygon([(at, 0), (at + 24, 0), (at + 24 - DRAWN, DRAWN), (at - DRAWN, DRAWN)], 255)
    draw = ImageDraw.Draw(corners)
    draw.rectangle([DRAWN * 0.6, 22, DRAWN, 44], 255)
    draw.rectangle([0, DRAWN - 44, DRAWN * 0.4, DRAWN - 22], 255)
    page.paste(pop, mask=ImageChops.multiply(tape, corners))

    key = f"{name}-" if name in ("jinni", "youkai", "ghost") else ""
    eye, iris = (Image.open(ART / f"{key}{part}.png").convert("RGBA") for part in ("eye", "iris"))
    # Sizes and reach as in `eye` in eridu.rs.
    wide = round(DRAWN * 0.8)
    edge = (DRAWN - wide) // 2
    halo = Image.new("L", size)
    ImageDraw.Draw(halo).ellipse([edge - 6, edge - 6, DRAWN - edge + 6, DRAWN - edge + 6], 200)
    page.paste(pop, mask=halo.filter(ImageFilter.GaussianBlur(12)))
    eye = eye.resize((wide, wide), Image.LANCZOS)
    page.paste(eye, (edge, edge), eye)

    frames, times = [], []
    for look, squint, time in moves():
        frame = page.copy()
        across = round(wide * 0.514 * squint)
        layer = iris.resize((across, across), Image.LANCZOS)
        corner = [round((DRAWN - across) / 2 + part * wide * 0.074) for part in look]
        frame.paste(layer, corner, layer)
        frames.append(frame.resize((SIDE, SIDE), Image.LANCZOS))
        times.append(time)
    # One palette for all, without dithering: nothing flickers but what moves.
    palette = frames[0].quantize(255, dither=Image.Dither.NONE)
    frames = [frame.quantize(palette=palette, dither=Image.Dither.NONE) for frame in frames]
    file = OUT / f"{name}.gif"
    frames[0].save(file, save_all=True, append_images=frames[1:], duration=times, loop=0)
    return file.name, len(frames), sum(times) / 1000, file.stat().st_size // 1024


if __name__ == "__main__":
    rust = (ROOT / "src/fairy/theme.rs").read_text()
    blue = re.search(r"const BLUE: u32 = 0x(\w{6})", rust)[1]
    dyes = re.findall(r"Self::(\w+) => \([^()]*?(BLUE|0x\w{6}), 0x(\w{6})\)", rust)
    assert len(dyes) == 8, dyes
    themes, fills, pops = zip(*dyes)
    fills = [color(blue if fill == "BLUE" else fill[2:]) for fill in fills]
    with ProcessPoolExecutor() as pool:
        for made in pool.map(picture, themes, fills, map(color, pops)):
            print(*made)
