//! Pièces des pistes officielles de PolyTrack refaites pour Godot, une famille de forme par fichier
//! (inventaire : docs/GODOT-PISTES.md, « Pistes officielles de PolyTrack »). Même règle que les pièces
//! de Killer Loop : mêmes dimensions que l'origine, géométrie écrite ici, aucun triangle copié.

use crate::{Materiau, Triangle};

pub mod blocs;
pub mod pentes;
pub mod portiques_releves;
pub mod routes;

/// Une famille : ses identifiants et ses fonctions (chacune rend `None` / vide hors de ses identifiants).
pub struct Famille {
    pub ids: &'static [u32],
    /// Nom du maillage d'affichage (unique dans pieces.glb).
    pub nom: fn(u32) -> Option<&'static str>,
    /// Triangles de collision avec leur matériau d'affichage, repère de la pièce.
    pub solide: fn(u32) -> Option<Vec<(Materiau, Triangle)>>,
    /// Décors d'affichage seulement (hors collision).
    pub decor: fn(u32) -> Vec<(Materiau, Triangle)>,
    /// Genre (0 point de passage, 1 arrivée), centre, taille.
    pub detecteur: fn(u32) -> Option<(i32, [f32; 3], [f32; 3])>,
    /// Décalage de départ de la voiture.
    pub depart: fn(u32) -> Option<[f32; 3]>,
}

pub const FAMILLES: [Famille; 4] = [routes::FAMILLE, pentes::FAMILLE, blocs::FAMILLE, portiques_releves::FAMILLE];

/// La famille qui fait la pièce `id`.
pub fn famille(id: u32) -> Option<&'static Famille> {
    FAMILLES.iter().find(|f| f.ids.contains(&id))
}
