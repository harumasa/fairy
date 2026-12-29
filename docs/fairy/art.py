# /// script
# dependencies = ["fonttools"]
# ///
"""Draws the pictures of the README. Run: uv run --script docs/fairy/art.py

Text becomes outlines, because GitHub shows an SVG without its fonts. The eyes
are the app's own, HoYoverse's design (see NOTICE)."""
import base64, math
from pathlib import Path
from fontTools.ttLib import TTFont
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.varLib.instancer import instantiateVariableFont

OUT = Path(__file__).parent
ART = OUT.parent.parent / "assets/fairy"
INK, CREAM, YELLOW, BLUE, CYAN = "#0b0b0e", "#f6f1e4", "#ffd21a", "#2d49f5", "#8fe6ff"
GREY = "#a9a69c"

def font(weight):
    f = TTFont(ART / "Gabarito.ttf")
    return instantiateVariableFont(f, {"wght": weight}) if "fvar" in f else f
FONTS = {"b": font(900), "m": font(600)}

def width(s, size, w="b"):
    f = FONTS[w]; cmap, hmtx = f.getBestCmap(), f["hmtx"]
    return sum(hmtx[cmap[ord(c)]][0] for c in s) * size / f["head"].unitsPerEm

def text(s, x, y, size, fill=CREAM, w="b", slant=0, anchor="start", extra=""):
    f = FONTS[w]; cmap, glyphs, hmtx = f.getBestCmap(), f.getGlyphSet(), f["hmtx"]
    k = size / f["head"].unitsPerEm
    if anchor != "start":
        x -= width(s, size, w) / (2 if anchor == "middle" else 1)
    pen = SVGPathPen(glyphs, lambda v: f"{v:.1f}".rstrip("0").rstrip("."))
    for c in s:
        name = cmap[ord(c)]
        glyphs[name].draw(TransformPen(pen, (k, 0, k * math.tan(math.radians(slant)), -k, x, y)))
        x += hmtx[name][0] * k
    return f'<path fill="{fill}" d="{pen.getCommands()}" {extra}/>'

def png(name):
    return "data:image/png;base64," + base64.b64encode((ART / name).read_bytes()).decode()

def save(name, w, h, body, title, style=""):
    (OUT / name).write_text(
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}" role="img" aria-label="{title}">'
        f"<title>{title}</title>"
        f"<style>{style}@media(prefers-reduced-motion:reduce){{*{{animation:none!important}}}}</style>{body}</svg>\n")

def cut(x, y, w, h, c, fill, extra=""):
    """A panel with its top left and bottom right corners cut."""
    return f'<path d="M{x+c} {y}H{x+w}V{y+h-c}L{x+w-c} {y+h}H{x}V{y+c}Z" fill="{fill}" {extra}/>'

