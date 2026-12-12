// Strox, moteur physique de GoofyTrack.
// Copyright (c) 2026 Pierre Mouilleseaux Lhuillier (Shyn), développeur principal.
// Libre d'utilisation et de modification, à condition de citer le développeur principal : voir strox/LICENSE
// (et strox/AUTRES-LICENCES.md pour le code de Bullet et de musl porté ici).

//! La logique de course au-dessus du moteur [`strox`], sans aucune interface : ni wasm, ni Godot.
//! `strox-wasm` (le module du jeu actuel) et la future GDExtension s'appuient dessus.
//!
//! Ce que le module physique d'origine fait autour de la physique, et que ce crate refait :
//!
//! - pose des pièces ([`Catalogue`]) : position = tuile × 5 m, rotation = l'une des 24 orientations, une
//!   pièce par objet de collision, puis la montagne (repère local + `mountainOffset`, marge 0,02), puis le
//!   plan `y = 0` ; un monde par voiture ;
//! - compteur de pas (`frames`, 1 au premier appel, continue après l'arrivée) ;
//! - détecteurs ([`passage`]) : boîte de la voiture (centre (0 ; 0,48 ; −0,15) dans le repère du centre de
//!   masse, demi-côtés (0,89 ; 0,22 ; 1,8)) contre la boîte du détecteur de la pièce (demi-côtés = taille / 2),
//!   testées après chaque pas sur la position et l'orientation publiées ;
//! - fichier de piste de Godot ([`fichier`], [`SimulationCourse::depuis_fichier`]) : les mêmes pièces sans le
//!   code d'export de PolyTrack, et sans montagne ;
//! - réapparition (`reset`, sur le front montant) : au dernier point de passage franchi (pièce +
//!   rotation de la pièce · (0 ; 0,35 ; −1,35), orientation de la pièce) ; la voiture est replacée immobile
//!   puis le pas se joue normalement.
//!
//! Utilisation : un [`Catalogue`] reçoit les types de pièce, puis [`SimulationCourse::nouvelle`] construit
//! une voiture sur une piste ; [`SimulationCourse::pas`] joue 1 ms avec des [`Commandes`] ;
//! [`SimulationCourse::etat`] (la physique) et [`SimulationCourse::course`] (index du prochain point de
//! passage, pas d'arrivée) donnent l'état ; [`SimulationCourse::passages`] donne le pas de chaque point franchi ;
//! [`replay`] enregistre et rejoue une course (commandes + vérification de la piste).

pub mod fichier;
pub mod passage;
pub mod replay;

use std::collections::HashMap;

use strox::{Commandes, Etat, MaillagePiece, Piste, Quat, Reglages, Simulation, Vec3};

pub use passage::{Course, DetecteurPose};

/// Taille d'une tuile de piste (m).
pub const TAILLE_TUILE: f64 = 5.0;

/// Les 24 orientations d'une pièce, `[axe][rotation]`, valeurs du jeu (table `eo` du worker, reprise
/// de polysim), en double comme dans le JS ; le moteur les reçoit arrondies en `f32`.
#[allow(clippy::excessive_precision, clippy::approx_constant)]
pub const ORIENTATIONS: [[[f64; 4]; 4]; 6] = [
    [[0.0, 0.0, 0.0, 1.0], [0.0, 0.7071067811865475, 0.0, 0.7071067811865476], [0.0, 1.0, 0.0, 0.0], [0.0, 0.7071067811865476, 0.0, -0.7071067811865475]],
    [[0.0, 0.0, 1.0, 0.0], [0.7071067811865475, 0.0, 0.7071067811865476, 0.0], [1.0, 0.0, 0.0, 0.0], [0.7071067811865476, 0.0, -0.7071067811865475, 0.0]],
    [[0.0, 0.0, -0.7071067811865477, 0.7071067811865475], [0.5, 0.5, -0.5, 0.5], [0.7071067811865475, 0.7071067811865477, 0.0, 0.0], [0.5, 0.5, 0.5, -0.5]],
    [[0.0, 0.0, 0.7071067811865475, 0.7071067811865476], [0.5, -0.5, 0.5, 0.5], [0.7071067811865476, -0.7071067811865475, 0.0, 0.0], [0.5, -0.5, -0.5, -0.5]],
    [[0.7071067811865475, 0.0, 0.0, 0.7071067811865476], [0.5, 0.5, 0.5, 0.5], [0.0, 0.7071067811865476, 0.7071067811865475, 0.0], [-0.5, 0.5, 0.5, -0.5]],
    [[-0.7071067811865477, 0.0, 0.0, 0.7071067811865475], [-0.5, -0.5, 0.5, 0.5], [0.0, -0.7071067811865475, 0.7071067811865477, 0.0], [0.5, -0.5, 0.5, -0.5]],
];

