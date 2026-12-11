# strox-godot

La GDExtension de Strox : une couche fine qui expose le moteur physique à Godot (classe `SimulationStrox`).

- `src/sol_plat.rs` : le sol plat, la sérialisation exacte de l'état et le scénario de test, sans dépendance à Godot.
- `src/extension.rs` : la classe Godot. `creer_sol_plat()`, `pas(haut, droite, bas, gauche, reset)` (un pas de 1 ms), `position()`, `rotation()`, `vitesse_kmh()`, `numero_pas()`, `etat_octets()`.
- `src/bin/reference.rs` : référence native. Joue le scénario avec Strox directement et écrit un fichier (par pas : l'octet des commandes, puis les 85 octets de l'état).

Vérification (Godot 4.7, chemin dans la variable `GODOT`) :

```
bash strox/godot/verifier.sh
cargo test -p strox-godot
```

Le script compile l'extension, génère la référence, importe le projet `godot/` puis rejoue le scénario dans Godot sans affichage : l'état doit être identique au bit près à chaque pas.
