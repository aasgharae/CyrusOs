#!/usr/bin/env bash
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

command -v mkosi >/dev/null 2>&1 || {
  echo "mkosi is required. See docs/development/building.md." >&2
  exit 127
}

python3 scripts/validate_repo.py
exec mkosi build "$@"
