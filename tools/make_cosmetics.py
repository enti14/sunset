#!/usr/bin/env python3
"""Draws Sunset's built-in pixel cosmetics (capes and wings) as 64x32 PNGs.

The layout is Minecraft's cape texture: the cape box at (0,0) (the visible back face is the
10x16 rectangle at (1,1)) and the elytra wing box at (22,0) (the visible wing is the 10x20
rectangle at (24,2); the other wing is the same pixels mirrored). A cape design also paints
the matching wings, so wearing an elytra with it shows the same look.

Pure Python, no Pillow. Writes crates/sunset-client/assets/sunset/textures/cosmetics/.

    python3 tools/make_cosmetics.py
"""
import struct
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "crates/sunset-client/assets/sunset/textures/cosmetics"

Color = tuple[int, int, int]
Grid = list[list[Color | None]]


def mix(a: Color, b: Color, t: float) -> Color:
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))


def darken(c: Color, f: float) -> Color:
    return tuple(max(0, min(255, round(v * f))) for v in c)


def lighten(c: Color, f: float) -> Color:
    return tuple(max(0, min(255, round(v + (255 - v) * f))) for v in c)


def ramp_at(colors: list[Color], t: float) -> Color:
    t = max(0.0, min(1.0, t)) * (len(colors) - 1)
    i = min(int(t), len(colors) - 2)
    return mix(colors[i], colors[i + 1], t - i)


# --- capes: 10 wide x 16 tall -------------------------------------------------------------

def cape_ember() -> Grid:
    """Sunset sky: purple to gold with a big pixel sun over dark hills."""
    sky = [(36, 18, 72), (72, 32, 108), (136, 54, 138), (196, 72, 108),
           (232, 100, 60), (255, 138, 76), (255, 193, 92), (255, 243, 176)]
    rows: Grid = []
    for y in range(16):
        row: list[Color | None] = []
        for x in range(10):
            c = ramp_at(sky, y / 13.0)
            d = ((x - 4.5) ** 2 + (y - 7.0) ** 2) ** 0.5
            if d < 2.0:
                c = (255, 243, 176)
            elif d < 2.9:
                c = (255, 209, 102)
            elif d < 3.5:
                c = (255, 138, 76)
            if y < 3 and (x * 3 + y * 5) % 7 == 0:
                c = (255, 243, 176)
            hill = 14 + (1 if x in (2, 3, 7) else 0)
            if y >= hill:
                c = (34, 18, 58) if y == hill else (22, 12, 40)
            row.append(c)
        rows.append(row)
    return rows


def cape_dusk() -> Grid:
    """Violet night with a crescent moon and a few pixel stars."""
    sky = [(22, 14, 48), (38, 24, 78), (62, 34, 108), (94, 44, 128)]
    stars = {(1, 2), (7, 1), (8, 5), (2, 6), (5, 9), (8, 10), (3, 11), (6, 13), (1, 13)}
    rows: Grid = []
    for y in range(16):
        row: list[Color | None] = []
        for x in range(10):
            c = ramp_at(sky, y / 15.0)
            if ((x - 6.4) ** 2 + (y - 4.6) ** 2) ** 0.5 < 2.8:
                c = (232, 226, 250)
            if ((x - 7.4) ** 2 + (y - 3.7) ** 2) ** 0.5 < 2.5:
                c = ramp_at(sky, y / 15.0)
            if (x, y) in stars:
                c = (255, 243, 176) if (x + y) % 2 else (176, 196, 255)
            row.append(c)
        rows.append(row)
    return rows


def cape_golden() -> Grid:
    """Amber banner with cream stripes and a pixel diamond."""
    rows: Grid = []
    for y in range(16):
        row: list[Color | None] = []
        for x in range(10):
            c = (255, 193, 92) if (x + y) % 2 == 0 else (255, 209, 118)
            if (x + 2 * y) % 9 < 2:
                c = (255, 243, 176)
            if abs(x - 4.5) + abs(y - 8) <= 2.5:
                c = (255, 243, 176) if y < 8 else (255, 138, 76)
            elif abs(x - 4.5) + abs(y - 8) == 3.5:
                c = (138, 58, 48)
            if y >= 14:
                c = (196, 86, 52) if y == 14 else (140, 58, 48)
            row.append(c)
        rows.append(row)
    return rows


