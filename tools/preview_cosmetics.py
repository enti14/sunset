#!/usr/bin/env python3
"""Python mock-up of Sunset's built-in pixel cosmetics (capes and wings) on a player from
behind. The textures come from tools/make_cosmetics.py. It is a preview of the look, not a
screenshot of the running game.

    python3 tools/preview_cosmetics.py [out.png]
"""
import struct
import sys
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(Path(__file__).resolve().parent))
import make_cosmetics as art  # noqa: E402
import preview_launcher_pixel as p  # noqa: E402

PANELS = [
    ("EMBER CAPE", "ember"),
    ("DUSK CAPE", "dusk"),
    ("GOLDEN CAPE", "golden"),
    ("MIDNIGHT CAPE", "midnight"),
    ("AURORA CAPE", "aurora"),
    ("OCEAN CAPE", "ocean"),
    ("PHOENIX WINGS", "phoenix"),
    ("STARLIGHT WINGS", "starlight"),
    ("SUNFLARE WINGS", "sunflare"),
    ("TWILIGHT WINGS", "twilight"),
    ("FROST WINGS", "frost"),
    ("SAKURA WINGS", "sakura"),
]
CELL = 160          # GUI pixels per panel
COLS, ROWS = 4, 3
GAP = 8
W = COLS * CELL + (COLS + 1) * GAP
H = ROWS * (CELL + 24) + (ROWS + 1) * GAP
p.W, p.H = W, H
p.PW, p.PH = W * 2, H * 2
S = 6               # GUI pixels per Minecraft skin pixel


def cell(x, y, c, shade=1.0):
    r, g, b = c
    color = (round(r * shade) << 16) | (round(g * shade) << 8) | round(b * shade)
    p.fill(x, y, S + 0.1, S + 0.1, color)


def panel(px, py, title, design):
    p.fill(px, py, CELL, CELL, 0x0a0718, 0.97)
    p.fill(px + 2, py + 2, CELL - 4, CELL - 4, 0x1c1338, 0.95)
    p.fill(px + 2, py + 2, CELL - 4, 2, 0x3a1f66, 0.95)
    p.fill(px + 2, py + CELL - 4, CELL - 4, 2, 0x120b26, 0.95)
    p.fill(px + 30, py + 2, 40, 3, 0xfff3b0, 0.9)
    p.fill(px + 70, py + 2, 40, 3, 0xffd166, 0.9)
    p.fill(px + 110, py + 2, 20, 3, 0xff8a4c, 0.9)
    cx = px + CELL // 2
    top = py + 24
    skin = (224, 172, 140)
    shirt = (54, 104, 118)
    pants = (44, 40, 78)
    hair = (58, 36, 28)
    # legs
    for x in range(8):
        for y in range(12):
            shade = 0.86 if x % 4 < 2 else 0.76
            cell(cx - 4 * S + x * S, top + (20 + y) * S, pants, shade)
    # torso
    for x in range(8):
        for y in range(12):
            cell(cx - 4 * S + x * S, top + (8 + y) * S, shirt, 0.95 if x % 2 == 0 else 0.85)
    # arms and hands
    for side in (-8, 4):
        for x in range(4):
            for y in range(12):
                cell(cx + side * S + x * S, top + (8 + y) * S, shirt, 0.82)
            for y in range(3):
                cell(cx + side * S + x * S, top + (20 + y) * S, skin, 0.9)
    # head
    for x in range(8):
        for y in range(8):
            c = hair if y < 3 or x in (0, 7) else skin
            cell(cx - 4 * S + x * S, top + y * S, c, 1.0 if y < 3 else 0.92)
    cape, wing = art.DESIGNS[design]
    if cape is not None:
        for y in range(16):
            for x in range(10):
                if cape[y][x] is not None:
                    cell(cx - 5 * S + x * S, top + (8 + y) * S, cape[y][x])
    else:
        for y in range(20):
            for x in range(10):
                c = wing[y][x]
                if c is None:
                    continue
                # the right wing (from behind): as painted; the left is its mirror
                cell(cx + x * S, top + (4 + y) * S, c)
                cell(cx - (x + 1) * S, top + (4 + y) * S, c, 0.9)
    p.pixel_text(px + 4, py + CELL + 6, title, 1.0, 0xfff3b0)


def main():
    p.new_canvas(0x0d0a1a)
    for i, (title, design) in enumerate(PANELS):
        col, row = i % COLS, i // COLS
        px = GAP + col * (CELL + GAP)
        py = GAP + row * (CELL + 24 + GAP)
        panel(px, py, title, design)
    raw = b"".join(b"\0" + b"".join(bytes(px) for px in line) for line in p.canvas)

    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    out = (Path(sys.argv[1]) if len(sys.argv) > 1
           else ROOT / "docs/media/cosmetics-preview.png")
    data = (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", p.PW, p.PH, 8, 6, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))
    out.write_bytes(data)
    print(f"wrote {out} ({p.PW}x{p.PH})")


if __name__ == "__main__":
    main()
