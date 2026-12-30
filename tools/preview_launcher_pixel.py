#!/usr/bin/env python3
"""Python preview of the launcher's pixel sunset scene and UI (same constants and geometry as the
`pixel_art` module in `crates/sunset-client/src/android_control_theme.rs`). It is a mock-up of the
look, not a screenshot of the running Android app.

    python3 tools/preview_launcher_pixel.py [out.png]
"""
import math
import struct
import sys
import zlib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from make_brand import FONT, art as tile_art  # noqa: E402

W, H, S = 412, 892, 2
PW, PH = W * S, H * S
canvas = []


def new_canvas(bg=0x0d0a1a):
    global canvas
    row = [((bg >> 16) & 255, (bg >> 8) & 255, bg & 255, 255)] * PW
    canvas = [list(row) for _ in range(PH)]
    return canvas


def blend(x, y, c, a=1.0):
    if a <= 0:
        return
    x, y = int(round(x)), int(round(y))
    if not (0 <= x < PW and 0 <= y < PH):
        return
    r, g, b, _ = canvas[y][x]
    a = max(0.0, min(1.0, a))
    cr, cg, cb = (c >> 16) & 255, (c >> 8) & 255, c & 255
    canvas[y][x] = (round(r + (cr - r) * a), round(g + (cg - g) * a), round(b + (cb - b) * a), 255)


def fill(x, y, w, h, c, a=1.0):
    x0, y0 = max(0, int(round(x * S))), max(0, int(round(y * S)))
    x1, y1 = min(PW, int(round((x + w) * S + 0.5))), min(PH, int(round((y + h) * S + 0.5)))
    if x1 <= x0 or y1 <= y0:
        return
    cr, cg, cb = (c >> 16) & 255, (c >> 8) & 255, c & 255
    if a >= 0.999:
        px = (cr, cg, cb, 255)
        for yy in range(y0, y1):
            row = canvas[yy]
            for xx in range(x0, x1):
                row[xx] = px
    else:
        for yy in range(y0, y1):
            row = canvas[yy]
            for xx in range(x0, x1):
                r, g, b, _ = row[xx]
                row[xx] = (round(r + (cr - r) * a), round(g + (cg - g) * a), round(b + (cb - b) * a), 255)


def rounded(x, y, w, h, r, c, a=1.0):
    for yy in range(max(0, int(y * S)), min(PH, int((y + h) * S + 1))):
        for xx in range(max(0, int(x * S)), min(PW, int((x + w) * S + 1))):
            px, py = xx / S, yy / S
            cx = min(max(px, x + r), x + w - r)
            cy = min(max(py, y + r), y + h - r)
            if (px - cx) ** 2 + (py - cy) ** 2 <= r * r:
                blend(xx, yy, c, a)


def plate(x, y, w, h, r, fill_c, border_c, a=0.95):
    rounded(x, y, w, h, r, border_c, a)
    rounded(x + 1, y + 1, w - 2, h - 2, max(0.0, r - 1), fill_c, a)


def pixel_text(x, y, text, scale, c, a=1.0):
    """Draws `text` with the 5x7 pixel font; `scale` is the dp height of one font pixel."""
    adv = 6.0 * scale
    for i, ch in enumerate(text):
        rows = FONT.get(ch)
        if not rows:
            continue
        for gy, row in enumerate(rows.split('/')):
            for gx, bit in enumerate(row):
                if bit == '1':
                    fill(x + i * adv + gx * scale, y + gy * scale, scale, scale, c, a)


def hashv(a, b):
    x = (a * 374761393 + b * 668265263) & 0xffffffff
    x = ((x ^ (x >> 13)) * 1274126177) & 0xffffffff
    return (x ^ (x >> 16)) & 0xffffffff


def draw_tile(x, y, size, alpha=1.0):
    u = size / 16.0
    rounded(x, y, size, size, u * 3, 0x100a1f, alpha)
    for sx, sy, sw, _sh, hx in tile_art(True):
        if sy in (0, 15):
            continue
        fill(x + sx * u, y + sy * u, sw * u, u + 0.4, int(hx[1:], 16), alpha)


