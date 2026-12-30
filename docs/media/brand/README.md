# Sunset's mark and icons

**The mark.** A pixel-art sunset over the sea on a dark violet tile (`#100a1f`): a warm sky grading
from twilight violet to amber, a stepped sun half below the horizon, its reflection on the water and
the deep violet sea. Every pixel sits on whole units of a 16-unit grid with crisp edges, so it is
sharp at 16 px and still clean at 1024 px.

Everything is drawn by Python. No image model, no drawing tool, no Pillow.

## Masters (written by `python3 tools/make_brand.py` — edit the palette there)

| File | What |
|------|------|
| `icon.svg` | the app icon on the 16 grid: the tile with 3-unit (3/16) corners (Windows, Linux, favicons) |
| `icon-macos.svg` | the same tile on Apple's 1024 grid (832 px tile, 156 px corners, transparent margin) |
| `avatar.svg` | full-bleed square for services that round or crop the image (GitHub, Discord) |
| `mark.svg`, `mark-dark.svg` | the mark alone, for light and for dark backgrounds |
| `social/card.html` | the GitHub social preview, as a page |
| `social/github-social-1280x640.png` | the same preview drawn as pixels by `make_brand.py` |
| `../../packaging/icons/sunset.svg` | the 512 px version Android's adaptive icon and stores read |

## Generated (don't edit)

`python3 tools/render_brand_icons.py` renders `icon.svg` pixel-exact (nearest neighbour) into:

| Output | Used by |
|--------|---------|
| `packaging/icons/hicolor/<size>/apps/sunset.png` (16–512) and `scalable/apps/sunset.svg` | Linux desktop icons |
| `packaging/icons/sunset.ico` | Windows: embedded in `sunset-client.exe`, its tools and `sunset-launcher.exe` as icon resource 1 (`build.rs` of each, Windows builds only) |
| `packaging/icons/sunset.icns` | macOS: `Sunset.app/Contents/Resources/sunset.icns` |
| `crates/sunset-theme/icons/sunset-64.png` | the game window's icon at run time (X11 and Windows title bars, `window::icon`) |
| `docs/media/brand/web/favicon.svg`, `favicon-32.png`, `apple-touch-icon.png` | the website (`website/public/assets/` carries copies) |
| `docs/media/brand/icon-1024.png`, `icon-macos-1024.png` | previews, store listings |
| `docs/media/brand/social/github-avatar-500.png` | GitHub: the organisation or account avatar |
| `docs/media/icon-256.png`, `crates/sunset-client/assets/sunset/textures/gui/mark.png` | documentation and the game's inline text sprite |

`python3 tools/android_adaptive_icon.py docs/media/brand/icon.svg packaging/android/res` renders the
Android adaptive icon foreground (the mark inside the 66 dp safe zone of the 108 dp layer) and writes
`ic_launcher_background.xml` from the tile colour. `res-preview/` uses the same script with its own
background.

The website (`website/`) carries copies of `web/favicon.svg`, `web/favicon-32.png`,
`web/apple-touch-icon.png`, `icon.svg` and `social/github-social-1280x640.png` in `website/public/assets/`.

## Uploading

- **GitHub avatar**: organisation settings, *Edit* the picture, upload `social/github-avatar-500.png`.
- **GitHub social preview**: the repository's *Settings › General › Social preview › Edit*,
  upload `social/github-social-1280x640.png`.