/// Orientation d'une pièce en `f32` ; identité si l'axe ou la rotation sont hors table.
pub fn orientation(axe: u8, rotation: u8) -> Quat {
    ORIENTATIONS
        .get(axe as usize)
        .and_then(|a| a.get(rotation as usize))
        .map_or([0.0, 0.0, 0.0, 1.0], |q| q.map(|v| v as f32))
}

/// Détecteur d'une pièce, tel que `addTrackPartConfiguration` le reçoit (repère de la pièce).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Detecteur {
    /// 0 : point de passage, 1 : arrivée.
    pub genre: i32,
    pub centre: Vec3,
    /// Tailles (côtés entiers) de la boîte.
    pub taille: Vec3,
}

/// Un type de pièce : son maillage de collision et son détecteur.
struct Configuration {
    /// Sommets reçus (9 flottants par triangle, repère de la pièce).
    sommets: Vec<f32>,
    /// Maillage préparé à la première pose (grille, ordre de la BVH), partagé ensuite.
    maillage: Option<MaillagePiece>,
    detecteur: Option<Detecteur>,
}

impl Configuration {
    fn maillage(&mut self) -> &MaillagePiece {
        let sommets = &self.sommets;
        self.maillage.get_or_insert_with(|| MaillagePiece::nouveau(&triangles(sommets)))
    }
}

/// Triangles d'une liste de sommets (9 flottants par triangle).
fn triangles(sommets: &[f32]) -> Vec<[Vec3; 3]> {
    sommets.chunks_exact(9).map(|t| [[t[0], t[1], t[2]], [t[3], t[4], t[5]], [t[6], t[7], t[8]]]).collect()
}

/// Une pièce posée sur la piste.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PiecePosee {
    pub id: u8,
    pub tuile: [i32; 3],
    pub rotation: u8,
    pub axe: u8,
    /// Ordre du point de passage, −1 s'il n'y en a pas.
    pub ordre: i32,
}

impl PiecePosee {
    /// Origine de l'objet de collision : tuile × 5 m.
    pub fn position(&self) -> Vec3 {
        self.tuile.map(|t| (f64::from(t) * TAILLE_TUILE) as f32)
    }

    pub fn orientation(&self) -> Quat {
        orientation(self.axe, self.rotation)
    }
}

/// Remplace les points de la coque de `reglages` par les sommets du maillage `Collision` de la voiture
/// (9 flottants par triangle), décalés de `decalage_masse` en y (`initializeCarCollisionShape`). Les
/// réglages mesurés gardent leurs points si le maillage n'a pas 48 sommets (ils sont identiques à ceux
/// du jeu, voir `strox::coque`).
pub fn appliquer_coque(reglages: &mut Reglages, decalage_masse: f32, sommets: &[f32]) {
    if sommets.len() == 3 * strox::coque::POINTS_COQUE.len() {
        reglages.points_coque = sommets.chunks_exact(3).map(|p| [p[0], p[1] + decalage_masse, p[2]]).collect();
    }
}

/// Les types de pièce connus (maillage de collision et détecteur), partagés par toutes les voitures.
#[derive(Default)]
pub struct Catalogue {
    configurations: HashMap<u8, Configuration>,
}

impl Catalogue {
    pub fn nouveau() -> Catalogue {
        Catalogue::default()
    }

    /// `addTrackPartConfiguration` : maillage d'un type de pièce (9 flottants par triangle, repère de la
    /// pièce) et son détecteur. Un identifiant hors de 0..=255 est ignoré ; un type déjà connu est remplacé.
    pub fn ajouter(&mut self, id: u32, sommets: &[f32], detecteur: Option<Detecteur>) {
        let Ok(id) = u8::try_from(id) else { return };
        self.configurations.insert(id, Configuration { sommets: sommets.to_vec(), maillage: None, detecteur });
    }

