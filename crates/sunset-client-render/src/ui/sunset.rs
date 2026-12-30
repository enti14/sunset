//! Sunset's part of ui.rs, out of Sunset's file (tools/sunset/move_out.py): what Sunset
//! adds there lives here, so a sync with Sunset meets only the `mod` line.
#![allow(clippy::wildcard_imports)]

#[allow(unused_imports)]
use super::*;

/// Sunset's low-budget skin (`assets/sunset/skin.json`, packaging/lowbudget): how many takes
/// of each button it drew (`widget/button_1`...), and the writing on a pressed one (RGB, 0: none).
pub(super) static BUTTON_TAKES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);

pub(super) static PRESSED_LABEL: std::sync::atomic::AtomicU32 =
    std::sync::atomic::AtomicU32::new(0);

pub fn load_skin(root: &sunset_assets::resource_source::ResourceSource) {
    use std::sync::atomic::Ordering::Relaxed;
    let skin: serde_json::Value = root
        .read("assets/sunset/skin.json")
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    let takes = skin["button_takes"].as_u64().unwrap_or(1).clamp(1, 16) as u32;
    BUTTON_TAKES.store(takes, Relaxed);
    let label = skin["pressed_label"]
        .as_str()
        .and_then(|s| u32::from_str_radix(s.trim_start_matches('#'), 16).ok());
    PRESSED_LABEL.store(label.map_or(0, |rgb| rgb | 0xff00_0000), Relaxed);
}

/// The take of a button `sprite` drawn at `x, y`: a skin draws its buttons several times over, and
/// a button keeps its take where it stands.
pub fn button_take(sprite: &str, x: i32, y: i32) -> String {
    let takes = BUTTON_TAKES.load(std::sync::atomic::Ordering::Relaxed);
    if takes <= 1 {
        return sprite.to_owned();
    }
    let mut h = (x as u32).wrapping_mul(0x9e37_79b9) ^ (y as u32).wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    match (h.wrapping_mul(0x2c1b_3c6d) >> 9) % takes {
        0 => sprite.to_owned(),
        k => format!("{sprite}_{k}"),
    }
}

thread_local! {
    /// The room kept free at the left of the button being drawn (`focused_button_padded`).
    static LEFT_ROOM: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) };
}

/// The room the button being drawn keeps at its left, out of its label's way.
pub(super) fn left_room() -> f32 {
    LEFT_ROOM.with(std::cell::Cell::get)
}

/// `focused_button` with `left_padding` GUI pixels at its left that its label keeps out of (the
/// face on a skin's button).
#[allow(clippy::too_many_arguments)]
pub(crate) fn focused_button_padded(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    rect: [f32; 4],
    label: &Text,
    active: bool,
    hover: bool,
    focused: bool,
    left_padding: f32,
) {
    let kept = LEFT_ROOM.with(|room| room.replace(left_padding));
    focused_button(batch, atlas, rect, label, active, hover, focused);
    LEFT_ROOM.with(|room| room.set(kept));
}

/// The writing on a pressed button when the skin darkens it (0xRRGGBB).
pub fn pressed_label() -> Option<u32> {
    match PRESSED_LABEL.load(std::sync::atomic::Ordering::Relaxed) {
        0 => None,
        argb => Some(argb & 0x00ff_ffff),
    }
}

// ---- Pixel sunset look for the game's menus (Sunset): the title screen, world lists,
// world creation, multiplayer, options and the pause menu draw a pixel-art sunset behind
// their widgets and step-cut pixel buttons instead of vanilla's stone texture. ----

fn menu_seconds() -> f32 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_secs_f32()
}

fn hash_u32(a: u32, b: u32) -> u32 {
    let mut x = a
        .wrapping_mul(374_761_393)
        .wrapping_add(b.wrapping_mul(668_265_263));
    x = (x ^ (x >> 13)).wrapping_mul(1_274_126_177);
    x ^ (x >> 16)
}

