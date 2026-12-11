# strox-ref

Courses de référence du moteur physique d'origine (le wasm Bullet `game/base/goofytrack_physics.wasm`),
rejouées sous wasmtime avec [polysim](https://github.com/SpideyZac/polysim) (Apache-2.0). Elles servent
de vérité terrain pour réécrire la physique des voitures en Rust.

## Commandes

```
cargo run -p strox-ref --release -- --scenario tous
cargo run -p strox-ref --release -- --scenario slalom --piste killer_loop
```

Options : `--scenario <nom|tous>` (défaut `tous`), `--piste <plate|nom|fichier.track>` (défaut `plate`),
`--wasm <chemin>` (défaut : le wasm du dépôt), `--sortie <dossier>` (défaut `strox/ref/courses`),
`--taille <dalles>` (côté de la piste plate, défaut 100 = 2 km x 2 km).

Sorties dans `courses/<piste>/` (ignoré par git, régénérable) : un `<scénario>.csv` par scénario et `resume.txt`
(vitesse max, 0 à 100 km/h, freinage, rayon de virage, braquage max).

## Pistes

- `plate` : générée par le programme, une grille de dalles plates (pièce 25, 20 m) de 2 km x 2 km, avec une pièce
  de départ plate (92) près du bord +z (la voiture roule vers -z) et une arrivée (76) dans un coin (polysim l'exige).
  Pas de murs : pour la tenue de route.
- Toute piste PolyTrack officielle ou `.track` lisible par polysim : `--piste summer1`, `--piste killer_loop`
  (cherchée dans `assets/tracks/` puis `game/base/tracks/official/`).
- Les circuits GoofyTrack (`spa`, `monaco`, `forest`, `montbeliard`, `strasbourg`, `dijon`, `coaster`) : ils utilisent des
  pièces propres au mod (identifiants 226 à 255) que le wasm ne connaît que par la configuration que le jeu lui envoie
  (`addTrackPartConfiguration`). `src/pistes_mod.rs` la reconstruit comme le jeu : table des circuits de
  `crates/goofy-build/src/tracks.rs` (incluse telle quelle), identifiants, largeur des portes et options de
  `assets/tracks/<circuit>/<circuit>.json`, maillage de collision du `.glb` (primitives bout à bout, route + murs
  invisibles de Forest), détecteurs (point de passage et arrivée : centre (0, 3,5, 0), taille (largeur, 7, 1)) et décalage
  de départ (0, hauteur, 0). Les 30 pièces sont envoyées au moteur après celles d'origine, dans l'ordre du jeu (circuit par
  circuit : route, route ouverte, départ, point de passage, arrivée). Chaque maillage est vérifié contre la somme SHA-256
  de `checksums.json` (celle que le jeu contrôle) : une différence arrête le programme. Forest n'a pas de montagnes (il
  apporte son terrain), comme dans le jeu. Piste décodée par la copie du décodeur de polysim vendu, qui connaît les
  points de passage et départs du mod.
  Limite : seules la géométrie et le moteur Bullet sont rejoués ; le mod ajoute aussi, dans le worker, des effets JS
  (`apex-sand.js` gravier et herbe, `apex-endurance.js`, `apex-collide.js` voiture contre voiture) qui ne sont pas
  rejoués ici : sur Forest, le gravier et l'herbe ne ralentissent donc pas la voiture. Les grilles de départ (`apexStart`)
  ne sont pas rejouées non plus : la voiture part de la ligne de départ.

## Scénarios (1 pas = 1 ms)

`repos` (5 s sans commande), `acceleration` (up 15 s), `freinage` (up 6 s puis down 6 s), `marche_arriere`
(down 8 s), `roue_libre` (up 6 s puis rien 8 s), `virage_gauche` / `virage_droite` (up 4 s puis up+gauche/droite 8 s),
`braquage_arret` (gauche 2 s, droite 2 s, rien 1 s, à l'arrêt), `slalom` (up, gauche/droite alternés toutes les
700 ms, 12 s), `freinage_en_virage` (up 5 s puis down+gauche 4 s), `pulse` (up 20 pas sur 40, 10 s).
Définis dans `src/scenarios.rs`.

## Format CSV

Séparateur virgule, point décimal, flottants imprimés sans perte (`{:?}`). Une ligne par pas ; le pas `k` (depuis 0)
est le `k`-ième appel du moteur avec les commandes de la ligne, l'état est celui après l'appel, `t = (k+1)` ms.

`pas,t,up,right,down,left,reset` (commandes) ; `x,y,z,qx,qy,qz,qw` (position, quaternion) ; `vitesse_kmh` (état officiel) ;
`vx,vy,vz` (différence de positions / 0,001 s ; 0 au pas 0) ; `ax,ay,az` (différence de v / 0,001 s ; 0 aux pas 0 et 1) ;
`wx,wy,wz` (vitesse angulaire, repère monde, rad/s, dérivée des quaternions successifs) ; `contact0..3` (roue en contact, 0/1) ;
`susp0..3` (longueur de suspension) ; `vsusp0..3` ; `rot0..3` (rotation des roues par pas) ; `glisse0..3` ; `braquage` (rad) ;
`fini` (0/1) ; `checkpoint` (prochain point de passage). Roues 0 et 1 à l'avant, 2 et 3 à l'arrière.

Limite : positions en f32, donc v et surtout a (différences à 1 ms) sont bruités (de l'ordre de 0,03 m/s sur v loin de l'origine).

## Accès à la mémoire du wasm (pour un autre module)

```rust
let mut banc = strox_ref::Banc::nouveau(chemin_wasm, &code_piste)?;
let etat = banc.pas(commandes)?;                      // EtatDecode (= polysim CarState)
let memoire: &[u8] = banc.memoire();                  // mémoire linéaire complète du wasm
let brut: &[u8] = banc.etat_brut();                   // les 227 octets officiels
```

Les adresses des structures Bullet sont des index dans `memoire()` (wasm 32 bits). polysim n'expose pas la mémoire :
`vendor/polysim` en est une copie avec trois accesseurs ajoutés (voir `vendor/polysim/README.md`).

Note : `polytrack_codes::tools::compress_*` tronquent les grandes pistes (tampon fixe de 4096 octets) ;
`src/pistes.rs` refait la compression pour la piste plate.

## Pilote automatique (scénario `pilote`)

Les scénarios fixes (« accélère 15 s ») finissent dans le premier mur sur un vrai circuit. Le scénario `pilote` rejoue
un vrai tour : `src/pilote.rs` conduit le moteur d'origine avec les 5 commandes booléennes, décidées à chaque pas
d'après le seul état de l'original, puis les commandes sont enregistrées et rejouées en boucle ouverte.

```
cargo run -p strox-ref --release --bin strox-ref -- --piste spa --scenario pilote
cargo run -p strox-ref --release --bin comparer -- --piste spa --scenario pilote
```

Options (les deux binaires) : `--regenerer-pilote` (refait le fichier même s'il existe), `--duree-pilote <s>`
(durée maximale du tour, défaut 400 s ; Spa dure environ 290 s). `GOOFY_PILOTE_TRACE=1` affiche une ligne de suivi par
seconde pendant la conduite. `--scenario tous` ajoute `pilote` sur toute piste autre que `plate`.

- `courses/<piste>/pilote.cmd` (généré à la volée s'il manque) : un en-tête `# duree=<pas>` puis une ligne par
  changement de commande `pas,up,right,down,left,reset` (0/1). Les deux moteurs rejouent exactement ces commandes.
- Ligne de course : les points de passage (centre du détecteur, par `cp_order`) puis l'arrivée sont reliés depuis le
  départ par un A* sur une grille de 2 m posée sur les surfaces roulables de la géométrie de collision (parois =
  cases fermées, centrage par distance au bord, sauts de tremplin puis ligne droite si rien d'autre), lissée et
  rééchantillonnée tous les 2,5 m. Vitesse cible : `sqrt(a_lat / courbure)` (10 m/s2, 7 m/s2 sous 20 m de rayon),
  puis freinage anticipé (11 m/s2). Conduite : visée d'un point devant (4 m + 0,28 v), braquage proportionnel rendu
  par un modulateur sigma-delta gauche/droite, haut/rien/bas selon la vitesse cible, marche arrière si la voiture
  reste à l'arrêt. Arrêt : arrivée franchie, durée maximale, ou voiture bloquée.
- `comparer --scenario pilote` ajoute le tableau « Tour du pilote » : temps du tour de l'original (le moteur Rust
  n'a ni points de passage ni arrivée : `n/a`), points de passage franchis par l'original, écart de position entre
  les deux moteurs aux instants où l'original franchit un point (max et dernier ; détail dans `resume.txt`).
- Résultats (moteur d'origine) : Monaco et Spa terminent le tour (4/4 points de passage, 169,6 s et 290,6 s) ; summer1
  est bloqué après 1 point de passage sur 3 : la grille ne relie pas ses surfaces (chute depuis le plateau de
  départ, murets bas, pièces empilées) et le pilote reste une aide simple.

## Pilote sur Strox (`pilote-strox`)

Le même pilote que ci-dessus, mais en boucle fermée sur **Strox** (une simulation Strox qui diverge un peu de l'original
doit quand même finir le tour). Pour l'étape 3 du passage à Godot : chaque circuit du mod doit se charger et se terminer.

```
cargo run -p strox-ref --release --bin pilote-strox -- --piste tous
cargo run -p strox-ref --release --bin pilote-strox -- --piste spa --duree 600
```

Options : `--piste <circuit|tous>` (killer_loop, coaster, dijon, forest, monaco, montbeliard, spa, strasbourg), `--duree <s>`
(durée maximale par circuit, défaut 600), `--sortie <dossier>` (défaut `target/pilote-strox`). Pour chaque circuit : points
de passage franchis / total, arrivée (pas et temps) ou échec (raison, pas, position, indice sur la ligne), et les commandes
jouées dans `target/pilote-strox/<circuit>.cmd` (même format que `pilote.cmd` : rejouables exactement, 1 pas = 1 ms).
`GOOFY_PILOTE_TRACE=1` affiche les jalons de la ligne et une ligne de suivi par seconde. Code de sortie 2 si un circuit
ne finit pas.

- `src/pilote_strox.rs` : `conduire_strox(sim, &ligne, duree_max_s) -> ResultatStrox` (et `conduire_strox_avec` avec des
  `Reglages`). La ligne de course est celle de `pilote::ligne_de_course` (calculée sur la géométrie, donc indépendante du
  moteur) ; la logique de commande est une copie commentée de `pilote::conduire` (visée, sigma-delta, vitesse cible,
  marche arrière), réglable sans toucher au pilote de l'original. La simulation est abstraite par le trait
  `SimulationPilotable` (`pas`, `prochain_point`, `pas_arrivee`), implémenté pour `strox_physics::Voiture` (le module du
  jeu en natif, construit par `moteur_pour_piste`) : pour une piste au format Godot, implémenter le trait pour la
  simulation de course (`strox_course::SimulationCourse` a déjà ces trois méthodes). Commandes `strox::Commandes`
  tout-ou-rien, pas de 1 ms, aucun aléa.
- Ordre des circuits : Killer Loop en dernier, car les pièces du mod doivent être enregistrées dans polysim avant tout autre
  usage de ses assets.

- Résultats (réglages par défaut de `pilote.rs`, durée max 600 s) : arrivée pour Dijon (180,445 s), Monaco (173,893 s),
  Montbéliard (82,622 s), Spa (290,767 s) et Strasbourg (166,534 s), 4/4 points de passage. Pas encore d'arrivée pour
  Coaster (bloqué à 1/4 : la ligne de course passe par des sauts entre les points 1-2 et 3-4), Forest (bloqué à 1/5 ;
  le moteur d'origine s'arrête à 4/5) et Killer Loop (la voiture tourne autour du bout de la ligne sans déclencher
  l'arrivée) : le moteur d'origine ne finit pas non plus ces trois circuits avec ce pilote (Coaster 1/4 bloqué,
  Killer Loop 600 s sans arrivée), la limite vient donc de la ligne de course, pas de Strox.

## Comparaison avec le moteur Rust (`strox`)

```
cargo run -p strox-ref --release --bin comparer -- --scenario tous
cargo run -p strox-ref --release --bin comparer -- --piste summer1 --scenario slalom --tolerance 0.1
```

Options : `--piste` (comme ci-dessus, `plate` par défaut, 100 dalles comme les courses de référence), `--scenario <nom|tous>`,
`--tolerance <m>` (écart de position qui compte comme divergence, défaut 0,05), `--wasm`, `--sortie`, `--taille`.

`comparer` rejoue chaque scénario dans le wasm d'origine ET dans `strox` (mêmes commandes pas à pas), avec une piste
construite par `construire_piste()` comme dans l'original : une pièce par objet (triangles en repère local + pose, via
`Piste::ajouter_piece`) dans l'ordre de décodage, puis la montagne (repère local + décalage, marge propre), puis le plan
`y = 0` ; transform de départ de `geometrie()`.
Il affiche un tableau (écarts de position max à 1 s, 5 s et fin ; écarts max de vitesse, d'orientation, de braquage ; premier
pas où la position diverge ; vitesse max, 0 à 100 km/h et rayon de virage, original/Rust) et écrit, dans
`courses/<piste>/comparaison/`, un `<scénario>.csv` (les deux séries côte à côte + écarts par pas) et `resume.txt`.

- `src/geometrie.rs` : `geometrie(code_piste) -> GeometriePiste { triangles, montagne, pieces, montagne_locale,
  montagne_decalage, sol_y, depart_position, depart_rotation }`. `pieces` : une `PiecePosee` par objet (triangles locaux
  partagés, position, rotation), dans l'ordre où le jeu les ajoute ; `triangles`/`montagne` : les mêmes en repère monde.
  La pose d'une pièce est faite dans le wasm ; on la reproduit : position = (tuile + minimum) × 5 m, rotation = table des 24
  orientations de polysim, sommet monde = rotation × sommet local + position. Le décodage, la montagne et le départ
  réutilisent le code de polysim (inclus par `#[path]`, `vendor/polysim` n'est pas modifié). Hauteur de repos de la piste
  plate : voir l'en-tête du fichier (dessus à 0,21 m, voiture à 0,35 m au départ puis 0,344 m au repos).
- `src/octets.rs` : comparaison des 227 octets avec `strox-wasm` (voir la section suivante).
- `src/comparaison.rs` : métriques pures (indépendantes de `strox`) sur deux séries d'`Echantillon`.

## Les 227 octets : moteur d'origine contre `strox-wasm` (`octets`)

```
cargo run -p strox-ref --release --bin octets -- --scenario tous
cargo run -p strox-ref --release --bin octets -- --piste spa --scenario pilote
cargo test -p strox-ref octets
```

`src/octets.rs` : `BancStrox` initialise `strox-wasm` **en natif** (le même code Rust que `strox_physics.wasm`)
exactement comme le worker initialise le module d'origine : coque et configurations de toutes les pièces connues de
polysim (pièces du mod comprises), puis `createCarModel` avec la montagne, le tampon des pièces et le départ
(`geometrie::donnees_creation`). `comparer` rejoue un scénario dans les deux moteurs et compare les 227 octets de
l'état à chaque pas. Il rapporte : le nombre de pas identiques, le premier octet différent (et son champ), le
premier écart de position ou d'orientation, le premier écart de la partie « jeu » de l'état (identifiant, compteur,
drapeaux de course, arrivée, point de passage, commandes) tant que la physique est identique, les points de passage
et l'arrivée des deux moteurs, et ceux que donne la détection de `strox-wasm` **rejouée sur la trajectoire de
l'original** (indépendante des écarts de physique). Avec `pilote`, il ajoute `reapparition` : le tour coupé un pas
après le premier point de passage de l'original, puis un reset. Code de sortie 2 si la détection rejouée diffère ou si
la partie « jeu » diffère alors que la physique est identique. Options : `--piste`, `--scenario`, `--pas-max <n>`,
`--wasm`, `--sortie`, `--taille`, `--regenerer-pilote`, `--duree-pilote`.

Résultats :

- piste plate (100 dalles), 3 000 premiers pas de chaque scénario : 227 octets identiques à chaque pas, sauf `repos`
  (à l'arrêt, le braquage de Strox s'écarte de 1e-9 rad dès le pas 4) ; `reset` sans point de passage : identique
  (sans effet dans les deux moteurs) ;
- summer1, tour du pilote : octets identiques jusqu'au pas 15 382 (glissement), position jusqu'au pas 25 624 ;
  point de passage au même pas (7 060) ; réapparition : identique au pas du reset, position finale identique ;
- Spa, tour du pilote : octets identiques jusqu'au pas 36 841 (braquage) ; points de passage 1 au même pas (65 908),
  2 à 35 pas d'écart, puis la trajectoire diverge ; détection rejouée sur la trajectoire de l'original : les 4 points
  et l'arrivée (290 584) au même pas ; réapparition après le point 1 : position finale identique.
