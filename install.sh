#!/usr/bin/env bash
set -euo pipefail

REPO="maestroi/TextBop"
ASSET="textbop-linux-x86_64.tar.gz"

API="https://api.github.com/repos/${REPO}/releases/latest"

echo "Fetching latest release..."
RELEASE_JSON="$(curl -fsSL -H "User-Agent: textbop-installer" "$API")"
ASSET_URL="$(printf '%s' "$RELEASE_JSON" | grep -o '"browser_download_url": *"[^"]*'"$ASSET"'[^"]*"' | head -1 | sed 's/.*": *"//; s/"$//')"
if [ -z "$ASSET_URL" ]; then
  echo "Error: asset $ASSET not found in latest release." >&2
  exit 1
fi

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

echo "Downloading $ASSET..."
curl -fsSL -H "User-Agent: textbop-installer" -L "$ASSET_URL" -o "$TMP/$ASSET"

echo "Verifying checksum..."
EXPECTED="$(curl -fsSL -H "User-Agent: textbop-installer" "${ASSET_URL}.sha256" | awk '{print $1}')"
if [ -z "$EXPECTED" ]; then
  echo "Error: no checksum asset ($ASSET.sha256) in this release." >&2
  exit 1
fi
ACTUAL="$(sha256sum "$TMP/$ASSET" | awk '{print $1}')"
if [ "$EXPECTED" != "$ACTUAL" ]; then
  echo "Error: checksum mismatch for $ASSET — refusing to install." >&2
  exit 1
fi

tar -xzf "$TMP/$ASSET" -C "$TMP"

BIN_DIR="$HOME/.local/bin"
if [ ! -w "$BIN_DIR" ] && [ ! -d "$BIN_DIR" ]; then
  if mkdir -p "$BIN_DIR" 2>/dev/null && [ -w "$BIN_DIR" ]; then
    :
  else
    BIN_DIR="/usr/local/bin"
    SUDO="sudo"
  fi
fi

SUDO="${SUDO:-}"
for bin in textbop textbop-desktop; do
  if [ -f "$TMP/$bin" ]; then
    $SUDO install -m 0755 "$TMP/$bin" "$BIN_DIR/$bin"
  elif [ -f "$TMP/$bin.tar.gz" ]; then
    echo "Error: unexpected layout for $bin" >&2; exit 1
  else
    echo "Error: $bin not found in archive" >&2; exit 1
  fi
done

APP_DIR="$HOME/.local/share/applications"
mkdir -p "$APP_DIR"
cat > "$APP_DIR/textbop.desktop" <<'DESKTOP'
[Desktop Entry]
Name=TextBop
Exec=textbop-desktop
Icon=textbop
Type=Application
Categories=Utility
DESKTOP

ICON_DIR="$HOME/.local/share/icons"
ICON="$ICON_DIR/textbop.png"
if [ ! -f "$ICON" ]; then
  REPO_ICON="apps/desktop/src-tauri/icons/icon.png"
  if [ -f "$REPO_ICON" ]; then
    mkdir -p "$ICON_DIR"
    cp "$REPO_ICON" "$ICON"
  else
    echo "Note: icon not found (repo icon missing); skipping icon."
  fi
fi

echo
echo "Installed to $BIN_DIR"
echo "Next steps:"
echo "  - Ensure $BIN_DIR is on your PATH"
echo "  - Run 'textbop' (CLI) or 'textbop-desktop' (GUI)"
echo "  - Desktop entry: $APP_DIR/textbop.desktop"
