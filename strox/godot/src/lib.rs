//! Strox dans Godot : une couche fine au-dessus de `strox`.
//!
//! - `sol_plat` : la piste d'essai, la sérialisation de l'état et le scénario de test, **sans** dépendance
//!   à Godot (utilisés tels quels par le binaire de référence et par l'extension) ;
//! - `extension` : la classe Godot `SimulationStrox` ;
//! - `decor` : la classe Godot `DecorCircuit` (les décors générés par `goofy-logic`).

pub mod decor;
pub mod extension;
pub mod rendu;
pub mod sol_plat;
