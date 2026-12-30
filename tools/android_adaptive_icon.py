r"""Android adaptive launcher icon from Sunset's 16-grid icon SVG (docs/media/brand/icon.svg).

    python3 tools/android_adaptive_icon.py ICON.svg RES_DIR [NAME]

The SVG's first `<rect>` is the tile (its fill becomes the adaptive background); every other `<rect>` is the
mark, drawn here as the foreground, scaled so it sits in the 66 dp safe zone of the 108 dp layer. Pure Python:
no Pillow, no image tool. Writes `mipmap-<density>/NAME_foreground.png`, `mipmap-anydpi-v26/NAME.xml` and
`values/NAME_background.xml` under RES_DIR.
"""
import re
import struct
import sys
import zlib
from pathlib import Path

src, res = Path(sys.argv[1]), Path(sys.argv[2])
name = sys.argv[3] if len(sys.argv) > 3 else "ic_launcher"
svg = src.read_text(encoding="utf-8")
import xml.etree.ElementTree as ET
NS = "{http://www.w3.org/2000/svg}"
rects = [
    (float(e.get("x", 0)), float(e.get("y", 0)), float(e.get("width")), float(e.get("height")), e.get("fill"))
    for e in ET.fromstring(svg).iter(f"{NS}rect")
]
background = rects[0][4]
# The view box side: the whole tile.
side_units = 16.0
xs = [r[0] + r[2] for r in rects] + [r[0] for r in rects]
ys = [r[1] + r[3] for r in rects] + [r[1] for r in rects]
box = (min(xs), min(ys), max(xs), max(ys))
shapes = rects[1:]


def png(pixels):
    raw = b"".join(b"\0" + b"".join(bytes(p) for p in line) for line in pixels)
    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", len(pixels[0]), len(pixels), 8, 6, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))


DENSITIES = {"mdpi": 1, "hdpi": 1.5, "xhdpi": 2, "xxhdpi": 3, "xxxhdpi": 4}
for density, scale in DENSITIES.items():
    side = round(108 * scale)
    # The mark's longer side in 60 dp: inside the 66 dp circle every launcher shows.
    fit = 60 * scale / max(box[2] - box[0], box[3] - box[1])
    ox = side / 2 - (box[0] + box[2]) / 2 * fit
    oy = side / 2 - (box[1] + box[3]) / 2 * fit
    pixels = []
    for row in range(side):
        line = []
        for column in range(side):
            ux = (column + 0.5 - ox) / fit
            uy = (row + 0.5 - oy) / fit
            rgba = (0, 0, 0, 0)
            for x, y, w, h, fill in shapes:
                if x <= ux < x + w and y <= uy < y + h:
                    text = fill.lstrip("#")
                    rgba = tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (255,)
            line.append(rgba)
        pixels.append(line)
    folder = res / f"mipmap-{density}"
    folder.mkdir(parents=True, exist_ok=True)
    (folder / f"{name}_foreground.png").write_bytes(png(pixels))
(res / "mipmap-anydpi-v26").mkdir(parents=True, exist_ok=True)
(res / "mipmap-anydpi-v26" / f"{name}.xml").write_text(
    '<?xml version="1.0" encoding="utf-8"?>\n'
    '<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">\n'
    f'    <background android:drawable="@color/{name}_background"/>\n'
    f'    <foreground android:drawable="@mipmap/{name}_foreground"/>\n'
    "</adaptive-icon>\n",
    encoding="utf-8",
)
(res / "values").mkdir(parents=True, exist_ok=True)
(res / "values" / f"{name}_background.xml").write_text(
    '<?xml version="1.0" encoding="utf-8"?>\n<resources>\n'
    f'    <color name="{name}_background">{background.upper()}</color>\n</resources>\n',
    encoding="utf-8",
)
print(f"{src.name}: background {background}, shapes {len(shapes)} in {tuple(round(v) for v in box)}")
