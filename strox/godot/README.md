# strox-godot

La GDExtension de Strox : une couche fine qui expose le moteur physique à Godot (classe `SimulationStrox`).

- `src/sol_plat.rs` : le sol plat, la sérialisation exacte de l'état et le scénario de test, sans dépendance à Godot.
- `src/rendu.rs` : le transform des roues et le son du moteur, sans dépendance à Godot (testés en natif).
- `src/extension.rs` : la classe Godot `SimulationStrox` (voir « API » plus bas).
- `src/bin/reference.rs` : référence native. Joue le scénario avec Strox directement et écrit un fichier (par pas : l'octet des commandes, puis les 85 octets de l'état).

Vérification (Godot 4.7, chemin dans la variable `GODOT`) :

```
bash strox/godot/verifier.sh
cargo test -p strox-godot
```

Le script compile l'extension, puis vérifie deux choses, importe le projet `godot/` si besoin et rejoue tout dans Godot sans affichage (l'état doit être identique au bit près à chaque pas) :

- le scénario intégré de `sol_plat.rs` (`tests/sol_plat.gd`) ;
- tous les scénarios fixes de strox-ref (acceleration, freinage, marche_arriere, roue_libre, virages, braquage_arret, slalom, freinage_en_virage, pulse, repos) joués sur le sol plat (`tests/scenarios.gd`, une ligne par scénario : nom, pas, OK ou premier pas divergent).

Chaîne : `cargo run -p strox-ref --release --bin scenarios-godot -- <dossier>` écrit un fichier `<nom>.cmd` par scénario (un octet de commandes par pas) ; `cargo run -p strox-godot --bin reference -- --scenarios <dossier .cmd> <dossier sortie>` les joue en natif et écrit les `<nom>.bin` de référence. Tout est généré sous `target/`.

## API de `SimulationStrox` (RefCounted)

Simulation et état (un pas = 1 ms exactement) :

- `creer_sol_plat()` : pose une voiture au départ du sol plat.
- `pas(haut, droite, bas, gauche, reset)` : avance d'un pas. Sans voiture créée, sans effet.
- `recommencer()` : voiture au départ, compteur de pas à 0, boîte du son remise au point mort ; rejoue ensuite au bit près ce que jouerait une simulation neuve.
- `position()` (centre de masse), `rotation()` (caisse), `vitesse_kmh()` (négative en marche arrière), `numero_pas()`, `etat_octets()`.
- `braquage()` : angle de braquage des roues avant, en radians, positif à gauche. `feu_stop()` : « bas » freine à ce pas (et ne fait pas reculer).

Roues (0 et 1 avant, 2 et 3 arrière) :

- `roue_position(i)` : `Vector3` monde du centre de la roue après le dernier pas (point d'attache de la suspension + direction de suspension × longueur de suspension, comme `updateWheelTransform` de Bullet).
- `roue_rotation(i)` : `Quaternion` monde de la roue, braquage et rotation compris.
- `roue_contact(i)` : la roue touche le sol.
- Hors de 0..3 (ou sans voiture) : `Vector3.ZERO`, `Quaternion.IDENTITY`, `false`.

Convention des roues : la position et la rotation sont dans le même repère monde que `position()` et `rotation()` de la caisse. Le nœud d'une roue du modèle est dans le repère de la caisse (ses axes x, y, z sont ceux de la caisse quand la roue n'est ni braquée ni tournée) et **son axe de rotation est l'axe X local**. Le quaternion est donc `braquage (autour du haut de la caisse) · rotation (autour de l'axe de la roue) · orientation de la caisse` ; une roue qui avance tourne dans le sens positif autour de X local. Au repos, sans braquage, `roue_rotation(i)` vaut `rotation()` de la caisse. Un nœud de roue rattaché directement au monde reçoit `transform = Transform3D(Basis(roue_rotation(i)), roue_position(i))` ; la caisse elle-même n'est pas son parent (sinon les composer deux fois).

Son du moteur (la boîte de vitesses du mod, `crates/goofy-logic/src/gearbox.rs`, appelée directement en Rust avec les mêmes entrées que `ApexGearbox.engine()` du jeu ; elle n'agit pas sur la physique) :

- `definir_carrosserie(nom)` : `"r26"` (défaut) et `"mp4_7a"` (les sept rapports des F1), `"laguna"` (six rapports), `"calibra"` (cinq). Nom inconnu : avertissement, rien de changé.
- `moteur_son()` : `Dictionary` avec `hauteur` (float, facteur pour `AudioStreamPlayer.pitch_scale`), `volume` (float, gain linéaire, 0,285 au plus comme dans le jeu), `coupure` (bool, allumage coupé pendant un changement de rapport), `rapport` (int : 0 point mort, -1 marche arrière, 1 à 7 sinon), `voyants` (int, voyants du compte-tours allumés, sur 12).
- `definir_moteur_en_marche(bool)` : le jeu ne met le moteur en marche que pour une voiture partie et pas arrivée ; vrai par défaut.

`moteur_son()` fait avancer la boîte : à appeler une fois par image (comme le jeu), pas à chaque pas. Le temps de la boîte est `numero_pas() × 0,001 s`, jamais l'horloge ; rappelée au même pas, elle rend le même son. Entrées : vitesse en km/h ; gaz = la force du moteur n'est pas nulle (« haut », ou « bas » en marche arrière) ; frein = « bas » avec le feu stop ; marche arrière = « bas » sans feu stop avec des gaz ; au sol = au moins une roue en contact ; en marche (voir ci-dessus).

## Vitesse

Le dev du dépôt compile `strox`, `strox-course` et `goofy-logic` en `opt-level = 3` (`[profile.dev.package.*]` du `Cargo.toml` racine) pour que l'extension chargée en debug par l'éditeur tienne 1 000 pas/s en temps réel ; cela ne change pas les résultats. Le test `cargo test -p strox-godot vitesse -- --nocapture` chronomètre 10 000 pas (avec le son et les roues une fois par image).
