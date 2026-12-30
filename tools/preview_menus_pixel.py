#!/usr/bin/env python3
"""Python mock-up of Sunset's pixel redesign for the pause menu, the singleplayer world list
and the multiplayer server list (same colours and layout as the Rust drawing in
`sunset-client-render/src/ui/sunset.rs`, `screens.rs`, `title/draw.rs` and `multiplayer.rs`).
It is a preview of the look, not a screenshot of the running game.

    python3 tools/preview_menus_pixel.py [out.png]
"""
import math
import struct
import sys
import zlib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import preview_launcher_pixel as p  # noqa: E402

# One panel is 480 x 270 GUI pixels, drawn at 2x.
p.W, p.H = 480, 270
p.PW, p.PH = p.W * 2, p.H * 2

ICONS = {
    "bug": [
        "..#...#..", "...#.#...", ".ooooooo.", "ooyoooyoo", "ooooooooo",
        "ooyoooyoo", ".ooooooo.", ".#.#.#.#.", "#..#.#..#",
    ],
    "social": [
        ".#######.", "#wwwwwww#", "#w#w#w#w#", "#wwwwwww#", ".#######.",
        "..#......", ".#.......", ".........", ".........",
    ],
    "friends": [
        ".www.ooo.", ".www.ooo.", ".www.ooo.", "wwwww.ooo", "wwwww.ooo",
        "wwwww.ooo", ".........", ".........", ".........",
    ],
    "report": [
        ".yyyyyyy.", "yyyyyyyyy", "yyyyryyyy", "yyyyryyyy", "yyyyryyyy",
        "yyyyyyyyy", ".yyyryyy.", "..yyyyy..", "...yyy...",
    ],
    "server": [
        "..bbbbb..", ".b#bbb#b.", "bb#b#b#bb", "bbbb#bbbb", "bbbb#bbbb",
        "bbbb#bbbb", "bb#b#b#bb", ".b#bbb#b.", "..bbbbb..",
    ],
    "world": [
        ".ggggggg.", "ggggggggg", "ggggggggg", "ggggggggg", "ddddddddd",
        "ddddddddd", "ddddddddd", ".ddddddd.", "..ddddd..",
    ],
}
PALETTE = {
    "#": 0x120b26, "w": 0xfff3b0, "y": 0xffd166, "o": 0xff8a4c,
    "r": 0xe85864, "b": 0x8a86ff, "g": 0x7bd66b, "d": 0xa9634a,
}
HOT = {"w": 0xffffff, "y": 0xfff3b0, "o": 0xffc15c}


def pixel_icon(x, y, size, art, hot=False):
    cell = size / 9.0
    for ry, row in enumerate(art):
        for cx, ch in enumerate(row):
            c = PALETTE.get(ch)
            if c is None:
                continue
            if hot and ch in HOT:
                c = HOT[ch]
            p.fill(x + cx * cell, y + ry * cell, cell + 0.15, cell + 0.15, c)


def fit_text(cx, y, text, max_w, color, scale=1.5):
    scale = min(scale, max_w / max(1, len(text) * 6.0))
    tw = len(text) * 6.0 * scale - scale
    p.pixel_text(cx - tw / 2.0, y, text, scale, color)


def header(w, y, h):
    bw = max(120.0, min(232.0, w - 24.0))
    x = math.floor((w - bw) * 0.5)
    p.fill(x + 2, y + 2, bw, h, 0x080614, 0.5)
    p.fill(x, y, bw, h, 0x0a0718, 0.96)
    p.fill(x + 2, y + 2, bw - 4, h - 4, 0x1c1338, 0.94)
    p.fill(x + 2, y + 2, bw - 4, 2, 0x3a1f66, 0.95)
    p.fill(x + 2, y + h - 4, bw - 4, 2, 0x120b26, 0.95)
    band = [0xfff3b0, 0xffd166, 0xff8a4c, 0xe85864, 0x7b2a7f]
    inner = bw - 4
    bx = x + 2
    for i, c in enumerate(band):
        end = x + 2 + round(inner * (i + 1) / 5.0)
        if end > bx:
            p.fill(bx, y + h - 5, end - bx, 2, c, 0.95)
            bx = end
    sun = ["..#..", ".yyy.", "#yyy#", ".yyy.", "..#.."]
    cell = max(1.0, min(2.0, math.floor((h - 8) / 5.0)))
    s = cell * 5
    sy = y + max(1.0, math.floor((h - 6 - s) * 0.5))
    for sx in (x + 6, x + bw - 6 - s):
        for ry, row in enumerate(sun):
            for cx, ch in enumerate(row):
                if ch == ".":
                    continue
                p.fill(sx + cx * cell, sy + ry * cell, cell + 0.1, cell + 0.1,
                       0xffd166 if ch == "y" else 0xff8a4c)
    for px, py in ((x, y), (x + bw - 2, y), (x, y + h - 2), (x + bw - 2, y + h - 2)):
        p.fill(px, py, 2, 2, 0xff8a4c, 0.95)


