# goofy-physics-ref

Courses de référence du moteur physique d'origine (le wasm Bullet `game/base/goofytrack_physics.wasm`),
rejouées sous wasmtime avec [polysim](https://github.com/SpideyZac/polysim) (Apache-2.0). Elles servent
de vérité terrain pour réécrire la physique des voitures en Rust.

## Commandes

```
cargo run -p goofy-physics-ref --release -- --scenario tous
cargo run -p goofy-physics-ref --release -- --scenario slalom --piste killer_loop
```

Options : `--scenario <nom|tous>` (défaut `tous`), `--piste <plate|nom|fichier.track>` (défaut `plate`),
`--wasm <chemin>` (défaut : le wasm du dépôt), `--sortie <dossier>` (défaut `crates/goofy-physics-ref/courses`),
`--taille <dalles>` (côté de la piste plate, défaut 100 = 2 km x 2 km).

Sorties dans `courses/<piste>/` (ignoré par git, régénérable) : un `<scénario>.csv` par scénario et `resume.txt`
(vitesse max, 0 à 100 km/h, freinage, rayon de virage, braquage max).

## Pistes

- `plate` : générée par le programme, une grille de dalles plates (pièce 25, 20 m) de 2 km x 2 km, avec une pièce
  de départ plate (92) près du bord +z (la voiture roule vers -z) et une arrivée (76) dans un coin (polysim l'exige).
  Pas de murs : pour la tenue de route.
- Toute piste PolyTrack officielle ou `.track` lisible par polysim : `--piste summer1`, `--piste killer_loop`
  (cherchée dans `assets/tracks/` puis `game/base/tracks/official/`). Les circuits GoofyTrack (`spa`, `monaco`,
  `coaster`, `dijon`…) ne sont PAS rejouables : ils utilisent des pièces propres au mod (identifiants 237 et plus)
  que `polytrack-codes` ne sait pas décoder et que le wasm d'origine ne connaît pas.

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
let mut banc = goofy_physics_ref::Banc::nouveau(chemin_wasm, &code_piste)?;
let etat = banc.pas(commandes)?;                      // EtatDecode (= polysim CarState)
let memoire: &[u8] = banc.memoire();                  // mémoire linéaire complète du wasm
let brut: &[u8] = banc.etat_brut();                   // les 227 octets officiels
banc.pas_avec(commandes, |memoire, etat| { /* lu après chaque pas */ })?;
```

Les adresses des structures Bullet sont des index dans `memoire()` (wasm 32 bits). polysim n'expose pas la mémoire :
`vendor/polysim` en est une copie avec trois accesseurs ajoutés (voir `vendor/polysim/README.md`).

Note : `polytrack_codes::tools::compress_*` tronquent les grandes pistes (tampon fixe de 4096 octets) ;
`src/pistes.rs` refait la compression pour la piste plate.
