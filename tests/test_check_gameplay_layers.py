"""Unit tests for `tools/ci/check_gameplay_layers.py`."""

from __future__ import annotations

import argparse
from pathlib import Path
import tempfile
import unittest
from unittest import mock

from tools import pr_ready
from tools.ci import check_gameplay_layers as cgl

ROOT = Path(__file__).resolve().parents[1]


def write_workspace(root: Path, manifests: dict[str, str], workspace_toml: str | None = None) -> None:
    if workspace_toml is not None:
        (root / "Cargo.toml").write_text(workspace_toml, encoding="utf-8")
    for crate, content in manifests.items():
        path = root / "crates" / crate / "Cargo.toml"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")


def clean_manifests() -> dict[str, str]:
    return {
        "sunset-gameplay-common": (
            '[package]\nname = "sunset-gameplay-common"\nversion = "0.1.0"\n\n'
            "[dependencies]\n"
            'sunset-core = { path = "../sunset-core" }\n'
            'mod_api = { package = "sunset-mod-vocab", path = "../sunset-mod-vocab" }\n\n'
            "[dev-dependencies]\n"
            'mod_platform = { package = "sunset-mod-api", path = "../sunset-mod-api" }\n\n'
            "[build-dependencies]\n"
            'sunset-mod-api-gen = { path = "../sunset-mod-api-gen" }\n'
        ),
        "sunset-gameplay": (
            '[package]\nname = "sunset-gameplay"\nversion = "0.1.0"\n\n'
            "[dependencies]\n"
            'sunset-gameplay-common = { path = "../sunset-gameplay-common" }\n'
            'mod_platform = { package = "sunset-mod-api", path = "../sunset-mod-api", optional = true }\n'
        ),
        "sunset-client-gameplay": (
            '[package]\nname = "sunset-client-gameplay"\nversion = "0.1.0"\n\n'
            "[dependencies]\n"
            'sunset-gameplay-common = { path = "../sunset-gameplay-common" }\n'
            'sunset-client-render = { path = "../sunset-client-render" }\n'
            'wgpu = "30"\n'
            'winit = "0.30"\n'
        ),
    }


