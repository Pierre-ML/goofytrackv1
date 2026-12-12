# goofy-logic

Les calculs du mod de GoofyTrack, en Rust : collisions entre voitures (`collide.rs`), sable et herbe (`sand.rs`), endurance
(`endurance.rs`), boîte de vitesses (`gearbox.rs`) et géométrie des décors (`scenery`, `town`, `monaco`).

Deux utilisations, un seul code :

- **le jeu** : compilé en WebAssembly (`cargo build -p goofy-logic --release --target wasm32-unknown-unknown`), chargé par
  `game/mod/apex-logic.js` avec des exports `extern "C"` (pointeurs bruts, état statique) ;
- **Godot** : appelé en natif par la GDExtension (`strox/godot`), par l'API sûre `goofy_logic::natif` décrite plus bas.

Les résultats doivent être identiques au bit près (records et replays en dépendent). Le wasm appelle le `Math.*` du moteur
JavaScript ; en natif, `js.rs` appelle `v8.rs`, qui refait en Rust les algorithmes de V8.

## Parité natif / wasm

```
cargo build -p goofy-logic --release --target wasm32-unknown-unknown
node crates/goofy-logic/parity/reference.mjs        # PARITE_N=100000 pour aller vite (1 000 000 par défaut, environ 240 Mo)
cargo test -p goofy-logic                           # dont tests/parite_native.rs
```

