//! Génération des modèles du mod GoofyTrack : le modèle 3D de la voiture (`car.glb`) et les motifs de livrée
//! (SVG). Port en Rust des anciens `sources/build_car.js`, `sources/meshlib.js` et `sources/build_patterns.js`, avec la
//! même sortie, octet pour octet.

mod car;
mod glb;
mod js;
mod mesh;
mod patterns;

use anyhow::Result;
use std::path::Path;

/// Reconstruit le modèle F1 `car.glb` à partir du car.glb d'origine.
///
/// - `assets` : le dossier `assets/` (pour `models/calibra.bin` et `models/laguna.bin`) ;
/// - `original_car_glb` : la copie d'origine `game/base/models/car.glb` ;
/// - `out_glb` : le car.glb produit (son dossier est créé au besoin).
pub fn build_car(assets: &Path, original_car_glb: &Path, out_glb: &Path) -> Result<()> {
    car::build_car(assets, original_car_glb, out_glb)
}

/// Écrit dans `out_dir` (le dossier `images` de la sortie) les motifs de livrée `pattern_<nom>.svg`.
///
/// L'icône GoofyTrack que dessinent certains motifs (`assets/images/goofytrack_icon.svg`) est embarquée à la
/// compilation, d'où l'absence de dossier `assets` dans la signature.
pub fn build_patterns(out_dir: &Path) -> Result<()> {
    patterns::build_patterns(out_dir)
}

/// Construit la voiture pour Godot (`godot/assets/voiture/voiture.glb`), sans le car.glb d'origine : maillages du
/// mod, pneus générés, matériaux PBR. Nœuds `Carrosserie` et `Roue0`..`Roue3`, repère du centre de masse de Strox
/// (voir `car/godot.rs`).
pub fn build_car_godot(assets: &Path, out_glb: &Path) -> Result<()> {
    car::build_car_godot(assets, out_glb)
}
