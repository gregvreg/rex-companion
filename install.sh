#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
DATA_DIR="$HOME/.local/share/rex-reincarnated"
BIN_DIR="$HOME/.local/bin"
APP_DIR="$HOME/.local/share/applications"

for tool in rustc cargo; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    echo "Missing required tool: $tool (install Rust via https://rustup.rs or your package manager)" >&2
    exit 1
  fi
done

echo "Building rex-companion (release)..."
cargo build --release --manifest-path "$ROOT/Cargo.toml"

mkdir -p "$BIN_DIR" "$APP_DIR" "$DATA_DIR"
install -m755 "$ROOT/target/release/rex-companion" "$BIN_DIR/rex-companion"

# Install either an explicitly passed .xlsx workbook or the bundled one from data/
XLSX="${1:-}"
if [[ -z "$XLSX" && -d "$ROOT/data" ]]; then
  XLSX="$(find "$ROOT/data" -maxdepth 1 -type f -iname '*.xlsx' -printf '%T@ %p\n' 2>/dev/null | sort -nr | head -n1 | sed 's/^[^ ]* //')"
fi

if [[ -n "$XLSX" && -f "$XLSX" ]]; then
  install -m644 "$XLSX" "$DATA_DIR/$(basename "$XLSX")"
  echo "Installed workbook: $(basename "$XLSX") -> $DATA_DIR"
else
  echo "No bundled .xlsx found in $ROOT/data; you can pick any .xlsx file in Settings -> Workbook."
fi

ICON_DIR="$HOME/.local/share/icons/hicolor/256x256/apps"
ICON_NAME="applications-games"
if [[ -f "$ROOT/assets/icon.png" ]]; then
  mkdir -p "$ICON_DIR"
  install -m644 "$ROOT/assets/icon.png" "$ICON_DIR/rex-companion.png"
  ICON_NAME="rex-companion"
fi

cat > "$APP_DIR/rex-companion.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=REx: Reincarnated Companion
Comment=Desktop companion for exploring, collecting, and tracking REx: Reincarnated blocks
Exec=$BIN_DIR/rex-companion
Icon=$ICON_NAME
Terminal=false
Categories=Game;Utility;
EOF

echo "Installed binary to $BIN_DIR/rex-companion"
echo "Desktop entry created at $APP_DIR/rex-companion.desktop"
echo "Make sure $BIN_DIR is in your PATH, or launch REx: Reincarnated Companion from your app launcher."