    /// Construit la piste d'une voiture : une pièce = un objet de collision (maillage du type partagé),
    /// puis la montagne (repère local, `decalage_montagne`, marge 0,02) si elle n'est pas vide, puis le
    /// plan `y = 0`. Les pièces d'un type inconnu sont sautées.
    pub fn piste(&mut self, pieces: &[PiecePosee], montagne: &[f32], decalage_montagne: Vec3) -> Piste {
        let mut piste = Piste::nouvelle();
        for p in pieces {
            let Some(conf) = self.configurations.get_mut(&p.id) else { continue };
            piste.ajouter_maillage(conf.maillage(), p.position(), p.orientation(), 1.0, strox::piste::MARGE_TRIANGLES);
        }
        if !montagne.is_empty() {
            piste.ajouter_piece_avec_marge(&triangles(montagne), decalage_montagne, [0.0, 0.0, 0.0, 1.0], 1.0, strox::piste::MARGE_MONTAGNE);
        }
        piste.ajouter_sol(0.0, 1.0);
        piste
    }

    /// Les détecteurs des pièces posées, dans l'ordre de la liste.
    pub fn detecteurs(&self, pieces: &[PiecePosee]) -> Vec<DetecteurPose> {
        pieces
            .iter()
            .filter_map(|p| {
                let d = self.configurations.get(&p.id)?.detecteur?;
                Some(DetecteurPose::nouveau(&d, p.ordre, p.position(), p.orientation()))
            })
            .collect()
    }

    /// Une course neuve (détecteurs posés, rien de franchi), sans voiture : sert à rejouer la détection
    /// sur une trajectoire venue d'ailleurs.
    pub fn nouvelle_course(&self, pieces: &[PiecePosee]) -> Course {
        Course::nouvelle(self.detecteurs(pieces))
    }
}

/// Une voiture sur sa piste : sa simulation (son propre monde), le compteur de pas et la course.
pub struct SimulationCourse {
    sim: Simulation,
    frames: u32,
    course: Course,
    reset_precedent: bool,
}

impl SimulationCourse {
    /// Construit le monde de la voiture (pièces, montagne, plan `y = 0`) et la pose au départ
    /// (`position` du centre de masse, `rotation`), avec les réglages donnés.
    pub fn nouvelle(
        catalogue: &mut Catalogue,
        reglages: Reglages,
        pieces: &[PiecePosee],
        montagne: &[f32],
        decalage_montagne: Vec3,
        position: Vec3,
        rotation: Quat,
    ) -> SimulationCourse {
        let piste = catalogue.piste(pieces, montagne, decalage_montagne);
        let detecteurs = catalogue.detecteurs(pieces);
        let sim = Simulation::avec_reglages(piste, position, rotation, reglages);
        SimulationCourse { sim, frames: 0, course: Course::nouvelle(detecteurs), reset_precedent: false }
    }

    /// Nombre de pas joués.
    pub fn frames(&self) -> u32 {
        self.frames
    }

    pub fn simulation(&self) -> &Simulation {
        &self.sim
    }

    /// La simulation, pour modifier les vitesses du châssis entre deux pas (`corps_mut`).
    pub fn simulation_mut(&mut self) -> &mut Simulation {
        &mut self.sim
    }

    pub fn course(&self) -> &Course {
        &self.course
    }

    /// Dernier état de la physique.
    pub fn etat(&self) -> Etat {
        self.sim.etat()
    }

    /// `nextCheckpointIndex` : index du prochain point de passage à franchir.
    pub fn prochain_point(&self) -> u16 {
        self.course.prochain
    }

    /// `finishFrames` : le pas d'arrivée, une fois la ligne franchie.
    pub fn pas_arrivee(&self) -> Option<u32> {
        self.course.arrivee
    }

    /// Pour chaque point de passage franchi, dans l'ordre, la valeur de `frames` au pas où il l'a été (sans
    /// l'arrivée).
    pub fn passages(&self) -> &[u32] {
        &self.course.passages
    }

    /// Un pas de 1 ms, comme `updateCarModel` : réapparition sur le front montant de `reset`, pas de la
    /// physique, compteur, détecteurs. Renvoie l'état de la physique.
    pub fn pas(&mut self, commandes: Commandes) -> Etat {
        // Mesuré : sans point de passage franchi, `reset` ne fait rien (pour recommencer, le jeu recrée
        // la voiture) ; il n'agit que sur le front montant (reset tenu : un seul replacement).
        if commandes.reset && !self.reset_precedent {
            if let Some((position, rotation)) = self.course.reapparition {
                self.sim.definir_reapparition(position, rotation);
                self.sim.replacer();
            }
        }
        self.reset_precedent = commandes.reset;
        let etat = self.sim.pas(Commandes { reset: false, ..commandes });
        self.frames = self.frames.saturating_add(1);
        self.course.apres_pas(self.frames, etat.position, etat.rotation);
        etat
    }
}

#[cfg(test)]
mod tests;
