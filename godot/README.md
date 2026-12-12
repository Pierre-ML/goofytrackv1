# Projet Godot de GoofyTrack

Godot 4.7. Strox est chargé par la GDExtension `strox/godot` (`strox.gdextension`).

- Compiler l'extension : `cargo build -p strox-godot` (depuis la racine du dépôt).
- Lancer le jeu : `godot --path godot` (ou ouvrir `godot/` dans l'éditeur). Première fois : `godot --headless --path godot --import`.
- Test sans affichage : `bash strox/godot/verifier.sh` (compare Strox dans Godot à Strox natif, pas par pas, au bit près).
- `godot/.godot/` est généré et n'est pas commité.

## Conduite (étape 2)

`scenes/principale.tscn` : la voiture sur le sol plat (quadrillage), les caméras, le son moteur et un petit HUD de test.

- `scripts/principale.gd` : boucle. Strox avance par pas fixes de 1 ms, découplés de l'image (accumulateur sur le `delta` de `_process`, plafonné à 100 pas par image). Les commandes sont lues une fois par image et appliquées à chaque pas. Rien d'aléatoire.
- `scenes/voiture.tscn` + `scripts/voiture.gd` : charge `assets/voiture/voiture.glb` (nœuds `Roue0`..`Roue3`, les roues prennent la transform monde de l'extension) ; sans le glb, un repli (boîte + 4 cylindres) est créé par code.
- `scripts/cameras.gd` : les 4 vues du mod (`game/mod/apex-spectate.js`). Le lissage dépend du temps d'image et ne touche que l'affichage.
- `scripts/son_moteur.gd` : boucle `assets/audio/engine_*.wav` (copiés du mod), hauteur et volume de `moteur_son()`, coupure d'allumage atténuée.
- `scripts/sol.gdshader` : quadrillage (traits de 1 m et 10 m, damier de 10 m) calculé en coordonnées monde.

### Touches (physiques : ZQSD marche en AZERTY)

| Action | Clavier | Manette |
|---|---|---|
| Accélérer | W / ↑ | gâchette droite (seuil 30 %) |
| Freiner, reculer | S / ↓ | gâchette gauche |
| Gauche, droite (tout ou rien) | A, D / ←, → | stick gauche (zone morte 25 %), croix |
| Dernier point de passage | R | A (bas) |
| Recommencer | T | Y (haut) |
| Changer de caméra | C | B (droite) |
| Pause | P | Start |

### Caméras (touche C : Poursuite, Large, Embarquée, TV)

- Poursuite : 6,4 m derrière, 2,2 m au-dessus. Large : 14 m, 5,5 m. Regard 0,9 m au-dessus de la voiture ; cap lissé (taux 5), position lissée (taux 10).
- Embarquée : point fixe dans la voiture (`COCKPIT` de `cameras.gd`, à ajuster avec le modèle).
- TV : point fixe 48 m devant, 12 m sur le côté (un côté puis l'autre), 4,5 m en hauteur ; il passe au point suivant quand la voiture s'en éloigne de plus de 75 m.
- Un saut de plus de 30 m en une image (réapparition) replace la caméra d'un coup.

### Capture pour vérification visuelle

`GOOFY_CAPTURE=1` fait accélérer la voiture seule (braquage à droite entre les images 90 et 150) et change de caméra toutes les 60 images (`scripts/outils/capture.gd`). `GOOFY_CARROSSERIE` choisit la carrosserie (`r26`, `mp4_7a`, `laguna`, `calibra`).

```
GOOFY_CAPTURE=1 godot --path godot --write-movie <dossier>/capture.png --fixed-fps 60 --quit-after 240
```

Produit `capture00000000.png`, etc. (images 50, 110, 170 et 230 : une par caméra).

## Circuits (étape 3)

- `scenes/menu.tscn` (scène principale) : « Sol plat », la section « Pistes officielles » (Été 1 à 7, Hiver 1 à 5, Désert 1 à 5 : les fichiers dont l'en-tête porte un environnement), puis « Circuits GoofyTrack » : un bouton par `res://assets/pistes/*.piste` (nom lu dans l'en-tête). Navigation clavier et manette (focus ; la liste défile avec le focus). Échap (ou Retour de la manette) dans une course revient au menu ; la pause n'est plus que sur P / Start. Provisoire, avant l'interface V3.0.
- `scenes/circuit.tscn` + `scripts/circuit.gd` (dérive de `principale.gd`, donc même boucle, conduite, caméras et son) : charge `assets/pistes/<cle>.piste` avec `charger_piste`, pose un `MeshInstance3D` par pièce (`pieces_affichage()`, chaque glb de `assets/circuits/<cle>/<cle>.glb` chargé une fois, maillage retrouvé par son nom), construit le décor avec `DecorCircuit` (le sol quadrillé reste pour Goofy Coaster, qui n'a pas de décor), puis le HUD : nom, chrono `m:ss.mmm` (`numero_pas() × 0,001 s`), points de passage franchis / total, « ARRIVÉE » avec le temps. Le moteur s'arrête à l'arrivée.
- Paramètre `cle` (variable exportée) ; variable d'environnement `GOOFY_CIRCUIT` pour lancer un circuit directement : `GOOFY_CIRCUIT=spa godot --path godot res://scenes/circuit.tscn`.
- Les pistes et glb sont générés (ignorés par git) : `cargo run -p strox-ref --release --bin pistes-godot -- tous` (ou `-- officielles` : une piste officielle dont une pièce manque encore à `goofy-pieces` n'est pas écrite, les identifiants manquants sont affichés), puis `godot --headless --path godot --import`.
- Le décor est construit de façon synchrone (0,4 à 1,2 s) ; à passer sur un thread plus tard.
- Captures : `GOOFY_CIRCUIT=spa GOOFY_CAPTURE=1 godot --path godot res://scenes/circuit.tscn --write-movie <dossier>/c.png --fixed-fps 60 --quit-after 112` (images 50 : poursuite, 100 : large).

## Course (étape 4)

Interface de test (avant l'interface V3.0). `scripts/circuit.gd` porte la course ; les pièces sont dans `scripts/course/`.

- **Départ** : la voiture attend sur la ligne, simulation figée, chrono à 0:00.000. La course démarre à la première commande de conduite (accélérer, freiner, braquer) ; le pas 0 est joué avec cette commande. T / Y recommence (retour en attente) ; R / A réapparaît au dernier point de passage (géré par la simulation).
- **Chrono et secteurs** (`hud_course.gd`, `chrono.gd`) : `m:ss.mmm` (pas × 1 ms), un secteur par point de passage plus le dernier jusqu'à l'arrivée (comme `game/mod/apex-timer.js`). Chaque secteur fini montre son écart au record : vert plus rapide, jaune plus lent, violet meilleur secteur de la session ; gris à venir. L'écart en direct est donné à chaque point de passage (`passages()` de la simulation). Sans record, les secteurs montrent leur durée.
- **Arrivée** : écran « Arrivée — m:ss.mmm », écart au record ou « Nouveau record ». Le replay de la course (enregistré par Strox à chaque pas) est écrit dans `user://replays/<clé>/derniere.gtrp` et, si c'est un record, dans `meilleure.gtrp` (`stockage.gd`). Un replay n'est comparé qu'après `replay_infos` : clé et empreinte de la piste (FNV-1a du `.piste`) doivent être celles de la piste chargée, sinon il est ignoré (un record d'une ancienne version de la piste n'existe plus). Boutons : Recommencer (T / Y), Revoir le replay (V / X), Menu (Échap).
- **Fantôme** (`fantome.gd`) : si un record valide existe, une seconde `SimulationStrox` (même `.piste`) rejoue le record par `pas_replay()`, un pas par pas du joueur, à partir du départ. Voiture de `voiture.tscn` aux matériaux copiés en transparence alpha, sans ombre, sans son, aucune collision avec le joueur (deux simulations séparées). G l'affiche ou le masque.
- **Replay** : la simulation avance par `pas_replay()`. HUD « Replay » (chrono, secteurs comparés au record), P pause, 1 / 2 / 3 vitesse ×0,5 / ×1 / ×2 (le nombre de pas par image change, jamais la durée d'un pas), T / Y recommence la lecture, Échap menu. Au menu, « Revoir le record » est à côté de chaque piste qui en a un valide.
- La simulation reste faite de pas fixes de 1 ms découplés de l'image (hooks `_echelle_temps()` et `_jouer_pas()` de `principale.gd`) ; rien d'aléatoire.
- Actions ajoutées en code (`actions.gd`) : `fantome` (G), `revoir` (V, X de la manette), `vitesse_demi` / `vitesse_normale` / `vitesse_double` (1, 2, 3).

Variables d'environnement : `GOOFY_REPLAY=meilleure|derniere` (lance directement un replay), `GOOFY_REPLAYS=<dossier>` (remplace `user://replays`, pour les tests et captures), `GOOFY_PILOTE=<fichier .cmd>` (joue les commandes du pilote automatique), `GOOFY_ECHELLE_TEMPS=5` (plus de pas par image, plafonné à 100 par image : pratique pour capturer une course entière).

Test sans affichage : `godot --headless --path godot -s res://tests/replays.gd -- target/pilote-strox` (appelé par `strox/godot/verifier.sh`). Pour chaque piste ayant des commandes du pilote : course jouée avec `pas()`, `replay_infos` (même arrivée, mêmes points de passage), rejeu par `jouer_replay` + `pas_replay` sur une nouvelle simulation (même pas d'arrivée au pas près, donc même temps au millième, même état final `etat_octets`), replay d'une autre piste ou tronqué refusé, aller-retour par fichier sous `user://`. Les courses sont coupées à 300 000 pas. Les deux lignes `ERROR` de `jouer_replay` pendant ce test sont les refus attendus.

Captures (exemple : course de Montbéliard avec le pilote, à 5× le temps, record déjà enregistré) :

```
GOOFY_REPLAYS=<dossier> GOOFY_CIRCUIT=montbeliard GOOFY_PILOTE=<fichier>.cmd GOOFY_ECHELLE_TEMPS=5 GOOFY_CAPTURE=1 godot --path godot res://scenes/circuit.tscn --write-movie <dossier>/c.png --fixed-fps 60 --quit-after 1020
```

## Systèmes du mod (étape 5)

Interface de test (avant l'interface V3.0). Les calculs sont dans Strox (`strox/systemes`) ; Godot lit et affiche.

- **HUD de conduite** (`scripts/course/hud_conduite.gd`, créé par `principale.gd`, donc aussi sur le sol plat) : en bas à droite, la surface sous la voiture (« Sable », « Herbe » ; rien sur la route, `surface()`), le rapport engagé dans sa case (N, R, 1 à 7, `moteur_son()["rapport"]`) et le compte-tours de 12 voyants (7 verts, 3 jaunes, 2 rouges, `moteur_son()["voyants"]`), comme `game/mod/apex-gearbox.js`.
- **Son du moteur** (`son_moteur.gd`) : la hauteur, le volume et la coupure d'allumage viennent de `moteur_son()`, que la boîte de vitesses de Strox fait monter dans un rapport, retomber à chaque passage et couper un instant ; le script retient le rapport et compte les passages.
- **Endurance** : la case « Endurance » du menu lance la piste avec `endurance = true` (réglages par défaut du jeu : 5, 5, 5 points, 15 en tout, `REGLAGES_ENDURANCE` de `circuit.gd`). Le HUD montre le carburant (litres / réservoir), l'usure des pneus, et « À sec », « Stands », « Trop vite dans les stands ». T / Y remet le plein. Aucun record, aucun fantôme, aucun replay enregistré en endurance (l'écran d'arrivée le dit).
- **Fantôme solide** (touche O) : le fantôme (seconde simulation qui rejoue le record) devient un obstacle de la simulation du joueur : à chaque pas, sa pose et sa vitesse (déduite du pas joué) sont données par `mettre_a_jour_obstacle` (`fantome.gd`, `pousser_obstacle`). Il faut un record. La course ne compte alors pas pour les records (ni record, ni dernier replay, ni meilleurs secteurs) ; le bas de l'écran l'affiche. Un flash rouge discret marque chaque contact (`contacts()`). Indisponible en endurance et en replay.
- Touche ajoutée en code (`actions.gd`) : `solide` (O).

Test sans affichage : `godot --headless --path godot -s res://tests/systemes.gd -- target/pilote-strox` (appelé par `strox/godot/verifier.sh`) : (a) sur forest, un parcours (pilote automatique, sinon tout droit puis braquage) mène dans le sable, `surface()` vaut « sable », puis rejeu identique (`etat_octets`) ; (b) sur spa, 10 s à fond : le rapport monte de 1 à 4 au moins, les voyants varient ; (c) l'endurance fait baisser le carburant et user les pneus ; (d) deux simulations, chacune obstacle de l'autre, se percutent (`contacts() > 0`), deux exécutions identiques donnent le même état.

Captures : `GOOFY_CIRCUIT=spa GOOFY_CAPTURE=1 godot --path godot res://scenes/circuit.tscn --write-movie <dossier>/c.png --fixed-fps 60 --quit-after 112` ; en endurance, `GOOFY_ENDURANCE=1` (variable d'environnement de `circuit.gd`) a le même effet que la case du menu.