def cape_aurora() -> Grid:
    """Night sky with green and violet aurora ribbons over a dark horizon."""
    import math
    sky = [(8, 12, 40), (12, 24, 60), (18, 40, 78), (20, 56, 88)]
    stars = {(0, 0), (5, 1), (9, 2), (3, 3), (7, 4)}
    rows: Grid = []
    for y in range(16):
        row: list[Color | None] = []
        for x in range(10):
            c = ramp_at(sky, y / 15.0)
            wave = 5.5 + 2.0 * math.sin((x / 9.0) * 3.4 + 0.6)
            if wave <= y <= wave + 3.2:
                c = mix((60, 224, 150), (190, 255, 220), (y - wave) / 3.2)
            elif wave - 1.4 <= y < wave:
                c = mix((126, 96, 226), (60, 224, 150), (y - (wave - 1.4)) / 1.4)
            if (x, y) in stars:
                c = (224, 232, 255)
            if y == 14:
                c = (16, 44, 58)
            elif y == 15:
                c = (10, 26, 40)
            row.append(c)
        rows.append(row)
    return rows


def cape_ocean() -> Grid:
    """Deep blue water with pale wave crests and a glint of sun at the top."""
    sea = [(18, 62, 120), (22, 84, 148), (30, 110, 168), (44, 140, 190), (72, 172, 208)]
    rows: Grid = []
    for y in range(16):
        row: list[Color | None] = []
        for x in range(10):
            c = ramp_at(sea, y / 15.0)
            if (x + y) % 5 == 0:
                c = lighten(c, 0.22)
            if y in (4, 9, 13) and (x + y * 2) % 4 < 2:
                c = (226, 246, 255)
            if y < 2:
                c = ramp_at(sea, 0.0)
                if ((x - 4.5) ** 2 + (y + 1.0) ** 2) ** 0.5 < 2.2:
                    c = (255, 243, 176)
            if y == 15:
                c = (12, 40, 86)
            row.append(c)
        rows.append(row)
    return rows


def cape_midnight() -> Grid:
    """Deep navy night, pale stars and a warm horizon at the foot."""
    sky = [(10, 16, 46), (18, 26, 72), (28, 34, 96), (44, 40, 112)]
    stars = {(1, 1), (6, 2), (8, 4), (3, 5), (7, 6), (2, 8), (9, 8), (5, 3)}
    rows: Grid = []
    for y in range(16):
        row: list[Color | None] = []
        for x in range(10):
            c = ramp_at(sky, y / 14.0)
            if (x, y) in stars:
                c = (224, 232, 255)
            if y == 13:
                c = (255, 138, 76) if (x * 5) % 3 else (255, 193, 92)
            elif y == 14:
                c = (232, 100, 60)
            elif y == 15:
                c = (108, 42, 84)
            row.append(c)
        rows.append(row)
    return rows


# --- wings: 10 wide x 20 tall (one wing; the game mirrors it) ------------------------------

def in_wing(x: int, y: int) -> bool:
    """The feather silhouette: cut corners and a narrowing tip."""
    if y < 2 and x < 2 - y:
        return False
    if y > 11 and x < y - 11:
        return False
    if y > 16 and x > 9 - (y - 16):
        return False
    return True


