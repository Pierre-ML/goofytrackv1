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
