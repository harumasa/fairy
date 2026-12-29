# The other three "Keys" on Fairy's screen. Youkai's eye is cut from the
# game's own picture. The game shows Jinni only as a person, so hers is drawn
# here like the other two from what she wears: a silver star with a violet gem
# and a keyhole, in black and white. Ghost's is drawn from the "Old Capital"
# teaser: a red eye with a slanted pupil, in her indigo and silver hair, with
# her red halo and the pixels of her hair clip.
# Run: python3 -I keys.py <NPC_Youkai.png, 520x520>
import colorsys
import math
import os
import sys

from PIL import Image, ImageChops, ImageDraw, ImageFilter

HERE = os.path.dirname(os.path.abspath(__file__))


def save(image, name):
    image.save(os.path.join(HERE, name), optimize=True)


def mask(discs, size, ss=4):
    m = Image.new("L", (size * ss, size * ss), 0)
    for x, y, r in discs:
        box = [(x - r) * ss, (y - r) * ss, (x + r) * ss, (y + r) * ss]
        ImageDraw.Draw(m).ellipse(box, fill=255)
    return m.resize((size, size), Image.LANCZOS)


def around(image, center, half, size):
    x, y = center
    box = (round(x - half), round(y - half), round(x + half), round(y + half))
    return image.crop(box).resize((size, size), Image.LANCZOS)


def youkai(path):
    art = Image.open(path).convert("RGB")
    size, center = art.width, (259.5, 247.0)
    iris = [(*center, 82), (306, 301, 29)]
    # The eyeball without its iris: each line takes the color at its left end.
    empty, px = art.copy(), art.load()
    fill = empty.load()
    for y in range(size):
        dy = y - center[1]
        if abs(dy) < 112:
            color = px[int(center[0] - (128**2 - dy * dy) ** 0.5 + 8), y]
            for x in range(int(center[0] - 100), int(center[0] + 100)):
                fill[x, y] = color
    eye = Image.composite(empty, art, mask([(x, y, r + 3) for x, y, r in iris], size))
    eye = eye.convert("RGBA")
    eye.putalpha(mask([(*center, 214)], size))
    save(around(eye, center, 216, 256), "youkai-eye.png")
    pupil = art.convert("RGBA")
    pupil.putalpha(mask(iris, size))
    # As large against the eye as Fairy's: eridu.rs places both alike.
    save(around(pupil, center, 216 * 132 / 256, 132), "youkai-iris.png")


SIZE, SS = 520, 4


def shape(points=None, disc=None):
    """A polygon or a (radius) disc round the middle, as a mask."""
    m = Image.new("L", (SIZE * SS, SIZE * SS), 0)
    at = lambda x, y: ((SIZE / 2 + x) * SS, (SIZE / 2 + y) * SS)
    if points:
        ImageDraw.Draw(m).polygon([at(*p) for p in points], fill=255)
    else:
        ImageDraw.Draw(m).ellipse([at(-disc, -disc), at(disc, disc)], fill=255)
    return m.resize((SIZE, SIZE), Image.LANCZOS)


def star(tip, waist, turn=0.0):
    """Four points with hollow sides, `waist` from the middle between them."""
    points = []
    for n in range(4):
        a, b = (math.radians(turn + 90 * k) for k in (n, n + 1))
        p, q = [(tip * math.cos(t), tip * math.sin(t)) for t in (a, b)]
        mid = (a + b) / 2
        # The control point that brings the curve's middle to the waist.
        c = [2 * waist * f(mid) - (u + v) / 2 for f, u, v in zip((math.cos, math.sin), p, q)]
        for k in range(40):
            t = k / 40
            points.append(tuple((1 - t) ** 2 * u + 2 * t * (1 - t) * w + t * t * v for u, w, v in zip(p, c, q)))
    return points


def almond(height, width):
    """A gem cut to an eye, standing up."""
    r = (height**2 + width**2) / (2 * width)
    side = [((r * r - y * y) ** 0.5 - (r - width), y) for y in (height * (k / 30 - 1) for k in range(61))]
    return side + [(-x, y) for x, y in reversed(side)]


def shade(*stops):
    """Colors from top to bottom of the eye."""
    line = Image.new("RGB", (1, len(stops)))
    line.putdata([tuple(bytes.fromhex(s)) for s in stops])
    return line.resize((SIZE, SIZE), Image.BICUBIC)


def lay(image, color, m, strength=1.0):
    image.paste(color, (0, 0), m.point(lambda v: round(v * strength)))


