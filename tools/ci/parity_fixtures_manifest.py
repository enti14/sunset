#!/usr/bin/env python3
"""Writes crates/sunset-parity-fixtures/Cargo.toml from crates/sunset-client/Cargo.toml (#4896).

The `sunset-parity-fixtures` program compiles the parity fixtures through its thin `src/main.rs` wrapper
over the gameplay crates and `sunset-client`, with every dependency optional behind `fixtures` / `client`
so a workspace build that doesn't ask for `fixtures` builds and unifies nothing from it. `fixtures` is the server
gameplay's fixtures; `client` adds the client's, built with the vanilla game's sunset-client features
(tools/lab.py VANILLA_FEATURES): no extras.

Usage: parity_fixtures_manifest.py [--check]   (--check: fail when the manifest isn't what this writes)
"""
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
from tools import lab  # noqa: E402

CLIENT = ROOT / "crates/sunset-client/Cargo.toml"
MANIFEST = ROOT / "crates/sunset-parity-fixtures/Cargo.toml"


def value(item):
    if isinstance(item, bool):
        return "true" if item else "false"
    if isinstance(item, str):
        return '"' + item.replace("\\", "\\\\").replace('"', '\\"') + '"'
    if isinstance(item, list):
        return "[" + ", ".join(value(entry) for entry in item) + "]"
    if isinstance(item, dict):
        return "{ " + ", ".join(f"{key} = {value(entry)}" for key, entry in item.items()) + " }"
    raise TypeError(f"no TOML form for {item!r}")


def table(rows):
    return "".join(f"{name if name.replace('-', '').replace('_', '').isalnum() else value(name)} = {value(entry)}\n"
                   for name, entry in rows.items())


def render():
    package = tomllib.loads(CLIENT.read_text(encoding="utf-8"))["package"]
    client = [
        "fixtures",
        "dep:sunset-client-gameplay",
        "dep:sunset-client",
        "sunset-client-gameplay/parity-fixtures",
        "sunset-client/parity-fixtures",
        *(f"sunset-client/{name}" for name in lab.VANILLA_FEATURES.split(",")),
    ]
    dependencies = {
        "mod_platform": {"package": "sunset-mod-api", "path": "../sunset-mod-api", "features": ["engine-test-platform"], "optional": True},
        "sunset-client": {"path": "../sunset-client", "optional": True, "default-features": False},
        "sunset-client-gameplay": {"path": "../sunset-client-gameplay", "optional": True, "default-features": False},
        "sunset-gameplay": {"path": "../sunset-gameplay", "optional": True, "default-features": False},
        "sunset-gameplay-common": {"path": "../sunset-gameplay-common", "optional": True, "default-features": False},
    }
    features = {
        "client": client,
        "fixtures": [
            "dep:mod_platform",
            "dep:sunset-gameplay-common",
            "dep:sunset-gameplay",
            "sunset-gameplay-common/parity-fixtures",
            "sunset-gameplay/parity-fixtures",
        ],
    }
    return (
        "[package]\n"
        'name = "sunset-parity-fixtures"\n'
        f"version = {value(package['version'])}\n"
        "edition.workspace = true\n"
        "license.workspace = true\n"
        "rust-version.workspace = true\n"
        'description = "The parity harnesses\' sunset-client fixtures, without the lib test (CI only)"\n'
        "publish = false\n"
        "autolib = false\n"
        "autobins = false\n"
        "autoexamples = false\n"
        "autotests = false\n"
        "autobenches = false\n"
        "\n"
        "[[bin]]\n"
        'name = "sunset-parity-fixtures"\n'
        'path = "src/main.rs"\n'
        'required-features = ["fixtures"]\n'
        "test = false\n"
        "bench = false\n"
        "doc = false\n"
        "\n"
        "[lints]\n"
        "workspace = true\n"
        "\n"
        "[dependencies]\n" + table(dependencies)
        + "\n[features]\n" + table(features)
    )


def main(argv):
    text = render()
    if argv == ["--check"]:
        if MANIFEST.read_text(encoding="utf-8") != text:
            print(f"{MANIFEST.relative_to(ROOT)} is out of date: run python3 tools/ci/parity_fixtures_manifest.py")
            return 1
        return 0
    if argv:
        print(__doc__)
        return 2
    MANIFEST.parent.mkdir(parents=True, exist_ok=True)
    MANIFEST.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
