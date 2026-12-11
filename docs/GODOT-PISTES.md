# Pistes pour Godot : inventaire des pièces des 8 circuits du mod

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
