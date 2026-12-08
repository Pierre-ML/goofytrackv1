# Extraction côté JS de la physique PolyTrack 0.6.3 (GoofyTrack)

Sources lues : `game/base/simulation_worker.bundle.js` (W, 323 250 car., une ligne), `game/base/main.bundle.js` (M), `game/base/lib/goofytrack_physics.js` (glue emscripten, G), et, pour recouper, les scripts du mod `game/mod/apex-collide.js`, `apex-sand.js` et `crates/goofy-build/src/patch/worker.rs`. Le wasm n'a pas été lu. Les offsets cités sont des offsets en caractères dans le fichier (`s.indexOf(motif)`), à retrouver avec `grep -o -E ".{0,150}MOTIF.{0,250}"`.

Constat global : **aucune constante de réglage du véhicule n'est visible côté JS**. Masse, suspension, friction, moteur, freins, direction, gravité, rayon des roues, centre de gravité, tout est « inconnu (dans le wasm) ». Côté JS on ne voit que : le décalage de masse `0.6`, les positions visuelles des roues, le maillage de collision, le pas de temps (1 ms), et le format des états.

---

## 0. Architecture générale

- Le thread principal (M) crée un `Worker("simulation_worker.bundle.js")`. Le worker fait `importScripts("lib/polytrack_physics.js")` (G dans le dépôt est renommé `goofytrack_physics.js` par le build ; le patch `worker.rs` remplace l'import) puis `PolyTrackPhysics().then(t => …)`. `t` est le module emscripten ; tous les appels passent par `t.ccall(nom, retour, [types], [args])`. Il n'y a **aucun `cwrap`**.
- Exports wasm (G, `e._malloc=t.l, e._free=t.m, e._initializeCarCollisionShape=t.n, e._addTrackPartConfiguration=t.o, e._createCarModel=t.p, e._deleteCarModel=t.q, e._updateCarModel=t.r, e._testDeterminism=t.s`). Ce sont les 8 seules fonctions applicatives.
- Imports du wasm (G, objet `Y`) : uniquement des fonctions emscripten (assert, exception, abort, `setTimeout`/`clearTimeout`, `Date.now`, croissance mémoire, `fd_write`, exit). **Pas d'import Math** : sin/cos/pow etc. sont compilés dans le wasm, donc déterministes indépendamment du navigateur.
- Le worker remplace `Math` par un objet dont acos/asin/atan/atan2/exp/log/pow/sqrt/tan/log2/log10 viennent d'un petit wasm embarqué en base64 (`atob("AGFzbQEAAAAB…`, offset W ≈ 293909 à 315071) et sin/cos par des fonctions JS (`Ji`, `qi`) : sert au code JS du worker (parsing de piste, quaternions), pas à Bullet.
- Heap : G n'expose que `HEAPU8` et `HEAPF32` (`e.HEAPU8=h=new Uint8Array(t)`, `e.HEAPF32=new Float32Array(t)`). `HEAPF64` n'est pas exposé, aucune lecture f64. Tout l'état est en **float32** (Bullet en simple précision).

---

## 1. Appels ccall (les 8 fonctions)

### 1.1 Tableau récapitulatif

| Fonction | Types (retour ; args) | Appelée (offset W) | Quand |
|---|---|---|---|
| `malloc` | number ; [number] | 5 appels | tampons divers |
| `free` | void ; [number] | 4 appels | libère les tampons |
| `initializeCarCollisionShape` | void ; [number, number, number] | 316375 | message Init (une fois) |
| `addTrackPartConfiguration` | void ; 14 args (voir 1.3) | 316718 | message Init, une fois par type de bloc |
| `createCarModel` | void ; 15 × number | 321036 | création d'une voiture (CreateCar / Verify) |
| `updateCarModel` | void ; [number, boolean ×5, number] | 321428 | un pas de simulation par appel |
| `deleteCarModel` | void ; [number] | 2 appels | DeleteCar / fin de Verify |
| `testDeterminism` | boolean ; [] | 318407 | message TestDeterminism |

Extraits :
- `t.ccall("initializeCarCollisionShape","void",["number","number","number"],[n,o,a.length])`
- `t.ccall("updateCarModel","void",["number","boolean","boolean","boolean","boolean","boolean","number"],[e.id,r.up,r.right,r.down,r.left,r.reset,i])`
- `t.ccall("createCarModel","void",[15×"number"],[e,a,i.length,r.x,r.y,r.z,l,o,n.position.x,n.position.y,n.position.z,n.quaternion.x,n.quaternion.y,n.quaternion.z,n.quaternion.w])`
- `const e=t.ccall("testDeterminism","boolean");if("boolean"!=typeof e)throw …` : le résultat est renvoyé au principal (`DeterminismResult`), le jeu bloque/avertit si faux. Contenu du test : inconnu (dans le wasm).

### 1.2 `initializeCarCollisionShape(massOffset, ptr, nFloats)`

Extrait (W 315998+) : `const n=e.carMassOffset,a=e.carCollisionShapeVertices,o=t.ccall("malloc",…,[4*a.length]);…t.HEAPF32.set(a,o/4),t.ccall("initializeCarCollisionShape",…,[n,o,a.length]),t.ccall("free",…,[o])`

| Arg | Valeur / source |
|---|---|
| 1 `n` = `carMassOffset` | message Init, envoyé par M : `carMassOffset:a.A.massOffset`, avec **`ot.massOffset=.6`** (M 47370 ; classe voiture `ot`). Unité : m (supposé : décalage du centre de masse par rapport à l'origine du modèle, axe inconnu). |
| 2 `o` | pointeur wasm (malloc de `4*a.length` octets) |
| 3 `a.length` | **nombre de floats** (pas de sommets) = 3 × nb de sommets |

Origine des sommets (M) : `carCollisionShapeVertices:a.A.models.collisionShapeVertices`, calculé par `collisionShapeVertices:(0,l.gn)(B,B,"m",nt).call(B,i("Collision",!0))`. La fonction `nt` fait `e.geometry.toNonIndexed()` puis `Array.from(t.attributes.position.array)` : soit **le mesh nommé `Collision` du fichier `models/car.glb`** (nœud 1 du glTF : `Body, Collision, Wheel0..11, Exhaust0..7, Suspension`), triangles non indexés, positions xyz en float32, **dans le repère local du modèle** (aucune transformation appliquée, sauf ce que `i("Collision",true)` fait au chargement : non étudié en détail, probablement la matrice du nœud). Le fichier est compressé Draco (accesseurs sans bufferView, décodeur dans `lib/draco/`), donc je n'ai pas pu extraire les sommets sans décodeur Draco. Le jeu **vérifie l'intégrité** : SHA-256 des octets Float32 = `c12d4421883ae86b922550f98efea3cf5e6b9c168436f9f5c989ad33a41ce50b` (M ≈ 47216, fonction `it`), sinon `console.error("Car collision model checksum mismatch")`. Remarque : le build du mod réécrit `car.glb` (`goofy_models::build_car`), le checksum attendu est celui du modèle d'origine (`originals/car.glb`). C'est donc un maillage triangulé (forme de type btConvexHullShape ou btBvhTriangleMeshShape : inconnu, dans le wasm).

### 1.3 `addTrackPartConfiguration` (14 arguments, un appel par type de bloc)

Extrait (W 316718) : `[c.id,A,c.vertices.length,null!=c.detector?c.detector.type:-1,…center[0..2]…size[0..2]…,null!=c.startOffset,startOffset[0..2]]`

| # | Type | Valeur | Source |
|---|---|---|---|
| 1 | number | `c.id` : id de type de bloc (enum `Za`, 0..255 car stocké en u8 plus loin) | `getPhysicsParts()` (M 1663498) |
| 2 | number | pointeur du tampon de sommets du bloc | malloc `c.vertices.byteLength` |
| 3 | number | `c.vertices.length` = nb de floats | |
| 4 | number | type de détecteur : `0` Checkpoint, `1` Finish (enum `$a`/`to` dans W), **`-1` aucun** | `c.detector.type` |
| 5-7 | number | centre du détecteur (x,y,z), 0 si aucun | `c.detector.center` |
| 8-10 | number | taille de la boîte détecteur (x,y,z), 0 si aucun | `c.detector.size` |
| 11 | boolean | `c.startOffset != null` (le bloc est une ligne de départ) | |
| 12-14 | number | `startOffset` (x,y,z) ou 0 | |

Les sommets d'un bloc (`physicsShapeVertices`, M 1650991) : pour chaque bloc, les meshes listés dans `configuration.models` (paires `[scène glb, nom du mesh]`, ex. `["Road","Straight"]`, avec options flipX/Y/Z, offset, scale, quaternion) sont chargés depuis les glb (`models/road.glb`, `road_wide.glb`, `blocks.glb`, `planes.glb`, `wall_track.glb`, `pillar.glb`, `signs.glb`…), fusionnés (`vu.pP(i,true)` = mergeGeometries), `toNonIndexed()`, et **les positions de la première variante de couleur** sont envoyées en Float32Array (aucune normale, aucune couleur, aucun matériau). Donc **la forme de collision d'un bloc = son mesh visuel triangulé** (pas de formes convexes dédiées, pas de mesh « Physics » séparé). Chaque mesh de bloc est vérifié par SHA-256 contre `configuration.checksum` (ex. Start : `6d94d798abd14dc3bce4e99c180309d993ad43adb5f2c90eef8e350eedafe7cf`).

Table des détecteurs et décalages de départ (W 218475, `new lo(checksum, catégorie, id, models, colors, tiles, detector, startOffset)`) :

| Bloc | detector | startOffset |
|---|---|---|
| Start, PlaneStart | aucun | `new R(0,.35,1.35)` |
| StartWide, PlaneStartWide | aucun | `new R(-10,.35,1.35)` |
| Checkpoint | `{type:Checkpoint,center:[0,2.2,0],size:[10.5,3.8,1]}` | aucun |
| CheckpointWide | `center:[10,2.2,0],size:[30.6,3.8,1]` | |
| PlaneCheckpoint | `center:[0,2.2,0],size:[18.25,3.8,1]` | |
| PlaneCheckpointWide | `center:[10,2.2,0],size:[38.25,3.8,1]` | |
| Finish | `{type:Finish,center:[0,2.2,0],size:[10.5,3.8,2]}` | |
| FinishWide | `center:[10,2.2,0],size:[30.6,3.8,2]` | |
| PlaneFinish | `center:[0,2.2,0],size:[18.25,3.8,2]` | |
| PlaneFinishWide | `center:[10,2.2,0],size:[38.25,3.8,2]` | |

Les blocs de piste (tuiles de 5 m : `C.partSize=5`, M 562766) occupent des tuiles `[[-2,0,-2],[1,0,1]]` (4×1×4 pour un bloc normal, 8×... pour « Wide »). Côté JS, la boîte du détecteur de la voiture est aussi définie : `ot.detectorBoxCenter=new c.Pq0(0,.48,-.15)`, `ot.detectorBoxSize=new c.Pq0(.89,.22,1.8)` (M 47370+) : **non envoyée au wasm** et non utilisée ailleurs dans M d'après grep ; reste de l'API (la voiture est testée contre le détecteur à l'intérieur du wasm avec une boîte propre : inconnu).

### 1.4 `createCarModel` (15 arguments)

Fonction `s(e,i,r,s,n)` du worker (W ≈ 320800). Appelée avec `s(carId, mountainVertices, new R(mountainOffset), trackData(Ko), startTransform)` (CreateCar : `s(l,t.mountainVertices,new R(t.mountainOffset.x,y,z),i,o)`).

| # | Type | Expression | Signification | Source |
|---|---|---|---|---|
| 1 | number | `e` | id de la voiture (entier incrémental du principal : `d` compteur, `carId`) | message `carId` |
| 2 | number | `a` | pointeur du tampon des sommets de la « montagne » (terrain/décor lointain) : `malloc(4*i.length)` + `HEAPF32.set(i,a/4)` | |
| 3 | number | `i.length` | nombre de floats des sommets montagne | |
| 4-6 | number | `r.x,r.y,r.z` | décalage de la montagne (`mountainOffset`) | M `createMountainVertices` renvoie `{vertices,offset:new Pq0(centreX*5,0,centreZ*5)}` |
| 7 | number | `l` | pointeur du tampon de pièces de piste (19 octets par pièce, voir plus bas) | |
| 8 | number | `o` = `s.numberOfParts` | nombre de pièces | |
| 9-11 | number | `n.position.x,y,z` | position de départ de la voiture (`getStartTransform().position`) | |
| 12-15 | number | `n.quaternion.x,y,z,w` | orientation de départ | |

Position de départ (W 285772 `getStartTransform`) : `quaternion = rotation(rotation, rotationAxis) × Euler(0, π, 0)` ; `position = (x*5, y*5, z*5) + startOffset.applyQuaternion(quaternion)` (la pièce de départ de plus grand `startOrder` est retenue). Les x,y,z de pièce sont des **entiers de tuile** × 5 m.

Format du tampon de pièces (little endian, **19 octets/pièce**, ordre de `forEachPart` : trié par id croissant de type, puis ordre d'insertion), écrit dans `s.forEachPart(((t,e,i,r,s,n,a,o)=>{…}))` :

| Offset | Type | Contenu |
|---|---|---|
| 0 | u8 | `r` = id du type de bloc |
| 1 | i32 | `t` = x (en tuiles) |
| 5 | i32 | `e` = y (en tuiles) |
| 9 | i32 | `i` = z (en tuiles) |
| 13 | u8 | `s` = rotation (0..3) |
| 14 | u8 | `n` = rotationAxis (0..5, 24 orientations ; table de quaternions `eo` dans W) |
| 15 | i32 | `o ?? -1` = checkpointOrder (-1 si non checkpoint) |

(La couleur `a` et le `startOrder` ne sont pas envoyés.) Modification du mod : `t.apexStart` peut remplacer le point de départ (`worker.rs`).

Les sommets de la montagne (M 543725, `createMountainVertices(bounds)`) : maillage procédural déterministe (générateur pseudo-aléatoire `h` avec `t.next()`), disque en anneau de rayon `max(200, 160+max(|Δx|,|Δz|)*5/2*√2)`, `r=floor(n/10)` secteurs × 8 anneaux (hauteur `s=100` × valeur aléatoire 0..1, la première et la dernière = 0), 6 sommets/quad, `n>4500 → vide`. Utilise `Math.cos/sin` natifs du thread principal. Rôle physique : **sol/relief extérieur solide** (collision avec la montagne, dans le wasm). Interprétation du wasm : inconnu.

### 1.5 `updateCarModel(id, up, right, down, left, reset, statePtr)`

Fonction `n(e,r)` (W 321428) : retourne `new Uint8Array(t.HEAPU8.buffer,i,227).slice().buffer`.

| # | Type | Valeur | Commande / contenu |
|---|---|---|---|
| 1 | number | `e.id` | id voiture |
| 2 | boolean | `r.up` | accélérer (flèche haut / W) |
| 3 | boolean | `r.right` | braquer à droite |
| 4 | boolean | `r.down` | freiner / marche arrière |
| 5 | boolean | `r.left` | braquer à gauche |
| 6 | boolean | `r.reset` | respawn au dernier checkpoint / départ (touche reset ; état `hasCheckpointToRespawnAt`) |
| 7 | number | `i` | **pointeur d'un tampon de 227 octets** alloué une fois (`malloc(227)` au chargement du worker) où le wasm **écrit l'état de la voiture** |

Le « dernier nombre » est donc un pointeur de sortie (le wasm écrit 227 octets maxi à cette adresse). Le sens exact de `up/right/down/left/reset` (mapping des booléens sur Bullet) est inconnu, mais l'ordre (haut, droite, bas, gauche, reset) est confirmé par le tampon d'état (voir 1.6) qui renvoie les mêmes 5 bits.

### 1.6 État renvoyé (227 octets, little endian, tout en float32)

Écrit par le wasm, relu par le principal `m.VO(e.subarray(4))` (module M 3899 : `function i(e)` = encodeur, `function r(e)` = décodeur). Les 4 premiers octets = **id de la voiture** (u32) ; puis l'état (`CarState`) :

| Offset (depuis le début de l'état) | Taille | Champ | Notes |
|---|---|---|---|
| 0 | 3 octets u24 | `frames` | compteur de pas (1 pas = 1 ms), max `5999999` |
| 3 | f32 | `speedKmh` | vitesse en km/h (signée ?) |
| 7 | u8 | flags | bit0 `hasStarted`, bit1 `finished` (`finishFrames` présent), bit2 `hasCheckpointToRespawnAt`, bits3-6 `wheelContact[0..3]` |
| 8 | 3 octets u24 | `finishFrames` | **uniquement si bit1** (alors tout ce qui suit est décalé de 3) |
| 8 ou 11 | u16 | `nextCheckpointIndex` | |
| puis | 3×f32 | `position x,y,z` | positions de corps (motion state) |
| puis | 4×f32 | `quaternion x,y,z,w` | |
| puis | u8 | n impulsions de collision (≤ 4) | |
| puis | n×f32 | `collisionImpulses` | sert au son de collision |
| puis | 24 octets × (roues en contact) | pour chaque roue j avec bit `3+j` : `position` (3 f32) et `normal` (3 f32) du point de contact | roue absente si pas de contact |
| puis | 4×f32 | `wheelSuspensionLength[4]` | |
| puis | 4×f32 | `wheelSuspensionVelocity[4]` | |
| puis | 4×f32 | `wheelDeltaRotation[4]` | rotation roue par pas |
| puis | 4×f32 | `wheelSkidInfo[4]` | dérapage |
| puis | f32 | `steering` | angle de braquage |
| puis | u8 | bits0-4 `controls up,right,down,left,reset` (ceux effectivement appliqués), bit5 `brakeLightEnabled` | |

Taille max : 4 (id) + 3+4+1+3+2+12+16+1+16+96+64+4+1 = **227** (confirme le `malloc(227)`). Ordre des roues : `[0,1]` avant (`wheelSuspensionLength` initiale `suspensionResetLengthFront=.07809501004219055`), `[2,3]` arrière (`suspensionResetLengthRear=.0781289680480957`) ; roues 0 et 1 braquent (`(0==i||1==i)&&…setFromAxisAngle((0,1,0),steering)`, M `Ie`/update roues).

Autres lectures de la mémoire wasm (mod seulement, hors PolyTrack) : voir 6 (bits internes de Bullet).

Il n'y a **pas** de fonction wasm dédiée « getPosition », « getSpeed », etc. : tout vient de ce tampon de 227 octets rempli à chaque `updateCarModel`. Pas de vitesse linéaire/angulaire dans l'état officiel (le principal les déduit par différence de positions en multijoueur).

### 1.7 Données visuelles de roues côté JS (ne pilotent pas la physique)

M 47370+ (propriétés statiques de la classe voiture) :

| Constante | Valeur | Rôle |
|---|---|---|
| `ae` (positions des 4 roues, repère local voiture) | `[(.627909,.27,1.3478), (-.627909,.27,1.3478), (.720832,.27,-1.52686), (-.720832,.27,-1.52686)]` | position d'attache de roue ; la roue dessinée est à `ae[i] + (0,-wheelSuspensionLength[i],0)` transformée par la matrice du châssis (`(0,l.gn)(B,B,"f",ae)[n].clone().add(new c.Pq0(0,-…wheelSuspensionLength[n],0)).applyMatrix4(t)`). Avant = +z (z=1.3478), arrière = z=-1.52686 : **empattement 2.87 m** ; voie avant 1.2558 m, arrière 1.4417 m. Suppose que ces positions sont les points de connexion de suspension Bullet (très probable, mais le wasm n'est pas lu). |
| `suspensionResetLengthFront/Rear` | `.07809501004219055` / `.0781289680480957` | longueur initiale de suspension affichée avant 1er pas (valeur de repos) |
| `se` / `oe` / `le` | `.08` / `3` / `.5` | seuils des traces de pneus (`o=Math.min(1,|deltaRot|/.08)`, `Math.pow(o,3)*.5`, comparé à `wheelSkidInfo`) : visuel uniquement |
| `massOffset` | `.6` | envoyé au wasm |

Autres usages d'état dans M : le son moteur/pneus (`Math.min(3,Math.abs(speedKmh)/110)`, etc.), l'indice « reset » si vitesse < 50 km/h, interpolation `qr(a,b,t)` entre deux états (position/quaternion lerp, `frames`, etc.) pour les voitures distantes et fantômes.

---

## 2. Constantes de réglage visibles côté JS

| Paramètre | Valeur | Unité | Source / extrait |
|---|---|---|---|
| Pas de temps de simulation | **0.001 s (1 ms), fixe** | s | W 321782 `o+=Math.max(0,Math.min(.1,(t-a)/1e3)),a=t;…for(;o>.001;){o-=.001;` ; mod : « 1000 physics steps a second » (apex-collide.js) |
| Frames max d'une course | `5999999` (≈ 6000 s) | pas | W 203416 `Ta.maxFrames=5999999` |
| Décalage de masse | `0.6` | m | M 47370 `ot.massOffset=.6` |
| Positions de roues (visuel) | voir 1.7 | m | M 47370+ `ae={value:[new c.Pq0(.627909,.27,1.3478),…` |
| Détecteur voiture (boîte) | center (0,.48,-.15), size (.89,.22,1.8) | m | M `ot.detectorBoxCenter/Size` (non envoyée au wasm) |
| Longueur de suspension au repos | .078095 (avant) / .078129 (arrière) | m | M `ot.suspensionResetLengthFront/Rear` |
| Taille d'une tuile de piste | 5 | m | M 562766 `C.partSize=5` |
| Version vérifiée | `"0.6.3"` | | W 316000 `if("0.6.3"!=i)throw new Error("Simulation worker mismatch: 0.6.3")` |
| Taille d'état | 227 | octets | `malloc(…,[227])` |
| Max impulsions de collision | 4 | | M `if(p>4)throw …"Number of collision impulses exceeds maximum allowed"` |
| Taille de tampon pièces | 19 octets/pièce | | W `malloc(19*o)` |

**Tout le reste est inconnu (dans le wasm)** : masse, inertie, centre de gravité exact, rayon de roue, raideur/amortissement/course de suspension (`suspensionStiffness`, `dampingRelaxation/Compression`, `maxSuspensionTravel`), `frictionSlip`, `rollInfluence`, force moteur, vitesse max, freins, angle maxi de braquage, vitesse de braquage et dépendance à la vitesse, gravité (probablement 9.81 mais à confirmer), amortissement linéaire/angulaire, frottements de l'air, coefficients de friction/restitution des surfaces, `marge de collision`, nombre de sous-pas Bullet par appel. Recherches grep négatives sur W et M : `friction`, `stiffness`, `gravity`, `wheelRadius`, `maxSteer` : 0 résultat côté W ; M : seulement des noms CSS/audio sans lien.

Remarque réponse : les bits internes du corps rigide Bullet connus du mod (voir 6) laissent supposer `btRigidBody` simple précision avec `inverse mass` quelque part entre 1e-4 et 0.1 (donc **masse entre 10 et 10 000 kg**) ; cela ne donne pas la valeur.

---

## 3. Boucle de simulation

### 3.1 Principal → worker (messages `postMessage`, `messageType` entier)

Enum `Ki` (= `Yi`, W 151885) : `Init=0, Verify=1, TestDeterminism=2, CreateCar=3, DeleteCar=4, StartCar=5, ControlCar=6, PauseCar=7, VerifyResult=8, DeterminismResult=9, UpdateResult=10`.

| Message | Champs |
|---|---|
| Init (M 507973) | `{messageType:0, version:"0.6.3", isRealtime, trackParts:[{id,vertices:Float32Array,detector:{type,center:[3],size:[3]}|null,startOffset:[3]|null}], carCollisionShapeVertices:number[] , carMassOffset:.6}` |
| CreateCar | `{carId, mountainVertices:number[], mountainOffset:{x,y,z}, trackData:chaîne de sauvegarde (toSaveString), carRecording: chaîne de replay|null}` |
| StartCar | `{carId, targetSimulationTimeFrames: nombre de frames cible (replays/non temps réel) ou null}` |
| ControlCar (M 511394) | `{carId, up,right,down,left,reset}` (booléens, envoyé à **chaque changement** d'entrée, voir `addChangeCallback`) |
| PauseCar | `{carId,isPaused}` |
| DeleteCar | `{carId}` |
| Verify | `{trackData, carRecording, carId, targetFrames, mountainVertices, mountainOffset}` |
| TestDeterminism | `{}` |

La piste est transmise par une **chaîne de sauvegarde** (`Ko.fromSaveString` côté worker : base64 → inflate → base64 → inflate → binaire v0 ou v2 `wo(0,a)`) ; le worker la reparse avec son propre code (copie de la table des pièces `ho`, W 218475).

### 3.2 Boucle temps réel (`isRealtime=true`, jeu en direct)

W 321782 (fonction `l`) :

1. Appelée par `requestAnimationFrame` (boucle `u()`), plus un filet de sécurité `setInterval(…,1e3/60)` qui appelle `l()` si la dernière exécution date de plus de 100 ms (onglet en arrière-plan). Sans rAF : `setInterval(l,1e3/60)`.
2. Accumulateur `o` : `o += max(0, min(0.1, (now-last)/1000))` (au plus 100 ms par tick, donc au plus ~100 pas), puis `for(;o>.001;){o-=.001; …}` : **un pas toutes les 1 ms de temps réel**.
3. À chaque pas, pour chaque voiture `t` de la liste `e` (ordre de création) : si `t.hasStarted && t.frames<Qa.maxFrames && !t.isPaused` : choisit les commandes :
   - voiture contrôlée par l'utilisateur (`userControls != null`) : tant que `buffer[0].frame <= t.frames`, applique et dépile la commande ; commandes courantes = dernier état appliqué ; `t.frames++` ;
   - sinon (fantôme/replay, `controls.getControls(t.frames)`) : lit le replay à la frame courante ; `t.frames++`.
4. Puis, **après** les boucles, pour chaque (voiture, commandes) collectées : `r.push(n(t,e))` donc **un appel `updateCarModel` = un pas de 1 ms** (le tampon d'état de chaque pas est copié et gardé), et **un seul `postMessage` par tick** : `postMessage({messageType:Ki.UpdateResult,carStateBuffers:r},{transfer:r})` (tableau d'`ArrayBuffer` de 227 octets, un par pas par voiture, transférés sans copie). Le principal décode chaque tampon (`carId` = u32 des 4 premiers octets, puis `m.VO`).

   Ordre intra-pas : tous les pas d'un tick sont d'abord **décidés** (commandes), puis exécutés ; en pratique pas d'interférence entre voitures (chaque voiture a son propre monde Bullet, « each player's car alone in its own world » selon le mod), donc l'ordre inter-voitures n'a pas d'effet.
5. `setInterval(h)` à la place de `l` quand `isRealtime=false` (voir 3.3).

Horodatage des entrées (ControlCar, W 321036+) : `e=Math.max(0, now - a)` où `a` = instant du dernier tick `l` ; `r = s.frames + e` (frame à laquelle appliquer, en ms) ; `r=0` si la voiture n'a pas démarré ; l'entrée est insérée dans `userControls.buffer` (remplace la dernière si même frame, ajoute si frame plus grande, sinon ignorée). Les replays enregistrent donc la frame d'application réelle, pas l'instant brut.

### 3.3 Boucle non temps réel (replays, vérification, fantômes)

`h()` (`setInterval(h)`, sans délai) : exige `targetSimulationFrames` non nul ; tant que moins de 10 ms (`Math.max(0,performance.now()-t)/1e3<.01`) se sont écoulées, avance par blocs de `ceil(100/nVoitures)` pas par voiture jusqu'à `targetSimulationFrames` ; commandes = `t.controls.getControls(t.frames)` (replay) ; un seul `postMessage(UpdateResult)` par appel avec tous les états.

### 3.4 Vérification (Verify, serveur/classement)

W 317606 : crée la voiture avec `s(...)`, puis `for(;!h.hasFinished&&h.frames<c;){const t=n(h,a.getControls(h.frames));h.hasFinished=Xo(new Uint8Array(t)),h.frames++}` avec `Xo(t)=!!(2&t[11])` (bit « fini » du flag, octet 4+7 = 11 du tampon). Résultat : `A = hasFinished && frames == targetFrames` : **la course doit se terminer exactement à la frame annoncée**. Puis `deleteCarModel`. Aucun `postMessage` par pas.

### 3.5 Déterminisme et replays

- Un replay = **5 listes de frames d'inversion** (une par commande : `up,right,down,left,reset`), classe `Ta`/`Qa` (W 199554) : `recordFrame(t,e)` ajoute `t` à la liste d'une commande si l'état de cette commande diffère de l'état courant (pair/impair = pressée ou non) ; `getFrame(t)` renvoie, par commande, la parité du nombre d'inversions ≤ t. Sérialisation (`serialize`) : par commande 3 octets (nb) + 3 octets par frame (delta u24 par rapport à la précédente), concaténés, `Deflate level 9`, base64 url-safe. Frames ≤ 5 999 999.
- Le principal enregistre `recordFrame(n.frames, state.controls)` à chaque état reçu (frames = compteur du wasm ; controls = commandes appliquées lors de ce pas).
- Le déterminisme repose sur : pas fixe de 1 ms par appel (indépendant de l'horloge), commandes indexées par numéro de frame, un monde Bullet par voiture, pas d'import Math dans le wasm, entrées de piste identiques (blocs + montagne), et `testDeterminism()` au démarrage (M : `determinismState`, `T.determinismState = i ? … Ok : …` ; interdit le jeu classé si faux). Attention : la **montagne** est générée côté principal avec `Math.cos/sin` natifs ; le worker, lui, remplace `Math` par une version déterministe : pas de lien direct, mais la vérification reçoit les `mountainVertices` du principal.
- Sans le wasm, un port Rust doit reproduire à l'identique : float32, ordre des opérations de Bullet 2.x/3.x compilé en wasm (pas de FMA, libm interne), `Date.now` importé mais non utilisé pour la physique (probablement pour le timer interne).

### 3.6 Ce qui est envoyé au principal à chaque pas

Uniquement le tampon d'état de 227 octets décrit en 1.6 (un par pas de 1 ms, par voiture). Aucune vitesse linéaire/angulaire. Aucun événement séparé de checkpoint/arrivée : tout passe par `nextCheckpointIndex` (u16), `finishFrames` (u24, bit « fini ») et `frames`. Le principal détecte un checkpoint par `nextCheckpointIndex > ancien`.

---

## 4. La piste côté physique

| Aspect | Constat | Source |
|---|---|---|
| Géométrie des blocs | maillage triangulé non indexé (positions float32) **par type de bloc**, fourni une seule fois à `addTrackPartConfiguration` | 1.3 |
| Placement | une entrée de 19 octets par pièce posée (id, x, y, z en tuiles de 5 m, rotation, axe de rotation, ordre de checkpoint), passée à `createCarModel` ; **la transformation d'une pièce** (rotation 24 orientations, translation de tuile×5 m) est appliquée **dans le wasm** (la table de quaternions `eo` et `Ao`, côté JS, sert au parsing/éditeur) | 1.4 |
| Pas d'instanciation par bloc côté JS | aucun appel wasm par bloc au moment du jeu ; tout dans un seul `createCarModel` | |
| Montagne | maillage triangulé procédural (voir 1.4) en plus de la piste | M 543725 |
| Propriétés de surface | **aucune visible** : positions seules, aucun matériau/friction par triangle envoyé. La friction route/herbe/mur éventuelle est soit uniforme, soit déduite de la **géométrie/id de bloc** dans le wasm : inconnu (dans le wasm). Le mod ajoute le sable/herbe par un filtre JS sur les commandes (`apex-sand.js`), prouvant que **le wasm ne connaît qu'une seule surface** (« The physics … knows one road surface only ») | game/mod/apex-sand.js (commentaire d'en-tête) |
| Checkpoints / arrivée | boîte détecteur par type de bloc (centre, taille, type 0/1), placée via la pièce ; l'index de checkpoint vient de l'`checkpointOrder` de chaque pièce ; `nextCheckpointIndex` revient dans l'état ; la détection de franchissement (boîte voiture vs boîte détecteur) est dans le wasm | 1.3, 1.6 |
| Respawn | `reset` + `hasCheckpointToRespawnAt` : position de respawn gérée dans le wasm (dernier checkpoint ou départ) | 1.6 |
| Départ | `startOffset` du bloc Start (+ rotation) ; `getStartTransform()` fournit pos/quat ; `hasStarted` passe à vrai via `StartCar` côté worker (`hasStarted:true`) : **les voitures ne sont pas simulées avant `StartCar`** ; le décompte est géré par le principal | W 321036+, 3.2 |
| Environnement | Summer / Winter / Desert (+ Riviera ajouté par le mod) : n'affecte que les couleurs ; physique identique | W `ao` |

Les sauvegardes de piste côté worker : table `ho` (≈ 100+ types de blocs, `new lo(checksum, catégorie, id, models, couleurs, tuiles, detector, startOffset)`, W 218475) ; ids énumérés `Za` (`Start=0 … Checkpoint=52, HalfBlock=53, QuarterBlock=54, HalfPlane=55, QuarterPlane=56, …`).

---

## 5. Plusieurs modèles de voiture ?

**Non, un seul jeu de réglages physiques.** Le worker ne reçoit ni identifiant de voiture ni paramètre de modèle : `initializeCarCollisionShape(massOffset=.6, sommets_Collision)` et `createCarModel` sont les mêmes pour toutes les voitures. La personnalisation (`carStyle`, `w.A.exhausts`, `patterns`, jantes `rims`, 12 `Wheel0..11` et 8 `Exhaust0..7` dans le glb) est **purement visuelle** (M `w.A.isValidExhaust`, `B.models={chassis,suspension,rims,exhausts,collisionShapeVertices}`) ; le maillage `Collision` est unique. Le checksum du maillage est vérifié (M `it`), ce qui impose une physique unique (sinon les replays se désynchroniseraient).

(Le mod GoofyTrack remplace `car.glb` via `goofy_models::build_car` ; le checksum du maillage `Collision` d'origine reste exigé : le maillage `Collision` ne doit pas être modifié.)

---

## 6. Compléments utiles pour la réécriture (hors périmètre « JS PolyTrack », vus dans le mod)

Le mod lit/écrit directement la mémoire de Bullet (apex-collide.js, constantes commentées) :

- Le corps rigide du châssis est retrouvé par recherche en mémoire : la position (x,y,z) du **motion state** apparaît deux fois à 64 octets d'écart (`SECOND_COPY=64`) ; relatif à la première copie : `LINEAR_VELOCITY=260`, `ANGULAR_VELOCITY=276`, `INVERSE_MASS=292`, `INVERSE_INERTIA_Y=348`, `ANGULAR_FACTOR=492` (vaut 1,1,1), `INVERSE_MASS_VECTOR=508` (3 valeurs égales à l'inverse de masse, comprises entre 1e-4 et 0.1).
- Le corps est un **btRigidBody simple précision (float32)** ; « the body's own transform, 224 bytes before, is NOT always equal to it: Bullet interpolates the motion state ».
- Le mod modifie vitesse linéaire/angulaire en mémoire, comme `applyImpulse`.
- `apex-sand.js` lit la position après chaque pas et filtre les **commandes** avant le pas suivant (`controls(car, controls)` : `up` coupé par moments, `down` forcé par moments) : preuve que les commandes sont bien des booléens tout-ou-rien (pas d'analogique côté physique).
- La vitesse du mod (`moved*1000`, position à chaque ms) confirme « 1 pas = 1 ms ».

Éléments à obtenir ailleurs (hors JS) pour la réécriture : tous les paramètres de la section 2 « inconnus », le comportement de `reset`, la détection de checkpoint/arrivée, la gestion du détecteur, le contenu de `testDeterminism`, le nombre de sous-pas Bullet par `updateCarModel`, la gravité, et la table de friction. Pistes sans lire le bytecode : comparer les états réels (227 octets/ms) pour des entrées scriptées via un banc d'essai qui appelle le module JS officiel (replays déjà enregistrés dans `assets/` ou dans les pistes officielles) et ajuster un modèle Rust.
