//! API Rust sûre de goofy-logic, pour la GDExtension de Godot (et tout appelant natif).
//!
//! Le jeu appelle les fonctions `extern "C"` de ces modules à travers du wasm, avec des pointeurs bruts et un état
//! statique ; ici les mêmes calculs sont offerts sans `unsafe` et sans état global partagé : chaque sable, boîte de
//! vitesses ou obstacle est une valeur que l'appelant possède. Aucun calcul n'est refait : chaque fonction appelle celle
//! du jeu, donc les résultats sont ceux du jeu au bit près (les fonctions mathématiques natives sont celles de
//! [`crate::v8`], voir `js.rs`). Le README du crate dit, fonction par fonction, quand les appeler dans le pas de 1 ms.

pub mod boite;
pub mod collisions;
pub mod endurance;
pub mod sable;

pub use boite::{BoiteDeVitesses, SonMoteur};
pub use collisions::{
    avance, decalage_horloge, direction_voiture, distance3, placer, vitesse_et_rotation, Obstacle, Pose, ReponseContact, Sonde,
};
pub use endurance::{Commandes, LimitesEndurance, ReglagesEndurance};
pub use sable::{controles_sable, filtrer_commandes_sable, Sable, Surface, SABLE_FREIN, SABLE_GAZ};
