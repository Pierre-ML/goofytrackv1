# Pistes pour Godot : inventaire des pièces des 8 circuits du mod et des 17 pistes officielles

Inventaire de l'étape 3 de `docs/PASSAGE-GODOT.md`. Les chiffres viennent du décodage réel des fichiers `assets/tracks/*.track`, sans lire `game/base/`.

## Méthode et commande

Un petit programme Rust temporaire (hors du dépôt, supprimé du dépôt : aucun fichier de code n'a été ajouté) qui dépend de `strox-ref` et de `polysim` (copie vendue `strox/ref/vendor/polysim`) par chemin. Pour chacun des 8 circuits :

1. `strox_ref::pistes::depuis_fichier(racine, "<cle>")` lit `assets/tracks/<cle>.track` et, pour les circuits du mod, enregistre leurs pièces (`pistes_mod.rs`, mêmes `.glb` et `checksums.json` que le jeu) avant tout chargement des assets de polysim ;
2. `decode_track` (`polysim/src/simulation/track.rs`, décodeur qui connaît aussi les pièces du mod) donne l'environnement, les tuiles, les rotations, les ordres de points de passage ;
3. `strox_ref::geometrie::geometrie(code)` donne la pose de départ, la montagne (repère local, `mountainOffset`) et le plan `y = 0` ;
4. `polysim::data_reader::assets()` donne, par identifiant de pièce, les triangles de collision, le détecteur et le décalage de départ ; les dimensions sont la boîte englobante de ces triangles (une mesure, rien n'est copié).

Commande : `CARGO_TARGET_DIR=<repo>/target cargo run --release` dans le projet temporaire (sortie lue telle quelle). Pour refaire le même décodage sans ce programme : `cargo run -p strox-ref --release --bin octets -- --piste <cle> --scenario pilote` charge la même piste.

Rappels : la grille fait 5 m par tuile, une pièce standard fait 20 m = 4 tuiles (les tuiles des fichiers sont comptées après ajout du minimum de la piste). La position d'une pièce dans le monde est `tuile x 5 m`, son origine est au centre de sa boîte de 20 m. Un détecteur est dans le repère de la pièce ; `taille` = côtés entiers de la boîte (demi-côtés = taille / 2, voir `strox/course`).

## 1. Les circuits

Légende des rôles : route = maillage de collision de tout le circuit en une pièce ; départ = pièce portant la pose de la voiture (décalage de départ) ; point de passage et arrivée = pièces à détecteur.

Les « pièces du mod » sont celles déclarées par `crates/goofy-build/src/tracks.rs` (`CIRCUITS`, 228 à 255) plus celles du JSON de Monaco (226, 240 à 243). Seul **Killer Loop** n'utilise que des pièces standard de PolyTrack.

| Circuit | Fichier | Pièces | Pièces du mod (id x nombre) | Pièces standard (id x nombre) | Points de passage (ordres) | Environnement |
|---|---|---|---|---|---|---|
| Killer Loop | `killer_loop.track` | 85 | aucune | 10 x74, 11 x4, 12 x4, 65 x1, 74 x1, 91 x1 | 1 (ordre 0) | Summer, `sun_dir` 28 |
| Goofy Coaster | `coaster.track` | 7 | 232 x1 (route), 233 x1 (départ), 234 x4 (points de passage), 235 x1 (arrivée) | aucune | 4 (0 à 3) | Summer, `sun_dir` 29 |
| Dijon | `dijon.track` | 7 | 252 x1, 253 x1, 254 x4, 255 x1 | aucune | 4 (0 à 3) | Summer, 29 |
| Forest Speedway | `forest.track` | 8 | 228 x1, 229 x1, 230 x5, 231 x1 | aucune | 5 (0 à 4) | Summer, 30 |
| Monaco GP | `monaco.track` | 7 | 240 x1, 241 x1, 242 x4, 243 x1 | aucune | 4 (0 à 3) | Summer, 29 |
| Montbéliard | `montbeliard.track` | 7 | 244 x1, 245 x1, 246 x4, 247 x1 | aucune | 4 (0 à 3) | Summer, 29 |
| Spa-Francorchamps | `spa.track` | 7 | 236 x1, 237 x1, 238 x4, 239 x1 | aucune | 4 (0 à 3) | Summer, 29 |
| Strasbourg | `strasbourg.track` | 7 | 248 x1, 249 x1, 250 x4, 251 x1 | aucune | 4 (0 à 3) | Summer, 29 |

Total : 135 pièces posées sur les 8 circuits, dont 85 pour Killer Loop seul. Aucun circuit ne mélange pièces du mod et pièces standard.

Rôle des identifiants du mod (même rôle dans chaque circuit) : route = le premier id du circuit (`ids.road`), départ = `ids.start`, point de passage = `ids.checkpoint` (une pièce par point de passage, avec son ordre), arrivée = `ids.finish`.

| Circuit | route | départ | point de passage | arrivée | route « pit lane ouverte » (déclarée, absente du `.track`) |
|---|---|---|---|---|---|
| Goofy Coaster | 232 | 233 | 234 | 235 | aucune |
| Forest Speedway | 228 | 229 | 230 | 231 | 227 (`ForestRoad`, la route sans le mur qui ferme la pit lane) |
| Monaco GP | 240 | 241 | 242 | 243 | 226 (`MonacoRoadOpen`) |
| Spa | 236 | 237 | 238 | 239 | aucune |
| Montbéliard | 244 | 245 | 246 | 247 | aucune |
| Strasbourg | 248 | 249 | 250 | 251 | aucune |
| Dijon | 252 | 253 | 254 | 255 | aucune |

Les routes ouvertes 226 et 227 sont envoyées au moteur avec les autres pièces mais ne sont posées que dans les courses d'endurance (jamais dans les `.track`). Pour Godot : les garder dans le catalogue de pièces du circuit.

Pose, départ, arrivée et montagne, tels que décodés :

| Circuit | Tuile du départ | Hauteur d'apparition (position de la voiture) | Arrivée (tuile) | Tuiles x / y / z occupées | Montagne |
|---|---|---|---|---|---|
| Killer Loop | (0, 0, 0), pièce 91 | (10 ; 0,35 ; -1,35) : le décalage de la pièce (-10 ; 0,35 ; 1,35) tourné de 180 degrés | (0, 0, 4), pièce 74 | x 0..36, y 0, z -44..16 | oui |
| Goofy Coaster | (0, 12, 0) | y = 60,35 (12 x 5 + 0,35) | (0, 12, 4) | x 0..177, y 3..14, z -92..4 | oui |
| Dijon | (0, 1, 0) | y = 5,35 | (0, 1, 4) | x -53..213, y 1, z -159..73 | oui |
| Forest Speedway | (0, 2, 0) | y = 10,13 (décalage 0,13 : la voiture est posée sur la route) | (0, 2, -4) | x 0..106, y 2..6, z -4..116 | non |
| Monaco GP | (0, 1, 0) | y = 5,18 (décalage 0,18) | (0, 1, 4) | x 0..131, y 1..8, z -123..49 | oui |
| Montbéliard | (0, 1, 0) | y = 5,35 | (0, 1, 4) | x -104..0, y 1, z -42..45 | oui |
| Spa | (0, 11, 0) | y = 55,35 | (0, 11, 4) | x -160..46, y 2..21, z 0..370 | oui |
| Strasbourg | (0, 1, 0) | y = 5,35 | (0, 1, 4) | x 0..163, y 1, z -123..125 | oui |

Dans tous les cas : la voiture apparaît en (0 ; y ; 0) du repère de la piste (sauf Killer Loop, voir ci-dessus), orientée par le quaternion (0 ; 1 ; 0 ; 0) (demi-tour sur l'axe y) : elle roule vers -z, et l'arrivée est 4 tuiles (20 m) derrière le départ (+z), sauf Forest où elle est à -z (0, 2, -4). Pour les circuits du mod, la route est posée en (0, niveau, 0) avec le niveau du départ (`level` du JSON) et ses sommets sont dans le repère du circuit.

Tuiles des points de passage (x, y, z, rotation 0 ou 1) : elles sont dans les JSON (`checkpoints`) et se recoupent avec les `.track` ; la numérotation d'ordre dans le fichier n'est pas triée (ex. Dijon : ordres 0, 3, 1, 2 dans l'ordre de lecture), seul l'ordre compte.

Pour la pièce du mod, les trois maillages de portes ont les mêmes sommes de contrôle sur Dijon, Montbéliard, Spa, Strasbourg et Monaco (départ `39850c4b...`, point de passage `73b386b3...`, arrivée `3a5f7db1...` dans les `checksums.json`) : une seule géométrie de départ / point de passage / arrivée sert à ces cinq circuits. Forest (portes plus larges) et Coaster (portes plus étroites) ont les leurs.

### Pièces du mod : géométrie mesurée

Maillages de collision (triangles non indexés, repère de la pièce) ; boîte englobante en mètres.

| Id | Rôle | Triangles | Taille x / y / z (m) | Détecteur (centre ; taille ; type) | Décalage de départ |
|---|---|---|---|---|---|
| 232 | route Coaster | 164 514 | 900,5 / 84,4 / 824,7 (y de -72 à 12,4) | aucun | aucun |
| 233 | départ Coaster | 2 | 13,0 / 0 / 0,6 | aucun | (0 ; 0,35 ; 0) |
| 234 | point de passage Coaster | 38 | 17,0 / 6,9 / 1,0 | (0 ; 3,5 ; 0) ; (20 ; 7 ; 1) ; type 0 | aucun |
| 235 | arrivée Coaster | 38 | 17,0 / 6,9 / 0,9 | (0 ; 3,5 ; 0) ; (20 ; 7 ; 1) ; type 1 | aucun |
| 228 | route Forest (avec murs invisibles) | 90 063 | 1600 / 97,4 / 1920 (terrain compris) | aucun | aucun |
| 229 | départ Forest | 2 | 18,0 / 0 / 0,6 | aucun | (0 ; 0,13 ; 0) |
| 230 | point de passage Forest | 38 | 37,8 / 6,8 / 1,0 | (0 ; 3,5 ; 0) ; (40,8 ; 7 ; 1) ; type 0 | aucun |
| 231 | arrivée Forest | 76 | 37,8 / 6,8 / 1,8 | (0 ; 3,5 ; 0) ; (40,8 ; 7 ; 1) ; type 1 | aucun |
| 236 | route Spa | 74 624 | 1418,7 / 108,8 / 2150,4 | aucun | aucun |
| 240 | route Monaco | 70 592 | 676,8 / 44,4 / 1069,4 | aucun | aucun |
| 244 | route Montbéliard | 38 784 | 566,7 / 9,3 / 576,0 | aucun | aucun |
| 248 | route Strasbourg | 24 228 | 965,5 / 9,3 / 1614,4 | aucun | aucun |
| 252 | route Dijon | 26 208 | 1351,6 / 9,3 / 1456,9 | aucun | aucun |
| 237, 241, 245, 249, 253 | départ (Spa, Monaco, Montbéliard, Strasbourg, Dijon) | 2 | 15,0 / 0 / 0,6 | aucun | (0 ; 0,35 ; 0), Monaco (0 ; 0,18 ; 0) |
| 238, 242, 246, 250, 254 | point de passage | 38 | 20,8 / 6,8 / 1,0 | (0 ; 3,5 ; 0) ; (23,8 ; 7 ; 1) ; type 0 | aucun |
| 239, 243, 247, 251, 255 | arrivée | 76 | 20,8 / 6,8 / 1,8 | (0 ; 3,5 ; 0) ; (23,8 ; 7 ; 1) ; type 1 | aucun |

Les pièces 226 et 227 (routes ouvertes) se mesurent de la même façon avec le même programme si besoin ; elles ne sont pas dans les `.track`.

## 2. Pièces standard de PolyTrack utilisées

Seul Killer Loop en utilise. Le code Rust ne donne pas de nom aux identifiants standard (seulement trois listes : points de passage `[52, 65, 75, 77]`, départs `[5, 91, 92, 93]`, arrivées `[74, 6, 78, 76]` ; et le nom `StartWide` pour l'id 91 dans `crates/goofy-build/src/patch/circuits.rs`). Les rôles ci-dessous sont déduits de ces listes, des détecteurs et de la géométrie mesurée ; aucun nom n'est repris de `game/base/`.

Toutes les pièces standard ont leur dessus plat à y = 0,21 m (repère de la pièce) et des bords ou murs jusqu'à y = 0,94 m ; l'origine est au centre de la boîte de 20 m (4 tuiles). Hauteur de la voiture posée sur une pièce standard : le décalage de départ est de 0,35 m.

| Id | Rôle | Triangles | Boîte englobante x / y / z (m) | Dessus plat (y = 0,21) | Détecteur | Décalage de départ | Circuits | Exemplaires |
|---|---|---|---|---|---|---|---|---|
| 10 | route droite de 20 m (une ligne de 4 tuiles), bord ouvert d'un côté | 72 | x -10..6,57 (16,57), y -0,001..0,94, z -10..10 (20) | x -10..5,57, z -10..10 | aucun | aucun | Killer Loop | 74 |
| 11 | tuile pleine 20 x 20 m (remplissage des angles intérieurs) | 76 | x -10..10, y -0,001..0,94, z -10..10 | x -10..10, z -10..10 | aucun | aucun | Killer Loop | 4 |
| 12 | angle de 90 degrés, bord arrondi côté extérieur | 112 | x -6,57..10 (16,57), y -0,001..0,94, z -6,57..10 (16,57) | x -5,57..10, z -5,57..10 | aucun | aucun | Killer Loop | 4 |
| 65 | point de passage large (portique) | 180 | x -6,57..26,57 (33,13), y -0,001..4,92, z -10..10 | x -5,57..25,57, z -10..10 | centre (10 ; 2,2 ; 0), taille (30,6 ; 3,8 ; 1), type 0 | aucun | Killer Loop | 1 |
| 74 | arrivée large (portique, 596 triangles, fait aussi la ligne) | 596 | x -6,57..26,57 (33,13), y -0,001..4,92, z -10..10 | x -5,57..25,57, z -10..10 | centre (10 ; 2,2 ; 0), taille (30,6 ; 3,8 ; 2), type 1 | aucun | Killer Loop | 1 |
| 91 | départ large (`StartWide`) | 156 | x -6,57..26,57 (33,13), y -0,001..0,94, z -10..10 | x -5,57..25,57, z -10..10 | aucun | (-10 ; 0,35 ; 1,35) | Killer Loop | 1 |

Dimensions en tuiles de 5 m : toutes les pièces standard de Killer Loop occupent 4 x 4 tuiles (20 x 20 m) ; les trois pièces larges (65, 74, 91) dépassent de la boîte de 20 m sur +x (jusqu'à 26,57 m, soit un peu plus de 3 tuiles : le centre du détecteur est à x = 10 m et le décalage de départ à x = -10 m) et se posent sur la tuile de leur origine. Pour garder les tracés valides, Godot doit refaire ces pièces avec exactement ces boîtes et ces triangles de dessus : la voiture est posée à y = 5 x tuile_y + 0,35 et les tuiles sont à pas de 4.

Disposition de Killer Loop (tuiles x, z) : un anneau rectangulaire de 36 x 60 tuiles. Angles `12` en (0,-44), (36,-44), (0,16), (36,16) ; remplissages `11` en (4,-40), (4,12), (32,-40), (32,12) ; les 74 pièces `10` forment les côtés (rotations 0 à 3 selon le côté) ; départ `91` en (0,0,0), arrivée `74` en (0,0,4), le seul point de passage `65` en (32,0,-12) (rotation 0). Les pièces standard sont toutes posées au niveau y = 0.

Pièces standard du banc de test, hors circuits : 25 (dalle plate 20 x 20 m, 12 triangles), 92 (départ plat 20 x 20 m, dessus 0,21 m), 76 (arrivée plate) servent à la piste « plate » de `strox-ref`.

## 3. Ce que le moteur physique reçoit en plus des pièces

Source : `strox/course/src/lib.rs` (`Catalogue::piste`), `strox/moteur/src/piste.rs`, `strox/ref/vendor/polysim` (`prepared.rs`, `track.rs`), `strox/ref/src/pistes_mod.rs`, JSON des circuits.

Construction du monde d'une voiture, dans l'ordre : une pièce = un objet de collision (maillage du type, position tuile x 5 m, rotation parmi les 24 orientations, échelle 1, frottement 1, marge 0,01), puis la montagne s'il y en a une, puis le plan `y = 0`.

- **Sol** : plan infini horizontal `y = 0`, normale vers le haut, frottement 1, marge 0,01, pour les 8 circuits. Les routes sont posées au-dessus (niveau de départ de 5 m à 105 m) ; le maillage de la route Coaster descend jusqu'à y = -72 m dans son repère, soit environ y = -12 m dans le monde, donc sous le plan à cet endroit : à reproduire tel quel.
- **Frottement** : 1,0 pour toutes les pièces, la montagne et le sol.
- **Marge de collision** : 0,01 m pour les pièces et le sol, 0,02 m pour la montagne.
- **Montagne** : pour tout circuit dont aucune pièce n'a d'id « terrain propre » la montagne procédurale de polysim est chargée en collision (anneau de 8 secteurs par anneau de rayon, pas de 100 m, hauteur jusqu'à 100 m ; les secteurs 0 et 7 sont à y = 0 et laissent des ouvertures). Elle est dans son repère local avec `mountainOffset` = centre de la boîte des tuiles (y = 0), rotation identité. Rayon interne = max(200 ; 160 + demi-grande-dimension x racine de 2) ; aucune montagne si le rayon dépasse 4500 m. Mesures :

| Circuit | Montagne en collision | Triangles | `mountainOffset` (m) | Rayon interne / externe (m) | Hauteur max (m) |
|---|---|---|---|---|---|
| Killer Loop | oui | 518 | (90 ; 0 ; -70) | 372,1 / 1072,1 | 99,7 |
| Goofy Coaster | oui | 1 092 | (442,5 ; 0 ; -220) | 785,8 / 1485,8 | 99,7 |
| Dijon | oui | 1 540 | (400 ; 0 ; -215) | 1100,5 / 1800,5 | 99,7 |
| Forest Speedway | non (vide : terrain propre, id 228) | 0 | (0 ; 0 ; 0) | sans objet | sans objet |
| Monaco GP | oui | 1 064 | (327,5 ; 0 ; -185) | 768,1 / 1468,1 | 99,7 |
| Montbéliard | oui | 728 | (-260 ; 0 ; 7,5) | 527,7 / 1227,7 | 99,7 |
| Spa | oui | 2 044 | (-285 ; 0 ; 925) | 1468,1 / 2168,1 | 99,7 |
| Strasbourg | oui | 1 442 | (407,5 ; 0 ; 5) | 1036,8 / 1736,8 | 99,7 |

  Seul Forest (`terrain` dans `forest.json`, ids 228 et 227 dans `own_land_ids`) apporte son propre terrain : pas de montagne. Les 7 autres circuits (dont Killer Loop) ont la montagne de PolyTrack en collision, y compris les circuits du mod sans `terrain`. Elle commence à plus de 370 m du centre de la piste (le cercle englobant plus 160 m), donc hors de portée d'une conduite normale, mais elle ferme le monde et elle est déterministe (table fixe `RNG_TABLE`, mêmes triangles à reproduire).
- **Murs invisibles (`murs_caches`)** : seul Forest (`"hidden": true`). Le maillage `ForestRoadInvisible` est ajouté bout à bout à `ForestRoad` dans la collision de la pièce 228 (90 063 triangles en tout). Les autres circuits n'en ont pas. La route ouverte 227 est la route sans ce mur de pit lane.
- **Décalage de départ** : 0,35 m par défaut (pièces standard et mod), 0,13 m pour Forest, 0,18 m pour Monaco.
- **Largeur des portes (`gateWidth`)** : 20 m (Coaster), 23,8 m (Spa, Monaco, Montbéliard, Strasbourg, Dijon), 40,8 m (Forest) ; type de détecteur 0 pour les points de passage, 1 pour l'arrivée, boîte de hauteur 7 m centrée à 3,5 m, épaisseur 1 m.
- **Environnement** : Summer pour les 8 circuits (le moteur physique ne s'en sert pas ; seule la montagne dépend de la boîte des tuiles).

## 4. Conclusion

- **Circuits jouables sans aucune pièce standard** : 7 sur 8, Goofy Coaster, Dijon, Forest Speedway, Monaco GP, Montbéliard, Spa-Francorchamps et Strasbourg. Leurs pièces sont toutes des pièces du mod (ids 228 à 255 et les routes ouvertes 226 et 227), à reprendre telles quelles depuis `assets/tracks/<cle>/<cle>.glb`.
- **Pièces standard à refaire pour Godot** (une seule piste concernée, Killer Loop) : 6 identifiants.
  1. **91** (départ large), **74** (arrivée large) et **65** (point de passage large) : indispensables, sans elles le tour ne démarre ni ne se termine ; détecteurs et décalage de départ à reprendre exactement (section 2).
  2. **10** (route droite, 74 exemplaires), **12** (angle, 4) et **11** (tuile pleine, 4) : le corps du circuit.
  Je n'ai pas de chiffre de fréquentation par circuit : la priorité donnée ici est celle de l'ordre de dépendance dans Killer Loop.
- **Montagne** : oui pour 7 circuits sur 8 (tous sauf Forest) ; elle est générée par code (`build_mountain_mesh`, table fixe) à partir de la boîte des tuiles, à refaire dans le crate de logique de course et à fournir à Strox pour que les trajectoires restent identiques.
- Vérification par le pilote automatique : les circuits Spa et Monaco GP ont déjà des tours enregistrés dans `strox/ref/courses/` (arrivée en 290,585 s et 169,626 s, 4 points de passage). Les autres circuits n'ont pas été rejoués dans cette session.

## Pistes officielles de PolyTrack

Décision 10 du propriétaire (`docs/PASSAGE-GODOT.md`) : les 17 pistes officielles (`game/base/tracks/official/*.track` : `summer1` à `summer7`, `winter1` à `winter5`, `desert1` à `desert5`) sont reprises dans Godot avec leur tracé inchangé, c'est-à-dire le placement des pièces lu dans les `.track`. Leurs pièces sont refaites par notre code aux mêmes dimensions (aucun maillage, texture ni son de `game/base/`). Le décor autour (terrain, montagnes) est refait pour Godot. Les 70 pistes de la communauté ne sont pas reprises.

Cette section est l'inventaire des pièces à refaire. Seuls les fichiers `.track` (placement) et les mesures de la physique sont utilisés : aucune lecture des bundles JS ni du wasm de `game/base/`.

### Méthode

Même méthode qu'en tête de ce document : un petit programme Rust temporaire hors du dépôt (aucun code ajouté), qui dépend de `polysim` (`strox/ref/vendor/polysim`) par chemin et qui inclut `simulation/track.rs` comme le fait `strox/ref/src/pistes_mod.rs`. Pour chacune des 17 pistes : `decode_track` (environnement, `sun_dir`, tuiles, rotations, ordres de points de passage) et `build_mountain_mesh` (montagne). Pour chaque identifiant de pièce : `data_reader::assets()` donne les triangles de collision d'origine, le détecteur et le décalage de départ ; les boîtes sont les boîtes englobantes de ces triangles, et les « formes » sont déduites des mesures (profil de hauteur du dessus relevé par cellules de 2,5 m, nombre de triangles, boîte). Commande : `CARGO_TARGET_DIR=<repo>/target cargo run --release -j 2` dans le projet temporaire. Le même décodage se refait avec `cargo run -p strox-ref --release --bin octets -- --piste summer1 --scenario pilote` (le nom sans extension est cherché dans `game/base/tracks/official/`).

Repère et conventions (identiques aux pièces de Killer Loop, voir la section 2) : la grille fait 5 m par tuile ; une pièce standard fait 20 x 20 m (4 x 4 tuiles) au sol, son origine est au centre de sa boîte au sol ; les pièces hautes montent par pas de 5 m (une tuile). Les routes ont une surface plate à 0,2 m (0,21) et des murs de 0,9 m ; les dimensions « en tuiles » sont `(max - min) / 5`. Les pièces sont posées avec 1 des 24 orientations (axe + rotation, voir `PieceFichier`) ; les boîtes ci-dessous sont dans le repère de la pièce, avant rotation.

Total : 35 540 pièces posées pour 129 types différents (4 déjà refaits : 10, 11, 12, 65 ; les 6 de `goofy-pieces` sont 10, 11, 12, 65, 74, 91, mais 74 et 91 ne sont posés que dans Killer Loop). **Il reste 125 types à refaire.** Quatre pièces font à elles seules 25 484 des 35 540 poses (29 : 19 330 exemplaires, 20 : 2 739, 25 : 1 828, 71 : 1 587) : la moitié des types sont des formes très simples. Aucune des 17 pistes n'utilise de boucle : les « boucles et murs » demandés se limitent aux quarts-de-pipe et aux murs latéraux hauts de la famille F5.

### Par piste

| Piste | Environnement | Pièces posées | Types | Blocs de point de passage (ordres distincts) | Identifiants utilisés |
|---|---|---|---|---|---|
| `summer1.track` | Summer (sun_dir 28) | 679 | 32 | 3 (3) | 0, 2, 4, 5, 6, 8, 9, 10, 12, 13, 14, 17, 18, 19, 20, 21, 25, 26, 27, 29, 33, 35, 39, 42, 52, 53, 65, 68, 71, 94, 97, 168 |
| `summer2.track` | Summer (sun_dir 28) | 1087 | 41 | 2 (2) | 0, 2, 5, 6, 7, 9, 10, 12, 19, 20, 21, 23, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 45, 58, 59, 68, 71, 77, 85, 86, 87, 88, 94, 104, 107, 113, 115, 180, 181, 182, 183 |
| `summer3.track` | Summer (sun_dir 28) | 1422 | 41 | 5 (3) | 0, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 45, 48, 52, 68, 71, 85, 86, 114, 168 |
| `summer4.track` | Summer (sun_dir 28) | 3392 | 51 | 4 (4) | 0, 5, 6, 7, 8, 10, 11, 12, 13, 14, 17, 18, 19, 20, 21, 23, 25, 26, 28, 29, 33, 35, 37, 38, 39, 42, 45, 52, 53, 58, 59, 61, 68, 71, 72, 73, 77, 85, 86, 96, 97, 101, 102, 130, 145, 146, 147, 150, 151, 152, 168 |
| `summer5.track` | Summer (sun_dir 28) | 2947 | 55 | 8 (8) | 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 25, 26, 29, 31, 32, 33, 34, 35, 36, 37, 38, 39, 41, 52, 53, 55, 58, 59, 62, 63, 64, 68, 71, 73, 77, 85, 86, 94, 101, 115, 116, 130, 168, 171 |
| `summer6.track` | Summer (sun_dir 28) | 1123 | 55 | 10 (9) | 0, 4, 5, 7, 9, 10, 11, 19, 20, 21, 23, 25, 26, 27, 28, 29, 30, 31, 32, 34, 37, 38, 39, 41, 44, 45, 52, 53, 55, 58, 59, 61, 62, 64, 66, 68, 69, 70, 71, 72, 75, 76, 85, 86, 101, 113, 115, 116, 145, 146, 151, 164, 168, 183, 184 |
| `summer7.track` | Summer (sun_dir 28) | 2080 | 36 | 5 (4) | 0, 5, 6, 7, 10, 12, 25, 29, 30, 31, 32, 33, 34, 35, 36, 41, 42, 50, 51, 52, 53, 58, 59, 61, 62, 63, 66, 67, 68, 71, 75, 77, 85, 87, 88, 115 |
| `winter1.track` | Winter (sun_dir 28) | 676 | 30 | 2 (2) | 0, 5, 8, 10, 11, 12, 13, 14, 17, 22, 24, 25, 26, 27, 28, 29, 33, 35, 52, 53, 55, 59, 62, 68, 71, 77, 78, 85, 97, 165 |
| `winter2.track` | Winter (sun_dir 28) | 3331 | 27 | 2 (2) | 0, 7, 19, 20, 21, 22, 23, 25, 26, 28, 29, 33, 34, 35, 42, 52, 53, 55, 59, 62, 68, 71, 77, 78, 85, 86, 92 |
| `winter3.track` | Winter (sun_dir 28) | 2587 | 40 | 5 (5) | 0, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 17, 18, 19, 20, 21, 23, 25, 29, 30, 31, 32, 33, 35, 37, 41, 42, 44, 45, 50, 52, 53, 55, 71, 85, 86, 88, 101, 114, 115 |
| `winter4.track` | Winter (sun_dir 28) | 1366 | 40 | 4 (4) | 0, 6, 7, 8, 10, 14, 18, 19, 20, 21, 25, 26, 28, 29, 31, 32, 33, 35, 45, 50, 52, 53, 54, 55, 62, 68, 71, 75, 77, 83, 85, 86, 88, 92, 98, 101, 113, 142, 144, 151 |
| `winter5.track` | Winter (sun_dir 76) | 2622 | 48 | 2 (2) | 0, 5, 8, 10, 19, 20, 21, 25, 26, 28, 29, 31, 32, 35, 41, 45, 50, 52, 53, 58, 59, 68, 71, 72, 76, 77, 88, 101, 107, 108, 113, 114, 115, 142, 143, 144, 159, 163, 166, 167, 168, 170, 171, 173, 174, 175, 176, 188 |
| `desert1.track` | Desert (sun_dir 28) | 2051 | 42 | 3 (3) | 0, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 19, 20, 21, 22, 23, 25, 26, 29, 30, 31, 32, 36, 37, 38, 39, 45, 48, 50, 51, 52, 58, 59, 68, 71, 77, 101, 108, 113, 115, 130, 168 |
| `desert2.track` | Desert (sun_dir 28) | 2230 | 45 | 4 (4) | 0, 2, 3, 4, 5, 6, 7, 9, 10, 12, 19, 20, 21, 22, 25, 26, 28, 29, 31, 32, 33, 35, 45, 46, 50, 52, 53, 55, 58, 59, 62, 68, 71, 73, 77, 83, 85, 86, 101, 102, 106, 114, 115, 119, 168 |
| `desert3.track` | Desert (sun_dir 127) | 2831 | 38 | 2 (1) | 0, 7, 19, 20, 21, 22, 23, 25, 29, 30, 31, 32, 33, 35, 38, 45, 50, 53, 54, 55, 56, 58, 59, 61, 62, 71, 73, 76, 77, 85, 88, 92, 101, 108, 114, 151, 152, 155 |
| `desert4.track` | Desert (sun_dir 28) | 2162 | 43 | 3 (3) | 9, 10, 11, 12, 14, 18, 19, 20, 21, 22, 23, 25, 26, 29, 30, 32, 33, 34, 35, 41, 52, 53, 55, 58, 61, 62, 68, 71, 75, 78, 85, 86, 87, 88, 93, 94, 96, 97, 101, 107, 108, 111, 145 |
| `desert5.track` | Desert (sun_dir 23) | 2954 | 61 | 5 (4) | 0, 5, 6, 7, 8, 9, 10, 12, 19, 20, 21, 25, 26, 27, 28, 29, 30, 31, 32, 33, 35, 38, 45, 50, 52, 53, 55, 58, 59, 62, 66, 68, 71, 73, 75, 77, 85, 87, 88, 101, 108, 111, 142, 144, 145, 146, 147, 148, 149, 150, 151, 152, 156, 164, 165, 166, 167, 168, 169, 176, 177 |

Notes : chaque piste a une seule pièce de départ (ids 5, 92 ou 93). Les ids de point de passage reconnus par le décodeur sont 52, 65, 75, 77 et ceux d'arrivée 6, 74, 76, 78. Un « bloc de point de passage » est une pièce portant un ordre ; plusieurs blocs peuvent partager le même ordre (rangée de portiques côte à côte).

### Par identifiant de pièce

Union des 17 pistes, plus les 2 ids déjà refaits mais absents des officielles (74 et 91). « Utilisations » = nombre de pièces posées sur les 17 pistes (et nombre de pistes). Pistes : S = summer, W = winter, D = desert (S1 = `summer1`). Boîte « en tuiles » : largeur x hauteur x profondeur. Les x, y, z sont en mètres, dans le repère de la pièce. Détecteur : genre 0 = point de passage, 1 = arrivée ; centre et taille en mètres (taille = côtés entiers). Décalage de départ : position de la voiture par rapport à l'origine de la pièce. Famille : voir plus bas.

| Id | État | Famille | Utilisations | Pistes | Triangles | Boîte (tuiles) | Boîte (m) | Détecteur | Décalage de départ | Forme déduite |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | à refaire | F2 | 238 (16 p.) | S1 S2 S3 S4 S5 S6 S7 W1 W2 W3 W4 W5 D1 D2 D3 D5 | 132 | 2,63 x 0,19 x 4 | x -6,57..6,57, y 0..0,94, z -10..10 | - | - | Route droite de 20 m, largeur 13,1 m, surface plate à 0,2 m, murs de 0,9 m des deux côtés |
| 2 | à refaire | F3a | 7 (5 p.) | S1 S2 S3 D1 D2 | 584 | 2,63 x 1,19 x 4 | x -6,57..6,57, y 0..5,94, z -10..10 | - | - | Pente de 20 m à murs des deux côtés, profil en courbe, de 0,2 à 4,6 m (hauteur max 5,9 m avec les murs) |
| 3 | à refaire | F3a | 6 (3 p.) | S3 D1 D2 | 584 | 2,63 x 1,19 x 4 | x -6,57..6,57, y 0..5,94, z -10..10 | - | - | Pente de 20 m à murs des deux côtés, profil inverse, de 0,8 à 5,2 m |
| 4 | à refaire | F3a | 13 (6 p.) | S1 S3 S5 S6 D1 D2 | 132 | 2,63 x 2,19 x 4 | x -6,57..6,57, y 0..10,94, z -10..10 | - | - | Pente raide de 20 m à murs des deux côtés, de 0,8 à 9,6 m (hauteur max 10,9 m) |
| 5 | à refaire | F1 | 13 (13 p.) | S1 S2 S3 S4 S5 S6 S7 W1 W3 W5 D1 D2 D5 | 156 | 2,63 x 0,19 x 4 | x -6,57..6,57, y 0..0,94, z -10..10 | - | (0; 0,35; 1,35) | Départ : même forme que 0 (156 triangles), voiture posée en (0 ; 0,35 ; 1,35) |
| 6 | à refaire | F1 | 12 (11 p.) | S1 S2 S3 S4 S5 S7 W3 W4 D1 D2 D5 | 334 | 2,63 x 0,98 x 4 | x -6,57..6,57, y 0..4,91, z -10..10 | genre 1, centre (0; 2,2; 0), taille (10,5; 3,8; 2) | - | Arrivée sur route étroite (forme de 0 plus un portique à 4,9 m), détecteur arrivée |
| 7 | à refaire | F2 | 39 (13 p.) | S2 S3 S4 S5 S6 S7 W2 W3 W4 D1 D2 D3 D5 | 132 | 4 x 0,19 x 4 | x -10..10, y 0..0,94, z -10..10 | - | - | Tuile de 20 x 20 m, surface plate à 0,2 m, les deux coins du bord +z arrondis (murs de 0,9 m), sans mur sur les côtés |
| 8 | à refaire | F2 | 18 (10 p.) | S1 S3 S4 S5 W1 W3 W4 W5 D1 D5 | 132 | 3,31 x 0,19 x 4 | x -6,57..10, y 0..0,94, z -10..10 | - | - | Tuile de 20 m, mur de 0,9 m côté -x, coin arrondi côté +x/+z, plate à 0,2 m |
| 9 | à refaire | F2 | 17 (9 p.) | S1 S2 S3 S5 S6 W3 D2 D4 D5 | 132 | 3,31 x 0,19 x 4 | x -10..6,57, y 0..0,94, z -10..10 | - | - | Symétrique de 8 : mur côté +x, coin arrondi côté -x/+z |
| 10 | fait | F2 | 441 (15 p.) | S1 S2 S3 S4 S5 S6 S7 W1 W3 W4 W5 D1 D2 D4 D5 | 72 | 3,31 x 0,19 x 4 | x -10..6,57, y 0..0,94, z -10..10 | - | - | Route droite de 20 m à surface plate 0,2 m, mur de 0,9 m sur un seul côté (+x), côté -x ouvert (fait) |
| 11 | fait | F2 | 27 (8 p.) | S3 S4 S5 S6 W1 W3 D1 D4 | 76 | 4 x 0,19 x 4 | x -10..10, y 0..0,94, z -10..10 | - | - | Tuile pleine de 20 x 20 m, plate à 0,2 m, un coin arrondi (+x/+z) (fait) |
| 12 | fait | F2 | 51 (12 p.) | S1 S2 S3 S4 S5 S7 W1 W3 D1 D2 D4 D5 | 112 | 3,31 x 0,19 x 3,31 | x -6,57..10, y 0..0,94, z -6,57..10 | - | - | Angle droit : route de 13,1 m en L, murs de 0,9 m sur -x et -z, coin intérieur plein (fait) |
| 13 | à refaire | F3a | 10 (6 p.) | S1 S3 S4 S5 W1 W3 | 370 | 3,31 x 1,19 x 4 | x -6,57..10, y 0..5,94, z -10..10 | - | - | Pente de 20 m, route 13,1 m avec murs 0,9 m, profil en courbe : monte de 0,2 à 4,6 m en -z (mur +x seulement) |
| 14 | à refaire | F3a | 13 (8 p.) | S1 S3 S4 S5 W1 W3 W4 D4 | 370 | 3,31 x 1,19 x 4 | x -10..6,57, y 0..5,94, z -10..10 | - | - | Symétrique de 13 (mur -x seulement) |
| 15 | à refaire | F3a | 4 (2 p.) | S3 S5 | 374 | 3,31 x 1,19 x 4 | x -6,57..10, y 0..5,94, z -10..10 | - | - | Pente de 20 m en courbe inverse de 13 : de 0,8 à 5,2 m (mur +x), 374 triangles |
| 16 | à refaire | F3a | 4 (2 p.) | S3 S5 | 374 | 3,31 x 1,19 x 4 | x -10..6,57, y 0..5,94, z -10..10 | - | - | Symétrique de 15 (mur -x) |
| 17 | à refaire | F3a | 16 (6 p.) | S1 S3 S4 S5 W1 W3 | 58 | 3,31 x 2,19 x 4 | x -6,57..10, y 0..10,94, z -10..10 | - | - | Pente raide de 20 m, de 0,8 à 9,6 m, un côté, 58 triangles (version simple de 4) |
| 18 | à refaire | F3a | 18 (7 p.) | S1 S3 S4 S5 W3 W4 D4 | 58 | 3,31 x 2,19 x 4 | x -10..6,57, y 0..10,94, z -10..10 | - | - | Symétrique de 17 |
| 19 | à refaire | F4 | 429 (15 p.) | S1 S2 S3 S4 S5 S6 W2 W3 W4 W5 D1 D2 D3 D4 D5 | 28 | 0,6 x 1 x 0,6 | x -1,5..1,5, y 0..5, z -1,5..1,5 | - | - | Poteau 3 x 3 m, 5 m de haut, 28 triangles, dessus à 5 m |
| 20 | à refaire | F4 | 2739 (15 p.) | S1 S2 S3 S4 S5 S6 W2 W3 W4 W5 D1 D2 D3 D4 D5 | 12 | 0,4 x 1 x 0,4 | x -1..1, y 0..5, z -1..1 | - | - | Poteau 2 x 2 m, 5 m de haut, 12 triangles (boîte), 2739 exemplaires : le plus simple |
| 21 | à refaire | F4 | 624 (15 p.) | S1 S2 S3 S4 S5 S6 W2 W3 W4 W5 D1 D2 D3 D4 D5 | 28 | 0,6 x 1 x 0,6 | x -1,5..1,5, y 0..5, z -1,5..1,5 | - | - | Poteau 3 x 3 m, 5 m de haut, dessus à 0,5 m, 28 triangles (pied de poteau) |
| 22 | à refaire | F4 | 142 (7 p.) | S5 W1 W2 D1 D2 D3 D4 | 44 | 0,6 x 1 x 0,6 | x -1,5..1,5, y 0..5, z -1,5..1,5 | - | - | Poteau 3 x 3 m, 5 m de haut avec 44 triangles (dessus à 5 m, chanfreins) |
| 23 | à refaire | F2 | 39 (9 p.) | S2 S4 S5 S6 W2 W3 D1 D3 D4 | 38 | 4 x 1 x 4 | x -10..10, y 0..5, z -10..10 | - | - | Dalle de 20 x 20 m à 0,2 m avec un petit relief central à 0,7 m, hauteur max 5 m (38 triangles) |
| 24 | à refaire | F2 | 4 (1 p.) | W1 | 54 | 4 x 1 x 4 | x -10..10, y 0..5, z -10..10 | - | - | Dalle 20 x 20 m à 0,2 m avec un bloc central de 5 x 5 m jusqu'à 5 m (54 triangles) |
| 25 | à refaire | F2 | 1828 (17 p.) | S1 S2 S3 S4 S5 S6 S7 W1 W2 W3 W4 W5 D1 D2 D3 D4 D5 | 12 | 4 x 0,04 x 4 | x -10..10, y 0..0,21, z -10..10 | - | - | Dalle plate 20 x 20 m, surface à 0,2 m, 12 triangles |
| 26 | à refaire | F4 | 481 (14 p.) | S1 S2 S3 S4 S5 S6 W1 W2 W4 W5 D1 D2 D4 D5 | 44 | 4 x 1 x 0,2 | x -10..10, y 0..5, z 9..10 | - | - | Mur de 20 x 5 m, 1 m d'épaisseur, au bord +z (44 triangles) |
| 27 | à refaire | F4 | 22 (6 p.) | S1 S2 S3 S6 W1 D5 | 76 | 4 x 1 x 4 | x -10..10, y 0..5, z -10..10 | - | - | Enceinte 20 x 20 m, 5 m de haut, parois sans dessus (76 triangles, déduit) |
| 28 | à refaire | F4 | 85 (10 p.) | S2 S3 S4 S6 W1 W2 W4 W5 D2 D5 | 28 | 0,2 x 1 x 0,2 | x 9..10, y 0..5, z 9..10 | - | - | Poteau d'angle 1 x 1 m, 5 m de haut, coin +x/+z (28 triangles) |
| 29 | à refaire | F4 | 19330 (17 p.) | S1 S2 S3 S4 S5 S6 S7 W1 W2 W3 W4 W5 D1 D2 D3 D4 D5 | 12 | 4 x 1 x 4 | x -10..10, y 0..5, z -10..10 | - | - | Bloc plein de 20 x 5 x 20 m (12 triangles), 19 330 exemplaires : la pièce la plus utilisée |
| 30 | à refaire | F5 | 160 (9 p.) | S2 S3 S6 S7 W3 D1 D3 D4 D5 | 392 | 4 x 4 x 4 | x -10..10, y 0..20, z -10..10 | - | - | Quart-de-pipe de 20 m, mur courbe de 0,7 à 20 m de haut en -z, 392 triangles |
| 31 | à refaire | F4 | 2214 (12 p.) | S2 S3 S5 S6 S7 W3 W4 W5 D1 D2 D3 D5 | 20 | 4 x 1 x 0,04 | x -10..10, y 0..5, z -10..-9,79 | - | - | Panneau vertical de 20 x 5 m, 0,2 m d'épaisseur, au bord -z (20 triangles) |
| 32 | à refaire | F5 | 273 (13 p.) | S2 S3 S5 S6 S7 W3 W4 W5 D1 D2 D3 D4 D5 | 392 | 4 x 4 x 4 | x -10..10, y 0..20, z -10..10 | - | - | Quart-de-pipe de 20 m, courbe inverse de 30 (de 13,7 à 0,3 m), 392 triangles |
| 33 | à refaire | F3b | 238 (14 p.) | S1 S2 S3 S4 S5 S7 W1 W2 W3 W4 D2 D3 D4 D5 | 164 | 4 x 1,04 x 4 | x -10..10, y 0..5,21, z -10..10 | - | - | Pente pleine largeur 20 m, de 0,2 à 4,6 m, 164 triangles |
| 34 | à refaire | F3b | 55 (7 p.) | S2 S3 S5 S6 S7 W2 D4 | 164 | 4 x 1,04 x 4 | x -10..10, y 0..5,21, z -10..10 | - | - | Pente pleine largeur 20 m, de 0,8 à 5,2 m (courbe inverse), 164 triangles |
| 35 | à refaire | F3b | 694 (14 p.) | S1 S3 S4 S5 S7 W1 W2 W3 W4 W5 D2 D3 D4 D5 | 12 | 4 x 2,04 x 4 | x -10..10, y 0..10,21, z -10..10 | - | - | Pente pleine largeur 20 m, de 0,8 à 9,6 m, 12 triangles |
| 36 | à refaire | F2 | 5 (3 p.) | S5 S7 D1 | 1368 | 7,31 x 0,19 x 7,31 | x -6,57..30, y 0..0,94, z -26,57..10 | - | - | Virage à angle droit large, rayon de 30 m (boîte 36,6 x 36,6 m), route 13,1 m murs 0,9 m |
| 37 | à refaire | F2 | 9 (5 p.) | S4 S5 S6 W3 D1 | 2264 | 11,31 x 0,19 x 11,31 | x -6,57..50, y 0..0,94, z -46,57..10 | - | - | Virage à angle droit large, rayon de 50 m (boîte 56,6 x 56,6 m), 2264 triangles |
| 38 | à refaire | F3a | 7 (6 p.) | S4 S5 S6 D1 D3 D5 | 1144 | 2,63 x 2,19 x 8 | x -6,57..6,57, y 0..10,94, z -30..10 | - | - | Longue pente de 40 m, route 13,1 m murs des deux côtés, de 0,2 à 10 m en -z (courbe) |
| 39 | à refaire | F3a | 5 (5 p.) | S1 S4 S5 S6 D1 | 1144 | 2,63 x 2,19 x 8 | x -6,57..6,57, y 0..10,94, z -10..30 | - | - | Longue pente de 40 m, route 13,1 m murs des deux côtés, de 0,8 à 10,9 m en +z (courbe) |
| 41 | à refaire | F2 | 7 (6 p.) | S5 S6 S7 W3 W5 D4 | 1928 | 6,63 x 0,19 x 12 | x -26,57..6,57, y 0..0,94, z -50..10 | - | - | Chicane en S de 60 m de long et 20 m de décalage latéral vers -x, 1928 triangles |
| 42 | à refaire | F2 | 5 (5 p.) | S1 S4 S7 W2 W3 | 1928 | 6,63 x 0,19 x 12 | x -6,57..26,57, y 0..0,94, z -50..10 | - | - | Symétrique de 41 (décalage vers +x) |
| 44 | à refaire | F2 | 2 (2 p.) | S6 W3 | 252 | 4 x 0,19 x 4 | x -10..10, y 0..0,94, z -10..10 | - | - | Tuile arrondie de 20 x 20 m, quatre coins arrondis, plate à 0,2 m (252 triangles) |
| 45 | à refaire | F4 | 484 (11 p.) | S2 S3 S4 S6 W3 W4 W5 D1 D2 D3 D5 | 36 | 0,4 x 1 x 2,2 | x -1..1, y 0..5, z -10..1 | - | - | Poteau en L 2 x 2 m sur 11 m, 5 m de haut (36 triangles) |
| 46 | à refaire | F4 | 1 (1 p.) | D2 | 44 | 2,2 x 1 x 2,2 | x -1..10, y 0..5, z -10..1 | - | - | Poteau en L, 11 x 11 m (x -1..10, z -10..1), 5 m de haut, 44 triangles |
| 48 | à refaire | F4 | 2 (2 p.) | S3 D1 | 60 | 4 x 1 x 4 | x -10..10, y 0..5, z -10..10 | - | - | Bloc 20 x 5 x 20 m de 60 triangles, parois seulement (déduit) |
| 50 | à refaire | F4 | 142 (8 p.) | S7 W3 W4 W5 D1 D2 D3 D5 | 132 | 4 x 1 x 4 | x -10..10, y 0..5, z -10..10 | - | - | Bloc 20 x 5 x 20 m de 132 triangles, parois seulement (déduit) |
| 51 | à refaire | F5 | 4 (2 p.) | S7 D1 | 2176 | 4 x 4 x 4 | x -10..10, y 0..20, z -10..10 | - | - | Quart de dôme de 20 x 20 m, de 0 à 20 m de haut, 2176 triangles |
| 52 | à refaire | F1 | 39 (15 p.) | S1 S3 S4 S5 S6 S7 W1 W2 W3 W4 W5 D1 D2 D4 D5 | 180 | 2,63 x 0,98 x 4 | x -6,57..6,57, y 0..4,91, z -10..10 | genre 0, centre (0; 2,2; 0), taille (10,5; 3,8; 1) | - | Point de passage sur route étroite 13,1 m (route 0 plus portique à 4,9 m), détecteur genre 0 |
| 53 | à refaire | F3c | 1097 (14 p.) | S1 S4 S5 S6 S7 W1 W2 W3 W4 W5 D2 D3 D4 D5 | 8 | 4 x 1 x 4 | x -10..10, y 0..5, z -10..10 | - | - | Triangle plein 20 x 20 m de 5 m de haut (diagonale, moitié de 29), 8 triangles |
| 54 | à refaire | F3c | 51 (2 p.) | W4 D3 | 8 | 2 x 1 x 4 | x -10..0, y 0..5, z -10..10 | - | - | Demi-triangle (x -10..0) de 5 m de haut, 8 triangles |
| 55 | à refaire | F3c | 91 (10 p.) | S5 S6 W1 W2 W3 W4 D2 D3 D4 D5 | 8 | 4 x 0,04 x 4 | x -10..10, y 0..0,21, z -10..10 | - | - | Triangle plat à 0,2 m, moitié de 25, 8 triangles |
| 56 | à refaire | F3c | 3 (1 p.) | D3 | 8 | 2 x 0,04 x 4 | x -10..0, y 0..0,21, z -10..10 | - | - | Demi-triangle plat à 0,2 m (x -10..0), 8 triangles |
| 58 | à refaire | F4 | 76 (11 p.) | S2 S4 S5 S6 S7 W5 D1 D2 D3 D4 D5 | 128 | 4 x 1 x 0,04 | x -10..10, y 0..5, z -10..-9,79 | - | - | Panneau vertical de 20 x 5 m, 0,2 m d'épaisseur, bord -z, 128 triangles (ouvertures) |
| 59 | à refaire | F4 | 99 (12 p.) | S2 S4 S5 S6 S7 W1 W2 W5 D1 D2 D3 D5 | 128 | 4 x 1 x 0,04 | x -10..10, y 0..5, z -10..-9,79 | - | - | Symétrique de 58 (128 triangles) |
| 61 | à refaire | F4 | 15 (5 p.) | S4 S6 S7 D3 D4 | 92 | 4 x 1 x 0,04 | x -10..10, y 0..5, z -10..-9,79 | - | - | Panneau vertical de 20 x 5 m, 92 triangles |
| 62 | à refaire | F4 | 40 (10 p.) | S5 S6 S7 W1 W2 W4 D2 D3 D4 D5 | 92 | 4 x 1 x 0,04 | x -10..10, y 0..5, z -10..-9,79 | - | - | Panneau vertical de 20 x 5 m, 92 triangles (symétrique de 61) |
| 63 | à refaire | F4 | 11 (2 p.) | S5 S7 | 104 | 4 x 1 x 0,04 | x -10..10, y 0..5, z -10..-9,79 | - | - | Panneau vertical de 20 x 5 m, 104 triangles |
| 64 | à refaire | F4 | 8 (2 p.) | S5 S6 | 92 | 4 x 1 x 0,04 | x -10..10, y 0..5, z -10..-9,79 | - | - | Panneau vertical de 20 x 5 m, 92 triangles (symétrique de 63) |
| 65 | fait | F1 | 1 (1 p.) | S1 | 180 | 6,63 x 0,98 x 4 | x -6,57..26,57, y 0..4,91, z -10..10 | genre 0, centre (10; 2,2; 0), taille (30,6; 3,8; 1) | - | Point de passage large (portique), x -6,57..26,57 (fait) |
| 66 | à refaire | F3c | 17 (3 p.) | S6 S7 D5 | 20 | 4 x 0,04 x 4 | x -10..10, y 4,79..5, z -10..10 | - | - | Plaque plate à 5 m, 20 x 20 m (dessus 4,79..5 m), 20 triangles |
| 67 | à refaire | F3c | 12 (1 p.) | S7 | 20 | 4 x 0,04 x 4 | x -10..10, y 0..0,21, z -10..10 | - | - | Plaque plate à 0,2 m, 20 x 20 m, 20 triangles |
| 68 | à refaire | F4 | 276 (15 p.) | S1 S2 S3 S4 S5 S6 S7 W1 W2 W4 W5 D1 D2 D4 D5 | 8 | 4 x 2 x 4 | x -10..10, y 0..10, z -10..10 | - | - | Bloc plein 20 x 10 x 20 m, 8 triangles |
| 69 | à refaire | F4 | 1 (1 p.) | S6 | 10 | 4 x 2 x 4 | x -10..10, y 0..10, z -10..10 | - | - | Bloc plein 20 x 10 x 20 m, 10 triangles |
| 70 | à refaire | F4 | 1 (1 p.) | S6 | 6 | 4 x 2 x 4 | x -10..10, y 0..10, z -10..10 | - | - | Bloc plein 20 x 10 x 20 m, 6 triangles (sans une face) |
| 71 | à refaire | F3c | 1587 (17 p.) | S1 S2 S3 S4 S5 S6 S7 W1 W2 W3 W4 W5 D1 D2 D3 D4 D5 | 8 | 4 x 2 x 4 | x -10..10, y 0..10, z -10..10 | - | - | Rampe droite 20 x 20 m, de 0,6 à 9,4 m (pente linéaire de 10 m), 8 triangles |
| 72 | à refaire | F3c | 4 (3 p.) | S4 S6 W5 | 10 | 4 x 2 x 4 | x -10..10, y 0..10, z -10..10 | - | - | Coin de rampe triangulaire 20 x 10 m (moitié diagonale de 71 + mur), 10 triangles |
| 73 | à refaire | F3c | 17 (5 p.) | S4 S5 D2 D3 D5 | 6 | 4 x 2 x 4 | x -10..10, y 0..10, z -10..10 | - | - | Coin de rampe triangulaire opposé de 72, 6 triangles |
| 74 | fait | F1 | aucune | - | 596 | 6,63 x 0,98 x 4 | x -6,57..26,57, y 0..4,91, z -10..10 | genre 1, centre (10; 2,2; 0), taille (30,6; 3,8; 2) | - | Arrivée large (portique), boîte x -6,57..26,57 (fait, Killer Loop seulement) |
| 75 | à refaire | F1 | 11 (5 p.) | S6 S7 W4 D4 D5 | 68 | 4 x 0,98 x 4 | x -10..10, y 0..4,91, z -10..10 | genre 0, centre (0; 2,2; 0), taille (18,25; 3,8; 1) | - | Point de passage de 20 m : dalle plate 0,2 m avec portique à 4,9 m, détecteur 18,25 m |
| 76 | à refaire | F1 | 3 (3 p.) | S6 W5 D3 | 322 | 4 x 0,98 x 4 | x -10..10, y 0..4,91, z -10..10 | genre 1, centre (0; 2,2; 0), taille (18,25; 3,8; 2) | - | Arrivée de 20 m : dalle plate 0,2 m avec portique à 4,9 m, détecteur 18,25 m genre 1 |
| 77 | à refaire | F1 | 18 (12 p.) | S2 S4 S5 S7 W1 W2 W4 W5 D1 D2 D3 D5 | 68 | 8 x 0,98 x 4 | x -10..30, y 0..4,91, z -10..10 | genre 0, centre (10; 2,2; 0), taille (38,25; 3,8; 1) | - | Point de passage de 40 m : dalle plate avec portique, détecteur 38,25 m |
| 78 | à refaire | F1 | 3 (3 p.) | W1 W2 D4 | 574 | 8 x 0,98 x 4 | x -10..30, y 0..4,91, z -10..10 | genre 1, centre (10; 2,2; 0), taille (38,25; 3,8; 2) | - | Arrivée de 40 m : dalle plate avec portique, détecteur 38,25 m genre 1 |
| 83 | à refaire | F2 | 3 (2 p.) | W4 D2 | 4056 | 19,31 x 0,19 x 19,31 | x -6,57..90, y 0..0,94, z -86,57..10 | - | - | Virage à angle droit très large, rayon de 90 m (boîte 96,6 x 96,6 m), 4056 triangles |
| 85 | à refaire | F3b | 81 (14 p.) | S2 S3 S4 S5 S6 S7 W1 W2 W3 W4 D2 D3 D4 D5 | 84 | 4 x 1 x 4 | x -10..10, y 0..5, z -10..10 | - | - | Pente pleine largeur 20 m de 0 à 4,4 m, courbe concave, 84 triangles |
| 86 | à refaire | F3b | 67 (10 p.) | S2 S3 S4 S5 S6 W2 W3 W4 D2 D4 | 84 | 4 x 1 x 4 | x -10..10, y 0..5, z -10..10 | - | - | Pente pleine largeur 20 m de 0,6 à 5 m, courbe inverse de 85, 84 triangles |
| 87 | à refaire | F5 | 23 (4 p.) | S2 S7 D4 D5 | 128 | 4 x 4 x 4 | x -10..10, y 0..20, z -10..10 | - | - | Mur plein 20 x 20 m, 20 m de haut, côté -x absent, 128 triangles |
| 88 | à refaire | F3b | 42 (8 p.) | S2 S7 W3 W4 W5 D3 D4 D5 | 128 | 4 x 4 x 4 | x -10..10, y 0..20, z -10..10 | - | - | Pente courbe de 20 m, de 0 à 13 m, 128 triangles |
| 91 | fait | F1 | aucune | - | 156 | 6,63 x 0,19 x 4 | x -6,57..26,57, y 0..0,94, z -10..10 | - | (-10; 0,35; 1,35) | Départ large (StartWide), x -6,57..26,57, décalage (-10 ; 0,35 ; 1,35) (fait, Killer Loop seulement) |
| 92 | à refaire | F1 | 3 (3 p.) | W2 W4 D3 | 40 | 4 x 0,04 x 4 | x -10..10, y 0..0,21, z -10..10 | - | (0; 0,35; 1,35) | Départ plat de 20 m (dalle à 0,21 m), décalage (0 ; 0,35 ; 1,35) |
| 93 | à refaire | F1 | 1 (1 p.) | D4 | 40 | 8 x 0,04 x 4 | x -10..30, y 0..0,21, z -10..10 | - | (-10; 0,35; 1,35) | Départ plat de 40 m (x -10..30), décalage (-10 ; 0,35 ; 1,35) |
| 94 | à refaire | F2 | 6 (4 p.) | S1 S2 S5 D4 | 702 | 11,31 x 0,19 x 11,31 | x -6,57..50, y 0..0,94, z -46,57..10 | - | - | Virage à angle droit de rayon 50 m, version à 702 triangles (même boîte que 37) |
| 96 | à refaire | F2 | 3 (2 p.) | S4 D4 | 1038 | 15,31 x 0,19 x 15,31 | x -6,57..70, y 0..0,94, z -66,57..10 | - | - | Virage à angle droit de rayon 70 m (boîte 76,6 x 76,6 m), 1038 triangles |
| 97 | à refaire | F2 | 5 (4 p.) | S1 S4 W1 D4 | 1038 | 12 x 0,19 x 12 | x -10..50, y 0..0,94, z -50..10 | - | - | Virage à angle droit de rayon 50 m, pleine largeur 20 m (x -10..50), 1038 triangles |
| 98 | à refaire | F3a | 1 (1 p.) | W4 | 920 | 2,63 x 4 x 4 | x -6,57..6,57, y 0..20, z -10..10 | - | - | Pente raide en courbe de 20 m, route 13,1 m murs, de 0,3 à 16 m (hauteur max 20 m), 920 triangles |
| 101 | à refaire | F4 | 137 (11 p.) | S4 S5 S6 W3 W4 W5 D1 D2 D3 D4 D5 | 24 | 0,4 x 0,7 x 2,2 | x -1..1, y 0..3,5, z -10..1 | - | - | Poutre 2 x 3,5 m sur 11 m de long (z -10..1), 24 triangles |
| 102 | à refaire | F4 | 4 (2 p.) | S4 D2 | 24 | 0,4 x 0,7 x 2,2 | x -1..1, y 1,5..5, z -10..1 | - | - | Poutre 2 m de large, y 1,5..5 m, 11 m de long, 24 triangles |
| 104 | à refaire | F4 | 2 (1 p.) | S2 | 36 | 2,2 x 0,7 x 2,2 | x -1..10, y 0..3,5, z -10..1 | - | - | Poutre en L 2 x 3,5 m, x -1..10, z -10..1, 36 triangles |
| 106 | à refaire | F4 | 1 (1 p.) | D2 | 36 | 2,2 x 0,7 x 2,2 | x -1..10, y 1,5..5, z -10..1 | - | - | Poutre en L, y 1,5..5 m, 36 triangles |
| 107 | à refaire | F4 | 7 (3 p.) | S2 W5 D4 | 44 | 4 x 0,7 x 2,2 | x -10..10, y 0..3,5, z -10..1 | - | - | Poutre en L de 11 x 11 m, y 0..3,5 m, 44 triangles |
| 108 | à refaire | F4 | 27 (5 p.) | W5 D1 D3 D4 D5 | 36 | 4 x 0,4 x 2,2 | x -10..10, y 1,5..3,5, z -10..1 | - | - | Poutre horizontale 20 x 11 m, y 1,5..3,5 m, 36 triangles |
| 111 | à refaire | F4 | 63 (2 p.) | D4 D5 | 44 | 4 x 0,4 x 4 | x -10..10, y 1,5..3,5, z -10..10 | - | - | Plafond de tunnel 20 x 20 m, y 1,5..3,5 m, 44 triangles |
| 113 | à refaire | F4 | 39 (5 p.) | S2 S6 W4 W5 D1 | 44 | 4 x 1 x 0,4 | x -10..10, y 0..5, z -1..1 | - | - | Poutre transversale 20 x 2 m, y 0..5 m, 44 triangles |
| 114 | à refaire | F4 | 18 (5 p.) | S3 W3 W5 D2 D3 | 28 | 4 x 0,7 x 0,4 | x -10..10, y 0..3,5, z -1..1 | - | - | Poutre transversale 20 x 2 m, y 0..3,5 m, 28 triangles |
| 115 | à refaire | F4 | 114 (8 p.) | S2 S5 S6 S7 W3 W5 D1 D2 | 12 | 4 x 0,4 x 0,4 | x -10..10, y 1,5..3,5, z -1..1 | - | - | Poutre transversale 20 x 2 m, y 1,5..3,5 m (barre), 12 triangles |
| 116 | à refaire | F4 | 5 (2 p.) | S5 S6 | 28 | 4 x 0,7 x 0,4 | x -10..10, y 1,5..5, z -1..1 | - | - | Poutre transversale 20 x 2 m, y 1,5..5 m, 28 triangles |
| 119 | à refaire | F2 | 2 (1 p.) | D2 | 158 | 2,63 x 1 x 4 | x -6,57..6,57, y 0..5, z -10..10 | - | - | Route droite comme 0 avec un relief central de 5 x 5 m à 0,7 m (bosse), 158 triangles |
| 130 | à refaire | F4 | 39 (3 p.) | S4 S5 D1 | 12 | 0,39 x 1 x 4 | x -0,98..0,98, y 0..5, z -10..10 | - | - | Poutre étroite 2 m de large, 5 m de haut, 20 m de long, 12 triangles |
| 142 | à refaire | F3b | 43 (3 p.) | W4 W5 D5 | 244 | 4 x 4 x 4 | x -10..10, y 0..20, z -10..10 | - | - | Pente courbe de 20 m, de 0 à 15 m (hauteur 20 m), 244 triangles |
| 143 | à refaire | F3b | 12 (1 p.) | W5 | 164 | 4 x 4 x 4 | x -10..10, y 0..20, z -10..10 | - | - | Pente courbe de 20 m, de 0 à 15 m, 164 triangles (version de 142) |
| 144 | à refaire | F3b | 16 (3 p.) | W4 W5 D5 | 160 | 4 x 4 x 4 | x -10..10, y 0..20, z -10..10 | - | - | Pente courbe de 20 m, de 0 à 14,6 m, 160 triangles |
| 145 | à refaire | F3b | 31 (4 p.) | S4 S6 D4 D5 | 324 | 4 x 2,04 x 8 | x -10..10, y 0..10,21, z -30..10 | - | - | Longue pente de 40 m, pleine largeur 16 m, de 0,2 à 10 m, 324 triangles |
| 146 | à refaire | F3b | 9 (3 p.) | S4 S6 D5 | 324 | 4 x 2,04 x 8 | x -10..10, y 0..10,21, z -10..30 | - | - | Longue pente de 40 m, de 0,8 à 10,2 m (sens inverse de 145), 324 triangles |
| 147 | à refaire | F3a | 2 (2 p.) | S4 D5 | 730 | 3,31 x 2,19 x 8 | x -10..6,57, y 0..10,94, z -30..10 | - | - | Longue pente de 40 m avec mur, de 0,2 à 10,9 m, 730 triangles |
| 148 | à refaire | F3a | 1 (1 p.) | D5 | 730 | 3,31 x 2,19 x 8 | x -6,57..10, y 0..10,94, z -30..10 | - | - | Symétrique de 147 |
| 149 | à refaire | F3a | 1 (1 p.) | D5 | 730 | 3,31 x 2,19 x 8 | x -10..6,57, y 0..10,94, z -10..30 | - | - | Longue pente de 40 m avec mur, sens inverse de 147, 730 triangles |
| 150 | à refaire | F3a | 2 (2 p.) | S4 D5 | 730 | 3,31 x 2,19 x 8 | x -6,57..10, y 0..10,94, z -10..30 | - | - | Symétrique de 149 |
| 151 | à refaire | F3b | 28 (5 p.) | S4 S6 W4 D3 D5 | 164 | 4 x 2 x 8 | x -10..10, y 0..10, z -30..10 | - | - | Longue pente de 40 m, de 0,2 à 9,4 m, 164 triangles |
| 152 | à refaire | F3b | 6 (3 p.) | S4 D3 D5 | 164 | 4 x 2 x 8 | x -10..10, y 0..10, z -10..30 | - | - | Longue pente de 40 m, sens inverse de 151, 164 triangles |
| 155 | à refaire | F3c | 16 (1 p.) | D3 | 68 | 4 x 1 x 4 | x -10..10, y 0..5, z -10..10 | - | - | Coin triangulaire à 5 m (diagonale), 68 triangles |
| 156 | à refaire | F3a | 1 (1 p.) | D5 | 600 | 2,63 x 4 x 4 | x -6,57..6,57, y 0..20, z -10..10 | - | - | Pente raide en courbe de 20 m, route 13,1 m, de 0,8 à 17,3 m (hauteur 20 m), 600 triangles |
| 159 | à refaire | F6 | 7 (1 p.) | W5 | 132 | 2,4 x 1,3 x 4 | x -5,87..6,11, y 2,06..8,56, z -10..10 | - | - | Route relevée de 20 m (inclinée en travers : de 7,1 à 3,3 m sur 12 m), y 2,1..8,6 m |
| 163 | à refaire | F6 | 1 (1 p.) | W5 | 4056 | 19,17 x 1,3 x 19,17 | x -5,87..90, y 2,06..8,56, z -85,87..10 | - | - | Grand virage relevé de 90 m (boîte 96 x 96 m), y 2,1..8,6 m, 4056 triangles |
| 164 | à refaire | F2 | 4 (2 p.) | S6 D5 | 2376 | 6,63 x 0,19 x 16 | x -26,57..6,57, y 0..0,94, z -70..10 | - | - | Chicane en S de 80 m (décalage latéral de 20 m vers -x), 2376 triangles |
| 165 | à refaire | F2 | 2 (2 p.) | W1 D5 | 2376 | 6,63 x 0,19 x 16 | x -6,57..26,57, y 0..0,94, z -70..10 | - | - | Symétrique de 164 (décalage vers +x) |
| 166 | à refaire | F6 | 2 (2 p.) | W5 D5 | 3864 | 2,63 x 1,3 x 12 | x -6,57..6,57, y 2,06..8,56, z -50..10 | - | - | Route relevée de 60 m, route 13,1 m, y 2,1..8,6 m, 3864 triangles |
| 167 | à refaire | F6 | 2 (2 p.) | W5 D5 | 3864 | 2,63 x 1,3 x 12 | x -6,57..6,57, y 2,06..8,56, z -50..10 | - | - | Symétrique de 166 |
| 168 | à refaire | F4 | 156 (9 p.) | S1 S3 S4 S5 S6 W5 D1 D2 D5 | 28 | 0,6 x 1,15 x 0,6 | x -1,5..1,5, y 0..5,75, z -1,5..1,5 | - | - | Poteau 3 x 3 m, 5,75 m de haut, dessus incliné (5,6 à 4,4 m), 28 triangles |
| 169 | à refaire | F4 | 1 (1 p.) | D5 | 46 | 0,6 x 1,15 x 0,6 | x -1,5..1,5, y 0..5,75, z -1,5..1,5 | - | - | Poteau 3 x 3 m, 5,75 m de haut, 46 triangles |
| 170 | à refaire | F3c | 5 (1 p.) | W5 | 8 | 4 x 2,04 x 4 | x -10..10, y 0..10,21, z -10..10 | - | - | Coin de rampe triangulaire (diagonale) 20 x 20 m, de 0,8 à 9,6 m, 8 triangles |
| 171 | à refaire | F3c | 3 (2 p.) | S5 W5 | 8 | 4 x 2,04 x 4 | x -10..10, y 0..10,21, z -10..10 | - | - | Symétrique de 170 |
| 173 | à refaire | F3c | 4 (1 p.) | W5 | 8 | 4 x 2,04 x 4 | x -10..10, y 0..10,21, z -10..10 | - | - | Coin de rampe triangulaire opposé (diagonale inverse), 8 triangles |
| 174 | à refaire | F3c | 3 (1 p.) | W5 | 4 | 4 x 2 x 4 | x -10..10, y 0..10, z -10..10 | - | - | Coin de rampe triangulaire diagonal, de 0,6 à 9,4 m, 4 triangles |
| 175 | à refaire | F3c | 6 (1 p.) | W5 | 4 | 4 x 2 x 4 | x -10..10, y 0..10, z -10..10 | - | - | Symétrique de 174, 4 triangles |
| 176 | à refaire | F3c | 5 (2 p.) | W5 D5 | 6 | 4 x 2 x 4 | x -10..10, y 0..10, z -10..10 | - | - | Rampe triangulaire diagonale de 0,6 à 9,4 m, 6 triangles |
| 177 | à refaire | F3c | 1 (1 p.) | D5 | 6 | 4 x 2 x 4 | x -10..10, y 0..10, z -10..10 | - | - | Symétrique de 176, 6 triangles |
| 180 | à refaire | F5 | 2 (1 p.) | S2 | 332 | 0,2 x 2 x 4 | x 9..10, y 0..10, z -10..10 | - | - | Mur courbe latéral de 1 m d'épaisseur, 10 m de haut, 20 m de long, côté +x, 332 triangles |
| 181 | à refaire | F5 | 2 (1 p.) | S2 | 332 | 0,2 x 2 x 4 | x -10..-9, y 0..10, z -10..10 | - | - | Symétrique de 180 (côté -x) |
| 182 | à refaire | F5 | 1 (1 p.) | S2 | 332 | 0,2 x 2 x 4 | x 9..10, y 0..10, z -10..10 | - | - | Mur latéral de 1 m d'épaisseur, 10 m de haut, côté +x, 332 triangles (même boîte que 180) |
| 183 | à refaire | F5 | 3 (2 p.) | S2 S6 | 332 | 0,2 x 2 x 4 | x -10..-9, y 0..10, z -10..10 | - | - | Mur latéral de 1 m d'épaisseur, 10 m de haut, côté -x, 332 triangles |
| 184 | à refaire | F5 | 1 (1 p.) | S6 | 652 | 0,2 x 3 x 8 | x 9..10, y 0..15, z -30..10 | - | - | Mur latéral de 1 m d'épaisseur, 15 m de haut, 40 m de long, côté +x, 652 triangles |
| 188 | à refaire | F3c | 10 (1 p.) | W5 | 68 | 4 x 1 x 4 | x -10..10, y 0..5, z -10..10 | - | - | Coin triangulaire à 5 m (diagonale) de 20 x 20 m, 68 triangles |

Les formes sont déduites de la boîte, du nombre de triangles et du profil de hauteur du dessus : les mentions « (déduit) » sont des interprétations moins sûres (pièces creuses ou sans face vers le haut). Avant de refaire une pièce, relever son profil exact avec le même programme (une mesure par cellule), puis la comparer à la nouvelle pièce avec le même relevé.

### Familles pour répartir le travail

| Famille | Contenu | Types | À refaire | Poses | Triangles (min..max) | Difficulté |
|---|---|---|---|---|---|---|
| F1 portiques | départs, points de passage, arrivées : 5, 6, 52, 65 (fait), 74 (fait), 75, 76, 77, 78, 91 (fait), 92, 93 | 12 | 9 | 104 | 40..596 | moyenne : les détecteurs et le décalage de départ doivent être exacts (sans eux, pas de tour) |
| F2 routes et virages plats | routes et tuiles à surface plate : 0, 7, 8, 9, 10 (fait), 11 (fait), 12 (fait), 23, 24, 25, 44, 119 ; virages larges de 30 à 90 m de rayon : 36, 37, 41, 42, 83, 94, 96, 97, 164, 165 | 22 | 19 | 2 755 | 12..4 056 | faible pour 0, 7 à 9, 23 à 25, 44, 119 ; moyenne à élevée pour les 10 virages et chicanes (arcs, 700 à 4 000 triangles) |
| F3a pentes avec murs | routes montantes de 13,1 m avec murs : 2, 3, 4, 13 à 18, 38, 39, 98, 147 à 150, 156 | 17 | 17 | 111 | 58..1 144 | moyenne : profils en courbe (rampes douces et raides) à reproduire à la dizaine de centimètres |
| F3b pentes pleine largeur | pentes sans murs sur 20 m : 33, 34, 35, 85, 86, 88, 142 à 146, 151, 152 | 13 | 13 | 1 322 | 12..324 | faible à moyenne : un profil par pièce, sans murs |
| F3c rampes linéaires, coins et triangles | 53 à 56, 66, 67, 71 à 73, 155, 170 à 177, 188 | 18 | 18 | 2 932 | 4..68 | faible : plans inclinés et triangles (4 à 68 triangles) ; 71 est la 4e pièce la plus posée |
| F4 blocs, piliers, panneaux et poutres | 19 à 22, 26 à 29, 31, 45, 46, 48, 50, 58 à 64, 68 à 70, 101 à 116, 130, 168, 169 | 36 | 36 | 27 835 | 6..132 | faible : boîtes et prismes (29 et 20 font à elles deux 22 069 poses) ; les panneaux 58 à 64 et les enceintes 27, 48, 50 demandent un relevé précis des ouvertures |
| F5 quarts-de-pipe, dôme et murs hauts | 30, 32 (quart-de-pipe), 51 (quart de dôme), 87 (mur de 20 m), 180 à 184 (murs latéraux de 1 m d'épaisseur) | 9 | 9 | 469 | 128..2 176 | élevée pour 51 (surface courbe en 2 axes, 2 176 triangles) et 30/32 (392 triangles, profil raide) ; moyenne pour les murs |
| F6 virages relevés | 159, 163, 166, 167 : routes inclinées en travers (y 2,1 à 8,6 m) | 4 | 4 | 12 | 132..4 056 | très élevée : surfaces gauches, 3 864 à 4 056 triangles, peu posées (12 en tout), dans `winter5` (159, 163, 166, 167) et `desert5` (166, 167) |

Légende : * « fait » = déjà dans `crates/goofy-pieces` (10, 11, 12, 65, 74, 91). Total : 131 types listés, dont 125 à refaire.

Ordre conseillé : F4 et F3c d'abord (la plupart des poses, formes triviales), puis F1 (indispensable pour qu'un tour se valide), F2 et F3a/F3b, et enfin F6 (seulement `winter5` et `desert5`) ; dans F5, 30 et 32 (quarts-de-pipe) sont posés sur 13 pistes, les autres sur 2 à 3. Pistes les plus « simples » pour valider les premières familles : `winter1` (676 pièces, 30 types) et `summer1` (679 pièces, 32 types), qui n'utilisent aucune pièce de F5 ni de F6.

Pièces les plus difficiles : 163 et 83 (4 056 triangles chacune, grand virage relevé et virage de 90 m), 166 et 167 (3 864 triangles, route relevée), 164 et 165 (2 376 triangles, chicane de 80 m), 37 (2 264), 51 (2 176, quart de dôme), 41 et 42 (1 928, chicane de 60 m), 36 (1 368), 38 et 39 (1 144, longues pentes avec murs), 96 et 97 (1 038).

### Ce que le moteur reçoit en plus pour ces pistes (pour mémoire)

Même construction que pour les circuits du mod (section 3) : une pièce = un objet de collision (maillage du type, position tuile x 5 m, une des 24 orientations, échelle 1, frottement 1, marge 0,01), puis la montagne, puis le plan `y = 0` (frottement 1, marge 0,01). Aucune des pièces des officielles n'est une pièce « à terrain propre » : toutes les 17 pistes ont la montagne de l'environnement en collision (marge 0,02, frottement 1). Elle est calculée par `build_mountain_mesh` (anneaux de 8 secteurs, pas de 100 m, table fixe `RNG_TABLE`) à partir de la boîte des tuiles ; `mountainOffset` est le centre de la boîte (y = 0). Décalage de départ : 0,35 m pour les 3 pièces de départ (5, 92, 93). L'environnement (Summer, Winter, Desert) et `sun_dir` ne servent pas à la physique, seulement au décor (ciel, lumière) que Godot doit refaire.

Mesures de la montagne de chaque piste officielle (rayon externe = distance maximale d'un sommet au centre dans son repère local, hauteur max = y maximal) :

| Piste | Triangles de la montagne | `mountainOffset` (m) | Rayon externe (m) | Hauteur max (m) |
|---|---|---|---|---|
| summer1 | 854 | (0,0; 0,0; 70,0) | 1312,5 | 99,7 |
| summer2 | 560 | (130,0; 0,0; -150,0) | 1100,4 | 99,7 |
| summer3 | 1428 | (-570,0; 0,0; -190,0) | 1722,7 | 99,7 |
| summer4 | 1246 | (160,0; 0,0; -350,0) | 1595,4 | 99,7 |
| summer5 | 1372 | (-140,0; 0,0; 190,0) | 1680,2 | 99,7 |
| summer6 | 1106 | (-250,0; 0,0; -160,0) | 1496,4 | 99,7 |
| summer7 | 616 | (40,0; 0,0; -140,0) | 1142,8 | 99,7 |
| winter1 | 756 | (180,0; 0,0; -250,0) | 1241,8 | 99,7 |
| winter2 | 1834 | (-150,0; 0,0; -540,0) | 2019,7 | 99,7 |
| winter3 | 1050 | (-90,0; 0,0; -260,0) | 1454,0 | 99,7 |
| winter4 | 826 | (90,0; 0,0; -50,0) | 1298,4 | 99,7 |
| winter5 | 924 | (-120,0; 0,0; -200,0) | 1369,1 | 99,7 |
| desert1 | 756 | (-190,0; 0,0; 50,0) | 1241,8 | 99,7 |
| desert2 | 868 | (270,0; 0,0; -110,0) | 1326,7 | 99,7 |
| desert3 | 1442 | (-120,0; 0,0; -360,0) | 1736,8 | 99,7 |
| desert4 | 1596 | (-360,0; 0,0; 210,0) | 1849,9 | 99,7 |
| desert5 | 1288 | (-160,0; 0,0; -40,0) | 1623,7 | 99,7 |

Ce sont des chiffres de `build_mountain_mesh` sur le décodage des `.track` (commande ci-dessus) : la montagne culmine à 99,7 m pour toutes les pistes, comme pour les circuits du mod. À refaire en code Rust pour Godot (décor visible et collision), à fournir à Strox pour que les trajectoires restent identiques ; le terrain autour des pistes officielles est refait par l'autre chantier (décor).
