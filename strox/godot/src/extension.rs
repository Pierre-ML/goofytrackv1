//! La classe Godot `SimulationStrox` : une couche fine sur `strox::Simulation`.

use godot::prelude::*;
use strox::{Commandes, Etat, Simulation};

use crate::sol_plat::{etat_en_octets, simulation_sol_plat};

struct ExtensionStrox;

#[gdextension]
unsafe impl ExtensionLibrary for ExtensionStrox {}

/// Une voiture Strox. Un appel à `pas` avance la simulation d'exactement 1 ms.
#[derive(GodotClass)]
#[class(init, base=RefCounted)]
struct SimulationStrox {
    sim: Option<Simulation>,
    etat: Etat,
    base: Base<RefCounted>,
}

#[godot_api]
impl SimulationStrox {
    /// Pose une voiture au départ du sol plat (même piste et même pose que les tests de Strox).
    #[func]
    fn creer_sol_plat(&mut self) {
        let sim = simulation_sol_plat();
        self.etat = sim.etat();
        self.sim = Some(sim);
    }

    /// Avance d'un pas de 1 ms avec ces commandes. Sans effet si aucune voiture n'a été créée.
    #[func]
    fn pas(&mut self, haut: bool, droite: bool, bas: bool, gauche: bool, reset: bool) {
        if let Some(sim) = self.sim.as_mut() {
            self.etat = sim.pas(Commandes { haut, droite, bas, gauche, reset });
        }
    }

    /// Position du centre de masse (repère Godot : y vers le haut).
    #[func]
    fn position(&self) -> Vector3 {
        let p = self.etat.position;
        Vector3::new(p[0], p[1], p[2])
    }

    /// Orientation de la caisse.
    #[func]
    fn rotation(&self) -> Quaternion {
        let r = self.etat.rotation;
        Quaternion::new(r[0], r[1], r[2], r[3])
    }

    #[func]
    fn vitesse_kmh(&self) -> f32 {
        self.etat.vitesse_kmh
    }

    /// Nombre de pas joués depuis la création.
    #[func]
    fn numero_pas(&self) -> i64 {
        i64::from(self.etat.pas)
    }

    /// Tous les champs de l'état, bit à bit, en little-endian (voir `sol_plat::etat_en_octets`).
    #[func]
    fn etat_octets(&self) -> PackedByteArray {
        PackedByteArray::from(etat_en_octets(&self.etat).as_slice())
    }
}