SKY = [0x0d0a1a, 0x160f2e, 0x241046, 0x3a1a5e, 0x552079, 0x7b2a7f, 0xb23a72, 0xe85a63, 0xff8a4c]
SEA = [0x6b2f78, 0x472a7c, 0x33215f, 0x281a52, 0x1a1238]


def draw_scene(veil=1.0, t=1.7):
    px = max(3.0, min(9.0, W / 96.0))
    horizon = round(math.floor(H * 0.68 / px) * px, 3)
    sky_h = horizon
    for i, c in enumerate(SKY):
        fill(0, sky_h * i / 9, W, sky_h / 9 + 0.6, c, veil)
    sea_h = H - horizon
    for i, c in enumerate(SEA):
        fill(0, horizon + sea_h * i / 5, W, sea_h / 5 + 0.6, c, veil)
    # stars
    for ry in range(int(sky_h * 0.42 / (px * 2))):
        for rx in range(int(W / (px * 3))):
            hv = hashv(rx, ry)
            if hv % 11 != 0 and hv % 17 != 0:
                continue
            sx = (rx + 0.2 + (hv % 7) * 0.1) * px * 3
            sy = (ry + 0.4) * px * 2
            if sy > horizon - px * 4:
                continue
            tw = 0.55 + 0.45 * math.sin(t * 1.8 + hv % 32)
            c = 0xc9a6ff if hv % 3 == 0 else 0xf4f2ff
            fill(sx, sy, px, px, c, veil * (0.3 + 0.5 * max(0.0, tw)))
            if hv % 5 == 0:
                fill(sx - px * 0.5, sy + px * 0.4, px * 0.4, px * 0.2, c, veil * 0.3)
                fill(sx + px * 1.1, sy - px * 0.2, px * 0.4, px * 0.2, c, veil * 0.3)

    def cloud(cx, cy, u, alpha, lit, body, shade):
        for ry, ox, rw, top in [(0, -2, 4, True), (1, -4, 8, True), (2, -5, 10, False), (3, -3, 6, False)]:
            fill(cx + ox * u, cy + ry * u, rw * u, u * 0.9, lit if top else body, alpha * veil)
        fill(cx - u, cy + 4 * u, 6 * u, u * 0.8, shade, alpha * veil * 0.85)
        fill(cx - 4 * u, cy + 1.5 * u, 1.4 * u, u * 0.8, lit, alpha * veil * 0.9)
        fill(cx + 2 * u, cy + 0.4 * u, 1.2 * u, u * 0.9, lit, alpha * veil)

    cloud(W + px * 8 - (t * px * 1.1) % (W + px * 60), sky_h * 0.34, px, 1.0, 0xf7a98a, 0x6e3a7e, 0x3b2869)
    cloud(W + px * 12 - (t * px * 0.6 + W * 0.3) % (W + px * 60), sky_h * 0.52, px * 1.35, 0.9, 0xffc0a0, 0x6e3a7e, 0x3b2869)
    cloud(W + px * 10 - (t * px * 0.4 + W * 0.6) % (W + px * 60), sky_h * 0.18, px * 0.8, 0.75, 0xd6b8ff, 0x4b3a86, 0x3b2869)

    # sun
    sun_cx = round(W * 0.76 / px) * px
    sun_r = px * 8.5
    bob = round(math.sin(t * 0.35) * 0.6) * px * 0.5
    for scale, a in [(2.2, 0.05), (1.7, 0.07), (1.3, 0.10)]:
        gw = round(sun_r * scale)
        fill(sun_cx - gw, horizon - gw * 0.8 + bob, gw * 2, gw * 0.8, 0xffb347, a * veil)
    steps = 9
    for row in range(steps):
        r = row + 0.5
        half = math.sqrt(r * (2 * steps - r)) * px
        c = [0xfff3b0, 0xfff3b0, 0xfff3b0, 0xffd166, 0xffd166, 0xffd166, 0xffb347, 0xffb347, 0xff8a5c][row]
        fill(sun_cx - half, horizon - (steps - row) * px + bob, half * 2, px * 0.9, c, veil)

    # reflection and glints
    refl = [0xffd166, 0xff9f5a, 0xe85864, 0x8a3a8a]
    for k in range(9):
        yk = horizon + px * (0.8 + k * 1.45)
        if yk > H - px * 0.4:
            break
        wbar = max(1.2, 9.0 - k * 0.8) * px
        sway = round(math.sin(t * 2.2 + k * 0.9) * 1.1) * px
        gap = 0.0 if k % 2 == 0 else px * 0.9
        fill(sun_cx - wbar * 0.5 + sway, yk, wbar * 0.5 - gap * 0.5, px * 0.62, refl[k % 4], 0.9 * veil)
        if wbar > px * 3:
            fill(sun_cx + gap * 0.5 + sway, yk, wbar * 0.5 - gap * 0.5, px * 0.62, refl[(k + 1) % 4], 0.85 * veil)
    rows = int(sea_h / (px * 1.6))
    wcols = int(W / (px * 4))
    for ry in range(rows):
        for rx in range(wcols):
            hv = hashv(rx + 19, ry + 7)
            if hv % 7 != 0:
                continue
            shift = (math.sin(t * (0.6 + (hv % 5) * 0.2) + rx) * 0.5 + 0.5) * px * 0.8
            fill(rx * px * 4 + shift, horizon + sea_h * (ry + 0.6) / rows, px * (1.0 + hv % 3), px * 0.45,
                 0x9a86ff if hv % 2 == 0 else 0xff9f8a, 0.34 * veil)

    # palm island
    icx = round(W * 0.16 / px) * px
    col = 0x150f2e
    fill(icx - 11 * px, horizon - px * 0.9, 22 * px, px * 0.9, col, veil)
    fill(icx - 8 * px, horizon - px * 1.8, 16 * px, px * 0.9, col, veil)
    fill(icx - 4 * px, horizon - px * 2.6, 8 * px, px * 0.8, col, veil)
    bx = icx - px
    ty = horizon - 13 * px
    for i in range(11):
        fill(bx + (px if i > 6 else 0.0), horizon - (i + 2.6) * px, px, px + 0.3, col, veil)
    for ox, oy, bw, bh in [(-5, 0, 5, 1), (1, 0, 5, 1), (-4, 1, 4, 1), (1, 1, 4, 1), (-3, -1, 3, 1), (1, -1, 3, 1)]:
        fill(bx + px + ox * px, ty + oy * px, bw * px, bh * px, col, veil)
    fill(bx + px - 0.5 * px, ty - 1.4 * px, px, 1.4 * px, col, veil)
    for i in range(7):
        fill(icx + 5 * px, horizon - (i + 2.2) * px, px * 0.8, px + 0.2, col, veil)
    fill(icx + 2.5 * px, horizon - 9.4 * px, 2.5 * px, px * 0.8, col, veil)
    fill(icx + 5.4 * px, horizon - 9.4 * px, 2.5 * px, px * 0.8, col, veil)

    # hills
    hx = W * 0.86
    for ox, oh, ow in [(-14, 1, 28), (-10, 2.6, 20), (-6, 4.2, 12), (-2, 5.5, 5)]:
        fill(hx + ox * px, horizon - oh * px, ow * px, oh * px + 0.4, 0x2a1a4c, veil)

    # birds
    for i in range(6):
        phase = i * 0.7
        bxv = W * 0.4 + max(0.0, (t * px * 1.8 + phase * px * 4) % (W * 0.55))
        by = sky_h * 0.3 + math.sin(i * 1.3 + t * 0.4 + phase) * px * 2.2
        u = px * 0.75
        flap = math.sin(t * 5 + phase) > 0
        pts = [(-2, 0), (-1, 1), (0, 0.6), (1, 1), (2, 0)] if flap else [(-2, -1), (-1, 0), (0, 0.6), (1, 0), (2, -1)]
        for ox, oy in pts:
            fill(bxv + ox * u, by + oy * u, u, u, 0x1a1238, 0.85 * veil)


