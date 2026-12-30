#!/usr/bin/env python3
"""Starling / Sunrise -> Sunset in the tracked files' contents and paths.

Usage: python3 tools/rebrand_sunset.py [--dry-run]

Leaves alone:
- licences, notices and the governance text (legal attribution to the upstream projects),
- history/sync notes (SYNC.md, the sync todo, docs/horizon-parity.md, roadmap/journal),
- real upstream links and names (sunrise-org/*, starling-client/*),
- vanilla's own words (`sunrise_sunset_color`, "sunrise and sunset") and
- third-party product names that contain the old brand (Sunrise Tweaks).
"""
import os
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

DRY = "--dry-run" in sys.argv
os.chdir(Path(__file__).resolve().parent.parent)

SKIP_FILES = re.compile(
    r"(^|/)(LICENSE[^/]*|LICEN[CS]ING\.md|LICENSES/.*|licenses/.*|NOTICE[^/]*|COPYING[^/]*|"
    r"THIRD_PARTY_NOTICES\.md|GOVERNANCE\.md|SYNC\.md)$"
    r"|^tools/rebrand\.py$|^tools/rebrand_sunset\.py$"
    r"|^docs/starling-sync[^/]*\.md$|^docs/horizon-parity\.md$"
    r"|^roadmap/journal/")
SKIP_RENAME = re.compile(
    r"^(LICENSES/|licenses/|third_party/)|(^|/)(LICENSE[^/]*|NOTICE[^/]*|COPYING[^/]*)$"
    r"|^tools/rebrand\.py$|^tools/rebrand_sunset\.py$"
    r"|^docs/starling-sync[^/]*\.md$|^roadmap/journal/")

PROTECT = [
    # Real repositories of the upstream projects.
    r"https?://[^\s\"'<>)\]]*(?:sunrise-org|starling-client|horizon-rust|ludovic111)[^\s\"'<>)\]]*",
    r"\b(?:sunrise-org|starling-client|horizon-rust)/[\w./#?=&-]*",
    r"\bsunrise-org\b|\bstarling-client\b",
    # Vanilla's own sky words and the vanilla environment attribute.
    r"sunrise_sunset_color|SunriseSunset",
    r"\bsunrise\s*[/,&-]?\s*(?:and\s+|or\s+)?sunset\b",
    r"\bsunset\s*[/,&-]?\s*(?:and\s+|or\s+)?sunrise\b",
    r"\b(?:at|before|after|until|till|of|the|a)\s+sunrise\b(?=[^\n]{0,40}\bsunset\b)",
    # A third-party mod on the catalog, not this project.
    r"Sunrise Tweaks",
    # The old licence name, referenced as a name.
    r"\bSunrise Additional Terms\b",
]
PROTECT_RE = re.compile("|".join(f"(?:{p})" for p in PROTECT))
BRAND = re.compile(r"starling|sunrise", re.IGNORECASE)
DOMAIN = re.compile(r"playsunrise\.net", re.IGNORECASE)


def case(m):
    s = m.group(0)
    if s.isupper():
        return "SUNSET"
    return "Sunset" if s[0].isupper() else "sunset"


def brand(text):
    # Two Starling names would collide with a Sunrise name once both are Sunset:
    # the app's platform crate keeps its own crate (sunset-app-platform), and its
    # Horizon mod-API bridge is named after the API it bridges (horizon_compat).
    text = text.replace("starling-platform", "sunset-app-platform").replace("starling_platform", "sunset_app_platform")
    text = text.replace("starling_compat", "horizon_compat")
    return BRAND.sub(case, DOMAIN.sub("sunset.nureinfach.net", text))


def convert_line(text):
    keep = []

    def stash(m):
        keep.append(m.group(0))
        return f"\x00{len(keep) - 1}\x00"

    text = brand(PROTECT_RE.sub(stash, text))
    return re.sub("\x00(\\d+)\x00", lambda m: keep[int(m.group(1))], text)


def convert(text):
    return "".join(convert_line(line) for line in text.splitlines(keepends=True))


def convert_path(path):
    if SKIP_RENAME.search(path):
        return path
    parts = path.split("/")
    return "/".join(brand(p) for p in parts)


def main():
    tracked = [f for f in subprocess.run(["git", "ls-files", "-z"], capture_output=True, check=True).stdout.decode().split("\0") if f]
    files = [f for f in tracked if not os.path.islink(f)]
    links = [f for f in tracked if os.path.islink(f)]
    renamed = {f: convert_path(f) for f in tracked if convert_path(f) != f}
    tracked_set = set(tracked)
    clash = [(a, b) for a, b in renamed.items() if b in tracked_set and b not in renamed]
    targets = defaultdict(list)
    for a, b in renamed.items():
        targets[b].append(a)
    dup = {b: a for b, a in targets.items() if len(a) > 1}
    if clash or dup:
        sys.exit(f"path clashes: {clash[:20]} {list(dup.items())[:20]}")
    changed = 0
    for f in files:
        if SKIP_FILES.search(f):
            continue
        raw = Path(f).read_bytes()
        if b"\0" in raw[:8192]:
            continue
        try:
            text = raw.decode("utf-8")
        except UnicodeDecodeError:
            continue
        out = convert(text)
        if out != text:
            changed += 1
            if not DRY:
                Path(f).write_text(out, encoding="utf-8", newline="")
    if not DRY:
        for f in links:
            target = os.readlink(f)
            new_target = convert_path(target)
            if new_target != target:
                os.unlink(f)
                os.symlink(new_target, f)
        for a, b in sorted(renamed.items(), key=lambda kv: -kv[0].count("/")):
            os.makedirs(os.path.dirname(b) or ".", exist_ok=True)
            os.rename(a, b)
        for root, _, _ in os.walk(".", topdown=False):
            if ".git" not in root.split(os.sep) and root != "." and not os.listdir(root):
                os.rmdir(root)
    print(f"contents changed: {changed}, paths renamed: {len(renamed)}")


if __name__ == "__main__":
    main()