/// A 0xRRGGBB colour as a HUD colour with `alpha` (0..=1).
fn col(c: u32, alpha: f32) -> u32 {
    rgba(
        ((c >> 16) & 0xff) as u8,
        ((c >> 8) & 0xff) as u8,
        (c & 0xff) as u8,
        (alpha.clamp(0.0, 1.0) * 255.0) as u8,
    )
}

/// `widget/button`, `widget/button_highlighted` or `widget/button_disabled`, with an optional
/// low-budget skin take number: the button state as `(active, highlighted)`.
fn button_state(sprite: &str) -> Option<(bool, bool)> {
    let mut state = sprite.strip_prefix("widget/button")?;
    if let Some((head, tail)) = state.rsplit_once('_')
        && !tail.is_empty()
        && tail.chars().all(|c| c.is_ascii_digit())
    {
        state = head;
    }
    match state {
        "" => Some((true, false)),
        "_highlighted" => Some((true, true)),
        "_disabled" => Some((false, false)),
        _ => None,
    }
}

/// A menu button in the pixel sunset style: square corners, a dark pixel outline, a banded
/// plate with a light top-left edge and a shaded bottom-right edge; pointed at or focused it
/// turns sunset orange and shows a small pixel sun at its right.
#[allow(clippy::too_many_arguments)]
pub fn pixel_button(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    active: bool,
    highlighted: bool,
    tint: u32,
) {
    let a = (((tint >> 24) & 0xff) as f32) / 255.0;
    if a <= 0.0 || w <= 0.0 || h <= 0.0 {
        return;
    }
    let px = (h / 20.0).round().clamp(1.0, 3.0);
    let (border, fill, top, shade) = if !active {
        (0x0d0a1e, 0x1d1834, 0x2a2448, 0x161230)
    } else if highlighted {
        (0x3a1030, 0xff8a4c, 0xffc15c, 0xe85864)
    } else {
        (0x120b26, 0x221a44, 0x3a2f6e, 0x17112e)
    };
    let inner_w = (w - 2.0 * px).max(0.0);
    let inner_h = (h - 2.0 * px).max(0.0);
    batch.fill(atlas, x, y, w, h, col(border, a));
    batch.fill(atlas, x + px, y + px, inner_w, inner_h, col(fill, a));
    if inner_w > 0.0 && inner_h > 0.0 {
        batch.fill(atlas, x + px, y + px, inner_w, px, col(top, a));
        batch.fill(atlas, x + px, y + px, px, inner_h, col(top, a));
        batch.fill(atlas, x + px, y + h - 2.0 * px, inner_w, px, col(shade, a));
        batch.fill(atlas, x + w - 2.0 * px, y + px, px, inner_h, col(shade, a));
        if active && highlighted && w >= 60.0 && inner_h >= 2.0 * px {
            let s = px * 2.0;
            batch.fill(
                atlas,
                x + w - s - 2.0 * px,
                y + (h - s) / 2.0,
                s,
                s,
                col(0xfff3b0, a),
            );
        }
    }
}

