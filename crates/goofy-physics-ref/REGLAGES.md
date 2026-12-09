# Sonde mémoire du moteur physique d'origine (PolyTrack 0.6.3)

Wasm étudié : `game/base/goofytrack_physics.wasm` (SHA-256 `d4ef0267…4c180e`, identique à celui que
polysim fait tourner). Méthode : exécution sous wasmtime via polysim (clone local, avec trois
accesseurs ajoutés : `PolyTrackPhysics::memoire()`, `SimulationWorker::physique()`,
`PreparedTrack::from_track_info()`), lecture de la mémoire linéaire après chaque pas, et
comparaison avec la disposition publique des classes de Bullet. **Aucun désassemblage, aucune
lecture de section de code.**

Fichiers :

- crate de la sonde : `sonde/` (`src/main.rs` = expériences, `src/outils.rs`, `src/sonde.rs` = module
  livré, `donnees/*.csv` = journaux pas à pas) ;
- module livré : `crates/goofy-physics-ref/src/sonde.rs` (copie de `sonde/src/sonde.rs`, std seul,
  compilé seul par `rustc --edition 2024 --crate-type lib -D warnings`).

Piste d'essai : un bloc Start (id 5) seul, ou suivi de 30 lignes droites (id 0) espacées de
4 tuiles ; le monde contient un sol plan à y = 0, donc la voiture roule hors piste sur un sol plat.
Adresses ci-dessous = celles de cette piste d'essai (voiture unique) ; elles changent avec la
piste, d'où `sonde::trouver`.

## 0. Version de Bullet et disposition mémoire

- **Bullet 2.82** : `btRaycastVehicle` possède encore `m_tau`/`m_damping` (non initialisés :
  valeurs parasites 0xaf et 4619.8), `btCollisionObject` sans `m_worldArrayIndex`,
  `m_spinningFriction`, `m_userIndex`… mais avec `m_updateRevision`. `#define ROLLING_INFLUENCE_FIX`
  (version 2.82) s'applique.
- `ATTRIBUTE_ALIGNED16` vide sous Emscripten : `btVector3` = 16 octets alignés sur 4. Taille d'un
  `btWheelInfo` = **284 octets** (304 si aligné) : preuve par l'écart entre les 4 roues.
- Les objets ne sont pas toujours alignés sur 16 (véhicule de la 2e voiture d'un worker : adresse ≡ 8
  mod 16).
- **Un monde Bullet par voiture** (deux voitures → deux `btDiscreteDynamicsWorld`) ; la forme du
  châssis est partagée.
