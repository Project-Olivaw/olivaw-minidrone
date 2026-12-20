"""Draws the app icon: a plain quadcopter seen from above. Our own drawing."""
import sys
from PIL import Image, ImageDraw

out = sys.argv[1]
NIGHT, ORANGE, SNOW = (0x14, 0x17, 0x1C), (0xF0, 0x95, 0x5A), (0xEE, 0xF1, 0xF5)

def draw(size, background, scale):
    s = 4
    im = Image.new("RGBA", (size * s, size * s), background)
    d = ImageDraw.Draw(im)
    c = size * s / 2
    arm = size * s * 0.27 * scale
    r = size * s * 0.115 * scale
    w = int(size * s * 0.045 * scale)
    for sx, sy in ((1, 1), (1, -1), (-1, 1), (-1, -1)):
        d.line([(c, c), (c + sx * arm, c + sy * arm)], fill=SNOW, width=w)
    for sx, sy in ((1, 1), (1, -1), (-1, 1), (-1, -1)):
        x, y = c + sx * arm, c + sy * arm
        d.ellipse([x - r, y - r, x + r, y + r], outline=ORANGE, width=int(w * 0.8))
        d.ellipse([x - w * 0.5, y - w * 0.5, x + w * 0.5, y + w * 0.5], fill=SNOW)
    b = size * s * 0.075 * scale
    d.rounded_rectangle([c - b, c - b * 1.5, c + b, c + b * 1.5], radius=b * 0.4, fill=ORANGE)
    return im.resize((size, size), Image.LANCZOS)

draw(1024, NIGHT + (255,), 1.0).convert("RGB").save(f"{out}/icon.png")
draw(1024, (0, 0, 0, 0), 0.62).save(f"{out}/adaptive-icon.png")
draw(512, (0, 0, 0, 0), 1.0).save(f"{out}/splash-icon.png")
