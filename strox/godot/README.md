# strox-godot

La GDExtension de Strox : une couche fine qui expose le moteur physique à Godot (classe `SimulationStrox`).

- `src/sol_plat.rs` : le sol plat, la sérialisation exacte de l'état et le scénario de test, sans dépendance à Godot.
- `src/rendu.rs` : le transform des roues et le son du moteur, sans dépendance à Godot (testés en natif).
- `src/extension.rs` : la classe Godot `SimulationStrox` (voir « API » plus bas ; sol plat ou piste `.piste` via `strox-course`).
- `src/bin/reference.rs` : référence native. Joue le scénario avec Strox directement et écrit un fichier (par pas : l'octet des commandes, puis les 85 octets de l'état).

Vérification (Godot 4.7, chemin dans la variable `GODOT`) :

```
bash strox/godot/verifier.sh
cargo test -p strox-godot
```

Le script compile l'extension, puis vérifie deux choses, importe le projet `godot/` si besoin et rejoue tout dans Godot sans affichage (l'état doit être identique au bit près à chaque pas) :

- le scénario intégré de `sol_plat.rs` (`tests/sol_plat.gd`) ;
- tous les scénarios fixes de strox-ref (acceleration, freinage, marche_arriere, roue_libre, virages, braquage_arret, slalom, freinage_en_virage, pulse, repos) joués sur le sol plat (`tests/scenarios.gd`, une ligne par scénario : nom, pas, OK ou premier pas divergent).

Chaîne : `cargo run -p strox-ref --release --bin scenarios-godot -- <dossier>` écrit un fichier `<nom>.cmd` par scénario (un octet de commandes par pas) ; `cargo run -p strox-godot --bin reference -- --scenarios <dossier .cmd> <dossier sortie>` les joue en natif et écrit les `<nom>.bin` de référence. Tout est généré sous `target/`.

## API de `SimulationStrox` (RefCounted)

Simulation et état (un pas = 1 ms exactement) :

- `creer_sol_plat()` : pose une voiture au départ du sol plat.
- `pas(haut, droite, bas, gauche, reset)` : avance d'un pas. Sans voiture créée, sans effet.
- `recommencer()` : voiture au départ, compteur de pas à 0, boîte du son remise au point mort ; rejoue ensuite au bit près ce que jouerait une simulation neuve.
- `position()` (centre de masse), `rotation()` (caisse), `vitesse_kmh()` (négative en marche arrière), `numero_pas()`, `etat_octets()`.
- `braquage()` : angle de braquage des roues avant, en radians, positif à gauche. `feu_stop()` : « bas » freine à ce pas (et ne fait pas reculer).

Roues (0 et 1 avant, 2 et 3 arrière) :

