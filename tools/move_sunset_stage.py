#!/usr/bin/env python3
"""Move the stage binary and its integration tests out of the API generator. Run once from the checkout root."""
from pathlib import Path


GEN = Path("crates/sunset-mod-api-gen")
STAGE = Path("crates/sunset-stage")
DAILIES = Path("tools/ci/ignored-tests")


def replace(path, old, new, occurrences=1):
    path = Path(path)
    text = path.read_text()
    if text.count(old) != occurrences:
        raise ValueError(f"{path}: expected {occurrences} occurrences of {old!r}")
    path.write_text(text.replace(old, new))


def main():
    for src, dst in (
        ("src/bin/sunset-stage.rs", "src/main.rs"),
        ("tests/scan_child.rs", "tests/scan_child.rs"),
        ("tests/surface_diff.rs", "tests/surface_diff.rs"),
    ):
        new_path = STAGE / dst
        new_path.parent.mkdir(parents=True, exist_ok=True)
        (GEN / src).rename(new_path)

    (STAGE / "Cargo.toml").write_text('''[package]
name = "sunset-stage"
version = "0.1.0"
edition.workspace = true
rust-version.workspace = true
license.workspace = true
publish = false
description = "Stage prebuilt game sources, export the SDK surface and scan mod uses"

[dependencies]
sunset-mod-api-gen = { path = "../sunset-mod-api-gen" }
sunset-mod-source = { path = "../sunset-mod-source" }
sunset-mod-surface = { path = "../sunset-mod-surface" }
serde_json = "1"

[dev-dependencies]
tempfile = "3.27.0"

[lints]
workspace = true
''')
    replace(GEN / "Cargo.toml", '[[bin]]\nname = "sunset-stage"\npath = "src/bin/sunset-stage.rs"\n\n', "")
    replace("Cargo.toml", '    "crates/sunset-mod-api-gen",\n',
            '    "crates/sunset-mod-api-gen",\n    "crates/sunset-stage",\n')
    for profile in ("dev", "release"):
        row = f"[profile.{profile}.package.sunset-mod-api-gen]\nopt-level = 3\n"
        replace("Cargo.toml", row, row + f"[profile.{profile}.package.sunset-stage]\nopt-level = 3\n")
    replace("AGENTS.md", "| `sunset-mod-runtime` |", "| `sunset-stage` | Prebuilt game staging, SDK surface export and comparison, and standalone mod source scans (`surface`, `surface-diff`, `uses`, `fits`) |\n| `sunset-mod-runtime` |")
    replace("tools/layers.json", '    "xtask": "tool",', '    "sunset-stage": "tool",\n    "xtask": "tool",')
    replace("Cargo.lock", '[[package]]\nname = "sunset-system"', '''[[package]]
name = "sunset-stage"
version = "0.1.0"
dependencies = [
 "serde_json",
 "sunset-mod-api-gen",
 "sunset-mod-source",
 "sunset-mod-surface",
 "tempfile",
]

[[package]]
name = "sunset-system"''')

    moved = []
    for path in DAILIES.glob("*.txt"):
        text = path.read_text()
        kept = []
        for line in text.splitlines(keepends=True):
            if line.startswith("sunset-mod-api-gen ") and any(
                f" test:{target} " in line for target in ("scan_child", "surface_diff")
            ):
                moved.append(line.replace("sunset-mod-api-gen ", "sunset-stage ", 1))
            else:
                kept.append(line)
        if "".join(kept) != text:
            if any(line.strip() and not line.startswith("#") for line in kept):
                path.write_text("".join(kept))
            else:
                path.unlink()
    (DAILIES / "daily-sunset-stage.txt").write_text(
        "# The stage binary's integration tests run child processes.\n" + "".join(sorted(moved))
    )

    replace(".github/workflows/dyna-ci.yml", "-p sunset-mod-api-gen --bin sunset-stage", "-p sunset-stage --bin sunset-stage")
    for path, count in (("tools/modding_sdk_tables.py", 1), ("tools/prebuilt_game.py", 2)):
        # This checkout's tool is always built from the same revision as the calling script.
        replace(path, '"-p", "sunset-mod-api-gen",', '"-p", "sunset-stage",', count)
    for path in ("tools/ci/nightly.py", "tools/ci/surface_report.py"):
        # The binary has the same name even on revisions that build it from the generator package.
        replace(path, ' "-p", "sunset-mod-api-gen",', "")
    for workflow, count in (("modding-book-pages", 1), ("modding-book", 2)):
        row = '"crates/sunset-mod-api-gen/**", '
        replace(f".github/workflows/{workflow}.yml", row, row + '"crates/sunset-stage/**", ', count)
    replace("tools/release_train.py", 'JUDGES = ("crates/sunset-mod-api-gen",',
            'JUDGES = ("crates/sunset-stage", "crates/sunset-mod-api-gen",')
    doc = "docs/modding/src/reference/sdk/02-surface.md"
    replace(doc, '```sh\nSUNSET_STAGE_TOOL=target/debug/sunset-stage',
            '```sh\ncargo build --locked -p sunset-stage\nSUNSET_STAGE_TOOL=target/debug/sunset-stage')


if __name__ == "__main__":
    main()
