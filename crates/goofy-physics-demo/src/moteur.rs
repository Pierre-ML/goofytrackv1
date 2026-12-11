//! Les deux moteurs derrière une même interface : `goofy-physics` (Rust) et le wasm d'origine.

use std::path::Path;

use anyhow::Result;
use goofy_physics::{Commandes, Piste, Simulation, Vec3};
use goofy_physics_ref::Banc;

/// Ce que la démo lit de l'état d'une voiture, quel que soit le moteur.
#[derive(Clone, Debug, Default)]
pub struct Etat {
    pub pas: u32,
    pub position: Vec3,
    pub rotation: [f32; 4],
    pub vitesse_kmh: f32,
    /// rad, positif à gauche (même signe dans les deux moteurs).
    pub braquage: f32,
    pub contacts: [bool; 4],
    pub suspension: [f32; 4],
    /// Seul le moteur d'origine connaît les points de passage et l'arrivée.
    pub points_passage: Option<u16>,
    pub arrivee_ms: Option<u32>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Nom {
    Rust,
    Original,
}

impl Nom {
    pub fn autre(self) -> Nom {
        match self {
            Nom::Rust => Nom::Original,
            Nom::Original => Nom::Rust,
        }
    }

    pub fn libelle(self) -> &'static str {
        match self {
            Nom::Rust => "Rust (goofy-physics)",
            Nom::Original => "Original (wasm Bullet)",
        }
    }
}

pub enum Moteur {
    Rust(Box<Simulation>),
    Original(Box<Banc>),
}

impl Moteur {
    /// Nouvelle voiture au départ.
    pub fn nouveau(nom: Nom, piste: &Piste, depart: (Vec3, [f32; 4]), wasm: &Path, code: &str) -> Result<Moteur> {
        Ok(match nom {
            Nom::Rust => Moteur::Rust(Box::new(Simulation::nouvelle(piste.clone(), depart.0, depart.1))),
            Nom::Original => Moteur::Original(Box::new(Banc::nouveau(wasm, code)?)),
        })
    }

    /// Un pas de 1 ms.
    pub fn pas(&mut self, c: Commandes) -> Result<Etat> {
        Ok(match self {
            Moteur::Rust(s) => {
                let e = s.pas(c);
                Etat {
                    pas: e.pas,
                    position: e.position,
                    rotation: e.rotation,
                    vitesse_kmh: e.vitesse_kmh,
                    braquage: e.braquage,
                    contacts: e.contacts,
                    suspension: e.suspension,
                    points_passage: None,
                    arrivee_ms: None,
                }
            }
            Moteur::Original(b) => {
                let e = b.pas(goofy_physics_ref::Commandes { up: c.haut, right: c.droite, down: c.bas, left: c.gauche, reset: c.reset })?;
                Etat {
                    pas: e.frames,
                    position: e.position,
                    rotation: e.quaternion,
                    vitesse_kmh: e.speed_kmh,
                    braquage: e.steering,
                    contacts: [0, 1, 2, 3].map(|i| e.wheel_contacts[i].is_some()),
                    suspension: e.wheel_suspension_lengths,
                    points_passage: Some(e.next_checkpoint_index),
                    arrivee_ms: e.finish_frames,
                }
            }
        })
    }
}