def jinni():
    solid = lambda c: Image.new("RGB", (SIZE, SIZE), c)
    ball = shape(disc=128)
    eye = solid("#eceef4")
    lay(eye, shade("2c2d33", "1a1b1f", "0c0c0e"), shape(disc=210))
    # Her star over a darker one between its points, both under the eyeball.
    lay(eye, shade("6c7080", "4a4d59", "33353e"), shape(star(196, 120, 45)))
    lay(eye, solid("#0c0c0e"), shape(star(214, 128)))
    lay(eye, shade("ffffff", "c9cdd9", "8b90a0", "e3e6ef"), shape(star(206, 122)))
    lay(eye, solid("#000000"), shape(disc=140).filter(ImageFilter.GaussianBlur(5)), 0.75)
    lay(eye, shade("ffffff", "f3f3f8", "d9dbe4"), ball)
    for y in range(0, SIZE, 4):
        eye.paste(eye.crop((0, y, SIZE, y + 1)).point(lambda v: round(v * 0.93)), (0, y))
    eye = eye.convert("RGBA")
    eye.putalpha(shape(disc=214))
    middle = (SIZE / 2, SIZE / 2)
    save(around(eye, middle, 216, 256), "jinni-eye.png")

    gem = Image.new("RGB", (SIZE, SIZE))
    rim, stone = shape(almond(92, 62)), shape(almond(78, 48))
    lay(gem, shade("8e93a4", "4a4d5a", "9a9fb0"), rim)
    lay(gem, shade("1b0a2c", "3c1764", "7d3fc4", "c48bf5", "f0d8ff"), stone)
    lay(gem, solid("#ffffff"), ImageChops.subtract(stone, shape(almond(74, 44))), 0.5)
    hole = ImageChops.lighter(
        shape([(-5, 0), (5, 0), (12, 40), (-12, 40)]), shape(disc=17)
    )
    lay(gem, solid("#0c0610"), ImageChops.offset(hole, 0, -8))
    # The glint every Key has in its eye.
    glint = ImageChops.offset(shape(disc=22), 36, 42)
    lay(gem, solid("#fbfaff"), glint)
    gem = gem.convert("RGBA")
    gem.putalpha(ImageChops.lighter(rim, glint))
    save(around(gem, middle, 216 * 132 / 256, 132), "jinni-iris.png")


def ghost():
    solid = lambda c: Image.new("RGB", (SIZE, SIZE), c)
    turned = lambda m, by: m.rotate(by, Image.BICUBIC)
    eye = solid("#d9d2f7")
    lay(eye, shade("5a4f82", "3d3560", "241d3d"), shape(disc=208))
    # The halo runs round behind the eyeball, thicker at its two ends.
    ring = ImageChops.subtract(shape(almond(204, 172)), shape(almond(176, 158)))
    lay(eye, shade("ff4a5c", "e0142f", "a80a22"), turned(ring, -52))
    for x, y, half in [(-128, -128, 15), (-153, -101, 11), (-101, -154, 9), (128, 130, 13), (154, 106, 8)]:
        square = [(x - half, y - half), (x + half, y - half), (x + half, y + half), (x - half, y + half)]
        lay(eye, solid("#ff5a78"), shape(square))
    lay(eye, solid("#12091c"), shape(disc=141).filter(ImageFilter.GaussianBlur(5)), 0.8)
    lay(eye, shade("cfc4ee", "f4efff", "fbf8ff"), shape(disc=128))
    for y in range(0, SIZE, 4):
        eye.paste(eye.crop((0, y, SIZE, y + 1)).point(lambda v: round(v * 0.93)), (0, y))
    eye = eye.convert("RGBA")
    eye.putalpha(shape(disc=214))
    middle = (SIZE / 2, SIZE / 2)
    save(around(eye, middle, 216, 256), "ghost-eye.png")

    ball = shape(disc=84)
    iris = solid("#3a0713")
    lay(iris, shade("8a0a1c", "c4142c", "ee3d48", "ff9a94"), shape(disc=77))
    lay(iris, shade("c4142c", "e8323f", "ff7a78"), shape(disc=57))
    # Her hair's lavender falls across one side.
    sheen = ImageChops.subtract(shape(disc=77), ImageChops.offset(shape(disc=92), 42, 20))
    lay(iris, solid("#c9a6ea"), sheen, 0.75)
    slit = lambda height, width: turned(shape(almond(height, width)), 28)
    lay(iris, solid("#7d0618"), slit(60, 27))
    lay(iris, solid("#ff5a6a"), slit(51, 20))
    lay(iris, shade("ffd9e2", "ffffff", "ffd9e2"), slit(39, 11))
    glint = ImageChops.offset(shape(disc=20), 40, -40)
    lay(iris, solid("#ffffff"), glint)
    iris = iris.convert("RGBA")
    iris.putalpha(ball)
    save(around(iris, middle, 216 * 132 / 256, 132), "ghost-iris.png")


def dyed(name, out, dye):
    image = Image.open(os.path.join(HERE, name)).convert("RGBA")
    image.putdata([(*dye(r, g, b), a) for r, g, b, a in image.get_flattened_data()])
    save(image if name != "screen.png" else image.convert("RGB"), out)


def to_hue(degrees, strength=1.0, light=1.0):
    def dye(r, g, b):
        _, l, s = colorsys.rgb_to_hls(r / 255, g / 255, b / 255)
        rgb = colorsys.hls_to_rgb(degrees / 360, min(1, l * light), min(1, s * strength))
        return tuple(round(c * 255) for c in rgb)

    return dye


def ink(low, high, light=1.0):
    """Black up to `low`, white from `high`, a little cool."""

    def dye(r, g, b):
        v = 0.3 * r + 0.59 * g + 0.11 * b
        v = max(0.0, min(1.0, (v - low) / (high - low))) * light
        return tuple(round(16 + v * c) for c in (228, 230, 237))

    return dye


youkai(sys.argv[1])
dyed("screen.png", "youkai-screen.png", to_hue(328, 0.62, 0.8))
jinni()
dyed("screen.png", "jinni-screen.png", ink(20, 330))
ghost()
dyed("screen.png", "ghost-screen.png", to_hue(350, 0.8, 0.8))
