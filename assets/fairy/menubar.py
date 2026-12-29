# Fairy's eye with its four spikes, as macOS template images (18 pt at 2x).
# Run: python3 -I assets/fairy/menubar.py assets/fairy
import sys
from PIL import Image, ImageDraw
SIZE, UP = 36, 16
SPIKES = [[(318, 101), (366, 92), (375, 137)], [(413, 317), (422, 362), (376, 372)],
          [(196, 409), (150, 418), (141, 371)], [(103, 191), (95, 147), (141, 138)]]
CENTER = (258, 255)

def draw(name, gap, iris, pupil):
    big = SIZE * UP
    at = lambda x, y: ((x - 58) * big / 400, (y - 55) * big / 400)
    image = Image.new("L", (big, big), 0)
    pen = ImageDraw.Draw(image)
    def disc(radius, fill):
        (x, y), r = at(*CENTER), radius * big / 400
        pen.ellipse((x - r, y - r, x + r, y + r), fill=fill)
    disc(166, 255)
    for spike in SPIKES:
        pen.polygon([at(*CENTER)] + [at(*point) for point in spike], fill=255)
    disc(gap, 0)
    disc(iris, 255)
    disc(pupil, 0)
    alpha = image.resize((SIZE, SIZE), Image.LANCZOS)
    icon = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 255))
    icon.putalpha(alpha)
    icon.save(f"{sys.argv[1]}/menubar-{name}@2x.png")

draw("idle", 128, 84, 38)
draw("recording", 128, 106, 0)

# The same eye for Linux and Windows: the white tray mark (raw RGBA, and an SVG
# the desktop recolors), and the app icon in the sizes each of them wants.
# Run with the app's 1024 px icon as the second argument, from the repository.
if len(sys.argv) > 2:
    from pathlib import Path
    from PIL.PngImagePlugin import PngInfo
    mark = Image.open(f"{sys.argv[1]}/menubar-idle@2x.png").getchannel("A").resize((32, 32), Image.LANCZOS)
    tray = Image.new("RGBA", (32, 32), (255, 255, 255, 0))
    tray.putalpha(mark)
    Path("resources/windows/fairy-tray-32.rgba").write_bytes(tray.tobytes())

    at = lambda x, y: (round((x - 58) * 32 / 400, 2), round((y - 55) * 32 / 400, 2))
    ring = lambda r: "M{0} {1}a{2} {2} 0 1 0 {3} 0a{2} {2} 0 1 0 -{3} 0Z".format(
        round(at(*CENTER)[0] - r * .08, 2), at(*CENTER)[1], round(r * .08, 2), round(r * .16, 2))
    part = '  <path class="ColorScheme-Text" fill="currentColor" fill-rule="evenodd" d="{}"/>\n'.format
    spikes = "".join("M" + "L".join("{} {}".format(*at(*point)) for point in spike) + "Z" for spike in SPIKES)
    Path("resources/linux/fairy-tray-symbolic.svg").write_text(
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32" width="32" height="32">\n'
        "  <!-- Drawn by assets/fairy/menubar.py. X-Fairy-Managed=true -->\n"
        '  <style id="current-color-scheme" type="text/css">.ColorScheme-Text { color:#ffffff; }</style>\n'
        + part(spikes) + part(ring(166) + ring(128)) + part(ring(84) + ring(38)) + "</svg>\n")

    app = Image.open(sys.argv[2]).convert("RGBA")
    app.save("resources/windows/fairy.ico", sizes=[(n, n) for n in (16, 24, 32, 48, 64, 128, 256)])
    mine = PngInfo()
    mine.add_text("Comment", "X-Fairy-Managed=true")
    for n in (16, 24, 32, 48, 64, 128, 256, 512):
        folder = Path(f"packaging/linux/fairy-icons/hicolor/{n}x{n}/apps")
        folder.mkdir(parents=True, exist_ok=True)
        app.resize((n, n), Image.LANCZOS).save(folder / "app.fairy.Fairy.png", pnginfo=mine)
