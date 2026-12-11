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

## Décors

La classe `DecorCircuit` (`src/decor.rs`, RefCounted) rend affichables dans Godot les décors que `goofy-logic` génère pour le jeu : la géométrie reste calculée en Rust (celle de `monaco.rs` et `town.rs`, graine comprise : 1929 pour Monaco, celle du style de la ville pour les autres), Godot ne fait que l'afficher. Le JSON du circuit est mis à plat comme le font `apex-monaco.js` et `apex-town.js` (`src/decor/encodage.rs`, les clés gardent l'ordre du fichier).

- `DecorCircuit.circuits()` : les clés (`monaco`, `spa`, `montbeliard`, `strasbourg`, `dijon`, `forest`).
- `construire(cle, octets)` : `octets` = le JSON du circuit lu par `FileAccess.get_file_as_bytes("res://assets/decors/<cle>/<cle>.json")` (ça marche aussi une fois le jeu exporté, à condition que le filtre d'export inclue `*.json`). Rend un `Array` de `Dictionary` `{maillage: ArrayMesh, materiau: String, ombre: bool}` ; vide, avec une erreur en console, si le décor est impossible.
- `statistiques()` : ce que la dernière construction a dessiné (`batiments`, `arbres`, `garages`, `yachts` pour Monaco ; `detailles`, `sapins`, `tribunes`, `rochers`, `lampadaires` pour les villes).

goofy-logic ne connaît pas de matières par nom : il rend deux maillages par circuit, des triangles à plat avec une couleur **linéaire** par sommet. Les rôles sont donc `"sol"` (terrain : relief, routes, eau, parcs, quais, mer ; ne projette pas d'ombre) et `"decor"` (bâtiments, arbres, tribunes, yachts, tunnel… ; projette de l'ombre). Une seule matière convient, comme dans le jeu : `StandardMaterial3D` avec `vertex_color_use_as_albedo = true`. Le repère est celui du jeu (mètres, y vers le haut, main droite, départ à l'origine), identique à Godot ; seul l'ordre des sommets de chaque triangle est inversé (three.js et Godot n'ont pas le même sens de face avant). Les maillages sont lourds (de 0,5 à 2,2 millions de sommets par circuit, 0,4 à 1,2 s à construire) : à construire une fois, hors du thread principal en jeu.

Scène d'essai : `godot/scenes/essai_decor.tscn` (variable exportée `cle`, ou variable d'environnement `GOOFY_DECOR`).

Pas couvert : les montagnes, forêts et rochers d'`apex-scenery.js` (`scenery::build`) calculent à partir des sommets de la couronne de montagnes de PolyTrack (`Original::read` exige cette grille polaire, 7 anneaux) : sans ce maillage, impossible de les produire ; idem pour les environnements Été, Hiver, Désert et Riviera. À refaire avec un terrain propre à Godot. Monaco et les villes ont leur propre relief et n'en dépendent pas.