/// The pixel-art masks of Sunset's icons: 9×9 cells, `.` transparent.
fn pixel_icon_art(name: &str) -> Option<[&'static str; 9]> {
    Some(match name {
        "pause_menu/bug" | "bug" => [
            "..#...#..",
            "...#.#...",
            ".ooooooo.",
            "ooyoooyoo",
            "ooooooooo",
            "ooyoooyoo",
            ".ooooooo.",
            ".#.#.#.#.",
            "#..#.#..#",
        ],
        "pause_menu/social_interactions" | "social" => [
            ".#######.",
            "#wwwwwww#",
            "#w#w#w#w#",
            "#wwwwwww#",
            ".#######.",
            "..#......",
            ".#.......",
            ".........",
            ".........",
        ],
        "friends/friends" | "friends" => [
            ".www.ooo.",
            ".www.ooo.",
            ".www.ooo.",
            "wwwww.ooo",
            "wwwww.ooo",
            "wwwww.ooo",
            ".........",
            ".........",
            ".........",
        ],
        "pause_menu/player_reporting" | "report" => [
            ".yyyyyyy.",
            "yyyyyyyyy",
            "yyyyryyyy",
            "yyyyryyyy",
            "yyyyryyyy",
            "yyyyyyyyy",
            ".yyyryyy.",
            "..yyyyy..",
            "...yyy...",
        ],
        "icon/language" | "language" | "server" => [
            "..bbbbb..",
            ".b#bbb#b.",
            "bb#b#b#bb",
            "bbbb#bbbb",
            "bbbb#bbbb",
            "bbbb#bbbb",
            "bb#b#b#bb",
            ".b#bbb#b.",
            "..bbbbb..",
        ],
        "icon/accessibility" | "accessibility" => [
            "....o....",
            "....o....",
            "ooooooooo",
            "....o....",
            "....o....",
            "...o.o...",
            "..o...o..",
            ".o.....o.",
            ".........",
        ],
        "world" => [
            ".ggggggg.",
            "ggggggggg",
            "ggggggggg",
            "ggggggggg",
            "ddddddddd",
            "ddddddddd",
            "ddddddddd",
            ".ddddddd.",
            "..ddddd..",
        ],
        _ => return None,
    })
}

/// Draws one of Sunset's pixel icons (`pause_menu/*`, `friends/friends`, `icon/*`,
/// `world`, `server`) as pixel art at `x, y` with `size` pixels; false for any other
/// sprite, which the caller draws as usual. `hot` brightens the colours while its
/// button is pointed at or focused.
pub fn pixel_icon(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    name: &str,
    x: f32,
    y: f32,
    size: f32,
    hot: bool,
) -> bool {
    let Some(art) = pixel_icon_art(name) else {
        return false;
    };
    let cell = size / 9.0;
    for (ry, row) in art.iter().enumerate() {
        for (cx, ch) in row.bytes().enumerate() {
            let c = match ch {
                b'#' => 0x120b26,
                b'w' => {
                    if hot {
                        0xffffff
                    } else {
                        0xfff3b0
                    }
                }
                b'y' => {
                    if hot {
                        0xfff3b0
                    } else {
                        0xffd166
                    }
                }
                b'o' => {
                    if hot {
                        0xffc15c
                    } else {
                        0xff8a4c
                    }
                }
                b'r' => 0xe85864,
                b'b' => 0x8a86ff,
                b'g' => 0x7bd66b,
                b'd' => 0xa9634a,
                _ => continue,
            };
            batch.fill(
                atlas,
                x + cx as f32 * cell,
                y + ry as f32 * cell,
                cell + 0.15,
                cell + 0.15,
                col(c, 1.0),
            );
        }
    }
    true
}

/// A world or server list's default icon (`world`, `server`) as pixel art, centred
/// in `size` pixels; false when `name` is not one of them.
pub fn pixel_menu_icon(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    name: &str,
    x: f32,
    y: f32,
    size: f32,
) -> bool {
    matches!(name, "world" | "server") && pixel_icon(batch, atlas, name, x, y, size, false)
}

/// The pixel sunset panel behind list screens (Select World, Play Multiplayer, the
/// options lists): a dark indigo panel with scanlines, a dark pixel outline and a
/// sunset-tone bunting trim along its top edge.
pub fn pixel_list_background(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    top: f32,
    bottom: f32,
    in_world: bool,
) {
    let w = batch.width;
    let h = bottom - top;
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let a = if in_world { 0.86 } else { 0.72 };
    batch.fill(atlas, 0.0, top, w, h, col(0x0f0a22, a));
    let shade = if in_world { 0.22 } else { 0.32 };
    let mut y = top + 8.0;
    while y < bottom - 4.0 {
        batch.fill(atlas, 0.0, y, w, 1.0, col(0x241a4c, shade));
        y += 8.0;
    }
    // Top trim: dark edge, purple inner line, then the pixel sunset bunting.
    batch.fill(atlas, 0.0, top, w, 2.0, col(0x080614, 0.95));
    batch.fill(atlas, 0.0, top + 2.0, w, 1.0, col(0x3a1a5e, 0.9));
    const BUNTING: [u32; 5] = [0xfff3b0, 0xffd166, 0xff8a4c, 0xe85864, 0x7b2a7f];
    let mut x = 0.0;
    let mut i = 0usize;
    while x < w {
        let seg = (w - x).min(12.0);
        batch.fill(
            atlas,
            x,
            top + 3.0,
            seg - 1.0,
            2.0,
            col(BUNTING[i % 5], 0.85),
        );
        x += 12.0;
        i += 1;
    }
    // Bottom trim.
    batch.fill(atlas, 0.0, bottom - 4.0, w, 1.0, col(0x3a1a5e, 0.9));
    batch.fill(atlas, 0.0, bottom - 3.0, w, 3.0, col(0x080614, 0.95));
}