def render_launcher():
    new_canvas(0x0d0a1a)
    draw_scene(1.0)
    rounded(184, 56, 1, H - 68, 0, 0x3a2f5e, 0.9)
    draw_tile(18, 12, 28)
    pixel_text(54, 12, "SUNSET", 3.2, 0xf3ecff)
    pixel_text(54, 32, "0.9.0", 1.7, 0x9aa1bd)
    plate(W - 150, 11, 132, 36, 18, 0x231a40, 0x3a2f5e, 0.97)
    fill(W - 142, 18, 24, 22, 0x6f58d9, 0.9)
    pixel_text(W - 108, 24, "STEVE", 1.9, 0xf3ecff)
    for i, c in enumerate([0x6f58d9, 0xb23a72, 0xe85a63, 0xff8a4c, 0xffb347]):
        seg = W / 5
        fill(i * seg, 54, seg + 0.5, 2.0, c, 0.85)
    for i, label in enumerate(["PLAY", "MODS", "PACKS", "SHADERS", "FILES", "SETTINGS"]):
        y = 68 + i * 46
        if i == 0:
            plate(10, y, 164, 38, 12, 0x4c3a8a, 0x9a86ff, 0.94)
        pixel_text(26, y + 15, label, 2.2, 0xf3ecff if i == 0 else 0xb9a9d9)
    plate(200, 76, W - 218, 176, 18, 0x1b1435, 0x3a2f5e, 0.92)
    pixel_text(216, 96, "MINECRAFT 26.3", 2.1, 0xffb347)
    pixel_text(216, 124, "SURVIVAL READY", 1.9, 0xb9a9d9)
    rounded(216, 158, 150, 44, 14, 0xff8a4c, 0.97)
    rounded(216, 158, 150, 20, 10, 0xffb347, 0.6)
    pixel_text(250, 176, "PLAY", 2.8, 0x1c0f2e)
    plate(378, 158, 128, 44, 14, 0x231a40, 0x3a2f5e, 0.95)
    pixel_text(394, 176, "PROFILE", 2.0, 0xf3ecff)
    plate(200, 280, W - 218, 140, 18, 0x1b1435, 0x3a2f5e, 0.9)
    pixel_text(216, 302, "PIXEL SCENE", 2.1, 0xffb347)
    pixel_text(216, 330, "DRAWN IN CODE", 1.8, 0xb9a9d9)
    pixel_text(216, 358, "SUN - SEA - PALM", 1.8, 0x9a86ff)
    return [row[:] for row in canvas]


