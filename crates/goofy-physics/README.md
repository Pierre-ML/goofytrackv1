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
piste.ajouter_piece(&triangles_locaux, position, rotation, 1.0); // une pièce : repère local + pose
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
- `Piste::ajouter_piece(&[[Vec3; 3]], position, rotation, frottement)` ajoute une pièce comme le moteur d'origine : triangles dans le repère de la pièce, transform = position (tuile × 5) et rotation, marge 0,01. `ajouter_piece_avec_marge` sert à la montagne (repère local, position `mountainOffset`, rotation identité, marge 0,02).
  - C'est la forme à préférer : les calculs de contact se font dans le repère local, avec les mêmes arrondis que l'original (au bit près quand l'état d'entrée est identique).
  - `ajouter_triangles(&[[Vec3; 3]], frottement)` (et `_avec_marge`) reste disponible pour des triangles en repère monde (transform identité). Les arrondis diffèrent alors de l'original (ulp de 3e-5 vers x = 300).
  - Un appel = un objet de collision = un manifold. Il faut **un appel par pièce**.
  - `piste::ordre_bvh(&triangles)` donne l'ordre des feuilles de la BVH de Bullet pour un maillage (ordre de traitement des triangles).

## Architecture

| module | rôle (équivalent Bullet 2.82) |
|---|---|
| `maths` | `btVector3`, `btQuaternion`, `btMatrix3x3`, `btTransform`, `btTransformUtil::integrateTransform`, `btPlaneSpace1` |
| `coque` | coque convexe de 48 points (`btConvexHullShape`, marge 0,02), boîte englobante en cache, inertie |
| `piste` | objets de collision (maillage local + transform, ou plan), ordre des feuilles de la BVH (`btQuantizedBvh::buildTree` sans quantification), grille de 8 m pour la recherche, lancer de rayon des roues (`btTriangleRaycastCallback`) |
| `collision` | phase large (boîtes + 0,02), `btConvexConcaveCollisionAlgorithm` (triangles dans l'ordre de la BVH), `btGjkPairDetector` (simplexe de Voronoi), `btGjkEpa2` (GJK + EPA) pour la pénétration, `btPersistentManifold` à 4 points, tableau de manifolds du dispatcher et ordre du solveur (`quickSort` des îles) |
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

- La pénétration profonde (plus de 0,03 m, somme des marges) passe par le portage de `btGjkEpa2` (GJK puis EPA, repli sur la distance). L'ancienne résolution par axes séparateurs reste disponible avec la fonctionnalité `penetration-sat`.
- Le plan y = h n'est présent dans le monde d'origine que près du sol (piste plate) : il est ignoré tant que la coque est à plus de 5 m au-dessus (`HAUTEUR_PRESENCE_SOL`, valeur choisie, non mesurée).
- L'original n'ajoute au monde que les pièces proches de la voiture, avec une marge variable (0,26 à 1,27 m). Ici toutes les pièces sont présentes et filtrées par la phase large : même résultat, sauf l'ordre des manifolds quand une pièce est ajoutée tard.
- `sinf`, `cosf`, `powf` et `atan2f` des lois de commande et des roues sont des portages en Rust pur de la musl d'Emscripten (`maths::musl`), au bit près (comparés à musl compilé et à la crate `libm`). `Quaternion::axe_angle` et l'intégration des transforms (`maths.rs`) utilisent encore `sin`/`cos` de la plateforme, et l'amortissement (`corps.rs`) son `powf` (0,9^0,001 : même résultat que musl).
- `reset` n'a pas été mesuré sur l'original : il remet le corps, les contacts et les minuteries à zéro.

## Fidélité mesurée (piste plate, banc `goofy-physics-ref`)

- Hauteur de repos : 0,344074 m contre 0,344078 m.
- 0 à 100 km/h : 1,502 s des deux côtés. Vitesse max : 542,3 km/h des deux côtés.
- Rayon de virage : 223,9 m des deux côtés. Braquage à l'arrêt : identique.
- Avec les pièces posées dans leur repère local (`Piste::ajouter_piece`, comme l'original), `repos`, `acceleration`, `freinage`, `roue_libre`, `marche_arriere`, `braquage_arret` et `pulse` sont identiques au bit près sur toute la course. `slalom`, les virages et `freinage_en_virage` restent à moins de 5 mm.
- Causes d'écart trouvées et corrigées (comparaison au bit près des valeurs internes, pas à pas) :
  - lancer de rayons dans le repère local de la pièce : les sommets à 0,21 et 0,21000004 inclinent la normale ;
  - appui : impulsion avant le pas, amortie ensuite (voir `VitesseAppui::Amortie`) ;
  - `sinf`, `cosf` (roues), `powf` (angle max), `atan2f` (aide) de musl ;
  - pas de consigne `10 × 0,001` calculé en f32 (0,0100000007, pas 0,01) ;
  - plafond de l'aide 0,41025805 = `155 / 46^1,55`, l'angle max à basse vitesse (et non 0,41025807) ;
  - vitesse locale de l'aide et axe avant de l'appui pris dans la matrice reconstruite depuis le quaternion du châssis.
- Écarts restants (piste plate, valeurs de l'original imposées à chaque pas) : un quantum (1,2e-7 rad) sur `atan2f` dans l'aide pour environ 0,8 % des pas en virage, et un ulp sur la vitesse verticale en slalom. Cause non trouvée.
- Avec les triangles en repère monde (`ajouter_triangles`), les normales sont exactement verticales. À l'arrêt, la vitesse horizontale résiduelle (1e-14 m/s) change alors de signe, et l'aide, qui dépend de sa direction, braque jusqu'à 0,34 rad sur Spa (`repos`). Avec `ajouter_piece`, l'écart tombe à 1e-9 rad.
- Sans écart d'arrondi, `updateFriction` reste chaotique : il ne réduit l'impulsion d'une roue qui glisse que si son impulsion latérale est **non nulle**. Une impulsion qui tombe à 0 exactement d'un côté seulement donne un à-coup de lacet.

## Tests

`cargo test -p goofy-physics` lance :

- les tests unitaires des modules ;
- les tests d'ensemble de `src/tests.rs` : premier pas, repos, braquage, accélération et freinage, déterminisme, chute, mur, coupure moteur ;
- l'exemple de la documentation.
