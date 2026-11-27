#!/usr/bin/env bash
set -euo pipefail
rm -f "$HOME/.local/bin/rex-companion" "$HOME/.local/share/applications/rex-companion.desktop"
HYPR_KEYBINDS="$HOME/.config/hypr/config/keybinds.lua"
if [[ -f "$HYPR_KEYBINDS" ]] && grep -Fq 'hl.bind(mainMod .. " + SPACE", hl.dsp.exec_cmd("/home/greg/.local/bin/rex-companion"))' "$HYPR_KEYBINDS"; then
  sed -i '/mainMod \.\. " + SPACE"/c\hl.bind(mainMod .. " + SPACE", hl.dsp.exec_cmd("serpantinum msg toggle launcher"))' "$HYPR_KEYBINDS"
  echo "Raccourci Super+Espace restauré pour le lanceur Serpantinum."
fi
if [[ -f "$HYPR_KEYBINDS" ]] && grep -Fq 'hl.bind(mainMod .. " + P", hl.dsp.exec_cmd("/home/greg/.local/bin/rex-companion"))' "$HYPR_KEYBINDS"; then
  sed -i '\|hl.bind(mainMod .. " + P", hl.dsp.exec_cmd("/home/greg/.local/bin/rex-companion"))|d' "$HYPR_KEYBINDS"
  echo "Raccourci Super+P de REx supprimé."
fi
echo "Binaire et raccourci supprimés. Les données dans ~/.local/share/rex-reincarnated sont conservées."