def list_panel(w, top, bottom, in_world=False):
    h = bottom - top
    a = 0.86 if in_world else 0.72
    p.fill(0, top, w, h, 0x0f0a22, a)
    shade = 0.22 if in_world else 0.32
    yy = top + 8
    while yy < bottom - 4:
        p.fill(0, yy, w, 1, 0x241a4c, shade)
        yy += 8
    p.fill(0, top, w, 2, 0x080614, 0.95)
    p.fill(0, top + 2, w, 1, 0x3a1a5e, 0.9)
    bunting = [0xfff3b0, 0xffd166, 0xff8a4c, 0xe85864, 0x7b2a7f]
    x, i = 0, 0
    while x < w:
        seg = min(12.0, w - x)
        p.fill(x, top + 3, seg - 1, 2, bunting[i % 5], 0.85)
        x += 12
        i += 1
    p.fill(0, bottom - 4, w, 1, 0x3a1a5e, 0.9)
    p.fill(0, bottom - 3, w, 3, 0x080614, 0.95)


def row_selected(x, y, w, h):
    p.fill(x, y, w, h, 0xff8a4c, 0.95)
    p.fill(x + 2, y + 2, w - 4, h - 4, 0x1c1338, 0.92)
    p.fill(x + 2, y + 2, w - 4, 1, 0xffc15c, 0.9)


def button(x, y, w, label, hot=False, active=True):
    p.pixel_button(x, y, w, 20, active, hot)
    fit_text(x + w / 2.0, y + 7, label, w - 14, 0x1c0f2e if hot else (0xf3ecff if active else 0x8a82a8))


def text_field(x, y, w, h, text):
    p.fill(x - 1, y - 1, w + 2, h + 2, 0xa0a0a0)
    p.fill(x, y, w, h, 0x000000)
    fit_text(x + 4 + 60, y + 6, text, w - 16, 0x808080, 1.0)


def render_pause():
    new = p.new_canvas(0x0d0a1a)
    p.draw_scene(1.0)
    p.fill(0, 0, p.W, p.H, 0x080612, 150 / 255.0)
    header(p.W, 34, 20)
    fit_text(p.W / 2.0, 40, "GAME MENU", 180, 0xfff3b0)
    x0, y0 = 134, 26
    button(x0 + 4, y0 + 50, 204, "BACK TO GAME", hot=True)
    button(x0 + 4, y0 + 74, 98, "ADVANCEMENTS")
    button(x0 + 110, y0 + 74, 98, "STATISTICS")
    for i, name in enumerate(("bug", "social", "friends", "report")):
        bx, by = x0 + 60 + i * 24, y0 + 98
        p.pixel_button(bx, by, 20, 20, True, i == 1)
        pixel_icon(bx + 3, by + 3, 15, ICONS[name], i == 1)
    button(x0 + 4, y0 + 122, 98, "OPTIONS...")
    button(x0 + 110, y0 + 122, 98, "WORLD OPTIONS")
    button(x0 + 4, y0 + 146, 204, "SAVE AND QUIT TO TITLE")
    return new


