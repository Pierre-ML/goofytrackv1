// Strox, moteur physique de GoofyTrack.
// Copyright (c) 2026 Pierre Mouilleseaux Lhuillier (Shyn), développeur principal.
// Libre d'utilisation et de modification, à condition de citer le développeur principal : voir strox/LICENSE
// (et strox/AUTRES-LICENCES.md pour le code de Bullet et de musl porté ici).

//! Strox dans le jeu : la même interface que le module physique d'origine (`goofytrack_physics.wasm`),
//! pour que le worker du jeu (`simulation_worker.bundle.js`) puisse l'utiliser sans changement.
//!
//! Le worker appelle 8 fonctions (voir `strox/ref/APPELS.md` §1) : `malloc`, `free`,
//! `initializeCarCollisionShape`, `addTrackPartConfiguration`, `createCarModel`, `updateCarModel`,
//! `deleteCarModel` et `testDeterminism`. Ce crate les reproduit au-dessus du moteur [`strox`] et de la
//! logique de course [`strox_course`] :
//!
//! - [`Moteur`] : la partie Rust, une couche fine au-dessus de `strox-course`, appelable en natif (les
//!   comparaisons de `strox-ref` l'utilisent directement) ;
//! - `abi` (compilé seulement pour `wasm32`) : les fonctions exportées, aux noms et aux types du
//!   module d'origine, plus `stroxCorps` pour le mod ;
//! - [`etat`] : l'écriture de l'état de 227 octets ;
//! - [`lire_pieces`] : le décodage du tampon des pièces (19 octets par pièce) ;
//! - [`passage`], [`Course`], [`PiecePosee`], [`orientation`]… : ré-exportés de `strox-course`.
//!
//! Ce que le module d'origine fait autour de la physique (pose des pièces, montagne, plan `y = 0`,
//! compteur de pas, détecteurs, réapparition) est dans `strox-course` ; [`Moteur`] y ajoute le miroir du
//! châssis du mod et l'état de 227 octets.

pub mod etat;

#[cfg(target_arch = "wasm32")]
mod abi;

use std::collections::BTreeMap;

use strox::{Commandes, Piste, Quat, Reglages, Simulation, Vec3};
// ré-exportés pour strox-ref (convertisseur et tests des fichiers de piste de Godot)
pub use strox_course::{Catalogue, SimulationCourse, appliquer_coque, fichier};

pub use strox_course::{Course, Detecteur, DetecteurPose, ORIENTATIONS, PiecePosee, TAILLE_TUILE, orientation, passage};

/// Taille d'une entrée du tampon des pièces passé à `createCarModel` (octets).
pub const OCTETS_PAR_PIECE: usize = 19;

/// Décode le tampon des pièces (19 octets par pièce, petit-boutiste, APPELS.md §1.4).
pub fn lire_pieces(octets: &[u8]) -> Vec<PiecePosee> {
    let i32_a = |o: &[u8], a: usize| i32::from_le_bytes([o[a], o[a + 1], o[a + 2], o[a + 3]]);
    octets
        .chunks_exact(OCTETS_PAR_PIECE)
        .map(|o| PiecePosee { id: o[0], tuile: [i32_a(o, 1), i32_a(o, 5), i32_a(o, 9)], rotation: o[13], axe: o[14], ordre: i32_a(o, 15) })
        .collect()
}

/// Une voiture : la simulation de course de `strox-course` et le miroir de son châssis pour le mod.
pub struct Voiture {
    base: SimulationCourse,
    /// Copie des vitesses du châssis, lisible et modifiable par le JS du mod entre deux pas
    /// (voir [`Voiture::miroir`]). Boîte : son adresse ne change pas.
    miroir: Box<[f32; TAILLE_MIROIR]>,
}

/// Nombre de flottants du miroir du châssis : vitesse linéaire (3), vitesse angulaire (3), masse
/// inverse, inertie inverse locale en y.
pub const TAILLE_MIROIR: usize = 8;

impl Voiture {
    /// Nombre de pas joués.
    pub fn frames(&self) -> u32 {
        self.base.frames()
    }

    pub fn simulation(&self) -> &Simulation {
        self.base.simulation()
    }

    pub fn course(&self) -> &Course {
        self.base.course()
    }

    /// Miroir du châssis après le dernier pas : `[vx, vy, vz, wx, wy, wz, 1/m, inertie inverse locale y]`.
    /// Ce que le JS y écrit (les six vitesses) est repris par le châssis au début du pas suivant : c'est
    /// l'équivalent, pour Strox, des lectures et écritures du mod dans la mémoire du `btRigidBody`.
    pub fn miroir(&self) -> &[f32; TAILLE_MIROIR] {
        &self.miroir
    }

    pub fn miroir_mut(&mut self) -> &mut [f32; TAILLE_MIROIR] {
        &mut self.miroir
    }

    fn ecrire_miroir(&mut self) {
        let c = self.base.simulation().corps();
        *self.miroir = [
            c.vitesse.x,
            c.vitesse.y,
            c.vitesse.z,
            c.vitesse_angulaire.x,
            c.vitesse_angulaire.y,
            c.vitesse_angulaire.z,
            c.masse_inverse,
            c.inertie_inverse_locale.y,
        ];
    }