/// A centred pixel plaque behind a menu screen's title (`y` top, `h` high): a dark
/// indigo plate with a pixel outline, a sunset colour band along its bottom and a
/// small stepped pixel sun at each side. The caller draws the title text on it.
pub fn pixel_header(batch: &mut HudBatch, atlas: &HudAtlas, w: f32, y: f32, h: f32) {
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let bw = (w - 24.0).clamp(120.0, 232.0);
    let x = ((w - bw) * 0.5).floor();
    batch.fill(atlas, x + 2.0, y + 2.0, bw, h, col(0x080614, 0.5));
    batch.fill(atlas, x, y, bw, h, col(0x0a0718, 0.96));
    batch.fill(atlas, x + 2.0, y + 2.0, bw - 4.0, h - 4.0, col(0x1c1338, 0.94));
    batch.fill(atlas, x + 2.0, y + 2.0, bw - 4.0, 2.0, col(0x3a1f66, 0.95));
    batch.fill(atlas, x + 2.0, y + h - 4.0, bw - 4.0, 2.0, col(0x120b26, 0.95));
    // Sunset colour band inside the bottom edge.
    const BAND: [u32; 5] = [0xfff3b0, 0xffd166, 0xff8a4c, 0xe85864, 0x7b2a7f];
    let inner = bw - 4.0;
    if inner > 0.0 {
        let mut bx = x + 2.0;
        for (i, c) in BAND.iter().enumerate() {
            let end = x + 2.0 + (inner * (i + 1) as f32 / 5.0).round();
            if end > bx {
                batch.fill(atlas, bx, y + h - 5.0, end - bx, 2.0, col(*c, 0.95));
                bx = end;
            }
        }
    }
    // Small stepped pixel suns at the plaque's left and right.
    const SUN: [&str; 5] = ["..#..", ".yyy.", "#yyy#", ".yyy.", "..#.."];
    let cell = ((h - 8.0) / 5.0).floor().clamp(1.0, 2.0);
    let s = cell * 5.0;
    let sy = y + ((h - 6.0 - s) * 0.5).floor().max(1.0);
    for sx in [x + 6.0, x + bw - 6.0 - s] {
        for (ry, row) in SUN.iter().enumerate() {
            for (cx, ch) in row.bytes().enumerate() {
                let c = match ch {
                    b'y' => 0xffd166,
                    b'#' => 0xff8a4c,
                    _ => continue,
                };
                batch.fill(
                    atlas,
                    sx + cx as f32 * cell,
                    sy + ry as f32 * cell,
                    cell + 0.1,
                    cell + 0.1,
                    col(c, 1.0),
                );
            }
        }
    }
    // Pixel studs at the plaque's outer corners.
    for (px, py) in [(x, y), (x + bw - 2.0, y), (x, y + h - 2.0), (x + bw - 2.0, y + h - 2.0)] {
        batch.fill(atlas, px, py, 2.0, 2.0, col(0xff8a4c, 0.95));
    }
}

