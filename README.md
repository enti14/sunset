<p align="center">
  <img src="docs/media/brand/icon.svg" alt="Sunset" width="96" height="96">
</p>

<h1 align="center">Sunset</h1>

<p align="center">
  <strong>Minecraft: Java Edition 26.3, rewritten in Rust for Android and desktop.</strong><br>
  <a href="https://sunset.nureinfach.net">sunset.nureinfach.net</a> ·
  <a href="#download">Download</a> ·
  <a href="#mods">Mods</a> ·
  <a href="#build-from-source">Build from source</a> ·
  <a href="https://github.com/enti14/sunset">GitHub</a>
</p>

Sunset is a free, open-source client and game logic for **Minecraft: Java Edition 26.3**, written in
Rust with wgpu. It reads the same worlds, follows the same rules and generates the same terrain as
Java Edition, and differential harnesses check it against the real game. It runs natively — no Java
virtual machine and no OpenGL translation layer — so it starts fast on a phone and plays smoothly on
all four Android ABIs and on Windows, macOS and Linux.

Sunset lives in the lineage of [Horizon](https://github.com/ludovic111/horizon) and its Android port,
and it is an independent community fork. It is not an official Minecraft product and is not approved
by or associated with Mojang or Microsoft. Sunset contains no Minecraft code, assets or data: you
need your own legally obtained copy of Minecraft: Java Edition 26.3.

## What works today

- **The game:** singleplayer with vanilla's world generation, mobs, villagers, raids, redstone, every
  command, the HUD and the recipe book, on saves in vanilla's format. Worlds from 1.8 to 26.2 are
  upgraded as vanilla does.
- **Android:** a launcher before the game, profiles, a mod and content catalog, and a first start that
  signs in with a Microsoft account and downloads and prepares the game files right on the phone
  (or opens resources prepared on a computer). Touch controls with an editable layout, a stick,
  D-pad or crosshair mode, Bedrock-style on-screen buttons, physical controllers, and a settings
  overlay for FPS, memory and temperature.
- **Desktop:** keyboard, mouse and controller play on Windows, macOS and Linux, with the same game
  and options as on the phone.
- **Vanilla parity:** block and entity behaviour, redstone, world generation, command output and
  networking are compared against 26.3 by differential harnesses, with the port ledger pointing
  from each vanilla method to its Rust counterpart.
- **Mods:** a native mod API — hooks, `Host` handles, parts and attachments — with one package format
  for content mods and native Rust mods, plus a generated API reference, hook notes and NeoForge
  counterparts in [the modding book](docs/modding/src/introduction.md).
- **Shader packs:** Iris and OptiFine packs (Complementary, MakeUp, BSL, Photon, Bliss and others)
  are translated when they load, beside Sunset's own phone-first pack, **Sunset Visuals**
  (`packaging/shaderpacks/sunset-visuals`).
- **Servers:** offline-mode and proxy servers with resource packs, coloured chat, boss bars, plugin
  dialogs and custom models, Open to LAN, a dedicated `sunset-server` with a web panel, backups,
  `server.toml` and Docker.
- **Tooling:** `sunset-ctl` and MCP for agent and scripted control of the game, `sunset-prepare` for
  game files, `sunset-shader` and `cargo-sunset-mod` for pack and mod authors, and hundreds of
  comparison harnesses in `tools/`.

## Download

- **Website:** [sunset.nureinfach.net](https://sunset.nureinfach.net) (site source in `website/`).
- **Releases:** [github.com/enti14/sunset/releases](https://github.com/enti14/sunset/releases) — install
  the APK for your Android ABI, or the desktop build for your system.
- **Requirements:** Android 8 or newer, a compatible graphics driver and about 2 GB free; or a desktop
  OS supported by wgpu. See [Android architectures](docs/android-armv7.md) for ABI, GPU and memory
  limits, and [Native client](docs/native-client.md) for the desktop game.

## Sunset's mark

The app icon is a pixel-art sunset over the sea on a 16-unit grid, drawn with crisp edges and placed
pixel by pixel by Python — no image model involved. Masters live in `docs/media/brand/`:

```sh
python3 tools/make_brand.py             # draws the SVG masters and the social card
python3 tools/render_brand_icons.py     # renders every PNG, ICO and ICNS from icon.svg
python3 tools/android_adaptive_icon.py docs/media/brand/icon.svg packaging/android/res
```

See [docs/media/brand/README.md](docs/media/brand/README.md) for what each file feeds.

## Build from source

For developers. Requirements: Rust 1.95 or newer (with the `aarch64-linux-android` target for
Android), `cargo-ndk`, the Android SDK (build-tools 35.0.0, platform 36, NDK r28c), a JDK 25 and
Python 3.10 or newer.

```sh
git clone -b starling https://github.com/enti14/sunset.git
cd sunset
python3 packaging/android/build_apk.py            # the APK lands in target/android/
```

The APK holds no game files: on first start Sunset downloads them from Mojang's servers and prepares
them on the phone. To prepare them on a computer instead, use your own copy of Minecraft: Java
Edition 26.3 (the launcher's `versions/26.3`, `libraries/` and `assets/`, plus the 26.3 server jar):

```sh
cargo run --release -p sunset-prepare -- --prepare --server-jar ~/Downloads/server.jar
cargo run --release -p sunset-game -- --render-distance 12      # play, once resources are prepared
```

Prepared files are derived from the game: never commit them or share them. The tooling, CI tiers,
harness commands and agent rules are in [AGENTS.md](AGENTS.md),
[docs/agent-code-map.md](docs/agent-code-map.md) and [CONTRIBUTING.md](CONTRIBUTING.md).

## Rebranding notes

This fork was renamed from Starling / Sunrise to **Sunset** with
[`tools/rebrand_sunset.py`](tools/rebrand_sunset.py): crate names, binaries, environment variables,
file paths, the Android package (`io.github.juanluci.sunset`), app extension (`.sunset`), docs and
brand assets. Licences, notices, upstream links (`sunrise-org`, `starling-client`) and historical
sync notes keep the old names on purpose.

## Licence

The [PolyForm Shield licence with the Sunset Additional Terms](LICENSE), adapted from the Sunrise
licence. Code published before earlier renames stays under its own licence, including Horizon's
[MIT licence](LICENSES/MIT-Horizon.txt). Dependencies keep their own licences. Minecraft is a
trademark of Mojang Synergies AB; Minecraft code and assets belong to Mojang and Microsoft and are
covered by the [Minecraft EULA](https://www.minecraft.net/en-us/eula). Prepared resources stay on
your devices and are never published. Third-party credits: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