def tape(x, y, w, h, a=YELLOW, b=INK, moving=True):
    n = h * 1.6
    go = f'<animateTransform attributeName="patternTransform" type="translate" from="0 0" to="{n} 0" dur="2.4s" repeatCount="indefinite"/>' if moving else ""
    i = f"t{int(x)}{int(y)}"
    return (f'<pattern id="{i}" width="{n}" height="{h}" patternUnits="userSpaceOnUse" y="{y}">'
            f'<rect width="{n}" height="{h}" fill="{a}"/><path d="M0 {h}L{h} 0H{h+n/2}L{n/2} {h}ZM{-n} {h}L{h-n} 0H{h-n/2}L{-n/2} {h}Z" fill="{b}"/>{go}</pattern>'
            f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="url(#{i})"/>')

def dots(x0, y0, w, h, step, fill, most, toward=1):
    """Halftone that grows to the right (1) or to the left (-1)."""
    out = []
    for r in range(int(h / step) + 1):
        for c in range(int(w / step) + 1):
            t = c * step / w
            size = most * (t if toward > 0 else 1 - t)
            if size > 0.5:
                out.append(f"M{x0+c*step+(r%2)*step/2-size:.0f} {y0+r*step:.0f}a{size:.1f} {size:.1f} 0 1 0 {2*size:.1f} 0a{size:.1f} {size:.1f} 0 1 0 {-2*size:.1f} 0")
    return f'<path fill="{fill}" d="{"".join(out)}"/>'

GAZE = ('<animateTransform attributeName="transform" type="translate" additive="sum" dur="9s" repeatCount="indefinite" calcMode="spline" '
        'keyTimes="0;.12;.16;.34;.38;.55;.59;.78;.82;1" keySplines="{k}" values="{v}"/>')

def gaze(r):
    stops = [(-1, .1), (-1, .1), (.2, -.8), (.2, -.8), (.9, .3), (.9, .3), (-.2, .7), (-.2, .7), (-1, .1), (-1, .1)]
    return GAZE.format(k=";".join([".3 0 .1 1"] * 9), v=";".join(f"{a*r:.1f} {b*r:.1f}" for a, b in stops))

def fairy_eye(cx, cy, r):
    """Her eye as outlines, sharp at any size."""
    k = r / 128
    spikes = "".join(
        f'<path transform="rotate({a})" d="M-19 -96L4 -112L26 -92Z" fill="#1a2296"/>' for a in (45, 135, 225, 315))
    return (f'<g transform="translate({cx} {cy}) scale({k})">'
            f'<circle r="127" fill="#dfe6ff"/><circle r="124.5" fill="url(#ring)"/><circle r="98" fill="#1a2296"/>{spikes}'
            f'<circle r="86" fill="#5a63c9" opacity=".6"/><circle r="82" fill="url(#white)"/>'
            f'<g>{gaze(16)}<circle r="58" fill="#8794d6"/><circle r="41" fill="#a8c4f5"/><circle r="39" fill="#2a62c4"/><circle r="27" fill="#5d90e0"/><circle r="25.5" fill="#233d8f"/>'
            f'<circle cx="27" cy="39" r="20" fill="#e9ebf5"/></g></g>')

DEFS = ('<defs><linearGradient id="ring" x1="0" y1="0" x2="0" y2="1"><stop stop-color="#2f45ff"/><stop offset="1" stop-color="#2a3fae"/></linearGradient>'
        '<radialGradient id="white"><stop stop-color="#eae6e8"/><stop offset="1" stop-color="#d3ced4"/></radialGradient>'
        '<radialGradient id="crt" cx=".72" cy=".45" r=".8"><stop stop-color="#5b86ff"/><stop offset=".45" stop-color="#2c4fd0"/><stop offset="1" stop-color="#101f66"/></radialGradient>'
        '<pattern id="scan" width="6" height="6" patternUnits="userSpaceOnUse"><rect width="6" height="2" fill="#000" opacity=".17"/></pattern></defs>')

def hero(name, w, h, moving=True):
    top, bottom = 22, h - 58
    screen = f"M70 {top}H{w-22}V{bottom-46}L{w-68} {bottom}H22V{top+48}Z"
    cy = (top + bottom) / 2
    b = DEFS + cut(0, 0, w, h, 60, INK)
    b += f'<clipPath id="s"><path d="{screen}"/></clipPath><g clip-path="url(#s)"><rect width="{w}" height="{h}" fill="url(#crt)"/>'
    b += dots(560, top, w - 560, h, 26, "#0c1a5e", 9)
    b += f'<path d="M{w-470} 0H{w-250}L{w-420} {h}H{w-640}Z" fill="{INK}" opacity=".22"/>'
    b += f'<rect width="{w}" height="{h}" fill="url(#scan)"/></g>'
    b += f'<path d="{screen}" fill="none" stroke="{CREAM}" stroke-width="4"/>'
    b += fairy_eye(w - 290, cy, 208)
    y = cy + 40
    b += text("Fairy", 78, y + 9, 270, INK, slant=11) + text("Fairy", 68, y, 270, CREAM, slant=11)
    line = "Voice dictation and voice commands"
    b += cut(68, y + 52, width(line, 33) + 56, 60, 16, INK) + text(line, 96, y + 93, 33, CREAM)
    x = 68
    for os in ("Mac", "Windows", "Linux"):
        ww = width(os, 25) + 40
        b += f'<path d="M{x+10} {y+126}H{x+ww}L{x+ww-10} {y+166}H{x}Z" fill="{YELLOW}"/>' + text(os, x + ww / 2, y + 154.5, 25, INK, anchor="middle")
        x += ww + 8
    b += tape(22, h - 42, w - 82, 24, moving=moving)
    save(name, w, h, b, "Fairy: voice dictation and voice commands for Mac, Windows and Linux")

def keys():
    names = [("Fairy", ""), ("Jinni", "jinni-"), ("Youkai", "youkai-"), ("Ghost", "ghost-")]
    w, h, lean = 1280, 330, 56
    b = cut(0, 0, w, h, 44, INK)
    step = (w - 44 - lean) / 4
    for i, (name, f) in enumerate(names):
        x = 22 + i * step
        a, c = x + lean, x + step - 12
        p = f"M{a} 20H{c+lean}L{c} {h-20}H{x}Z"
        cx, cy = x + step / 2 + 22, 134
        b += (f'<clipPath id="k{i}"><path d="{p}"/></clipPath><g clip-path="url(#k{i})">'
              f'<image href="{png(f+"screen.png")}" x="{x-60}" y="0" width="{step+190}" height="{h}" preserveAspectRatio="none"/>'
              f'<path d="M0 {h-96}H{w}V{h}H0Z" fill="{INK}" opacity=".72"/></g>'
              f'<image href="{png(f+"eye.png")}" x="{cx-92}" y="{cy-92}" width="184" height="184"/>'
              f'<g>{gaze(11)}<image href="{png(f+"iris.png")}" x="{cx-47}" y="{cy-47}" width="94" height="94"/></g>'
              + text(name, x + step / 2 - 6, h - 42, 48, CREAM, slant=11, anchor="middle"))
    save("keys.svg", w, h, b, "The four AI themes: Fairy, Jinni, Youkai and Ghost, each with an eye that follows your pointer")

def demo():
    """Three things said, five seconds each."""
    w, h = 1280, 400
    css = ("@keyframes s{0%{opacity:0}2%,31%{opacity:1}33.3%,100%{opacity:0}}"
           "@keyframes p{0%,4%{opacity:0;transform:translateY(16px)}6%,100%{opacity:1;transform:none}}"
           ".s{opacity:0;animation:s 15s infinite}.s1{opacity:1}.s2{animation-delay:5s}.s3{animation-delay:10s}"
           ".p{animation:p 15s infinite backwards}.s2 .p{animation-delay:5s}.s3 .p{animation-delay:10s}"
           "@keyframes w{0%,100%{transform:scaleY(.35)}50%{transform:scaleY(1)}}.w{transform-box:fill-box;transform-origin:center;animation:w .9s ease-in-out infinite}"
           "@media(prefers-reduced-motion:reduce){.s1{opacity:1}}")
    b = DEFS + cut(0, 0, w, h, 44, INK) + dots(720, 24, 540, 352, 22, "#1b1b22", 7)
    b += f'<path d="M640 24L590 {h-24}" stroke="{YELLOW}" stroke-width="5"/>'
    b += text("You say", 56, 78, 30, YELLOW, slant=11) + text("She does", 672, 78, 30, YELLOW, slant=11)
    # The speaking pill, two strands of dots.
    b += f'<rect x="56" y="282" width="230" height="58" rx="29" fill="#000" stroke="#33333d" stroke-width="2"/>'
    for i in range(17):
        x = 82 + i * 11.2; t = 5 + 12 * abs(math.sin(i * .62))
        b += (f'<rect class="w" style="animation-delay:{-i*.13:.2f}s" x="{x}" y="{311-t}" width="5" height="{2*t}" rx="2.5" fill="{CYAN if i%2 else "#4f7bff"}"/>')
    b += text("Hold the key and talk", 306, 319, 25, GREY, "m")
    def said(lines):
        out = cut(56, 106, 500, 146, 22, CREAM)
        for i, l in enumerate(lines):
            out += text(l, 84, (190 if len(lines) == 1 else 166 + i * 46), 37, INK)
        return out
    def window(x, y, ww, hh, title, body):
        return (f'<rect x="{x}" y="{y}" width="{ww}" height="{hh}" rx="12" fill="#191a22" stroke="#4a4c5a" stroke-width="2"/>'
                f'<path d="M{x} {y+38}H{x+ww}" stroke="#4a4c5a" stroke-width="2"/>' + text(title, x + 18, y + 27, 20, CREAM, "m") + body)
    term = window(676, 110, 262, 180, "Terminal", f'<path d="M700 178l14 12-14 12" fill="none" stroke="{CYAN}" stroke-width="5" stroke-linecap="round" stroke-linejoin="round"/><rect x="726" y="200" width="24" height="5" fill="{CREAM}"/>')
    tube = window(962, 110, 262, 180, "YouTube", '<rect x="1044" y="178" width="98" height="68" rx="16" fill="#e5262c"/><path d="M1081 195l28 17-28 17Z" fill="#fff"/>')
    def told(s):
        return (f'<g transform="translate(702 335)"><circle r="25" fill="url(#ring)"/><circle r="17" fill="#e4e0e4"/><circle r="11" fill="#2a62c4"/><circle r="5" fill="#16296b"/></g>' + text(s, 742, 344, 28, CREAM))
    note = window(676, 110, 548, 180, "Fairy Notes.md", text("Buy milk", 700, 220, 40, CREAM))
    chat = window(676, 110, 548, 180, "Any app", f'<rect x="700" y="176" width="500" height="80" rx="16" fill="#262833"/>' + text("See you at Random Play at eight.", 722, 224, 27, CREAM, "m") + f'<rect x="{728+width("See you at Random Play at eight.",27,"m")}" y="200" width="4" height="32" fill="{CYAN}"/>')
    b += f'<g class="s s1">{said(["Open Terminal", "and YouTube"])}<g class="p">{term}{tube}{told("Opening Terminal and YouTube")}</g></g>'
    b += f'<g class="s s2">{said(["Take a note", "to buy milk"])}<g class="p">{note}{told("Noted: Buy milk")}</g></g>'
    b += f'<g class="s s3">{said(["See you at Random", "Play at eight"])}<g class="p">{chat}{told("Not a command, so she types it")}</g></g>'
    save("demo.svg", w, h, b, "Say Open Terminal and YouTube and Fairy opens both. Say anything else and she types it.", css)

def button(name, label, small):
    w, h = 400, 104
    b = f'<path d="M52 4H{w-4}V{h-34}L{w-34} {h-4}H4V52Z" fill="{INK}" stroke="{YELLOW}" stroke-width="4"/>'
    b += f'<circle cx="62" cy="52" r="27" fill="{YELLOW}"/><path d="M62 38v25M51 53l11 11 11-11" stroke="{INK}" stroke-width="6" fill="none" stroke-linecap="round" stroke-linejoin="round"/>'
    b += text(label, 106, 52, 34, CREAM, slant=8) + text(small, 106, 80, 19, GREY, "m")
    save(name, w, h, b, f"Download Fairy for {label}")

ICONS = {
    "talk": '<rect x="-6" y="-15" width="12" height="19" rx="6" fill="{k}"/><path d="M-11 -1a11 11 0 0 0 22 0M0 10v6"/>',
    "fix": '<path d="M-12 12L6 -6M2 -10l8 8M-14 14l4 -1"/><path d="M8 -14l6 6-4 4-6-6Z" fill="{k}"/>',
    "keys": '<circle r="13"/><circle r="5" fill="{k}"/>',
    "get": '<path d="M0 -14v20M-9 -2l9 9 9-9M-12 14h24"/>',
    "build": '<path d="M-12 -9l9 9-9 9M2 11h12"/>',
    "ask": '<path d="M-7 -6a7 7 0 1 1 10 6c-3 1.500-3 3-3 6"/><circle cy="13" r="1.500" fill="{k}"/>',
    "thanks": '<path d="M0 13C-20 -1 -11 -15 0 -6C11 -15 20 -1 0 13Z" fill="{k}"/>',
}
def icons():
    for name, d in ICONS.items():
        save(f"icon-{name}.svg", 64, 64, f'<circle cx="32" cy="32" r="31" fill="{INK}"/><circle cx="32" cy="32" r="26" fill="{YELLOW}"/><g transform="translate(32 32)" fill="none" stroke="{INK}" stroke-width="5" stroke-linecap="round" stroke-linejoin="round">{d.replace("{k}", INK)}</g>', name)

hero("hero.svg", 1280, 560)
# social.png, the picture of shared links: hero("social.svg", 1280, 640, moving=False),
# photographed at 1280x640 with a browser.
keys(); demo(); icons()
button("get-mac.svg", "Mac", "Apple silicon, macOS 15+")
button("get-windows.svg", "Windows", "10 and 11, x64 and ARM")
button("get-linux.svg", "Linux", "x64 and ARM64")