def wing_banded(colors: list[Color], streak: bool = True, sparkle: bool = False) -> Grid:
    rows: Grid = []
    for y in range(20):
        row: list[Color | None] = []
        band = min(len(colors) - 1, y * len(colors) // 20)
        for x in range(10):
            if not in_wing(x, y):
                row.append(None)
                continue
            c = colors[band]
            if streak and (x + y) % 3 == 0:
                c = darken(c, 0.78)
            if streak and (x + 2 * y) % 3 == 1:
                c = lighten(c, 0.16)
            if sparkle and (x * 7 + y * 11) % 13 == 0:
                c = (255, 255, 255)
            row.append(c)
        rows.append(row)
    return rows


def wing_phoenix() -> Grid:
    return wing_banded([(104, 24, 40), (160, 34, 38), (200, 52, 42), (232, 100, 44),
                        (255, 138, 76), (255, 193, 92), (255, 243, 176)])


def wing_starlight() -> Grid:
    return wing_banded([(20, 18, 64), (34, 30, 92), (52, 44, 128), (76, 62, 164),
                        (104, 84, 196), (144, 120, 224), (196, 176, 248)], sparkle=True)


def wing_sunflare() -> Grid:
    return wing_banded([(232, 100, 44), (255, 138, 76), (255, 166, 84), (255, 193, 92),
                        (255, 209, 102), (255, 226, 140), (255, 243, 176)])


def wing_twilight() -> Grid:
    return wing_banded([(48, 22, 92), (76, 28, 118), (110, 40, 140), (150, 56, 152),
                        (190, 76, 150), (224, 104, 156), (255, 150, 190)])


def wing_frost() -> Grid:
    return wing_banded([(64, 108, 160), (96, 148, 198), (140, 190, 230), (180, 220, 246),
                        (210, 236, 254), (232, 246, 255), (255, 255, 255)], sparkle=True)


def wing_sakura() -> Grid:
    return wing_banded([(112, 44, 88), (152, 62, 110), (192, 86, 134), (224, 118, 160),
                        (244, 156, 190), (255, 196, 218), (255, 232, 242)], sparkle=True)


# --- box unwrap and PNG output ------------------------------------------------------------

def put_box(img, u: int, v: int, grid: Grid, w: int, h: int, d: int) -> None:
    """Paints a Minecraft box of w x h x d at (u, v): the front face is `grid` (w x h)."""
    def px(x, y, c, f=1.0):
        if c is None:
            return
        c = darken(c, f) if f != 1.0 else c
        img[y][x] = (c[0], c[1], c[2], 255)

    def cell(x, y):
        if x < 0 or y < 0 or x >= w or y >= h:
            return None
        return grid[y][x]

    front = u + d
    side2 = front + w
    back = side2 + d
    for y in range(h):
        for x in range(w):
            px(front + x, v + d + y, cell(x, y))
            px(back + x, v + d + y, cell(w - 1 - x, y), 0.84)
    for y in range(h):
        for k in range(d):
            px(u + k, v + d + y, cell(0, y), 0.72)
            px(side2 + k, v + d + y, cell(w - 1, y), 0.72)
    for x in range(w):
        for k in range(d):
            px(front + x, v + k, cell(x, 0), 1.1)
            px(front + w + x, v + k, cell(x, h - 1), 0.66)


def texture(cape: Grid | None, wing: Grid | None) -> list[list[tuple[int, int, int, int]]]:
    img = [[(0, 0, 0, 0) for _ in range(64)] for _ in range(32)]
    if cape is not None:
        put_box(img, 0, 0, cape, 10, 16, 1)
    if wing is not None:
        put_box(img, 22, 0, wing, 10, 20, 2)
    return img


def write_png(path: Path, img: list[list[tuple[int, int, int, int]]]) -> None:
    h, w = len(img), len(img[0])
    raw = b"".join(b"\0" + b"".join(bytes(p) for p in row) for row in img)

    def chunk(kind: bytes, data: bytes) -> bytes:
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    data = (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)


# id -> (cape grid or None, wing grid)
DESIGNS = {
    "ember": (cape_ember(), wing_phoenix()),
    "dusk": (cape_dusk(), wing_twilight()),
    "golden": (cape_golden(), wing_sunflare()),
    "midnight": (cape_midnight(), wing_starlight()),
    "aurora": (cape_aurora(), wing_frost()),
    "ocean": (cape_ocean(), wing_frost()),
    "phoenix": (None, wing_phoenix()),
    "starlight": (None, wing_starlight()),
    "sunflare": (None, wing_sunflare()),
    "twilight": (None, wing_twilight()),
    "frost": (None, wing_frost()),
    "sakura": (None, wing_sakura()),
}


def main() -> None:
    for name, (cape, wing) in DESIGNS.items():
        img = texture(cape, wing)
        path = OUT / f"{name}.png"
        write_png(path, img)
        print(f"wrote {path.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