/// The pixel selection frame of a list row (world or server): a sunset-orange pixel
/// outline around a dark indigo plate.
pub fn pixel_row_selected(batch: &mut HudBatch, atlas: &HudAtlas, x: f32, y: f32, w: f32, h: f32) {
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    batch.fill(atlas, x, y, w, h, col(0xff8a4c, 0.95));
    batch.fill(atlas, x + 2.0, y + 2.0, w - 4.0, h - 4.0, col(0x1c1338, 0.92));
    batch.fill(atlas, x + 2.0, y + 2.0, w - 4.0, 1.0, col(0xffc15c, 0.9));
}

/// Draws `sprite` in the pixel style when it is a vanilla button sprite; false for any other
/// sprite, which the caller draws as usual.
pub fn pixel_button_sprite(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    sprite: &str,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    tint: u32,
) -> bool {
    match button_state(sprite) {
        Some((active, highlighted)) => {
            pixel_button(batch, atlas, x, y, w, h, active, highlighted, tint);
            true
        }
        None => false,
    }
}

#[allow(clippy::too_many_arguments)]
fn pixel_cloud(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    cx: f32,
    cy: f32,
    u: f32,
    alpha: f32,
    lit: u32,
    body: u32,
    shade: u32,
) {
    for (ry, ox, rw, top) in [
        (0.0f32, -2.0f32, 4.0f32, true),
        (1.0, -4.0, 8.0, true),
        (2.0, -5.0, 10.0, false),
        (3.0, -3.0, 6.0, false),
    ] {
        batch.fill(
            atlas,
            cx + ox * u,
            cy + ry * u,
            rw * u,
            u * 0.9,
            col(if top { lit } else { body }, alpha),
        );
    }
    batch.fill(atlas, cx - u, cy + 4.0 * u, 6.0 * u, u * 0.8, col(shade, alpha * 0.85));
    batch.fill(atlas, cx - 4.0 * u, cy + 1.5 * u, 1.4 * u, u * 0.8, col(lit, alpha * 0.9));
    batch.fill(atlas, cx + 2.0 * u, cy + 0.4 * u, 1.2 * u, u * 0.9, col(lit, alpha));
}