def render_singleplayer():
    new = p.new_canvas(0x0d0a1a)
    p.draw_scene(1.0)
    header(p.W, 4, 16)
    fit_text(p.W / 2.0, 8, "SELECT WORLD", 180, 0xfff3b0, 1.4)
    text_field(140, 21, 200, 20, "SEARCH...")
    top, bottom = 49, 210
    list_panel(p.W, top, bottom)
    left, row_w, row_h = 105, 270, 36
    worlds = [
        ("MY SURVIVAL WORLD", "My_Survival (30/12/2026, 14:02)", "Survival, Cheats, Version: 26.3"),
        ("PIXEL CITY", "Pixel_City (29/12/2026, 21:45)", "Creative, Version: 26.3"),
        ("SUNSET ISLES", "Sunset_Isles (28/12/2026, 18:10)", "Survival, Version: 26.3"),
        ("OLD HARDCORE", "Old_Hardcore (20/12/2026, 11:03)", "Hardcore, Version: 26.3"),
    ]
    for i, (name, line, details) in enumerate(worlds):
        y = top + 4 + i * 36
        x = left + 2
        if i == 1:
            row_selected(left, y - 2, row_w, row_h)
        pixel_icon(x, y, 32, ICONS["world"])
        p.pixel_text(x + 35, y + 1, name, 1.15, 0xffffff)
        p.pixel_text(x + 35, y + 12, line, 0.9, 0x808080)
        p.pixel_text(x + 35, y + 21, details, 0.9, 0x808080)
    # Footer buttons.
    cy = p.W / 2.0
    button(cy - 154, 218, 150, "PLAY SELECTED WORLD", hot=True)
    button(cy + 4, 218, 150, "CREATE NEW WORLD")
    button(cy - 154, 242, 71, "EDIT")
    button(cy - 75, 242, 71, "DELETE")
    button(cy + 4, 242, 71, "RE-CREATE")
    button(cy + 83, 242, 71, "BACK")
    return new


def render_multiplayer():
    new = p.new_canvas(0x0d0a1a)
    p.draw_scene(1.0)
    header(p.W, 6, 21)
    fit_text(p.W / 2.0, 12, "PLAY MULTIPLAYER", 190, 0xfff3b0, 1.4)
    top, bottom = 33, 210
    list_panel(p.W, top, bottom)
    left, row_w, row_h = 88, 305, 36
    servers = [
        ("SUNSET SMP", "Pixel sunset survival", "3/20", 0x7bd66b),
        ("PIXEL REALM", "Build in the warm light", "12/50", 0xffd166),
        ("FRIEND'S WORLD", "Invite code only", "1/8", 0xe85864),
    ]
    for i, (name, motd, count, ping) in enumerate(servers):
        y = top + 2 + i * 36
        cy = y + 2
        cx = left + 2
        if i == 1:
            row_selected(left, y, row_w, row_h)
        pixel_icon(cx, cy, 32, ICONS["server"])
        p.pixel_text(cx + 35, cy + 1, name, 1.15, 0xffffff)
        p.pixel_text(cx + 35, cy + 12, motd, 0.9, 0x808080)
        p.pixel_text(cx + 35, cy + 22, "sunset.example:25565", 0.9, 0x808080)
        # Player count and pixel ping bars at the right of the row.
        p.pixel_text(cx + row_w - 4 - 20 - 15 - len(count) * 6, cy + 1, count, 1.0, 0xa0a0a0)
        ix = cx + row_w - 4 - 15
        for b in range(4):
            bh = 2 + b * 1.6
            p.fill(ix + b * 2.5, cy + 8 - bh, 2, bh, ping if b < 3 + (i == 1) else 0x4a4066)
    y = top + 2 + len(servers) * 36
    fit_text(p.W / 2.0, y + 6, "SCANNING FOR GAMES ON YOUR LOCAL NETWORK...", 280, 0xf3ecff, 1.0)
    p.pixel_text(p.W / 2.0 - 24, y + 20, "O O O", 1.0, 0x808080)
    x = 86
    button(x, 218, 100, "JOIN SERVER", hot=True)
    button(x + 104, 218, 100, "DIRECT CONNECTION")
    button(x + 208, 218, 100, "ADD SERVER")
    button(x, 242, 74, "EDIT")
    button(x + 78, 242, 74, "DELETE")
    button(x + 156, 242, 74, "REFRESH")
    button(x + 234, 242, 74, "BACK")
    return new


def main():
    panels = [render_pause(), render_singleplayer(), render_multiplayer()]
    gap = 24 * 2
    width = p.PW
    height = p.PH * len(panels) + gap * (len(panels) - 1)
    dark = [8, 6, 16, 255]
    lines = []
    for pi, panel in enumerate(panels):
        lines.extend(panel)
        if pi + 1 < len(panels):
            lines.extend([[tuple(dark)] * width for _ in range(gap)])
    raw = b"".join(b"\0" + b"".join(bytes(px) for px in line) for line in lines)

    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    out = (Path(sys.argv[1]) if len(sys.argv) > 1
           else Path(__file__).resolve().parents[1] / "docs/media/menus-pixel-preview.png")
    data = (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))
    out.write_bytes(data)
    print(f"wrote {out} ({width}x{height})")


if __name__ == "__main__":
    main()
