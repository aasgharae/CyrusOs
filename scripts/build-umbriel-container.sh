#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"

command -v docker >/dev/null || {
  echo "Docker is required to build the pinned desktop components in Fedora 45." >&2
  exit 2
}

docker run --rm \
  --volume "$ROOT:/workspace" \
  --workdir /workspace \
  fedora:45 \
  bash -euo pipefail -c '
    dnf install --setopt=install_weak_deps=False --assumeyes \
      git gcc gcc-c++ meson ninja-build pkgconf-pkg-config diffutils \
      wayland-devel wayland-protocols-devel wlroots-devel \
      libxkbcommon-devel libinput-devel libei-devel libeis-devel systemd-devel \
      pixman-devel libdrm-devel libdisplay-info-devel \
      cairo-devel pango-devel libpng-devel tomlplusplus-devel \
      nlohmann-json-devel libxcb-devel xcb-util-wm-devel \
      xcb-util-renderutil-devel xcb-util-errors-devel \
      mesa-libEGL-devel mesa-libGLES-devel mesa-libgbm-devel \
      lcms2-devel freetype-devel fontconfig-devel librsvg2-devel \
      libxml2-devel glib2-devel libwebp-devel libjxl-devel \
      stb_image_resize2-devel
    bash scripts/build-umbriel.sh /workspace/mkosi.extra
    bash scripts/build-noctalia-greeter.sh /workspace/mkosi.extra
  '
