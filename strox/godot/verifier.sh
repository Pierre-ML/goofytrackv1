#!/usr/bin/env bash
# Vérifie que Strox joué dans Godot donne, au bit près, le même état à chaque pas que Strox en natif.
# Variable GODOT : chemin de l'exécutable Godot 4.7 (version console).
set -euo pipefail

GODOT="${GODOT:-C:/Users/pierr/Desktop/godot/Godot_v4.7.2-stable_win64_console.exe}"
RACINE="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$RACINE"

echo "== Compilation de l'extension"
cargo build -p strox-godot

echo "== Référence native"
mkdir -p target
cargo run -q -p strox-godot --bin reference -- target/reference_sol_plat.bin

echo "== Import du projet Godot"
if [ ! -f godot/.godot/extension_list.cfg ]; then
    "$GODOT" --headless --path godot --editor --quit >/dev/null 2>&1 || true
fi

echo "== Test dans Godot"
REFERENCE="$(cd target && pwd)/reference_sol_plat.bin"
"$GODOT" --headless --path godot -s res://tests/sol_plat.gd -- "$REFERENCE"
