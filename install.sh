#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
XLSX_DIR="/home/greg/Documents/Rex/rex-table/xlsx"
for tool in rustc cargo; do
  command -v "$tool" >/dev/null 2>&1 || { echo "Outil manquant : $tool (sudo pacman -S rust)" >&2; exit 1; }
done
for pkg in base-devel pkgconf libxkbcommon wayland libx11 mesa; do
  pacman -Q "$pkg" >/dev/null 2>&1 || { echo "Dépendance manquante : $pkg (sudo pacman -S $pkg)" >&2; exit 1; }
done
cargo build --release --manifest-path "$ROOT/Cargo.toml"
XLSX="$(find "$XLSX_DIR" -maxdepth 1 -type f -iname '*.xlsx' -printf '%T@ %p\n' 2>/dev/null | sort -nr | head -n1 | sed 's/^[^ ]* //')"
if [[ -z "$XLSX" || ! -f "$XLSX" ]]; then
  echo "Aucun classeur .xlsx trouvé dans $XLSX_DIR" >&2
  exit 1
fi
mkdir -p "$HOME/.local/bin" "$HOME/.local/share/applications" "$HOME/.local/share/rex-reincarnated"
install -m755 "$ROOT/target/release/rex-companion" "$HOME/.local/bin/rex-companion"
install -m644 "$XLSX" "$HOME/.local/share/rex-reincarnated/$(basename "$XLSX")"
cat > "$HOME/.local/share/applications/rex-companion.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=REx: Reincarnated Companion
Comment=Encyclopédie et outils pour REx: Reincarnated
Exec=$HOME/.local/bin/rex-companion
Icon=applications-games
Terminal=false
Categories=Game;Utility;
EOF
HYPR_KEYBINDS="$HOME/.config/hypr/config/keybinds.lua"
if [[ -f "$HYPR_KEYBINDS" ]]; then
  if grep -Fq 'mainMod .. " + SPACE"' "$HYPR_KEYBINDS"; then
    sed -i '/mainMod \.\. " + SPACE"/c\hl.bind(mainMod .. " + SPACE", hl.dsp.exec_cmd("serpantinum msg toggle launcher"))' "$HYPR_KEYBINDS"
  else
    printf '\nhl.bind(mainMod .. " + SPACE", hl.dsp.exec_cmd("serpantinum msg toggle launcher"))\n' >> "$HYPR_KEYBINDS"
  fi
  if grep -Fq 'mainMod .. " + P"' "$HYPR_KEYBINDS"; then
    sed -i '/mainMod \.\. " + P"/c\hl.bind(mainMod .. " + P", hl.dsp.exec_cmd("/home/greg/.local/bin/rex-companion"))' "$HYPR_KEYBINDS"
  else
    printf 'hl.bind(mainMod .. " + P", hl.dsp.exec_cmd("/home/greg/.local/bin/rex-companion"))\n' >> "$HYPR_KEYBINDS"
  fi
  echo "Raccourcis Hyprland configurés : Super+Espace lance Serpantinum, Super+P lance REx."
fi
echo "Installé dans $HOME/.local/bin/rex-companion"