class CheckGameplayLayersTests(unittest.TestCase):
    def test_real_workspace_manifests_pass(self) -> None:
        self.assertEqual(cgl.check_gameplay_layers(ROOT), [])

    def test_clean_synthetic_workspace_passes(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_workspace(root, clean_manifests())
            self.assertEqual(cgl.check_gameplay_layers(root), [])

    def test_common_rejects_side_crates_desktop_crates_and_non_dev_mod_platform(self) -> None:
        cases = [
            ('[dependencies]\nsunset-gameplay = { path = "../sunset-gameplay" }\n', "side crate sunset-gameplay"),
            (
                '[dev-dependencies]\nsunset-client-gameplay = { path = "../sunset-client-gameplay" }\n',
                "side crate sunset-client-gameplay",
            ),
            ('[dependencies]\nsunset-client = { path = "../sunset-client" }\n', "may not depend on sunset-client"),
            (
                '[dependencies]\nmod_platform = { package = "sunset-mod-api", path = "../sunset-mod-api" }\n',
                "mod_platform outside dev-dependencies",
            ),
            (
                '[build-dependencies]\nsunset-mod-api = { path = "../sunset-mod-api" }\n',
                "mod_platform outside dev-dependencies",
            ),
            (
                '[target."cfg(unix)".dependencies]\nmod_platform = { package = "sunset-mod-api", path = "../sunset-mod-api" }\n',
                "mod_platform outside dev-dependencies",
            ),
        ]
        for token in cgl.DESKTOP_TOKENS:
            cases.append((f'[dependencies]\nsome-{token}-dep = "1"\n', f"name contains {token!r}"))

        for extra, expected in cases:
            with self.subTest(expected=expected, extra=extra.strip()):
                with tempfile.TemporaryDirectory() as tmp:
                    root = Path(tmp)
                    manifests = clean_manifests()
                    manifests["sunset-gameplay-common"] = (
                        '[package]\nname = "sunset-gameplay-common"\nversion = "0.1.0"\n\n' + extra
                    )
                    write_workspace(root, manifests)
                    problems = cgl.check_gameplay_layers(root)
                    self.assertTrue(any(expected in p for p in problems), problems)

    def test_common_allows_target_dev_mod_platform(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifests = clean_manifests()
            manifests["sunset-gameplay-common"] += (
                '\n[target."cfg(unix)".dev-dependencies]\n'
                'mod_platform = { package = "sunset-mod-api", path = "../sunset-mod-api" }\n'
            )
            write_workspace(root, manifests)
            self.assertEqual(cgl.check_gameplay_layers(root), [])

    def test_server_rejects_client_gameplay_entry_and_desktop_crates(self) -> None:
        cases = [
            ('[dependencies]\nsunset-client-gameplay = { path = "../sunset-client-gameplay" }\n',
             "may not depend on sunset-client-gameplay"),
            ('[dependencies]\naliased = { package = "sunset-client-gameplay", path = "../sunset-client-gameplay" }\n',
             "may not depend on sunset-client-gameplay"),
            ('[dev-dependencies]\nsunset-client = { path = "../sunset-client" }\n',
             "may not depend on sunset-client"),
            ('[target."cfg(windows)".dependencies]\nwgpu = "30"\n', "name contains 'wgpu'"),
            ('[dependencies]\nsunset-theme = { path = "../sunset-theme" }\n', "name contains 'theme'"),
            ('[dependencies]\nsunset-audio-input = { path = "../sunset-audio-input" }\n', "name contains 'audio'"),
        ]
        for extra, expected in cases:
            with self.subTest(expected=expected):
                with tempfile.TemporaryDirectory() as tmp:
                    root = Path(tmp)
                    manifests = clean_manifests()
                    manifests["sunset-gameplay"] = (
                        '[package]\nname = "sunset-gameplay"\nversion = "0.1.0"\n\n' + extra
                    )
                    write_workspace(root, manifests)
                    problems = cgl.check_gameplay_layers(root)
                    self.assertTrue(any(expected in p for p in problems), problems)

    def test_client_gameplay_rejects_server_and_entry_but_allows_desktop(self) -> None:
        cases = [
            ('[dependencies]\nsunset-gameplay = { path = "../sunset-gameplay" }\n',
             "may not depend on sunset-gameplay"),
            ('[dev-dependencies]\nsunset_gameplay = { path = "../sunset-gameplay" }\n',
             "may not depend on sunset-gameplay"),
            ('[dependencies]\nsunset-client = { path = "../sunset-client" }\n',
             "may not depend on sunset-client"),
        ]
        for extra, expected in cases:
            with self.subTest(expected=expected):
                with tempfile.TemporaryDirectory() as tmp:
                    root = Path(tmp)
                    manifests = clean_manifests()
                    manifests["sunset-client-gameplay"] = (
                        '[package]\nname = "sunset-client-gameplay"\nversion = "0.1.0"\n\n' + extra
                    )
                    write_workspace(root, manifests)
                    problems = cgl.check_gameplay_layers(root)
                    self.assertTrue(any(expected in p for p in problems), problems)

    def test_workspace_dependency_package_rename_is_checked(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifests = clean_manifests()
            manifests["sunset-gameplay"] += "graphics = { workspace = true }\n"
            ws = '[workspace.dependencies]\ngraphics = { package = "wgpu", version = "30" }\n'
            write_workspace(root, manifests, workspace_toml=ws)
            problems = cgl.check_gameplay_layers(root)
            self.assertTrue(any("graphics (package wgpu)" in p for p in problems), problems)

    def test_missing_manifest_fails_closed(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifests = clean_manifests()
            del manifests["sunset-gameplay"]
            write_workspace(root, manifests)
            problems = cgl.check_gameplay_layers(root)
            self.assertEqual(problems, ["crates/sunset-gameplay/Cargo.toml: manifest is missing"])

    def test_wired_into_pr_ready_and_dyna_ci(self) -> None:
        with mock.patch.object(pr_ready, "affected_here", return_value=[]):
            steps = pr_ready.plan(
                argparse.Namespace(host="local", quick=True, harnesses=False),
                "origin/main",
                {"README.md"},
                {"sunset-core": "crates/sunset-core"},
                {"sunset-core"},
                {},
                merge_base="deadbeef",
            )
        by_name = {step.name: step for step in steps}
        self.assertEqual(by_name["Gameplay layers"].command, "python3 tools/ci/check_gameplay_layers.py")

        wf = (ROOT / ".github/workflows/dyna-ci.yml").read_text(encoding="utf-8")
        self.assertIn("python3 tools/ci/check_gameplay_layers.py", wf)


if __name__ == "__main__":
    unittest.main()
