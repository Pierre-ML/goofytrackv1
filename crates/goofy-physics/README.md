# goofy-physics

Moteur physique de la voiture de GoofyTrack, en Rust pur (bibliothèque standard seulement).

Il reproduit le moteur d'origine, un wasm compilé depuis Bullet 2.82 avec `btRaycastVehicle`.
Le portage part du **source open source de Bullet 2.82** (tag `2.82`) et des mesures du banc
`goofy-physics-ref`. Le wasm n'a jamais été désassemblé.

- Aucune dépendance : ni moteur de rendu, ni navigateur, ni Godot.
- Déterministe : pas d'horloge, pas d'aléatoire. Un appel à `pas()` vaut exactement 1 ms.
- Calculs en `f32`, opération par opération comme dans le wasm (Rust ne fusionne jamais en FMA).

## API

```rust
use goofy_physics::{Commandes, Piste, Simulation};

let mut piste = Piste::nouvelle();
piste.ajouter_sol(0.0, 1.0);                          // plan infini y = 0, frottement 1
piste.ajouter_triangles(&triangles_d_une_piece, 1.0); // triangles en repère monde
let mut sim = Simulation::nouvelle(piste, [0.0, 0.35, 0.0], [0.0, 0.0, 0.0, 1.0]);
let etat = sim.pas(Commandes { haut: true, ..Default::default() });
println!("{} km/h, braquage {}", etat.vitesse_kmh, etat.braquage);
```

- `Vec3 = [f32; 3]` et `Quat = [f32; 4]` (x, y, z, w).
- `Commandes { haut, droite, bas, gauche, reset }`. `reset` replace la voiture à son départ, ou au point donné par `definir_reapparition`.
- `Etat` contient :
  - `pas`, `position` et `rotation` (transform d'interpolation, comme le jeu) ;
  - `vitesse_lineaire`, `vitesse_angulaire`, `vitesse_kmh` ;
  - `contacts` et `suspension` (par roue), `braquage` (rad).
- `Simulation::nouvelle(piste, position, rotation)` crée la simulation. La position est celle du **centre de masse**, c'est-à-dire la transform passée à `createCarModel`. Exemple sur la piste plate : départ `(0, 0.35, 758.65)`, dalles à y = 0,21.
- `Simulation::avec_reglages(…, Reglages)` remplace les réglages. `reglages()` les lit.
- `etat()` relit le dernier état. `vehicule()`, `corps()` et `manifolds()` servent à l'analyse.
- `Piste::ajouter_triangles(&[[Vec3; 3]], frottement)` utilise la marge 0,01 des pièces. `ajouter_triangles_avec_marge` permet de passer 0,02 pour la montagne.
  - Le moteur d'origine crée un objet de collision par pièce. Il faut donc faire **un appel par pièce**, car chaque appel a son propre manifold de contacts.

## Architecture

| module | rôle (équivalent Bullet 2.82) |
|---|---|
| `maths` | `btVector3`, `btQuaternion`, `btMatrix3x3`, `btTransform`, `btTransformUtil::integrateTransform`, `btPlaneSpace1` |
| `coque` | coque convexe de 48 points (`btConvexHullShape`, marge 0,02), boîte englobante en cache, inertie |
| `piste` | triangles (grille de 8 m) et sols, lancer de rayon des roues (`btTriangleRaycastCallback`) |
| `collision` | `btPersistentManifold` à 4 points, convexe/plan, convexe/triangle par GJK (simplexe de Voronoi), `btManifoldResult` |
| `corps` | `btRigidBody` : gravité, amortissement, impulsions, intégration |
| `solveur` | `btSequentialImpulseConstraintSolver` (SIMD, démarrage à chaud 0,85, impulsion séparée, 10 itérations, une direction de frottement) |
| `vehicule` | `btRaycastVehicle` : rayons, suspension, `updateFriction` (contrainte bilatérale, `ROLLING_INFLUENCE_FIX`) |
| `reglages` | toutes les constantes (`Reglages`, `ReglagesRoue`, `ConditionAide`, `VitesseAppui`) |
| `lib` | `Simulation` : lois de commande du jeu puis un `stepSimulation(0.001, 0)` |

Chaque pas suit l'ordre de Bullet :

1. commandes ;
2. gravité ;
3. amortissement (`predictUnconstraintMotion`) ;
4. collisions de la coque ;
5. solveur ;
6. intégration ;
7. véhicule (`updateActions`) ;
8. effacement des forces.

## Lois de commande (REGLAGES.md §3 et §6 de goofy-physics-ref)

- Moteur : 4000 N sur les roues arrière.
  - La poussée est coupée après 0,2 s consécutives sans roue au sol.
  - Elle revient après 0,2 s au sol.
- Frein (10) si `bas && (v > 1 km/h || aucune roue au sol)`. Les contacts sont ceux du pas précédent.
- Marche arrière : `−2000·min(1, 1 + v/100)`.
- Braquage :
  - la consigne avance de ±0,01 par pas ;
  - l'angle max vaut `155·max(|v|, 46)^−1,55`.
- Aide au contre-braquage :
  - active si la roue 0 ou la roue 1 touche, et si v > 0 (`ConditionAide::UneRoueAvant`, valeur par défaut) ;
  - valeur : `(atan2f(vlong, −vlat) − π/2 en double) × min(1, v/30)` ;
  - en ligne droite, elle laisse la constante 4,371139e-8 rad, reproduite au bit près.
- Appui : `50·|v|` vers le bas du châssis, avec la vitesse après amortissement (`VitesseAppui::Amortie`).
- Frottements :
  - coque : produit des frottements, plafonné à ±10 ;
  - les roues ignorent le frottement de la surface ;
  - restitution 0.

## Écarts volontaires avec l'original

- **EPA remplacé par une SAT.** Une coque qui s'enfonce de plus que la somme des marges (0,03 m) dans un triangle est résolue par axes séparateurs. La profondeur est identique, le point de contact peut différer légèrement. Cela ne concerne pas la conduite normale.
- Les triangles sont stockés en repère monde (l'original : maillage local + transform de la pièce). Les arrondis peuvent différer d'un ulp.
- `sin`, `cos`, `powf` et `atan2` viennent de la libm de la plateforme, pas de celle d'emscripten.
- `reset` n'a pas été mesuré sur l'original : il remet le corps, les contacts et les minuteries à zéro.

## Fidélité mesurée (piste plate, banc `goofy-physics-ref`)

- Hauteur de repos : 0,344074 m contre 0,344078 m.
- 0 à 100 km/h : 1,502 s des deux côtés. Vitesse max : 542,3 km/h des deux côtés.
- Rayon de virage : 223,9 m des deux côtés. Braquage à l'arrêt : identique.
- Les scénarios avec freinage ou slalom finissent par diverger de quelques centimètres à quelques mètres.
  - Cause : `updateFriction` ne réduit l'impulsion d'une roue qui glisse que si son impulsion latérale est **non nulle**.
  - Une impulsion latérale de 1e-5 qui tombe à 0 exactement, à cause d'un écart d'arrondi de 1e-7, donne un à-coup de lacet.
  - Cet à-coup arrive à des pas différents dans les deux moteurs. L'original a ce même comportement chaotique.

## Tests

`cargo test -p goofy-physics` lance :

- les tests unitaires des modules ;
- les tests d'ensemble de `src/tests.rs` : premier pas, repos, braquage, accélération et freinage, déterminisme, chute, mur, coupure moteur ;
- l'exemple de la documentation.
