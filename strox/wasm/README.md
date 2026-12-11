# strox-wasm

Strox dans le jeu : le moteur `strox` avec la **même interface** que le module physique d'origine
(`game/base/goofytrack_physics.wasm`), compilé en `strox_physics.wasm` (cible `wasm32-unknown-unknown`, sans import).
Le worker du jeu l'utilise sans changement, par la colle `game/mod/strox.js`.

## Choisir le moteur dans le jeu

- Clé `localStorage` `goofytrack.moteurPhysique` : `"strox"`, ou `"origine"` (défaut, clé absente = origine).
  Le bouton de `apex-moteur.js` l'écrit puis recharge la page.
- `goofy-build` (`patch/worker.rs`) :
  - `main.bundle.js` crée le worker avec `simulation_worker.bundle.js?moteur=strox` quand la clé vaut `"strox"` ;
  - le worker charge alors `strox.js` et appelle `StroxPhysics()` au lieu de `PolyTrackPhysics()` ; sans le
    paramètre, rien ne change.
- `strox.js` rend l'objet que le worker attend du module Emscripten : `ccall(nom, type, types, arguments)`,
  `HEAPU8`, `HEAPF32` (vues refaites si la mémoire grandit), `_malloc`, `_free`, plus `strox.corps(id)`.
- `npm run game:build` compile ce crate et copie `strox_physics.wasm` et `strox.js` dans `public/game/`.

## Fonctions exportées

Mêmes noms et mêmes types que l'original (voir `strox/ref/APPELS.md` §1) : `malloc`, `free`,
`initializeCarCollisionShape`, `addTrackPartConfiguration`, `createCarModel`, `updateCarModel`, `deleteCarModel`,
`testDeterminism`. En plus, pour le mod : `stroxCorps(id)`, adresse d'un miroir du châssis (8 `f32` : vitesse
linéaire, vitesse angulaire, masse inverse, inertie inverse locale en y). Ce que le JS écrit dans les six vitesses
est repris au pas suivant. `apex-collide.js` s'en sert à la place des lectures et écritures dans le `btRigidBody`
de Bullet. `apex-sand.js` et `apex-endurance.js` ne lisent que l'état de 227 octets : ils marchent tels quels.

En natif, les mêmes fonctions sont des méthodes de `Moteur` (`initialiser_coque`, `ajouter_configuration`,
`creer_voiture`, `mettre_a_jour`, `supprimer_voiture`, `tester_determinisme`) ; les exports C n'existent que pour
`wasm32` (un `malloc` exporté remplacerait celui du système).

## Ce que le module refait autour de la physique (mesuré sur l'original)

- Un monde par voiture : une pièce = un objet de collision (`Piste::ajouter_maillage`, maillage du type de pièce
  partagé), position = tuile × 5 m, rotation = l'une des 24 orientations ; puis la montagne (repère local,
  `mountainOffset`, marge 0,02) ; puis le plan `y = 0`.
- Coque : les sommets du maillage `Collision` décalés de `massOffset` en y (identiques au bit près aux points mesurés).
- `frames` : 1 au premier appel, continue après l'arrivée. `hasStarted` : toujours vrai.
- Détecteurs, testés après chaque pas sur la position et l'orientation publiées : boîte de la voiture centrée en
  (0 ; 0,48 ; −0,15), demi-côtés (0,89 ; 0,22 ; 1,8), contre la boîte du détecteur (demi-côtés = taille / 2), posée
  comme la pièce. Un point de passage compte s'il porte l'ordre attendu ; l'arrivée, quand tous sont franchis
  (`finishFrames` = compteur du pas). Vérifié sur summer1 et Spa : mêmes pas que l'original pour les 5 points et l'arrivée.
- `reset` : seulement sur le front montant, et seulement après un point de passage (sinon rien : le jeu recrée la
  voiture pour recommencer). Réapparition à l'origine de la pièce + rotation · (0 ; 0,35 ; −1,35), orientation de la
  pièce, voiture immobile, puis le pas se joue normalement ; le compteur continue.
- État de 227 octets : impulsions de collision = impulsions appliquées des points de contact de la coque, manifold
  par manifold, 4 au plus (mêmes valeurs que l'original) ; données des roues ; braquage ; commandes reçues ; feux
  stop = « bas » freine.

## Écarts connus

- Ceux de la physique de `strox` (voir son README) : premier écart au bit au pas 36 841 du tour de Spa, 15 382 sur
  summer1, braquage à l'arrêt (1e-9 rad).
- L'original n'ajoute au monde que les pièces proches de la voiture : juste après une réapparition loin de la
  voiture, ses roues ne touchent rien pendant un pas, alors que dans Strox toutes les pièces sont là.

## Vérification

- `cargo test -p strox-wasm` : tests du module (pièces, boîtes, course, réapparition, miroir, déterminisme).
- `cargo test -p strox-ref octets` : contre le moteur d'origine, 227 octets identiques à chaque pas sur la piste plate.
- `cargo run -p strox-ref --release --bin octets -- --piste spa --scenario pilote` (voir le README de `strox-ref`).