- Correction du commentaire d'`apex-collide.js` : la « première copie » de la position est
  `m_worldTransform.m_origin` du corps (corps+52), la seconde `m_interpolationWorldTransform.m_origin`
  (corps+116) ; la copie située 224 octets avant est `btDefaultMotionState::m_graphicsWorldTrans`
  (le motion state n'a pas de décalage de centre de masse : `m_centerOfMassOffset` = identité). Les
  décalages du mod restent justes (+260 = vitesse, +292 = masse inverse, +348 = inertie inverse Y,
  +492 = facteur angulaire, +508 = vecteur masse inverse).

## 1. Châssis (`btRigidBody`, base = vtable, ex. 18390640)

| Réglage Bullet | Valeur | Décalage | Preuve |
|---|---|---|---|
| m_inverseMass → masse | 0.0025 → **400 kg** | +344 | m_invMass (+560) = (0.0025 ×3) ; m_gravity = (0,−3928,0) = 400·9.82 |
| m_invInertiaLocal | (0.0019647402, 0.0017376974, 0.008428765) | +396 | constant sur 3000 pas |
| tenseur d'inertie local (diag.) | **(508.973, 575.474, 118.641) kg·m²** | 1/+396 | = m/12·(ly²+lz², lx²+lz², lx²+ly²) avec l = 2·(demi-étendue des points + 0.08), formule `btPolyhedralConvexShape::calculateLocalInertia` (marge 0.04 de l'AABB en cache + 2×0.02) ; écart < 1e-4 |
| m_linearDamping / m_angularDamping | **0.1 / 0.1** | +444 / +448 | décélération en roue libre = −ln(0.9)·v ; facteur par pas 0.9^0.001 = 0.99989465 |
| m_additionalDamping | false | +452 | (facteurs 0.005 / 0.01 / 0.01 / 0.01 présents mais inactifs) |
| m_friction / m_restitution / m_rollingFriction | **1.0 / 0.0 / 0.0** | +224 / +228 / +232 | |
| m_anisotropicFriction | (1,1,1), inactif | +164 / +180 | |
| m_contactProcessingThreshold | **0.0** (défaut Bullet 1e18 : modifié par le jeu) | +184 | le plan statique garde 1e18 |
| m_gravity_acceleration | **(0, −9.82, 0)** | +380 | |
| m_linearFactor / m_angularFactor | (1,1,1) / (1,1,1) | +348 / +544 | |
| seuils de sommeil lin./ang. | 0.8 / 1.0 (sans effet) | +472 / +476 | m_activationState1 = 4 = DISABLE_DEACTIVATION (+216) |
| m_collisionFlags / m_rigidbodyFlags | 0 / 0 (pas de force gyroscopique) | +204 / +504 | |
| CCD | rayon 0, seuil 0 (désactivé) | +248 / +252 | |
| m_optionalMotionState | `btDefaultMotionState` (ex. 18390416) | +480 | pointe 224 octets avant l'origine |
| forme : m_shapeType | **4 = btConvexHullShape** | forme+4 (ex. 88272) | |
| forme : marge | **0.02** (défaut 0.04) | forme+44 | AABB en cache calculée avec 0.04 avant `setMargin(0.02)` |
| forme : points | 48 points (16 triangles non indexés) = sommets `carCollisionShapeVertices` **+ (0, 0.6, 0)** (massOffset) | m_unscaledPoints, forme+96 (nb) / +104 (données) | comparaison aux actifs polysim |
| forme : AABB locale (avec 0.04) | min (−0.79324, 0.21400, −2.01630), max (0.79324, 1.01837, 1.70989) | forme+56 / +72 | points : x ±0.75324, y 0.25400…0.97837, z −1.97630…1.66989 |

Conséquence : l'origine du corps (= position de l'état officiel) est le centre de masse ; la coque
et les roues sont décrites dans ce repère.

## 2. Véhicule (`btRaycastVehicle`, ex. 18391504) et roues (`btWheelInfo`, ex. 18319520, pas 284)

Véhicule : m_vehicleRaycaster +100 (btDefaultVehicleRaycaster → monde), m_pitchControl +104 (0),
m_steeringValue +108 (0, inutilisé), m_currentVehicleSpeedKmHour +112 (= vitesse de l'état
officiel), m_chassisBody +116, **axes droite/haut/avant = 0 / 1 / 2** (+120/+124/+128), tableau de
roues +132 (taille +136 = 4, données +144). Impulsions du dernier pas : m_forwardWS +16,
m_axle +36, m_forwardImpulse +56, m_sideImpulse +76 (pointeurs de données).

| Réglage (`btWheelInfo`) | Roue 0 (AvG) | Roue 1 (AvD) | Roue 2 (ArG) | Roue 3 (ArD) | Décalage |
|---|---|---|---|---|---|
| m_chassisConnectionPointCS | (0.627909, 0.27, 1.3478) | (−0.627909, 0.27, 1.3478) | (0.720832, 0.27, −1.52686) | (−0.720832, 0.27, −1.52686) | +156 |
| m_wheelDirectionCS | (0, −1, 0) | idem | idem | idem | +172 |
| m_wheelAxleCS | (−1, 0, 0) | idem | idem | idem | +188 |
| m_suspensionRestLength1 | **0.12** | 0.12 | 0.12 | 0.12 | +204 |
| m_maxSuspensionTravelCm | **1000** (±10 m : pas de butée) | idem | idem | idem | +208 |
| m_wheelsRadius | **0.331** | idem | idem | idem | +212 |
| m_suspensionStiffness | **50** | idem | idem | idem | +216 |
| m_wheelsDampingCompression | **200** | idem | idem | idem | +220 |
| m_wheelsDampingRelaxation | **1.35** | idem | idem | idem | +224 |
| m_frictionSlip | **3.0** | idem | idem | idem | +228 |
| m_rollInfluence | **0.5** | idem | idem | idem | +244 |
| m_maxSuspensionForce | **1e6** | idem | idem | idem | +248 |
| m_bIsFrontWheel | true | true | false | false | +260 |