/// The pixel sunset scene for the game's menu screens, across `x, y, w, h` (GUI pixels):
/// banded sky and sea, twinkling stars, drifting pixel clouds, a stepped sun with its
/// reflection, sea glints, a palm island, hills and flying birds. In a world the scene is
/// darkened like vanilla's translucent in-world menu background.
pub fn pixel_menu_background(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    in_world: bool,
) {
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let t = menu_seconds();
    let px = (w.min(h) / 96.0).clamp(2.0, 6.0);
    const SKY: [u32; 9] = [
        0x0d0a1a, 0x160f2e, 0x241046, 0x3a1a5e, 0x552079, 0x7b2a7f, 0xb23a72, 0xe85a63, 0xff9a4c,
    ];
    const SEA: [u32; 5] = [0x6b2f78, 0x472a7c, 0x33215f, 0x281a52, 0x1a1238];
    let horizon = ((y + h * 0.68) / px).floor() * px;
    let sky_h = (horizon - y).max(1.0);
    let sea_h = (y + h - horizon).max(1.0);
    for (i, c) in SKY.iter().enumerate() {
        batch.fill(atlas, x, y + sky_h * i as f32 / 9.0, w, sky_h / 9.0 + 0.6, col(*c, 1.0));
    }
    for (i, c) in SEA.iter().enumerate() {
        batch.fill(
            atlas,
            x,
            horizon + sea_h * i as f32 / 5.0,
            w,
            sea_h / 5.0 + 0.6,
            col(*c, 1.0),
        );
    }
    // Stars.
    let star_rows = (sky_h * 0.42 / (px * 2.0)).floor().max(0.0) as u32;
    let star_cols = (w / (px * 3.0)).floor().max(0.0) as u32;
    for ry in 0..star_rows {
        for rx in 0..star_cols {
            let hv = hash_u32(rx, ry);
            if hv % 11 != 0 && hv % 17 != 0 {
                continue;
            }
            let sx = x + (rx as f32 + 0.2 + (hv % 7) as f32 * 0.1) * px * 3.0;
            let sy = y + (ry as f32 + 0.4) * px * 2.0;
            if sy > horizon - px * 4.0 {
                continue;
            }
            let tw = 0.55 + 0.45 * (t * 1.8 + (hv % 32) as f32).sin();
            let c = if hv % 3 == 0 { 0xc9a6ff } else { 0xf4f2ff };
            batch.fill(atlas, sx, sy, px, px, col(c, 0.3 + 0.5 * tw.max(0.0)));
            if hv % 5 == 0 {
                batch.fill(atlas, sx - px * 0.5, sy + px * 0.4, px * 0.4, px * 0.2, col(c, 0.3));
                batch.fill(atlas, sx + px * 1.1, sy - px * 0.2, px * 0.4, px * 0.2, col(c, 0.3));
            }
        }
    }
    // Clouds.
    let cloud_span = w + px * 60.0;
    pixel_cloud(
        batch,
        atlas,
        x + w + px * 8.0 - (t * px * 1.1) % cloud_span,
        y + sky_h * 0.34,
        px,
        1.0,
        0xf7a98a,
        0x6e3a7e,
        0x3b2869,
    );
    pixel_cloud(
        batch,
        atlas,
        x + w + px * 12.0 - (t * px * 0.6 + w * 0.3) % cloud_span,
        y + sky_h * 0.52,
        px * 1.35,
        0.9,
        0xffc0a0,
        0x6e3a7e,
        0x3b2869,
    );
    pixel_cloud(
        batch,
        atlas,
        x + w + px * 10.0 - (t * px * 0.4 + w * 0.6) % cloud_span,
        y + sky_h * 0.18,
        px * 0.8,
        0.75,
        0xd6b8ff,
        0x4b3a86,
        0x3b2869,
    );
    // Sun and its glow.
    let sun_cx = x + ((w * 0.76) / px).round() * px;
    let sun_r = px * 8.5;
    let bob = ((t * 0.35).sin() * 0.6).round() * px * 0.5;
    for (scale, a) in [(2.2f32, 0.05f32), (1.7, 0.07), (1.3, 0.10)] {
        let gw = (sun_r * scale).round();
        batch.fill(atlas, sun_cx - gw, horizon - gw * 0.8 + bob, gw * 2.0, gw * 0.8, col(0xffb347, a));
    }
    const SUN_ROWS: [u32; 9] = [
        0xfff3b0, 0xfff3b0, 0xfff3b0, 0xffd166, 0xffd166, 0xffd166, 0xffb347, 0xffb347, 0xff8a5c,
    ];
    for (row, c) in SUN_ROWS.iter().enumerate() {
        let r = row as f32 + 0.5;
        let half = (r * (18.0 - r)).max(0.0).sqrt() * px;
        batch.fill(
            atlas,
            sun_cx - half,
            horizon - (9.0 - row as f32) * px + bob,
            half * 2.0,
            px * 0.9,
            col(*c, 1.0),
        );
    }
    // Reflection bars and sea glints.
    const REFL: [u32; 4] = [0xffd166, 0xff9f5a, 0xe85864, 0x8a3a8a];
    for k in 0..9usize {
        let yk = horizon + px * (0.8 + k as f32 * 1.45);
        if yk > y + h - px * 0.4 {
            break;
        }
        let wbar = (9.0 - k as f32 * 0.8).max(1.2) * px;
        let sway = (t * 2.2 + k as f32 * 0.9).sin().round() * px;
        let gap = if k % 2 == 0 { 0.0 } else { px * 0.9 };
        batch.fill(
            atlas,
            sun_cx - wbar * 0.5 + sway,
            yk,
            wbar * 0.5 - gap * 0.5,
            px * 0.62,
            col(REFL[k % 4], 0.9),
        );
        if wbar > px * 3.0 {
            batch.fill(
                atlas,
                sun_cx + gap * 0.5 + sway,
                yk,
                wbar * 0.5 - gap * 0.5,
                px * 0.62,
                col(REFL[(k + 1) % 4], 0.85),
            );
        }
    }
    let glint_rows = (sea_h / (px * 1.6)).floor().max(0.0) as u32;
    let glint_cols = (w / (px * 4.0)).floor().max(0.0) as u32;
    for ry in 0..glint_rows {
        for rx in 0..glint_cols {
            let hv = hash_u32(rx + 19, ry + 7);
            if hv % 7 != 0 {
                continue;
            }
            let shift = ((t * (0.6 + (hv % 5) as f32 * 0.2) + rx as f32).sin() * 0.5 + 0.5) * px * 0.8;
            let wy = horizon + sea_h * (ry as f32 + 0.6) / glint_rows as f32;
            let c = if hv % 2 == 0 { 0x9a86ff } else { 0xff9f8a };
            batch.fill(
                atlas,
                x + rx as f32 * px * 4.0 + shift,
                wy,
                px * (1.0 + (hv % 3) as f32),
                px * 0.45,
                col(c, 0.34),
            );
        }
    }
    // Palm island.
    let icx = x + ((w * 0.16) / px).round() * px;
    let dark = 0x150f2e;
    batch.fill(atlas, icx - 11.0 * px, horizon - px * 0.9, 22.0 * px, px * 0.9, col(dark, 1.0));
    batch.fill(atlas, icx - 8.0 * px, horizon - px * 1.8, 16.0 * px, px * 0.9, col(dark, 1.0));
    batch.fill(atlas, icx - 4.0 * px, horizon - px * 2.6, 8.0 * px, px * 0.8, col(dark, 1.0));
    let trunk_x = icx - px;
    let top_y = horizon - 13.0 * px;
    for i in 0..11 {
        let lean = if i > 6 { px } else { 0.0 };
        batch.fill(atlas, trunk_x + lean, horizon - (i as f32 + 2.6) * px, px, px + 0.3, col(dark, 1.0));
    }
    let crown_x = trunk_x + px;
    for (ox, oy, bw, bh) in [
        (-5.0f32, 0.0f32, 5.0f32, 1.0f32),
        (1.0, 0.0, 5.0, 1.0),
        (-4.0, 1.0, 4.0, 1.0),
        (1.0, 1.0, 4.0, 1.0),
        (-3.0, -1.0, 3.0, 1.0),
        (1.0, -1.0, 3.0, 1.0),
    ] {
        batch.fill(atlas, crown_x + ox * px, top_y + oy * px, bw * px, bh * px, col(dark, 1.0));
    }
    batch.fill(atlas, crown_x - 0.5 * px, top_y - 1.4 * px, px, 1.4 * px, col(dark, 1.0));
    for i in 0..7 {
        batch.fill(atlas, icx + 5.0 * px, horizon - (i as f32 + 2.2) * px, px * 0.8, px + 0.2, col(dark, 1.0));
    }
    batch.fill(atlas, icx + 2.5 * px, horizon - 9.4 * px, 2.5 * px, px * 0.8, col(dark, 1.0));
    batch.fill(atlas, icx + 5.4 * px, horizon - 9.4 * px, 2.5 * px, px * 0.8, col(dark, 1.0));
    // Hills on the right.
    let hx = x + w * 0.86;
    for (ox, oh, ow) in [
        (-14.0f32, 1.0f32, 28.0f32),
        (-10.0, 2.6, 20.0),
        (-6.0, 4.2, 12.0),
        (-2.0, 5.5, 5.0),
    ] {
        batch.fill(atlas, hx + ox * px, horizon - oh * px, ow * px, oh * px + 0.4, col(0x2a1a4c, 1.0));
    }
    // Birds.
    for i in 0..6 {
        let phase = i as f32 * 0.7;
        let bx = x + w * 0.4 + (t * px * 1.8 + phase * px * 4.0) % (w * 0.55).max(1.0);
        let by = y + sky_h * 0.3 + (phase * 1.3 + t * 0.4 + phase).sin() * px * 2.2;
        let u = px * 0.75;
        let up = (t * 5.0 + phase).sin() > 0.0;
        let pts: [(f32, f32); 5] = if up {
            [(-2.0, 0.0), (-1.0, 1.0), (0.0, 0.6), (1.0, 1.0), (2.0, 0.0)]
        } else {
            [(-2.0, -1.0), (-1.0, 0.0), (0.0, 0.6), (1.0, 0.0), (2.0, -1.0)]
        };
        for (ox, oy) in pts {
            batch.fill(atlas, bx + ox * u, by + oy * u, u, u, col(0x1a1238, 0.85));
        }
    }
    if in_world {
        batch.fill(atlas, x, y, w, h, rgba(8, 6, 18, 150));
    }
}