- `roue_position(i)` : `Vector3` monde du centre de la roue après le dernier pas (point d'attache de la suspension + direction de suspension × longueur de suspension, comme `updateWheelTransform` de Bullet).
- `roue_rotation(i)` : `Quaternion` monde de la roue, braquage et rotation compris.
- `roue_contact(i)` : la roue touche le sol.
- Hors de 0..3 (ou sans voiture) : `Vector3.ZERO`, `Quaternion.IDENTITY`, `false`.

Convention des roues : la position et la rotation sont dans le même repère monde que `position()` et `rotation()` de la caisse. Le nœud d'une roue du modèle est dans le repère de la caisse (ses axes x, y, z sont ceux de la caisse quand la roue n'est ni braquée ni tournée) et **son axe de rotation est l'axe X local**. Le quaternion est donc `braquage (autour du haut de la caisse) · rotation (autour de l'axe de la roue) · orientation de la caisse` ; une roue qui avance tourne dans le sens positif autour de X local. Au repos, sans braquage, `roue_rotation(i)` vaut `rotation()` de la caisse. Un nœud de roue rattaché directement au monde reçoit `transform = Transform3D(Basis(roue_rotation(i)), roue_position(i))` ; la caisse elle-même n'est pas son parent (sinon les composer deux fois).

Son du moteur (la boîte de vitesses du mod, `crates/goofy-logic/src/gearbox.rs`, appelée directement en Rust avec les mêmes entrées que `ApexGearbox.engine()` du jeu ; elle n'agit pas sur la physique) :

- `definir_carrosserie(nom)` : `"r26"` (défaut) et `"mp4_7a"` (les sept rapports des F1), `"laguna"` (six rapports), `"calibra"` (cinq). Nom inconnu : avertissement, rien de changé.
- `moteur_son()` : `Dictionary` avec `hauteur` (float, facteur pour `AudioStreamPlayer.pitch_scale`), `volume` (float, gain linéaire, 0,285 au plus comme dans le jeu), `coupure` (bool, allumage coupé pendant un changement de rapport), `rapport` (int : 0 point mort, -1 marche arrière, 1 à 7 sinon), `voyants` (int, voyants du compte-tours allumés, sur 12).
- `definir_moteur_en_marche(bool)` : le jeu ne met le moteur en marche que pour une voiture partie et pas arrivée ; vrai par défaut.

`moteur_son()` fait avancer la boîte : à appeler une fois par image (comme le jeu), pas à chaque pas. Le temps de la boîte est `numero_pas() × 0,001 s`, jamais l'horloge ; rappelée au même pas, elle rend le même son. Entrées : vitesse en km/h ; gaz = la force du moteur n'est pas nulle (« haut », ou « bas » en marche arrière) ; frein = « bas » avec le feu stop ; marche arrière = « bas » sans feu stop avec des gaz ; au sol = au moins une roue en contact ; en marche (voir ci-dessus).


## Mode piste (étape 3)

`strox-godot` dépend de `strox-course`. `SimulationStrox` a deux modes exclusifs : le sol plat (`creer_sol_plat`) et une piste (`charger_piste`) ; toutes les méthodes ci-dessus (pas, position, roues, `moteur_son`, `recommencer`...) marchent dans les deux, sur la simulation de course en mode piste.

- `charger_piste(octets: PackedByteArray) -> bool` : lit un fichier `.piste` (`strox_course::fichier::lire`) et construit la course (`SimulationCourse::depuis_fichier`), voiture sur le départ. Fichier invalide : `false`, erreur en console, rien de changé.
- `nom_piste()`, `cle_piste()` : `String` (vides sur le sol plat). `environnement_piste()` : `ete`, `hiver` ou `desert` pour une piste officielle, vide pour un circuit qui a son décor (et pour un fichier de version 1, sur le sol plat).
- `prochain_point()` : nombre de points de passage franchis ; `nombre_points()` : total ; `pas_arrivee()` : pas de franchissement de la ligne, -1 si la course n'est pas finie.
- `pieces_affichage() -> Array` : un `Dictionary` `{affichage: String, position: Vector3, rotation: Quaternion}` par pièce posée dont le type a un maillage d'affichage (`"circuits/<cle>/<cle>.glb#<Maillage>"`) ; position = tuile × 5 m, rotation = l'une des 24 orientations, comme la pose physique.
- `pas(..., reset)` : `reset` (front montant) replace la voiture au dernier point de passage franchi, sans effet avant le premier. `recommencer()` refait la course de zéro (la simulation est reconstruite à partir du fichier).

### Replays (étape 4)

En mode piste, chaque appel de `pas(...)` ajoute ses commandes à un enregistrement ; `recommencer()` et `charger_piste()` le vident. Les replays suivent le format `GTRP` de `strox_course::replay` (voir `strox/course/README.md`). Sur le sol plat, ces méthodes renvoient vide, -1 ou `false`.

- `passages() -> PackedInt32Array` : le numéro de pas (compteur après le pas) de chaque point de passage franchi, dans l'ordre, sans l'arrivée.
- `replay_octets() -> PackedByteArray` : le replay de la course en cours (clé et empreinte du `.piste` chargé, commandes enregistrées, pas d'arrivée, passages).
- `empreinte_piste() -> int` : FNV-1a 64 bits des octets du `.piste` chargé (bits du `u64` dans un `int`).
- `jouer_replay(octets) -> bool` : vérifie le format et que la clé et l'empreinte sont celles de la piste chargée (sinon erreur en console et `false`, rien de changé), remet la course au départ et arme la lecture.
- `pas_replay() -> bool` : joue un pas avec les commandes du replay armé (enregistré comme `pas`) ; `false`, sans avancer, quand le replay est épuisé ou absent.
- `replay_infos(octets) -> Dictionary` : `{valide, cle_piste, empreinte, nombre_pas, pas_arrivee (-1 si aucune), passages}` sans armer le replay.
- `commandes_replay(pas) -> int` : l'octet de commandes (1 haut, 2 droite, 4 bas, 8 gauche, 16 reset) du pas donné du replay armé, -1 hors bornes.

Le rejeu au bit près (même arrivée, mêmes passages, même état final) est testé dans `strox-course` (`tests.rs`) ; les méthodes Godot ne se testent que dans Godot.

## Vitesse

Le dev du dépôt compile `strox`, `strox-course` et `goofy-logic` en `opt-level = 3` (`[profile.dev.package.*]` du `Cargo.toml` racine) pour que l'extension chargée en debug par l'éditeur tienne 1 000 pas/s en temps réel ; cela ne change pas les résultats. Le test `cargo test -p strox-godot vitesse -- --nocapture` chronomètre 10 000 pas (avec le son et les roues une fois par image).

## Décors

La classe `DecorCircuit` (`src/decor.rs`, RefCounted) rend affichables dans Godot les décors que `goofy-logic` génère pour le jeu : la géométrie reste calculée en Rust (celle de `monaco.rs` et `town.rs`, graine comprise : 1929 pour Monaco, celle du style de la ville pour les autres), Godot ne fait que l'afficher. Le JSON du circuit est mis à plat comme le font `apex-monaco.js` et `apex-town.js` (`src/decor/encodage.rs`, les clés gardent l'ordre du fichier).

- `DecorCircuit.circuits()` : les clés (`monaco`, `spa`, `montbeliard`, `strasbourg`, `dijon`, `forest`).
- `construire(cle, octets)` : `octets` = le JSON du circuit lu par `FileAccess.get_file_as_bytes("res://assets/decors/<cle>/<cle>.json")` (ça marche aussi une fois le jeu exporté, à condition que le filtre d'export inclue `*.json`). Rend un `Array` de `Dictionary` `{maillage: ArrayMesh, materiau: String, ombre: bool}` ; vide, avec une erreur en console, si le décor est impossible.
- `statistiques()` : ce que la dernière construction a dessiné (`batiments`, `arbres`, `garages`, `yachts` pour Monaco ; `detailles`, `sapins`, `tribunes`, `rochers`, `lampadaires` pour les villes).

goofy-logic ne connaît pas de matières par nom : il rend deux maillages par circuit, des triangles à plat avec une couleur **linéaire** par sommet. Les rôles sont donc `"sol"` (terrain : relief, routes, eau, parcs, quais, mer ; ne projette pas d'ombre) et `"decor"` (bâtiments, arbres, tribunes, yachts, tunnel… ; projette de l'ombre). Une seule matière convient, comme dans le jeu : `StandardMaterial3D` avec `vertex_color_use_as_albedo = true`. Le repère est celui du jeu (mètres, y vers le haut, main droite, départ à l'origine), identique à Godot ; seul l'ordre des sommets de chaque triangle est inversé (three.js et Godot n'ont pas le même sens de face avant). Les maillages sont lourds (de 0,5 à 2,2 millions de sommets par circuit, 0,4 à 1,2 s à construire) : à construire une fois, hors du thread principal en jeu.

Scène d'essai : `godot/scenes/essai_decor.tscn` (variable exportée `cle`, ou variable d'environnement `GOOFY_DECOR`).

Pas couvert : les montagnes, forêts et rochers d'`apex-scenery.js` (`scenery::build`) calculent à partir des sommets de la couronne de montagnes de PolyTrack (`Original::read` exige cette grille polaire, 7 anneaux) : sans ce maillage, impossible de les produire ; idem pour les environnements Été, Hiver, Désert et Riviera. À refaire avec un terrain propre à Godot. Monaco et les villes ont leur propre relief et n'en dépendent pas.

## Test des circuits

`tests/circuits.gd` (appelé en dernier par `verifier.sh`) charge chaque `godot/assets/pistes/*.piste` avec `charger_piste` (nombre de pièces affichées et de points de passage), puis, si `target/pilote-strox/<cle>.cmd` existe (commandes du pilote automatique de strox-ref : lignes `pas,haut,droite,bas,gauche,reset`, `# duree=`), les rejoue et affiche les points franchis et le pas d'arrivée. Sans pistes ou sans commandes, il le signale sans échouer ; il ne vérifie pas que le pilote arrive.

## Terrain

La classe `TerrainCircuit` (`src/terrain.rs` et `src/terrain/`, RefCounted) fabrique le terrain visuel autour d'une piste : sol, collines, anneau de montagnes, second massif plus loin, forêts, rochers, cactus. Géométrie à nous (la montagne de PolyTrack n'est pas reprise), style inspiré de celui du mod (couleurs par pente et altitude). **Visuel seulement** : pas de collision, la physique ne change pas.

- `TerrainCircuit.environnements()` : `ete`, `hiver`, `desert`, `riviera`.
- `construire(environnement, bornes_min, bornes_max, graine) -> Array` de `Dictionary` `{maillage: ArrayMesh, materiau: String, ombre: bool}`, comme `DecorCircuit` : `"sol"` (indexé, normales lissées ; sans ombre) et `"decor"` (arbres, rochers, cactus ; avec ombre). Couleurs de sommets linéaires : `StandardMaterial3D` avec `vertex_color_use_as_albedo`. Vide, avec une erreur en console, si l'environnement est inconnu.
- `statistiques()` : `sommets`, `arbres`, `rochers`, `cactus`.
- Les bornes sont l'emprise de la piste (seuls x et z comptent ; le sol plat reste à y = 0). Le terrain ne dessine rien à moins de 30 m des bornes, son relief est exactement nul jusqu'à 40 m : jamais sous ni au-dessus de la piste. Le sol plat de la scène reste dans ce « trou » (`circuit.gd` le réduit à l'emprise + 30 m).
- Déterministe : bruit de valeur et hasard écrits dans `src/terrain/bruit.rs` (hachage d'entiers), tirage par cellule ; mêmes arguments, même terrain. Mesuré : environ 0,35 à 0,5 million de sommets (jusqu'à 0,6 pour une piste de 2 km), 0,4 à 0,9 s en debug.
- Branchement : `godot/scripts/circuit.gd` construit le terrain pour les pistes sans décor `DecorCircuit` (Goofy Coaster, Killer Loop, pistes officielles) avec les bornes des pièces affichées. L'environnement est celui du fichier `.piste` (`environnement_piste()`, pistes officielles) ; `ete` par défaut s'il est vide (propriété `environnement`) ; la variable `GOOFY_ENVIRONNEMENT` est prioritaire.
- Scène d'essai : `godot/scenes/essai_terrain.tscn` (variable `GOOFY_TERRAIN`), emprise fictive de 300 × 300 m.
- Il reste à faire : la mer de la Riviera, les villages .

## Systèmes du mod (étape 5)

En mode piste, `SimulationStrox` joue chaque pas par `SimulationJeu` (crate `strox-systemes`, voir son README), qui applique autour du pas de Strox, dans l'ordre du jeu actuel : filtre du sable, filtre de l'endurance (si activée), pas, collisions avec les autres voitures, surface, carburant, usure et stands, boîte de vitesses. **`pas(...)` reçoit toujours les commandes brutes du pilote** : ce sont elles que le replay enregistre, et le rejeu repasse par les mêmes filtres (même sable, même endurance, mêmes obstacles). Sur une piste sans sable, endurance désactivée et sans obstacle, rien ne change : le pas est identique au bit près à celui de `SimulationCourse` (testé). Sur le sol plat, rien de tout ça n'existe (sauf `rapport()` et `voyants()`, ceux du dernier `moteur_son()`).

Sable et herbe (Forest Speedway ; les tableaux viennent du `.piste` version 3) :

- `surface() -> String` : `"route"`, `"sable"` ou `"herbe"` au dernier pas. Dans le sable l'accélérateur ne passe que 4 pas sur 20 et les freins accrochent ; sur l'herbe 8 sur 20 et 2 sur 20 (le filtre d'`apex-sand.js`, calculé par `goofy-logic`).

Boîte de vitesses (calculée à chaque pas, à l'horloge de la course `pas / 1000` s, jamais l'horloge réelle : le son est le même quelle que soit la cadence d'affichage ; elle n'agit pas sur la physique) :

- `rapport() -> int` : 0 point mort, -1 marche arrière, 1 et plus. `voyants() -> int` : 0 à 12 voyants allumés. `regime() -> float` : régime lissé, 1 = point de passage du rapport supérieur.
- `moteur_son()` garde ses clés (`hauteur`, `volume`, `coupure`, `rapport`, `voyants`) ; en mode piste il lit l'état de la boîte au dernier pas (plus de calcul à l'appel, on peut l'appeler à chaque image). `definir_carrosserie` et `definir_moteur_en_marche` valent aussi pour la piste (gardées d'une piste à l'autre). Une voiture arrivée est au ralenti, comme dans le jeu.

Endurance (réglages et filtre d'`apex-endurance.js`) :

- `activer_endurance(reservoir, moteur, pneus)` : réservoir plein, pneus neufs. Les trois nombres sont les **jauges du jeu** : des points entiers de 0 à 10, 15 en tout (5, 5, 5 : équilibré). `reservoir` : plus d'essence, moins d'arrêts (45 L pour la jauge à 0, 80 L à 5) ; `moteur` : plus d'accélération et de vitesse, mais plus de consommation ; `pneus` : usure plus lente, freins qui tiennent. D'autres valeurs sont ramenées à des jauges valides comme `strategyOf` du jeu. Sans effet sans piste.
- `definir_duree_endurance(minutes)` (avant `activer_endurance`) : le jeu règle ses courbes sur 15 minutes et brûle et use `15 / minutes` fois plus vite pour une course plus courte (10 minutes : ×1,5). Par défaut : 15 minutes.
- `desactiver_endurance()`.
- `endurance_etat() -> Dictionary` : `{active: bool, carburant: float (litres), reservoir: float (litres), usure: float (0 neufs → 1 usés), a_sec: bool, aux_stands: bool, trop_vite_stands: bool, penalites: int (stop-and-go à purger)}` ; sans endurance, `active = false` et le reste à zéro.
- Effets : l'accélérateur, la direction et les freins ne passent que sur une part des pas (réglage du moteur, usure des pneus) ; au réservoir vide la voiture rampe (accélérateur à 0,3, 60 km/h) ; carburant et usure avancent à chaque pas de 1 ms (la page du jeu les avance à chaque image : mêmes formules, pas plus fins). Les commandes du carburant et de l'usure sont les commandes brutes du pilote.
- **Les stands dépendent de données absentes du `.piste`** : la voie des stands, les box et leur numéro sont dans le JSON du circuit (`pit`, `fine`, `tools/pit_lane.js`). Sans elles, `aux_stands` et `trop_vite_stands` restent faux et rien ne se ravitaille. `definir_stands(donnees: Dictionary) -> bool` les donne (`retirer_stands()` les enlève) : `fine` (PackedFloat64Array, 5 nombres par section de la ligne de référence : x, z, hauteur, demi-largeur gauche, demi-largeur droite), `voie` (Vector2i : première et dernière sections de la voie, `pit.lane`), `pleine` (PackedInt32Array : sections à pleine largeur, `pit.full`), `cote` (-1 ou 1, `pit.side`), `exterieur` (float, `pit.outer`) ; facultatifs : `interieur` (`pit.inner`), `garage` (Vector2 : début et fin du box du pilote le long de la voie, un élément de `pit.garages`), `origine` (Vector3 : origine du circuit, par défaut celle de la route à sable). Avec elles : plein d'essence après 0,6 s arrêté dans son box (6 L/s), pneus neufs après 4 s, limite de 100 km/h dans la voie (plus de 2 s au-dessus dans une visite : un stop-and-go de 5 s à purger dans son box, voiture tenue à 0,5 km/h). Sans box à soi (`garage` absent) : n'importe où au milieu des stands. Le temps des stands est celui de la course.
- Pas de replay des réglages : le fichier `GTRP` ne garde que les commandes. Pour rejouer une course d'endurance, activer les mêmes réglages (et stands) avant `jouer_replay`.

Collisions entre voitures (`apex-collide.js`) :

- `ajouter_obstacle() -> int` : une autre voiture, rend son identifiant (-1 sans piste) ; elle n'est solide qu'après sa première mise à jour.
- `mettre_a_jour_obstacle(id, position: Vector3, rotation: Quaternion, vitesse: Vector3, rotation_y_par_s: float)` : où est l'autre voiture (centre de masse, comme `position()` et `rotation()` de sa propre simulation), sa vitesse (m/s) et sa rotation autour de la verticale (rad/s). À appeler avant les pas, à chaque nouvelle donnée de l'autre voiture (sa simulation locale, le réseau) ; entre deux appels l'obstacle avance seul à sa dernière vitesse (120 pas au plus). Un saut de plus de 12 m entre deux appels est une réapparition : l'obstacle repart de zéro.
- `retirer_obstacle(id)`, `contacts() -> int` (contacts solides au dernier pas) et `choc() -> float` (volume 0 à 4000 du bruit d'un contact qui commence à ce pas, 0 sinon).
- Après chaque pas, les voitures proches (moins de 5 m, même hauteur à 0,9 m près) sont testées comme des rectangles vus de dessus ; au contact la vitesse linéaire (x, z) et la rotation autour de la verticale du châssis reçoivent la poussée (appliquée pour le pas suivant, comme le miroir du châssis de `strox.js`). Chaque joueur ne pousse que sa voiture : les deux simulations se repoussent. Une voiture apparue dans une autre (réapparition) n'est solide qu'une fois dégagée ; une voiture arrivée ne l'est plus.
- Comme dans le jeu, **les replays et les fantômes n'ont pas de collisions** : ne pas ajouter d'obstacles pendant un rejeu (il ne les garde pas).