    fn lire_miroir(&mut self) {
        let m = *self.miroir;
        let c = self.base.simulation_mut().corps_mut();
        (c.vitesse.x, c.vitesse.y, c.vitesse.z) = (m[0], m[1], m[2]);
        (c.vitesse_angulaire.x, c.vitesse_angulaire.y, c.vitesse_angulaire.z) = (m[3], m[4], m[5]);
    }

    /// Un pas de 1 ms, comme `updateCarModel` : le miroir est repris par le châssis, la course joue le pas
    /// (réapparition, physique, compteur, détecteurs), puis le miroir est relu. Renvoie l'état de la physique.
    pub fn pas(&mut self, commandes: Commandes) -> strox::Etat {
        self.lire_miroir();
        let etat = self.base.pas(commandes);
        self.ecrire_miroir();
        etat
    }
}

/// L'équivalent du module d'origine : la forme de la coque, les types de pièce, les voitures.
pub struct Moteur {
    reglages: Reglages,
    catalogue: Catalogue,
    voitures: BTreeMap<u32, Voiture>,
}

impl Default for Moteur {
    fn default() -> Self {
        Self::nouveau()
    }
}

impl Moteur {
    pub fn nouveau() -> Moteur {
        Moteur { reglages: Reglages::default(), catalogue: Catalogue::nouveau(), voitures: BTreeMap::new() }
    }

    /// `initializeCarCollisionShape` : les sommets du maillage `Collision` de la voiture (9 flottants
    /// par triangle), décalés de `decalage_masse` en y, sont les points de l'enveloppe convexe (voir
    /// [`strox_course::appliquer_coque`]).
    pub fn initialiser_coque(&mut self, decalage_masse: f32, sommets: &[f32]) {
        appliquer_coque(&mut self.reglages, decalage_masse, sommets);
    }

    /// `addTrackPartConfiguration` : maillage d'un type de pièce et son détecteur. Le décalage de départ
    /// sert au JS (`getStartTransform`), pas au moteur.
    pub fn ajouter_configuration(&mut self, id: u32, sommets: &[f32], detecteur: Option<Detecteur>, depart: Option<Vec3>) {
        let _ = depart;
        self.catalogue.ajouter(id, sommets, detecteur);
    }

    /// `createCarModel` : construit le monde de la voiture `id` (pièces, montagne, plan `y = 0`) et la pose
    /// au départ. Une voiture du même identifiant est remplacée.
    pub fn creer_voiture(&mut self, id: u32, montagne: &[f32], decalage_montagne: Vec3, pieces: &[u8], position: Vec3, rotation: Quat) {
        let pieces = lire_pieces(pieces);
        let base = SimulationCourse::nouvelle(&mut self.catalogue, self.reglages.clone(), &pieces, montagne, decalage_montagne, position, rotation);
        let mut voiture = Voiture { base, miroir: Box::new([0.0; TAILLE_MIROIR]) };
        voiture.ecrire_miroir();
        self.voitures.insert(id, voiture);
    }

    /// Une course neuve (détecteurs posés, rien de franchi) pour le tampon de pièces `pieces`, sans
    /// voiture : sert à rejouer la détection sur une trajectoire venue d'ailleurs.
    pub fn nouvelle_course(&self, pieces: &[u8]) -> Course {
        self.catalogue.nouvelle_course(&lire_pieces(pieces))
    }

    /// `updateCarModel` : un pas pour la voiture `id`, puis l'état écrit dans `sortie` (227 octets au
    /// plus, identifiant de la voiture compris). Renvoie le nombre d'octets écrits (0 si la voiture
    /// n'existe pas).
    pub fn mettre_a_jour(&mut self, id: u32, commandes: Commandes, sortie: &mut [u8]) -> usize {
        let Some(v) = self.voitures.get_mut(&id) else { return 0 };
        let etat = v.pas(commandes);
        etat::ecrire(sortie, id, v, &etat, commandes)
    }

    /// `deleteCarModel`.
    pub fn supprimer_voiture(&mut self, id: u32) {
        self.voitures.remove(&id);
    }

    pub fn voiture(&self, id: u32) -> Option<&Voiture> {
        self.voitures.get(&id)
    }

    pub fn voiture_mut(&mut self, id: u32) -> Option<&mut Voiture> {
        self.voitures.get_mut(&id)
    }

    /// `testDeterminism` : deux simulations identiques (sol plat, accélération puis virage) doivent
    /// donner des états identiques au bit près, et la voiture doit avoir avancé.
    pub fn tester_determinisme(&self) -> bool {
        let course = || {
            let mut piste = Piste::nouvelle();
            piste.ajouter_sol(0.0, 1.0);
            let mut sim = Simulation::avec_reglages(piste, [0.0, 0.35, 0.0], [0.0, 0.0, 0.0, 1.0], self.reglages.clone());
            let mut bits = Vec::new();
            for k in 0..1500 {
                let e = sim.pas(Commandes { haut: true, gauche: k >= 800, ..Default::default() });
                bits.extend(e.position.iter().chain(&e.rotation).map(|v| v.to_bits()));
                bits.push(e.vitesse_kmh.to_bits());
            }
            (bits, sim.etat().vitesse_kmh)
        };
        let (a, va) = course();
        let (b, _) = course();
        a == b && va > 30.0
    }
}

#[cfg(test)]
mod tests;