(+x local = gauche de la voiture, +z = avant.) Champs variables : m_steering +232, m_rotation +236,
m_deltaRotation +240, m_engineForce +252, m_brake +256, m_suspensionRelativeVelocity +272,
m_wheelsSuspensionForce +276, m_skidInfo +280 ; raycastInfo : normale +0, point +16,
longueur +32, isInContact +84.

Preuves de l'algorithme Bullet 2.82 inchangé : m_wheelsSuspensionForce = (50·(0.12−L)·clipped −
amort·v_rel)·400 retrouvé à 1e-4 près (ex. 1467.54 N) ; m_deltaRotation = v·0.001/0.331·0.99 ;
la position avance exactement de (v_après − impulsions_véhicule/m)·0.001 (écart ≤ 7e-6 m, précision
float) ; aucun couple résiduel (voir 3.6).

Note : sans contact la longueur affichée vaut 0.12 ; avec l'appui aérodynamique elle devient
négative à haute vitesse (−0.053 à 668 km/h), ce que Bullet accepte (course max 10 m).

## 3. Lois de commande (mesurées sur 25 journaux, vérifiées pas à pas par `sonde verif`)

Notations : `v` = vitesse signée en km/h **de l'état précédent** (champ `speedKmh` de l'état de
227 octets = m_currentVehicleSpeedKmHour = 3.6·|vitesse|, négatif si la vitesse va vers l'arrière
du châssis). Au tout premier pas `v` est traité comme « inconnu » (voir frein).

### 3.1 Moteur, frein, marche arrière (erreur 0 sur tous les journaux)

Roues motrices : **arrière seules (2 et 3)** ; les roues avant ont toujours m_engineForce = 0.

```
freine = bas && (v > 1 || premier pas)
si freine           : m_brake = 10 sur les 4 roues ; moteur arrière = haut ? 4000 : 0
sinon si bas        : m_brake = 0 ; moteur arrière = −2000 · min(1, 1 + v/100)   (marche arrière)
sinon si haut       : moteur arrière = 4000
sinon               : 0 partout (roue libre : aucun frein moteur)
```

