#!/usr/bin/env bash
set -euo pipefail

image=$(realpath "${1:?Usage: smoke-test-appimage.sh path/to/TextBop.AppImage}")

# Use the AppImage's own extraction and entry point without requiring FUSE in CI.
xvfb-run -a bash -s -- "$image" <<'SMOKE_TEST'
set -euo pipefail

log=$(mktemp)
APPIMAGE_EXTRACT_AND_RUN=1 timeout --kill-after=5s 45s "$1" >"$log" 2>&1 &
launcher=$!
cleanup() {
  kill "$launcher" 2>/dev/null || true
  wait "$launcher" 2>/dev/null || true
  unlink "$log"
}
trap cleanup EXIT

for ((attempt = 0; attempt < 60; attempt++)); do
  if ! kill -0 "$launcher" 2>/dev/null; then
    break
  fi
  if xwininfo -root -tree | grep -E '"TextBop":' >/dev/null; then
    echo "TextBop opened a window from the AppImage"
    exit 0
  fi
  sleep 0.5
done

cat "$log" >&2
echo "The AppImage did not open a TextBop window" >&2
exit 1
SMOKE_TEST
