#!/usr/bin/env bash
set -euo pipefail

rm -f "$HOME/.local/bin/rex-companion" "$HOME/.local/share/applications/rex-companion.desktop"

echo "Removed binary and desktop entry."
echo "Your save data and workbooks in ~/.local/share/rex-reincarnated were kept."
