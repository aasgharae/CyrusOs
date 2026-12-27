#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
DESTDIR="${1:-$ROOT/mkosi.extra}"
BUILD_ROOT="${BUILD_ROOT:-/tmp/cyrus-noctalia-greeter-build}"
SOURCE_DIR="$BUILD_ROOT/source"
BUILD_DIR="$BUILD_ROOT/build"

# shellcheck source=../packages/noctalia-greeter/source.lock
source "$ROOT/packages/noctalia-greeter/source.lock"

[[ "$UPSTREAM_COMMIT" =~ ^[0-9a-f]{40}$ ]] || {
  echo "Invalid immutable Noctalia Greeter commit pin" >&2
  exit 2
}

for command in git meson ninja; do
  command -v "$command" >/dev/null 2>&1 || {
    echo "Missing build tool: $command" >&2
    exit 2
  }
done

mkdir -p "$BUILD_ROOT" "$DESTDIR"
if [[ ! -d "$SOURCE_DIR/.git" ]]; then
  git clone --filter=blob:none --no-checkout "$UPSTREAM_REPOSITORY" "$SOURCE_DIR"
fi

git -C "$SOURCE_DIR" fetch --depth 1 origin "$UPSTREAM_COMMIT"
git -C "$SOURCE_DIR" checkout --detach "$UPSTREAM_COMMIT"
actual_commit="$(git -C "$SOURCE_DIR" rev-parse HEAD)"
[[ "$actual_commit" == "$UPSTREAM_COMMIT" ]] || {
  echo "Noctalia Greeter source pin mismatch" >&2
  exit 1
}

actual_version="$(sed -n "s/^[[:space:]]*version: *'\\([^']*\\)'.*/\\1/p" "$SOURCE_DIR/meson.build" | head -n1)"
[[ "$actual_version" == "$UPSTREAM_VERSION" ]] || {
  echo "Noctalia Greeter version mismatch: expected $UPSTREAM_VERSION, got $actual_version" >&2
  exit 1
}

if [[ -d "$BUILD_DIR" ]]; then
  meson setup --wipe "$BUILD_DIR" "$SOURCE_DIR" --buildtype=release --prefix=/usr
else
  meson setup "$BUILD_DIR" "$SOURCE_DIR" --buildtype=release --prefix=/usr
fi

meson compile -C "$BUILD_DIR"
meson test -C "$BUILD_DIR" --print-errorlogs
DESTDIR="$DESTDIR" meson install -C "$BUILD_DIR"

for binary in noctalia-greeter noctalia-greeter-compositor noctalia-greeter-session; do
  test -x "$DESTDIR/usr/bin/$binary"
done
test -f "$DESTDIR/usr/share/noctalia-greeter/assets/greeter.qml" || \
  find "$DESTDIR/usr/share/noctalia-greeter" -maxdepth 3 -type f -print -quit | grep -q .

printf 'Noctalia Greeter %s (%s) built, tested and staged under %s\n' \
  "$UPSTREAM_VERSION" "$UPSTREAM_COMMIT" "$DESTDIR"