def pixel_button(x, y, w, h, active=True, highlighted=False):
    """Same layout and colours as the Rust `pixel_button` in ui/sunset.rs."""
    px = max(1.0, min(3.0, round(h / 20.0)))
    if not active:
        border, plate, top, shade = 0x0d0a1e, 0x1d1834, 0x2a2448, 0x161230
    elif highlighted:
        border, plate, top, shade = 0x3a1030, 0xff8a4c, 0xffc15c, 0xe85864
    else:
        border, plate, top, shade = 0x120b26, 0x221a44, 0x3a2f6e, 0x17112e
    iw, ih = max(0.0, w - 2 * px), max(0.0, h - 2 * px)
    fill(x, y, w, h, border)
    fill(x + px, y + px, iw, ih, plate)
    if iw > 0 and ih > 0:
        fill(x + px, y + px, iw, px, top)
        fill(x + px, y + px, px, ih, top)
        fill(x + px, y + h - 2 * px, iw, px, shade)
        fill(x + w - 2 * px, y + px, px, ih, shade)
        if active and highlighted and w >= 60 and ih >= 2 * px:
            ss = px * 2
            fill(x + w - ss - 2 * px, y + (h - ss) / 2, ss, ss, 0xfff3b0)


def render_title_menu():
    """Mock of the in-game title screen: pixel sunset scene, SUNSET wordmark, pixel buttons."""
    new_canvas(0x0d0a1a)
    draw_scene(1.0)
    cx = W / 2
    # logo + drop shadow
    total = 6 * 6 * 4.5 - 4.5
    for off, col in [(3.0, 0x1a0c2e), (0.0, 0xfff3b0)]:
        pixel_text(cx - total / 2 + off, 34 + off, "SUNSET", 4.5, col)
    pixel_text(cx + 14, 64, "PIXEL SUNSET!", 2.0, 0xffff55)
    buttons = [("SINGLEPLAYER", True), ("MULTIPLAYER", False), ("MINECRAFT REALMS", False),
               ("OPTIONS...", False), ("QUIT GAME", False)]
    y = 104
    for label, hot in buttons:
        if label == "OPTIONS...":
            y += 14
        pixel_button(cx - 100, y, 200, 20, True, hot)
        pixel_text(cx - (len(label) * 6 * 1.8) / 2, y + 7, label, 1.8,
                   0x1c0f2e if hot else 0xf3ecff)
        y += 24
    pixel_text(2, H - 12, "SUNSET 26.3 (RUST)", 1.4, 0xf3ecff)
    pixel_text(cx - 48, H - 12, "COPYRIGHT MOJANG AB", 1.4, 0xf3ecff)
    return [row[:] for row in canvas]


