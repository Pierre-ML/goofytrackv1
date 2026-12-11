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
- `passage` : points de passage, arrivée, réapparition (boîtes orientées, constantes mesurées sur l'original).
- `appliquer_coque` : la coque de la voiture depuis le maillage `Collision`.

Les valeurs et le comportement sont ceux mesurés sur le moteur d'origine (voir `strox/wasm/README.md`) ; rien n'est
changé par rapport à l'ancien code de `strox-wasm`.

```
cargo test -p strox-course
```