`parity/reference.mjs` joue des scénarios déterministes sur `goofy_logic.wasm` (sable avec les vraies pièces du jeu quand
`public/game/apex-sand.js` existe, endurance, boîte de vitesses conduite sur des profils réalistes, obstacles de collision
en suites d'événements, pose des voitures distantes, et un million de valeurs pour chaque fonction mathématique) et écrit
entrées et sorties dans `target/goofy-logic-parite/*.f64` (f64 little-endian, enregistrements de largeur fixe, décrits en
tête de chaque `parity/ref-*.mjs`). `tests/parite_native.rs` relit ces fichiers, rappelle les mêmes fonctions en natif et exige
l'égalité de `f64::to_bits` (deux NaN sont égaux). S'il manque les fichiers, il échoue en disant la commande à lancer.

Les anciens `parity/{sand,endurance,gearbox,collide}.mjs` comparent toujours le wasm au JavaScript d'origine (`node
crates/goofy-logic/parity/<nom>.mjs` après le build wasm).

Résultat actuel : 0 écart sur tout, sauf `pow` (voir plus bas).

### Fonctions mathématiques natives (`src/v8.rs`)

La bibliothèque standard de Rust donne un dernier bit différent de V8 pour `sin` (2 % des appels), `cos`, `exp` (4 %),
`atan2` (13 %). `v8.rs` refait donc :

| `Math.*` | refait comme | écarts sur un million de valeurs aléatoires (mêmes que `parity/maths.mjs`) |
| --- | --- | --- |
| `sin`, `cos` | fdlibm de V8 : `__ieee754_rem_pio2` avec le contrôle `npio2_hw`, `__kernel_rem_pio2` pour les grands arguments (jusqu'à 1e300) | 0 |
| `exp` | fdlibm (`libm::exp`), sauf `exp(1)` qui rend exactement `Math.E` chez V8 | 0 |
| `atan2` | `e_atan2.c` de fdlibm, seuil `|y/x| > 2^60` (la crate `libm` a 2^64 : 624 écarts), `atan` de `libm` | 0 |
| `hypot` (2, 3 ou 4 arguments) | l'algorithme de `Math.hypot` de V8 (valeurs absolues divisées par la plus grande, somme de Kahan, racine) : ce n'est pas la fonction `hypot` de la bibliothèque C, qui s'écarte de V8 sur 38 % des appels, même à deux arguments | 0 |
| `pow` | `f64::powf` avec les règles de JavaScript (voir ci-dessous) | 144 dernier bit (1,4 pour dix mille), au plus 1 ulp |

Constantes et algorithmes de fdlibm (« Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved. Permission to use,
copy, modify, and distribute this software is freely granted, provided that this notice is preserved. »), refaits à partir
de la même source que la crate `libm` (MIT). `libm` n'est une dépendance qu'en natif (`cfg(not(target_arch = "wasm32"))`) :
le wasm du jeu est inchangé octet pour octet.

**`pow`** : V8 ne l'implémente pas, il appelle le `pow` de la bibliothèque C avec laquelle il est compilé (mesuré : ni
fdlibm, qui s'écarte de V8 sur 3 % des appels, ni le `pow` de cette machine, qui s'en écarte sur 3 appels sur dix mille). Le
dernier bit de quelques appels sur dix mille dépend donc du moteur (Node, WebView2, version de la bibliothèque C) et ne peut
pas être reproduit. Seuls les décors s'en servent (gamma des couleurs, semis des arbres) : ni le sable, ni l'endurance, ni
la boîte de vitesses, ni les collisions n'appellent `pow`. Le test exige au plus 1 ulp d'écart et moins de 0,1 % d'appels
différents.

**Réserve sur `sin` et `cos`** : Chromium (donc WebView2) peut compiler V8 avec `v8_use_libm_trig_functions`, qui remplace
fdlibm par `sin` et `cos` de glibc pour la vitesse ; le Node utilisé pour les références n'a pas ce réglage. Si le jeu tourne
sur un tel moteur, ses `sin` et `cos` s'écartent de ceux de `v8.rs` (et de ceux du wasm de `reference.mjs`) du dernier bit
sur une petite part des appels. Aucune des parités vérifiées ici ne dépend du moteur choisi : elles comparent le natif au
`Math.*` du moteur qui exécute `reference.mjs`.

## API native (Godot)

Module `goofy_logic::natif`. Aucun `unsafe` pour l'appelant, aucun état global à partager : sable, boîte et obstacles sont
des valeurs que l'appelant possède. Rien n'est recalculé : chaque fonction appelle celle du jeu (les `extern "C"` restent et
gardent leur comportement), donc les résultats sont ceux du jeu.

Le pas de physique du jeu est d'**une milliseconde** (1 000 par seconde) ; `frames` est le compteur de pas de la voiture
(un par milliseconde depuis le départ). Unités : mètres, secondes, m/s, rad/s, km/h là où c'est dit. Dans le jeu, avant chaque
pas la page filtre les commandes : sable, puis endurance (la sortie du premier est l'entrée du second) ; après chaque pas
elle appelle les collisions, puis le sable, puis l'endurance.

### Sable et herbe (`sable.rs`, port de `apex-sand.js`)

Repère : celui du circuit (mètres, ligne de départ à l'origine : retirer l'origine de la pièce de la position de la voiture).

- `Sable::nouveau() -> Sable` : un sable sans pièce.
- `Sable::ajouter_piece(&mut self, fine: &[f64], sable: &[f64], demi: &[f64], bord: Option<&[f64]>) -> usize` : enregistre
  une pièce de route et rend son numéro. `fine` : 3 nombres par point de l'axe (x, z, hauteur) ; `sable` : des triplets
  (indice du point, largeur du bac à gauche, à droite) ; `demi` : 2 nombres par point (demi-largeur gauche, droite) ;
  `bord` : 2 nombres par point (distance de l'axe à la barrière, gauche et droite) ou `None` sans herbe. Au chargement du
  circuit, une fois par pièce. Panique si les longueurs ne se correspondent pas.
- `Sable::nombre_de_pieces(&self) -> usize`.
- `Sable::surface(&self, piece: usize, x: f64, y: f64, z: f64) -> Surface` : sur quoi se trouve le point (x, y hauteur, z).
  `Surface::{Route, Sable, Herbe}`. Une pièce inconnue, une position NaN ou infinie, une voiture à plus de 1,5 m au-dessus de
  la route (en vol) ou sur un autre niveau (plus de 4 m d'écart : un pont) donnent `Route`. Après chaque pas de physique,
  avec la position de la voiture.
- `controles_sable(surface: Surface, frames: f64, vitesse: f64) -> u8` : le filtre des commandes avant un pas. Bit 0
  (`SABLE_GAZ`, 1) : l'accélérateur passe à ce pas ; bit 1 (`SABLE_FREIN`, 2) : les freins accrochent à ce pas. Dans le
  sable l'accélérateur passe 4 pas sur 20 et les freins accrochent les 6 derniers pas du cycle (au-dessus de 12 m/s) ; sur
  l'herbe 8 sur 20 et 2 sur 20. Sur la route : `SABLE_GAZ` seul (rien n'est filtré). `vitesse` en m/s.
- `filtrer_commandes_sable(surface, frames, vitesse, haut: bool, bas: bool) -> (bool, bool)` : la composition d'`apex-sand.js`
  (`haut && gaz`, `bas || frein`) ; gauche et droite ne sont pas touchés.

### Endurance (`endurance.rs`, port d'`apex-endurance.js`)

- `ReglagesEndurance::depuis_jauges(reservoir, moteur, pneus: f64) -> ReglagesEndurance` : trois jauges de 0 à 10 (5
  équilibré) donnent `reservoir` (litres), `gaz` (part des pas où l'accélérateur passe), `consommation`, `usure` et
  `fatigue_freins` (multiplicateurs). Une fois, au choix des réglages.
- `limites(vide: bool, retenue: bool, usure: f64, gaz: f64, fatigue_freins: f64) -> LimitesEndurance` : ce que la page donne à la
  physique, à chaque image : `gaz`, `direction`, `frein` (parts des pas où chaque commande passe, de 0 à 1) et `vmax` (m/s, 0 :
  aucune). `vide` : réservoir vide (accélérateur à 0,3, 60 km/h) ; `retenue` : tenue dans son stand (0,5 km/h) ; `usure` de 0 à 1.
- `controles(commandes: Commandes, frames: f64, vitesse: f64, limites: &LimitesEndurance) -> Commandes` : le filtre avant chaque
  pas de 1 ms, après celui du sable. Cycle de 20 pas : l'accélérateur passe si `frames % 20 < gaz * 20`, la direction si
  `(frames + 7) % 20 < direction * 20`, le frein si la vitesse est sous 5 m/s (c'est la marche arrière) ou si
  `(frames + 13) % 20 < frein * 20` ; au-delà de `vmax` l'accélérateur est coupé. `Commandes { haut, droite, bas, gauche }`.
- `vitesse(deplacement: f64) -> f64` : la vitesse (m/s) que le worker garde de la distance parcourue en un pas (m) ; 0 pour un
  saut de 1 m ou plus (réapparition) ou NaN. Après chaque pas.
- `carburant(carburant: f64, gaz: bool, consommation: f64, dt: f64) -> f64` : litres restants après `dt` ms (0,32 L/s plein
  gaz fois `consommation`, 0,02 L/s sinon). À chaque image de la page, avec le temps de course écoulé en ms.
- `usure_pneus(usure, metres, kmh, bas, gauche, droite: bool, dt, mult: f64) -> f64` : l'usure (0 à 1) après `metres` en `dt` ms ;
  le frein à plus de 60 km/h et la direction à plus de 120 km/h usent plus ; une distance trop longue pour le temps
  (réapparition) laisse l'usure telle quelle. À chaque image.
- `plein(carburant, reservoir, dt: f64) -> f64` : litres après `dt` ms de ravitaillement (6 L/s) aux stands, au plus `reservoir`.
- `trop_vite(kmh: f64) -> bool` : au-dessus de 100,5 km/h (limite de la voie des stands).

### Boîte de vitesses (`boite.rs`, port d'`apex-gearbox.js`)

`BoiteDeVitesses` est un bloc d'état par voiture. L'horloge `maintenant` (secondes, qui ne recule pas ; `performance.now() / 1000`
dans le jeu) est passée à chaque appel, la boîte n'en lit aucune.

- `BoiteDeVitesses::nouvelle(carrosserie: i32)` : point mort, ralenti. 3 : Laguna GT (6 rapports), 4 : Calibra (5), toute autre valeur : la
  boîte à 7 rapports de la F1. La table n'est adoptée qu'au premier `moteur()`, comme dans le jeu.
- `moteur(&mut self, kmh, accelere, freine, marche_arriere, au_sol, en_course: bool, maintenant) -> SonMoteur` : du son du
  moteur, à chaque image audio. `accelere` : le moteur tire (compte la marche arrière) ; `freine` : frein pris, feux de stop
  allumés ; `marche_arriere` : touche de frein prise, feux éteints, moteur qui tire ; `au_sol` : une roue touche le sol ;
  `en_course` : partie et pas arrivée. Rend `SonMoteur { hauteur, gain, coupure }` (hauteur 0,7 au ralenti à 2 au point de
  passage ; gain jusqu'à 0,285 ; `coupure` : allumage coupé pendant un changement).
- `hud(&mut self, kmh, gaz, freine, en_course: bool, maintenant) -> bool` : du compteur de vitesse, à chaque image : si aucun
  son n'a joué depuis 0,2 s la boîte avance ici (`true`), sinon rien (`false`). `gaz` : l'accélérateur est pris, en course et
  sans frein.
- `voyants(&self) -> f64` : voyants de régime allumés (0 à 12). `rapport()` : 0 point mort, -1 marche arrière, 1 et plus.
  `regime()` : régime lissé (1 : point de passage). `etat()` : le bloc brut.

### Collisions entre voitures (`collisions.rs`, port d'`apex-collide.js`)

Repère : celui de la physique, en mètres, vu de dessus ; direction `(fx, fz)` unitaire, l'avant étant +z dans le repère de la
voiture ; rectangle de 1,72 m sur 3,94 m. La voiture du joueur passe sous forme `VoiturePropre = [x, y, z, fx, fz]`.

Côté physique, à chaque pas de 1 ms, après le pas de la voiture :

1. `direction_voiture(quaternion: [f64; 4], derniere: [f64; 2]) -> [f64; 2]` : la direction depuis le quaternion (x, y, z, w) ;
   sur le nez, rend `derniere`.
2. Si `distance3(position, dernière_position)` dépasse quelques mètres (réapparition) : `Obstacle::desarmer()` pour chaque
   obstacle (rien n'est solide tant que la voiture est dedans).
3. Pour chaque obstacle : `Obstacle::sonder(&mut self, propre: &VoiturePropre) -> Sonde` (`Loin`, `Proche`, `NonArme`,
   `Contact` ; `est_contact()`), qui fait aussi avancer l'obstacle seul entre deux messages (120 pas au plus).
4. Sur `Contact` : `Obstacle::reponse(&mut self, propre, lvx, lvz, avy, inv_masse, inv_inertie_y) -> ReponseContact` juste
   après `sonder` du même obstacle (la sortie de passage est gardée dans l'obstacle ; les mêmes valeurs que le jeu). `lvx`, `lvz` :
   vitesse linéaire (m/s) ; `avy` : rotation autour de la verticale (rad/s) ; masse inverse (1/kg) et inertie inverse en y.
   `ReponseContact { pousse, dvx, dvz, rotation, bruit }` : si `pousse`, ajouter `dvx`, `dvz` (m/s) à la vitesse et `rotation`
   (rad/s) à la rotation en y avant le pas suivant ; `bruit` : volume du choc (0 à 4000) quand le contact commence.

Au message de la page sur une voiture distante (pas à chaque pas) :

- `Obstacle::nouveau(vx, vz) -> Obstacle` : création, ou quand la voiture repart de zéro (nouvelle manche).
- `Obstacle::mettre_a_jour(&mut self, x, y, z, fx, fz, vx, vz, rotation)` : position, direction, vitesse (m/s) et rotation (rad/s).
- `Obstacle::bloc()`, `bloc_mut()` : le bloc `OB_*` brut.

Pose d'une voiture distante, côté page :

- `Pose { position: [f64; 3], orientation: [f64; 4] }`.
- `vitesse_et_rotation(avant: &Pose, apres: &Pose, dt: f64) -> ([f64; 3], [f64; 3])` : à chaque nouveau message ; vitesse
  linéaire (m/s) et rotation (rad/s, monde, au plus 6) ; `dt` : temps entre les deux messages, en secondes.
- `decalage_horloge(decalage, maintenant_ms, frames) -> f64` : à chaque message ; partir de `f64::INFINITY`.
- `avance(maintenant_ms, decalage, frames) -> f64` : à chaque image : de combien la voiture est dessinée en avance, en secondes
  (0 à 0,25).
- `placer(dernier: &Pose, vitesse, rotation, affichee: &Pose, avance, dt, saut: bool) -> Pose` : à chaque image : la pose à
  dessiner ; avec `saut` elle saute à la prédiction, sinon elle s'en rapproche (rattrapage à 10 par seconde).
- `distance3(a: [f64; 3], b: [f64; 3]) -> f64` : `Math.hypot` de la différence (détection des réapparitions).

Écart avec `sonder` du plan initial : `sonder` prend `&mut self` (l'obstacle avance) et rend une `Sonde` ; `est_contact()` donne le
booléen.