def render_intro():
    new_canvas(0x0d0a1a)
    fill(0, 0, W, H, 0x0f0c20, 0.97)
    draw_scene(0.9)
    cx, cy = W * 0.5, H * 0.37
    ring_r = 66 * 0.64
    rounded(cx - ring_r, cy - ring_r, ring_r * 2, ring_r * 2, ring_r * 0.36, 0x9a7bff, 0.12)
    fill(cx - 60, cy - 60, 120, 120, 0xff8a4c, 0.07)
    draw_tile(cx - 29, cy - 29, 58)
    ty = cy + 66 * 0.68
    plate_w = min(420, max(230, W * 0.66))
    rounded(cx - plate_w / 2, ty - 14, plate_w, 112, 18, 0x0f0a20, 0.55)
    pixel_text(cx - 96, ty + 8, "SUNSET", 5.2, 0xf3ecff)
    pixel_text(cx - 112, ty + 48, "RUST EDITION - ANDROID LAUNCHER", 1.3, 0xb9a9d9)
    rounded(cx - 90, ty + 64, 180, 6, 3, 0x2b2350)
    rounded(cx - 90, ty + 64, 110, 6, 3, 0x9a7bff)
    pixel_text(cx - 70, ty + 82, "INITIALIZING 61", 1.4, 0x9aa1bd)
    return [row[:] for row in canvas]


def main():
    a = render_launcher()
    b = render_intro()
    c = render_title_menu()
    gap = 24 * S
    width = PW * 3 + gap * 2
    pixels = []
    dark = (8, 6, 16, 255)
    for y in range(PH):
        pixels.append(a[y] + [dark] * gap + b[y] + [dark] * gap + c[y])
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parents[1] / 'docs/media/launcher-pixel-preview.png'
    raw = b''.join(b'\0' + b''.join(bytes(p) for p in line) for line in pixels)
    def chunk(kind, data):
        return struct.pack('>I', len(data)) + kind + data + struct.pack('>I', zlib.crc32(kind + data))
    data = (b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', width, PH, 8, 6, 0, 0, 0))
            + chunk(b'IDAT', zlib.compress(raw, 9)) + chunk(b'IEND', b''))
    out.write_bytes(data)
    print(f'wrote {out} ({width}x{PH})')


if __name__ == '__main__':
    main()
