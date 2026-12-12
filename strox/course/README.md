# strox-course

La logique de course au-dessus du moteur [`strox`](../moteur), sans interface : utilisable en natif, sans wasm.
`strox-wasm` (le module du jeu actuel) et la GDExtension de Godot s'appuient dessus. Ne dépend que de `strox`.

- `Catalogue` : les types de pièce (maillage de collision, détecteur) ; construit la piste d'une voiture (pièces posées
  à tuile × 5 m, une des 24 `ORIENTATIONS`, puis la montagne, puis le sol `y = 0`) et ses détecteurs.
- `SimulationCourse` : une voiture sur sa piste.
  - `SimulationCourse::nouvelle(&mut catalogue, reglages, &pieces, montagne, decalage, position, rotation)` ;
  - `pas(Commandes)` : 1 ms, avec la réapparition (front montant de `reset`, après un point de passage), le
    compteur de pas et les détecteurs ;
  - `etat()` (`strox::Etat`), `prochain_point()` (`nextCheckpointIndex`), `pas_arrivee()` (`finishFrames`),
    `course()`, `frames()`, `simulation_mut()` (vitesses du châssis entre deux pas).
  `passages()` : pour chaque point de passage franchi, dans l'ordre, la valeur de `frames` à son franchissement (sans l'arrivée) ; ajout pur, rien d'autre ne change.
- `replay` : une course enregistrée (`Replay { cle_piste, empreinte_piste, commandes, pas_arrivee, passages }`). Strox est déterministe : les mêmes commandes sur la même piste redonnent la même course au bit près (testé sur Spa). `en_octets` / `depuis_octets` : en-tête `GTRP`, version `u16` = 1, clé, empreinte, arrivée, passages, puis les commandes en plages (nombre de pas `u32` + octet : bits 1 haut, 2 droite, 4 bas, 8 gauche, 16 reset), petit-boutiste ; un fichier tronqué, d'une autre version, avec des octets en trop ou de plus de 10 millions de pas est refusé. `empreinte(octets)` : FNV-1a 64 bits du fichier `.piste`, pour refuser un replay sur une autre piste.
- `passage` : points de passage, arrivée, réapparition (boîtes orientées, constantes mesurées sur l'original).
- `appliquer_coque` : la coque de la voiture depuis le maillage `Collision`.
- `fichier` : le fichier de piste de Godot (`.piste`, binaire petit-boutiste, en-tête `GTPISTE` + version `u16`, version 3 : le sable des routes du mod (tableaux de `sand_add_part`, f64 tels quels) après l'environnement du terrain `ete`/`hiver`/`desert` ou vide (version 2) ; les versions 1 et 2 restent lisibles).
  `lire` / `ecrire` (`PisteFichier` : types de pièce avec maillage de collision, détecteur, décalage de départ, frottement,
  marge et maillage d'affichage ; pièces posées ; sol) et `SimulationCourse::depuis_fichier`, qui construit la même
  piste que `Catalogue::piste` (mêmes triangles, poses et marges, même ordre d'ajout), sans montagne ni code d'export de
  PolyTrack. `ordre` d'une pièce = ordre du point de passage (type à détecteur) ou ordre de départ (type à décalage de
  départ) ; la voiture apparaît sur le départ de plus grand ordre. Le format est décrit dans l'en-tête de `fichier.rs`.
  `cargo run -p strox-ref --release --bin pistes-godot` écrit `godot/assets/pistes/<cle>.piste` pour les pistes du mod et les 17 pistes officielles (placement lu dans les `.track`, pièces de `goofy-pieces`).

Les valeurs et le comportement sont ceux mesurés sur le moteur d'origine (voir `strox/wasm/README.md`) ; rien n'est
changé par rapport à l'ancien code de `strox-wasm`.

```
cargo test -p strox-course
```
