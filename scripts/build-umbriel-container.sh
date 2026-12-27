#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
DESTDIR="${1:-$ROOT/mkosi.extra}"

command -v docker >/dev/null || {
  echo "Docker is required to build Umbriel in the matching Fedora 45 environment." >&2
  exit 2
}

docker run --rm \
  --volume "$ROOT:/workspace" \
  --workdir /workspace \
  fedora:45 \
  bash -euo pipefail -c '
    dnf install --setopt=install_weak_deps=False --assumeyes \
      git gcc-c++ meson ninja-build pkgconf-pkg-config \
      wayland-devel wayland-protocols-devel wlroots-devel \
      libxkbcommon-devel libinput-devel libei-devel systemd-devel \
      pixman-devel libdrm-devel libdisplay-info-devel \
      cairo-devel pango-devel libpng-devel tomlplusplus-devel \
      nlohmann-json-devel libxcb-devel xcb-util-wm-devel \
      xcb-util-renderutil-devel xcb-util-errors-devel \
      mesa-libEGL-devel mesa-libGLES-devel mesa-libgbm-devel \
      lcms2-devel
    bash scripts/build-umbriel.sh /workspace/mkosi.extra
  '
