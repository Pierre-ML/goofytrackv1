#!/usr/bin/env bash
# Vérifie que Strox joué dans Godot donne, au bit près, le même état à chaque pas que Strox en natif :
# le scénario intégré, puis tous les scénarios de strox-ref joués sur le sol plat.
# Variable GODOT : chemin de l'exécutable Godot 4.7 (version console).
# Fichiers générés sous target/ (jamais commités).
set -euo pipefail

GODOT="${GODOT:-C:/Users/pierr/Desktop/godot/Godot_v4.7.2-stable_win64_console.exe}"
RACINE="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$RACINE"

echo "== Compilation de l'extension"
cargo build -p strox-godot

echo "== Commandes des scénarios de strox-ref"
mkdir -p target/godot-scenarios
rm -f target/godot-scenarios/*.cmd target/godot-scenarios/*.bin
cargo run -q -p strox-ref --release --bin scenarios-godot -- target/godot-scenarios/commandes >/dev/null

echo "== Références natives"
mkdir -p target
cargo run -q -p strox-godot --bin reference -- target/reference_sol_plat.bin
cargo run -q -p strox-godot --bin reference -- --scenarios target/godot-scenarios/commandes target/godot-scenarios/references >/dev/null

echo "== Import du projet Godot"
if [ ! -f godot/.godot/extension_list.cfg ]; then
    "$GODOT" --headless --path godot --editor --quit >/dev/null 2>&1 || true
fi

echo "== Test dans Godot : scénario intégré"
REFERENCE="$(cd target && pwd)/reference_sol_plat.bin"
"$GODOT" --headless --path godot -s res://tests/sol_plat.gd -- "$REFERENCE"

echo "== Test dans Godot : scénarios de strox-ref"
DOSSIER="$(cd target/godot-scenarios/references && pwd)"
"$GODOT" --headless --path godot -s res://tests/scenarios.gd -- "$DOSSIER"

echo "== Test dans Godot : circuits (pistes .piste et, si présentes, commandes du pilote)"
"$GODOT" --headless --path godot -s res://tests/circuits.gd -- "$RACINE/target/pilote-strox"

echo "== Test dans Godot : replays (rejeu identique au pas près, état final compris, aller-retour par fichier)"
"$GODOT" --headless --path godot -s res://tests/replays.gd -- "$RACINE/target/pilote-strox"

echo "== Test dans Godot : systèmes du mod (sable, boîte de vitesses, endurance, collisions entre voitures)"
"$GODOT" --headless --path godot -s res://tests/systemes.gd -- "$RACINE/target/pilote-strox"

echo "== Test dans Godot : socle d'interface (traductions, pile d'écrans, focus, modale, onglets)"
"$GODOT" --headless --path godot -s res://tests/ui.gd

echo "== Test dans Godot : paramètres (valeurs par défaut, sauvegarde, application, écran)"
"$GODOT" --headless --path godot -s res://tests/parametres.gd

echo "== Test dans Godot : accueil et pistes (catalogue, liste, page de piste, navigation)"
"$GODOT" --headless --path godot -s res://tests/pistes.gd