/// A GUI sprite drawn at a size as vanilla's `blitSprite` does: nine-sliced when its `.mcmeta`
/// says so (the buttons), stretched otherwise (an icon).
pub fn sprite_sized(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    sprite: &str,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    color: u32,
) {
    nine_slice(batch, atlas, sprite, x, y, w, h, color);
}

impl std::fmt::Debug for Caret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Caret")
            .field("field", &self.field)
            .field("text", &"<hidden>")
            .finish()
    }
}

impl Caret {
    /// Draw only a masked copy; editing retains the original text and cursor.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_password(
        &mut self,
        batch: &mut HudBatch,
        atlas: &HudAtlas,
        (id, value, max): (crate::clipboard::FieldId, &str, usize),
        rect: [f32; 4],
        focused: bool,
        focused_at: Instant,
    ) {
        let mut masked = if focused {
            self.sync(id, value, max).clone()
        } else {
            let mut idle = EditBox::new(0.0, 0.0, 0.0, 0.0);
            idle.max_length = max;
            idle.set_value(value);
            idle
        };
        masked.value = "*".repeat(value.chars().count());
        [masked.x, masked.y, masked.width, masked.height] = rect;
        masked.focused = focused;
        masked.focused_at = focused_at;
        masked.draw(batch, atlas, None);
    }

    pub fn press_password(
        &mut self,
        atlas: &HudAtlas,
        (id, value, max): (crate::clipboard::FieldId, &mut String, usize),
        rect: [f32; 4],
        x: f32,
        shift: bool,
    ) {
        let mut mask = "*".repeat(value.chars().count());
        self.press(atlas, (id, &mut mask, max), rect, x, shift);
        self.edit.value.clone_from(value);
    }

    pub fn drag_password(
        &mut self,
        atlas: &HudAtlas,
        (id, value, max): (crate::clipboard::FieldId, &mut String, usize),
        x: f32,
    ) -> bool {
        if !self.held || self.last_click.is_none_or(|(_, field)| field != id) {
            return false;
        }
        let mut mask = "*".repeat(value.chars().count());
        self.edit.value.clone_from(&mask);
        let dragged = self.drag(atlas, (id, &mut mask, max), x);
        self.edit.value.clone_from(value);
        dragged
    }
}

impl EditBox {
    /// Passwords are not Minecraft chat: a section sign is a legal credential.
    pub fn insert_password(&mut self, text: &str) {
        if !self.editable {
            return;
        }
        use mod_api::client::widgets::{byte_index, char_len, utf16_len, utf16_prefix};
        let plain: String = text.chars().filter(|c| !c.is_control()).collect();
        // TextEdit::insert_text without its chat filter (`filter_text`): the selection replaced,
        // cut to what the maximum length leaves room for, as EditBox.insertText.
        let edit = &mut self.edit;
        let (a, b) = edit.selected();
        let selected_units: usize = edit
            .value
            .chars()
            .skip(a)
            .take(b - a)
            .map(char::len_utf16)
            .sum();
        let room = edit
            .max_length
            .saturating_sub(utf16_len(&edit.value) - selected_units);
        let insert = utf16_prefix(&plain, room);
        let (ba, bb) = (byte_index(&edit.value, a), byte_index(&edit.value, b));
        edit.value.replace_range(ba..bb, &insert);
        edit.set_cursor(a + char_len(&insert), false);
        self.moved();
    }
}
