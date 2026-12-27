#!/usr/bin/env python3
"""Fast, dependency-free structural checks for the Cyrus OS repository."""

from configparser import ConfigParser
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[1]
errors: list[str] = []

def require(condition: bool, message: str) -> None:
    if not condition:
        errors.append(message)

config = ConfigParser(interpolation=None, strict=True)
try:
    loaded = config.read(ROOT / "mkosi.conf", encoding="utf-8")
    require(bool(loaded), "mkosi.conf is missing or unreadable")
except Exception as exc:
    errors.append(f"mkosi.conf could not be parsed: {exc}")
else:
    require(config.get("Distribution", "Distribution", fallback="") == "fedora",
            "Base distribution must remain Fedora")
    require(config.get("Distribution", "Release", fallback="") == "45",
            "Fedora release must be explicitly pinned to 45")
    require(config.get("Distribution", "Architecture", fallback="") == "x86-64",
            "Initial build architecture must be x86-64")
    require(config.get("Output", "Format", fallback="") == "disk",
            "mkosi output must be a disk image")
    require(config.get("Output", "ImageId", fallback="") == "cyrus-os",
            "ImageId must be cyrus-os")
    require(config.getboolean("Build", "ToolsTree", fallback=False),
            "Build must use an isolated mkosi tools tree")
    require(config.get("Build", "ToolsTreeDistribution", fallback="") == "fedora",
            "Tools tree must use Fedora to match the target package ecosystem")
    require(config.get("Build", "ToolsTreeRelease", fallback="") == "45",
            "Tools tree Fedora release must be pinned to 45")
    require("python3-pefile" in config.get("Build", "ToolsTreePackages", fallback=""),
            "The tools tree must include python3-pefile for UKI generation")
    packages = set(config.get("Content", "Packages", fallback="").replace("\n", " ").split())
    for package in ("kernel-core", "systemd", "systemd-udev", "systemd-boot-unsigned",
                    "dracut", "wlroots", "xorg-x11-server-Xwayland", "xkeyboard-config"):
        require(package in packages, f"Required package missing: {package}")

lock_path = ROOT / "packages/umbriel/source.lock"
if lock_path.is_file():
    lock = lock_path.read_text(encoding="utf-8")
    require(bool(re.search(r'^UPSTREAM_VERSION="1\.1\.0"$', lock, re.M)),
            "Umbriel upstream version must be explicitly pinned to 1.1.0")
    require(bool(re.search(r'^UPSTREAM_COMMIT="[0-9a-f]{40}"$', lock, re.M)),
            "Umbriel source must use a full immutable commit SHA")
else:
    require(False, "Umbriel source lock is missing")

required_paths = (
    "README.md",
    "docs/architecture/desktop-stack-v1.md",
    "docs/architecture/compositor-umbriel-v1.md",
    "docs/architecture/wayland-compositor-contract.md",
    "docs/architecture/base-system-v1.md",
    "docs/development/building.md",
    "mkosi.conf",
    "Makefile",
    "packages/umbriel/source.lock",
    "scripts/build-image.sh",
    "scripts/build-umbriel.sh",
    "scripts/build-umbriel-container.sh",
    "scripts/run-vm.sh",
    "mkosi.extra/etc/systemd/system-preset/90-cyrus.preset",
)
for relative in required_paths:
    require((ROOT / relative).is_file(), f"Required file missing: {relative}")

for relative in ("boot", "kernel", "system", "desktop", "runtime", "installer", "packages", "tests"):
    require((ROOT / relative / "README.md").is_file(), f"Subsystem boundary missing: {relative}/README.md")

if errors:
    print("Cyrus OS validation failed:")
    for error in errors:
        print(f" - {error}")
    sys.exit(1)

print("Cyrus OS repository structure: OK")
print("mkosi configuration, boot packages and immutable Umbriel source pin: OK")