- Force moteur avant : **4000 N par roue arrière, constante** quelle que soit la vitesse (vérifié
  jusqu'à 668 km/h et en marche arrière, où « haut » pousse aussi à 4000 N sans freiner).
- Vitesse max théorique avant : 8000 N = m·(−ln 0.9)·v → **683.4 km/h** (asymptote ; 536 km/h à
  15 s, 668.6 km/h à 40 s).
- Seuil frein / marche arrière : v_prec = 1.007 km/h → frein, 0.935 → marche arrière (seuil 1 km/h).
- Marche arrière : −2000·(1 + v/100) avec v < 0 (ex. −1424.99 à −28.77 km/h, exact), −2000 tant que
  v ≥ 0. Asymptote ≈ −77 km/h (−72 km/h après 6 s).
- Frein : m_brake est, dans Bullet, un **plafond d'impulsion par pas** (N·s) dans
  `calcRollingFriction` : 10 N·s/pas ≈ 10 kN par roue au plus ; ignoré sur les roues arrière si
  m_engineForce ≠ 0 (haut+bas au-dessus de 1 km/h : seules les roues avant freinent).
- « haut + bas » sous 1 km/h : marche arrière (le bas l'emporte).

### 3.2 Braquage (roues 0 et 1, même angle ; erreur max 7e-7 rad hors vitesses < 0.5 km/h)

```
s ← s + clamp(cible − s, −0.01, +0.01)      cible = gauche − droite ∈ {−1, 0, 1}   (0.1 s du centre à la butée)
angle_max(v) = 155 · max(|v|, 46)^(−1.55)    (= 0.41025807 rad sous 46 km/h)
base = s · angle_max(v)
aide = 0 si v ≤ 0 ou si aucune roue avant n'était en contact au pas précédent
     sinon clamp( atan2(vlat, vlong) · min(1, v/30), −0.41025807, +0.41025807 )
       (vlat, vlong = vitesse du châssis dans son repère, x local et z local, pas précédent)
angle = base + aide                    si base et aide de signes opposés (ou l'un nul)
      = celui de plus grande valeur absolue, sinon (même signe)
m_steering(roues 0 et 1) = angle ; roues 2 et 3 : 0
```

- Vitesse de braquage : s varie de 0.01 par pas (10 /s) → l'angle varie de **10·angle_max(v)
  rad/s** à l'aller comme au retour (4.10 rad/s sous 46 km/h, 1.41 rad/s à 92 km/h, 0.126 rad/s à
  435 km/h) ; 0.1 s pour aller de 0 à la butée.
- Angle max : 0.4103 rad (23.5°) jusqu'à 46 km/h, 0.2157 à 69.6, 0.1409 à 91.7, 0.0503 à 178,
  0.0208 à 315, 0.0126 à 435 km/h (régression log-log : exposant −1.549997, A = 154.997).
- **Aide au contre-braquage** : relâché, l'angle suit l'angle de dérive (vitesse vue depuis le
  châssis), donc les roues s'alignent sur la trajectoire ; pondérée par v/30 sous 30 km/h, coupée en
  marche arrière et quand les roues avant décollent (observé : contacts 1011 → aide active,
  0011 → aide nulle).
- Gauche + droite : cible 0.

### 3.3 Forces ajoutées par le jeu

- **Appui aérodynamique** : force centrale **F = −50·|v| N** (v en m/s) selon l'axe −Y **local**
  du châssis (le résidu bascule sur x monde en virage, reste nul en x/z locaux). Rapport mesuré
  49.995 ± 0.003 (≈ 50·0.9^0.001 : calcul probablement fait avec la vitesse après amortissement).
  Effet : la suspension s'écrase avec la vitesse (L = 0.115 m à 75 km/h, 0.06 m à 314 km/h).
- Aucun couple ajouté (anti-retournement, contrôle en l'air…) : accélération angulaire résiduelle
  ≤ 1e-4 rad/s² en ligne droite, virage, freinage, roues en l'air.
- Pas de traînée autre que l'amortissement linéaire 0.1, pas de frein moteur.
- Ordre Bullet 2.82 (confirmé par le bilan) : v ← v·0.9^dt, puis v += (g + F/m)·dt dans le solveur,
  position += v·dt, puis impulsions du véhicule (suspension au point de contact, frottements),
  qui ne servent qu'au pas suivant pour la position.

### 3.4 Particularités

- Premier pas de la voiture : « bas » freine (m_brake = 10) même à l'arrêt.
- À l'arrêt (v < 0.05 km/h), le signe de l'aide peut différer de celui calculé (atan2 de vitesses
  de l'ordre de 1e-7, vitesse avant légèrement négative) : sans effet pratique.
- Après l'arrivée, toutes les commandes restent à 0 (observé sur la piste de banc).
- m_updateRevision du châssis augmente de **3 par pas** : le jeu appelle trois setters de
  `btCollisionObject` par pas (sans effet mesurable sur la dynamique).

## 4. Monde (`btDiscreteDynamicsWorld`, ex. 18717408 ; un par voiture)

| Réglage | Valeur | Décalage | Preuve |
|---|---|---|---|
| m_gravity | **(0, −9.82, 0)** | +248 | idem m_gravity_acceleration du corps |
| m_localTime / m_fixedTimeStep | 0 / 0 | +264 / +268 | = mode « pas variable » de Bullet : `stepSimulation(0.001, 0)` |
| dispatchInfo.m_timeStep / solverInfo.m_timeStep | **0.001** | +28 / +104 | |
| pas internes par updateCarModel | **1** (1 ms) | — | position = x + v·0.001 exactement ; deltaRotation calculé avec 0.001 |
| solverInfo : tau, damping, friction | 0.6, 1.0, 0.3 | +92… | défauts Bullet |
| restitution, m_numIterations | 0, **10** | +108, +112 | |
| maxErrorReduction, sor, erp, erp2, globalCfm | 20, 1, 0.2, 0.8, 0 | +116…+132 | |
| splitImpulse, seuil, turnErp | 1, −0.04, 0.1 | +136…+144 | |
| linearSlop, warmstartingFactor | 0, 0.85 | +148, +152 | |
| solverMode | 260 = SIMD + WARMSTARTING | +156 | |
| restingContactRestitutionThreshold, minimumSolverBatchSize, maxGyroscopicForce | 2, 128, 100 | +160…+168 | |
| objets | châssis + **plan statique y = 0** (`btStaticPlaneShape`, normale (0,1,0), constante 0) + **pièces de piste proches seulement** (1 ou 2 à la fois, `btBvhTriangleMeshShape` type 21) | m_collisionObjects +4 | le nombre passe de 3 à 4 puis 2 en roulant le long de 30 lignes droites |
| frottement / restitution des surfaces | plan : **1.0 / 0** ; pièces (Start, Straight) : **1.0 / 0** ; marge 0.01 | objet+224/+228 | frottement combiné châssis-surface = 1·1 = 1 |

Les roues (lancer de rayons) n'utilisent pas le frottement des surfaces : Bullet 2.82 met
`m_groundObject = &getFixedBody()` et n'emploie que m_frictionSlip. Le frottement des surfaces ne
compte que pour les contacts de la coque.

## 5. Non trouvé / incertain

- Condition exacte de contact pour l'aide : « roue 0 en contact », « au moins une roue avant » ou
  « au moins 3 roues » sont tous compatibles avec les observations (1011 → active, 0011 → coupée).
- Marche arrière sous −100 km/h (le facteur 1+v/100 deviendrait négatif) : inatteignable, non testé.
- Raison du freinage au tout premier pas (vitesse « précédente » peut-être non initialisée).
- Quels setters incrémentent m_updateRevision (3/pas).
- Deux floats 0.1 / 0.1 en tête de la structure « voiture » du jeu (avant massOffset 0.6 et les
  longueurs de suspension de remise à zéro 0.0780950 / 0.0781290) : rôle inconnu.
- Frottement des autres pièces (seuls Start, Straight et le plan vérifiés) et de la montagne (pas vue
  dans le monde pendant les essais, chargée sans doute à proximité comme les pièces).
- Comportement des contacts coque/décor (solveur) : réglages lus, mais aucun choc analysé.

## 6. Compléments (aide, premier pas, frottements)

Enquête par écriture en mémoire (drapeaux de contact, vitesses, poses forcées) et prédiction pas à pas sur
288 000 pas (120 chutes de travers sur la piste plate, conduites pseudo-aléatoires sur summer1 et
killer_loop). Ces règles **remplacent** celles du §3.1 (frein), du §3.2 (aide) et du §3.4 (premier pas), et
lèvent les points du §5 sur l'aide, le premier pas et les frottements. Toutes les entrées sont lues
**avant** l'appel (état laissé par le pas précédent) :
`v` = m_currentVehicleSpeedKmHour (véhicule+112), `contact[i]` = m_raycastInfo.m_isInContact (roue+84),
`vl` = vitesse linéaire du châssis dans le repère de la voiture (x gauche, z avant), calculée avec
l'orientation publiée au pas précédent (le jeu garde une copie du quaternion ; identique au corps en
dynamique normale).

### 6.1 Commandes (erreur 0 sur frein et moteur des 4 roues, 288 000 pas)

```
en_l_air = !(contact[0] || contact[1] || contact[2] || contact[3])

// minuteries du jeu (f32, initialisées à 0 à la création de la voiture)
si en_l_air : t_air = min(t_air + 0.001, 0.2) ; si t_air >= 0.2 : t_coupure = 0.2
sinon       : t_air = 0 ; t_coupure = max(0, t_coupure - 0.001)
moteur_coupe = t_coupure > 0

freine = bas && (v > 1 || en_l_air)
si freine      : m_brake = 10 sur les 4 roues ; arrière = (haut && !moteur_coupe) ? 4000 : 0
sinon si bas   : m_brake = 0 ; arrière = -2000 * min(1, 1 + v/100)     (jamais coupé)
sinon si haut  : arrière = moteur_coupe ? 0 : 4000
sinon          : 0
roues avant : m_engineForce = 0 toujours
```

- Le « frein au premier pas » n'est que `en_l_air` : avant le premier lancer de rayons, les 4 drapeaux
  valent 0. Même chose à chaque création de voiture (`reset_car`). Le seuil `v > 1` lit bien
  véhicule+112 (écrit 1.01 → frein, 0.99 ou NaN → marche arrière) ; le compteur de pas n'y est pour rien.
- Coupure moteur : 200 pas consécutifs sans aucune roue en contact coupent la poussée avant (dès le
  200e) ; elle revient après 200 pas au sol cumulés (une roue suffit ; un passage en l'air de moins de
  200 pas ne remet pas le décompte à zéro). Frein, marche arrière et braquage ne sont pas touchés.
- « haut + bas » au-dessus de 1 km/h : frein 10 et 4000 N à l'arrière (moteur prioritaire sur le frein
  des roues arrière dans Bullet).

### 6.2 Aide au contre-braquage (erreur max 4.2e-7 rad, 288 000 pas, 0 pas faux)

```
active = (contact[0] || contact[1]) && v > 0          // au moins une roue AVANT en contact
θ = atan2(vl.x, vl.z)
si vl.z <= 0 et θ > 0 : θ = θ - 2π                    // angle ramené dans [-3π/2, π/2]
aide = active ? clamp(θ * min(1, v/30), -0.41025807, +0.41025807) : 0
angle = combinaison inchangée (§3.2) : même signe → la plus grande en valeur absolue, sinon somme
```

Hypothèses départagées (erreur max / pas faux, chutes puis conduites) : roue 0 seule 0.41 rad / 9 735 et
2 646 ; **une roue avant 3e-7 / 0 et 4.2e-7 / 0** ; au moins 3 roues 0.41 / 20 387 et 2 477 ; deux roues
avant 0.41 / 18 917 et 19 313. Situations discriminantes : 39 690 pas, dont ~7 500 avec la roue 1 seule
au sol et ~7 000 avec la roue 0 seule. Confirmé en forçant les 16 combinaisons de m_isInContact : aide
active ssi r0 ou r1 ; m_groundObject est ignoré. Conséquence de la correction 2π : voiture qui glisse en
arrière ou de côté (vl.z ≤ 0) avec v > 0 → aide = −0.41026 (butée négative) quel que soit le côté.

### 6.3 Frottements des objets statiques (summer1, killer_loop et piste plate parcourues bloc par bloc)

| Objet | forme | marge | m_friction | m_restitution | m_rollingFriction | m_collisionFlags | seuil de contact |
|---|---|---|---|---|---|---|---|
| plan y = 0 | btStaticPlaneShape (28) | 0.01 | 1 | 0 | 0 | 0x1 (statique) | 1e18 |
| montagne (origine = centre de la piste) | btBvhTriangleMeshShape (21) | 0.02 | 1 | 0 | 0 | 0x1 | 1e18 |
| chaque pièce (un objet par bloc, origine = bloc × 5 m) | btBvhTriangleMeshShape (21) | 0.01 | 1 | 0 | 0 | 0x1 | 1e18 |
| châssis (rappel) | btConvexHullShape (4) | 0.02 | 1 | 0 | 0 | 0 | 0 |

Pièces relevées : 0, 2, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 17, 18, 19, 20, 21, 25, 27, 29, 33, 35, 39, 42,
52, 53, 65, 68, 74, 76, 91, 92, 94, 97 (et 71, 168, superposées à d'autres blocs) : toutes identiques. La
pièce 26 de summer1 n'est jamais chargée dans le monde. Frottement anisotrope inactif partout.

- **Roues** : le frottement de la surface n'est **pas** combiné. Bullet 2.82 remplace l'objet touché par
  `getFixedBody()` et ne borne l'adhérence que par `m_wheelsSuspensionForce·dt·m_frictionSlip` ; mesuré :
  frottement des statiques mis à 0, 0.1 ou 5 → trajectoire et impulsions des roues identiques au bit près.
  `m_frictionSlip` reste 3.0 sur toutes les surfaces (le jeu ne le module pas).
- **Coque** : combinaison standard de Bullet, `m_combinedFriction = clamp(f_châssis·f_surface, −10, 10)`
  (mesuré : 1·1 = 1, 0.5·0.6 = 0.3, 4·5 → 10), restitution = produit (0), roulement = produit (0). Aucun
  objet n'a CF_CUSTOM_MATERIAL_CALLBACK : pas de rappel « contact added », pas de frottement personnalisé.
- Disposition utile : dispatcher = monde+24, `m_manifoldsPtr` (taille +12, données +20) ;
  btPersistentManifold : points de 184 octets à +4, m_body0 +740, m_body1 +744, m_cachedPoints +748 ;
  btManifoldPoint : distance +80, m_combinedFriction +84, roulement +88, restitution +92, m_lifeTime +148.

Détails, scripts et sorties brutes : crate d'enquête du scratchpad (`enquete/RAPPORT.md`).
