#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
DESTDIR="${1:-$ROOT/mkosi.extra}"
BUILD_ROOT="${BUILD_ROOT:-/tmp/cyrus-umbriel-build}"
SOURCE_DIR="$BUILD_ROOT/source"
BUILD_DIR="$BUILD_ROOT/build"

# shellcheck source=../packages/umbriel/source.lock
source "$ROOT/packages/umbriel/source.lock"

if [[ ! "$UPSTREAM_COMMIT" =~ ^[0-9a-f]{40}$ ]]; then
  echo "Invalid immutable Umbriel commit in packages/umbriel/source.lock" >&2
  exit 2
fi

for command in git meson ninja; do
  command -v "$command" >/dev/null || {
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
if [[ "$actual_commit" != "$UPSTREAM_COMMIT" ]]; then
  echo "Umbriel source pin mismatch: expected $UPSTREAM_COMMIT, got $actual_commit" >&2
  exit 1
fi

actual_version="$(tr -d '[:space:]' < "$SOURCE_DIR/VERSION")"
if [[ "$actual_version" != "$UPSTREAM_VERSION" ]]; then
  echo "Umbriel version mismatch: expected $UPSTREAM_VERSION, got $actual_version" >&2
  exit 1
fi

if [[ -d "$BUILD_DIR" ]]; then
  meson setup --wipe "$BUILD_DIR" "$SOURCE_DIR" \
    --buildtype=release --prefix=/usr \
    -Dtests=disabled -Dinit=systemd -Djemalloc=disabled
else
  meson setup "$BUILD_DIR" "$SOURCE_DIR" \
    --buildtype=release --prefix=/usr \
    -Dtests=disabled -Dinit=systemd -Djemalloc=disabled
fi

meson compile -C "$BUILD_DIR"
DESTDIR="$DESTDIR" meson install -C "$BUILD_DIR"

# Ship the upstream defaults as a system config, then make the selected shell
# the only desktop autostart and route the lock shortcut to Noctalia's PAM lock.
config="$DESTDIR/etc/xdg/umbriel/config.toml"
install -D -m 0644 "$SOURCE_DIR/examples/config.toml" "$config"
sed -i \
  -e 's|^# autostart = \["noctalia", "kitty"\]|autostart = ["noctalia"]|' \
  -e 's|^"Mod+Ctrl+L" = { action = "session-lock", repeat = false }|"Mod+Ctrl+L" = "spawn noctalia msg session lock"|' \
  "$config"

grep -Fq 'autostart = ["noctalia"]' "$config"
grep -Fq '"Mod+Ctrl+L" = "spawn noctalia msg session lock"' "$config"

test -x "$DESTDIR/usr/bin/umbriel"
test -x "$DESTDIR/usr/bin/start-umbriel"
test -f "$DESTDIR/usr/share/wayland-sessions/umbriel.desktop"

printf 'Umbriel %s (%s) built and staged with Noctalia autostart under %s\n' \
  "$UPSTREAM_VERSION" "$UPSTREAM_COMMIT" "$DESTDIR"
