# strox

Moteur physique de la voiture de GoofyTrack, en Rust pur (bibliothèque standard seulement).

Il reproduit le moteur d'origine, un wasm compilé depuis Bullet 2.82 avec `btRaycastVehicle`.
Le portage part du **source open source de Bullet 2.82** (tag `2.82`) et des mesures du banc
`strox-ref`. Le wasm n'a jamais été désassemblé.

- Aucune dépendance : ni moteur de rendu, ni navigateur, ni Godot.
- Déterministe : pas d'horloge, pas d'aléatoire. Un appel à `pas()` vaut exactement 1 ms.
- Calculs en `f32`, opération par opération comme dans le wasm (Rust ne fusionne jamais en FMA).

## API

```rust
use strox::{Commandes, Piste, Simulation};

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
  - `contacts` et `suspension` (par roue), `braquage` (rad), `feu_stop` (« bas » freine à ce pas).
- `Simulation::nouvelle(piste, position, rotation)` crée la simulation. La position est celle du **centre de masse**, c'est-à-dire la transform passée à `createCarModel`. Exemple sur la piste plate : départ `(0, 0.35, 758.65)`, dalles à y = 0,21.
- `Simulation::avec_reglages(…, Reglages)` remplace les réglages. `reglages()` les lit.
- `etat()` relit le dernier état. `vehicule()`, `corps()` et `manifolds()` servent à l'analyse. `corps_mut()` permet de modifier les vitesses entre deux pas (contact voiture contre voiture du mod). `rotation_publiee(&transform)` donne l'orientation telle que le jeu la relit (voir plus bas).
- `Piste::ajouter_piece(&[[Vec3; 3]], position, rotation, frottement)` ajoute une pièce comme le moteur d'origine : triangles dans le repère de la pièce, transform = position (tuile × 5) et rotation, marge 0,01. `ajouter_piece_avec_marge` sert à la montagne (repère local, position `mountainOffset`, rotation identité, marge 0,02).
- `MaillagePiece::nouveau(&triangles)` prépare une fois le maillage d'un type de pièce (grille, ordre de la BVH) ; `Piste::ajouter_maillage(&maillage, position, rotation, frottement, marge)` le pose, partagé entre toutes les pièces du même type (même résultat, au bit près, que `ajouter_piece`).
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
| `reglages` | toutes les constantes (`Reglages`, `ReglagesRoue`) |
| `lib` | `Simulation` : lois de commande du jeu puis un `stepSimulation(0.001, 0)` |

Chaque pas suit l'ordre du jeu puis de Bullet :

1. commandes (l'appui aérodynamique en premier, puis aide, moteur, frein, braquage) ;
2. gravité ;
3. amortissement (`predictUnconstraintMotion`) ;
4. collisions de la coque ;
5. solveur ;
6. intégration ;
7. véhicule (`updateActions`) ;
8. effacement des forces.

## Lois de commande (REGLAGES.md §3 et §6 de strox-ref)

- Appui aérodynamique, appliqué **en premier**, avant le pas de Bullet et avant le calcul de l'aide :
  - impulsion centrale `(haut·|v_long|)·(−50·dt)`, ajoutée à la vitesse après multiplication par `1/m` ;
  - `v_long` = vitesse le long de l'axe avant du châssis ; `haut` et `avant` sont les colonnes 1 et 2 de la matrice de
    `rotation_publiee` (et non les colonnes de la base du corps) ;
  - l'impulsion passe ensuite par l'amortissement avec le reste de la vitesse (rapport 49,995 mesuré).
- Moteur : 4000 N sur les roues arrière.
  - La poussée est coupée après 0,2 s consécutives sans roue au sol.
  - Elle revient après 0,2 s au sol.
- Frein (10) si `bas && (v > 1 km/h || aucune roue au sol)`. Les contacts sont ceux du pas précédent.
- Freinage en l'air (`bas` sans roue au sol au pas précédent) : amortissement angulaire 0,6 au lieu de 0,1 pour ce pas
  (`amortissement_angulaire_frein_en_l_air`, mesuré sur summer1, `marche_arriere`, pas 1836).
- Marche arrière : `−2000·min(1, 1 + v/100)`.
- Braquage :
  - la consigne avance au plus de `10 × 0,001` par pas, produit calculé en f32 (0,0100000007, et non 0,01) ;
  - l'angle max vaut `155 / max(|v|, 46)^1,55` (division par le `powf` de musl).
- Aide au contre-braquage :
  - active si la roue 0 ou la roue 1 touche, et si v > 0 ;
  - calculée sur la vitesse **après** l'impulsion d'appui, ramenée dans le repère du châssis par la transposée de la
    matrice de `rotation_publiee` ;
  - valeur : `(atan2f(vlong, −vlat) − π/2 en double) × min(1, v/30)`, plafonnée à ±0,41025805 (`155 / 46^1,55`) ;
  - en ligne droite, elle laisse la constante 4,371139e-8 rad, reproduite au bit près.
- Frottements :
  - coque : produit des frottements, plafonné à ±10 ;
  - les roues ignorent le frottement de la surface ;
  - restitution 0.

`rotation_publiee(transform)` donne l'orientation que le jeu relit après chaque pas (aller-retour par l'état de mouvement
de Bullet) : `getRotation(setRotation(normalise(getRotation(base))))`. Elle sert à `Etat::rotation`, à l'aide et à l'appui.

## Écarts volontaires avec l'original

- La pénétration profonde (plus de 0,03 m, somme des marges) passe par le portage de `btGjkEpa2` (GJK puis EPA, repli sur la distance).
- Le plan y = h n'est présent dans le monde d'origine que près du sol : il est ignoré tant que la coque est à plus de 5 m au-dessus (`HAUTEUR_PRESENCE_SOL`, valeur choisie, non mesurée).
- L'original n'ajoute au monde que les pièces proches de la voiture, avec une marge variable (0,26 à 1,27 m). Ici toutes les pièces sont présentes et filtrées par la phase large : même résultat, sauf l'ordre des manifolds quand une pièce est ajoutée tard (non mesuré).
- `sinf`, `cosf`, `powf` et `atan2f` sont partout des portages en Rust pur de la musl d'Emscripten (`maths::musl`), au bit près (comparés à musl compilé et à la crate `libm`) : lois de commande, roues, `Quaternion::axe_angle`, intégration des transforms, amortissement.
- `reset` de `Simulation::pas` remet le corps, les contacts et les minuteries à zéro à chaque pas où il est vrai. Le comportement mesuré du jeu (front montant seulement, seulement après un point de passage, réapparition sur la pièce) est dans `strox-wasm`.

## Fidélité mesurée (banc `strox-ref`, piste construite pièce par pièce comme l'original)

- Piste plate :
  - hauteur de repos : 0,344074 m contre 0,344078 m ;
  - 0 à 100 km/h : 1,502 s, vitesse max 542,3 km/h, rayon de virage 223,9 m, des deux côtés ;
  - tous les scénarios sont identiques au bit près en position, sauf `slalom` (1,3 mm en fin de course) et
    `freinage_en_virage` (0,6 mm).
- Spa : tous les scénarios restent sous 0,05 m (`freinage_en_virage` : 2,6 cm en fin de course). Le tour du pilote
  automatique diverge au pas 95 795 (le tour en compte 290 585).
- Monaco : tous les scénarios sont identiques en position (écart < 0,1 mm). Le tour du pilote diverge au pas 39 059.
- summer1 (sauts, murs) : `marche_arriere`, `slalom` et `pulse` sont exacts ; les autres se séparent après le pas 2 734
  (0,04 à 0,9 m en fin de course). Le pilote diverge au pas 29 400.
- Causes d'écart trouvées et corrigées (comparaison au bit près des valeurs internes, pas à pas) :
  - pièces posées une par une dans leur repère local (`Piste::ajouter_piece`), montagne comprise, et rayons lancés dans
    ce repère : les sommets à 0,21 et 0,21000004 inclinent la normale ;
  - appui : impulsion avant le pas et avant l'aide, axes pris dans `rotation_publiee` ;
  - orientation publiée par l'aller-retour de l'état de mouvement (`rotation_publiee`), pour l'état, l'aide et l'appui ;
  - `sinf`, `cosf`, `powf` et `atan2f` de musl, partout ;
  - pas de consigne `10 × 0,001` en f32 ; plafond de l'aide 0,41025805 ;
  - triangles touchés par un rayon examinés dans l'ordre des feuilles de la BVH (égalité de distance, Monaco pas 1 569) ;
  - plan : lancer de rayon comme `btStaticPlaneShape` (deux grands triangles autour du centre projeté du rayon) et normale
    multipliée par la base de l'objet (les −0 deviennent +0) ;
  - amortissement angulaire renforcé quand on freine en l'air.
- Écart restant : l'`atan2f` de l'aide rend parfois un quantum (1,2e-7 rad) de plus ou de moins que l'original, alors
  que ses entrées sont identiques au bit près (vitesse après appui, matrice publiée). Cela touche 32 pas sur 11 892 en
  accélération sur Spa et 285 sur 6 238 sur summer1. Ni l'`atan2f` de musl, ni un arrondi correct, ni des produits
  scalaires en f64 ne l'expliquent : cause non trouvée. C'est le premier écart au bit sur Spa (pas 6 702 en accélération,
  36 841 pour le pilote), sur Monaco (pas 19 240 pour le pilote) et sur summer1 (pas 2 734).
- Avec les triangles en repère monde (`ajouter_triangles`), les normales sont exactement verticales. À l'arrêt, la vitesse horizontale résiduelle (1e-14 m/s) change alors de signe, et l'aide, qui dépend de sa direction, braque jusqu'à 0,34 rad sur Spa (`repos`). Avec `ajouter_piece`, l'écart tombe à 1e-9 rad.
- Sans écart d'arrondi, `updateFriction` reste chaotique : il ne réduit l'impulsion d'une roue qui glisse que si son impulsion latérale est **non nulle**. Une impulsion qui tombe à 0 exactement d'un côté seulement donne un à-coup de lacet.

## Tests

`cargo test -p strox` lance :

- les tests unitaires des modules ;
- les tests d'ensemble de `src/tests.rs` : premier pas, repos, braquage, accélération et freinage, déterminisme, chute, mur, coupure moteur ;
- l'exemple de la documentation.

## Licence

Copyright (c) 2026 Pierre Mouilleseaux Lhuillier (Shyn), développeur principal de Strox.

Strox peut être utilisé, copié, modifié et redistribué librement, à condition de citer de façon visible :
« Moteur physique Strox, par Pierre Mouilleseaux Lhuillier (Shyn), développeur principal. »
Texte complet : [`strox/LICENSE`](../LICENSE). Le code porté de Bullet Physics et de musl garde ses propres licences :
[`strox/AUTRES-LICENCES.md`](../AUTRES-LICENCES.md).
