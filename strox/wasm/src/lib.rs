// Strox, moteur physique de GoofyTrack.
// Copyright (c) 2026 Pierre Mouilleseaux Lhuillier (Shyn), développeur principal.
// Libre d'utilisation et de modification, à condition de citer le développeur principal : voir strox/LICENSE
// (et strox/AUTRES-LICENCES.md pour le code de Bullet et de musl porté ici).

//! Strox dans le jeu : la même interface que le module physique d'origine (`goofytrack_physics.wasm`),
//! pour que le worker du jeu (`simulation_worker.bundle.js`) puisse l'utiliser sans changement.
//!
//! Le worker appelle 8 fonctions (voir `strox/ref/APPELS.md` §1) : `malloc`, `free`,
//! `initializeCarCollisionShape`, `addTrackPartConfiguration`, `createCarModel`, `updateCarModel`,
//! `deleteCarModel` et `testDeterminism`. Ce crate les reproduit au-dessus du moteur [`strox`] :
//!
//! - [`Moteur`] : la partie Rust, appelable en natif (les comparaisons de `strox-ref` l'utilisent
//!   directement) ;
//! - `abi` (compilé seulement pour `wasm32`) : les fonctions exportées, aux noms et aux types du
//!   module d'origine, plus `stroxCorps` pour le mod ;
//! - [`etat`] : l'écriture de l'état de 227 octets ;
//! - [`passage`] : points de passage, arrivée et réapparition.
//!
//! Ce que le module d'origine fait autour de la physique, et que [`Moteur`] refait :
//!
//! - pose des pièces : position = tuile × 5 m, rotation = l'une des 24 orientations, une pièce par
//!   objet de collision, puis la montagne (repère local + `mountainOffset`, marge 0,02), puis le plan
//!   `y = 0` ; un monde par voiture ;
//! - compteur de pas (`frames`, 1 au premier appel, continue après l'arrivée), `hasStarted` toujours vrai ;
//! - détecteurs : boîte de la voiture (centre (0 ; 0,48 ; −0,15) dans le repère du centre de masse,
//!   demi-côtés (0,89 ; 0,22 ; 1,8)) contre la boîte du détecteur de la pièce (demi-côtés = taille / 2),
//!   testées après chaque pas sur la position et l'orientation publiées ;
//! - réapparition (`reset`, sur le front montant) : au dernier point de passage franchi (pièce +
//!   rotation de la pièce · (0 ; 0,35 ; −1,35), orientation de la pièce) ou au départ ; la voiture est
//!   recréée immobile puis le pas se joue normalement ;
//! - état : impulsions de collision (impulsions appliquées des points de contact de la coque, dans
//!   l'ordre des manifolds, 4 au plus), données des roues, braquage, commandes et feux stop.

pub mod etat;
pub mod passage;

#[cfg(target_arch = "wasm32")]
mod abi;

use std::collections::{BTreeMap, HashMap};

use strox::{Commandes, MaillagePiece, Piste, Quat, Reglages, Simulation, Vec3};

pub use passage::{Course, DetecteurPose};

/// Taille d'une tuile de piste (m).
pub const TAILLE_TUILE: f64 = 5.0;

/// Taille d'une entrée du tampon des pièces passé à `createCarModel` (octets).
pub const OCTETS_PAR_PIECE: usize = 19;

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

fn triangles(sommets: &[f32]) -> Vec<[Vec3; 3]> {
    sommets.chunks_exact(9).map(|t| [[t[0], t[1], t[2]], [t[3], t[4], t[5]], [t[6], t[7], t[8]]]).collect()
}

/// Une pièce posée, lue dans le tampon de `createCarModel`.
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

/// Décode le tampon des pièces (19 octets par pièce, petit-boutiste, APPELS.md §1.4).
pub fn lire_pieces(octets: &[u8]) -> Vec<PiecePosee> {
    let i32_a = |o: &[u8], a: usize| i32::from_le_bytes([o[a], o[a + 1], o[a + 2], o[a + 3]]);
    octets
        .chunks_exact(OCTETS_PAR_PIECE)
        .map(|o| PiecePosee { id: o[0], tuile: [i32_a(o, 1), i32_a(o, 5), i32_a(o, 9)], rotation: o[13], axe: o[14], ordre: i32_a(o, 15) })
        .collect()
}

/// Une voiture : sa simulation (son propre monde) et la course.
pub struct Voiture {
    sim: Simulation,
    frames: u32,
    course: Course,
    reset_precedent: bool,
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
        self.frames
    }

    pub fn simulation(&self) -> &Simulation {
        &self.sim
    }

    pub fn course(&self) -> &Course {
        &self.course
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
        let c = self.sim.corps();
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
        let c = self.sim.corps_mut();
        (c.vitesse.x, c.vitesse.y, c.vitesse.z) = (m[0], m[1], m[2]);
        (c.vitesse_angulaire.x, c.vitesse_angulaire.y, c.vitesse_angulaire.z) = (m[3], m[4], m[5]);
    }

    /// Un pas de 1 ms, comme `updateCarModel` : réapparition sur le front montant de `reset`, pas de la
    /// physique, compteur, détecteurs. Renvoie l'état de la physique.
    pub fn pas(&mut self, commandes: Commandes) -> strox::Etat {
        self.lire_miroir();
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
        self.ecrire_miroir();
        etat
    }
}

/// L'équivalent du module d'origine : la forme de la coque, les types de pièce, les voitures.
pub struct Moteur {
    reglages: Reglages,
    configurations: HashMap<u8, Configuration>,
    voitures: BTreeMap<u32, Voiture>,
}

impl Default for Moteur {
    fn default() -> Self {
        Self::nouveau()
    }
}

impl Moteur {
    pub fn nouveau() -> Moteur {
        Moteur { reglages: Reglages::default(), configurations: HashMap::new(), voitures: BTreeMap::new() }
    }

    /// `initializeCarCollisionShape` : les sommets du maillage `Collision` de la voiture (9 flottants
    /// par triangle), décalés de `decalage_masse` en y, sont les points de l'enveloppe convexe. Les
    /// réglages mesurés gardent leurs points si le maillage n'a pas 48 sommets (ils sont identiques à
    /// ceux du jeu, voir `strox::coque`).
    pub fn initialiser_coque(&mut self, decalage_masse: f32, sommets: &[f32]) {
        if sommets.len() == 3 * strox::coque::POINTS_COQUE.len() {
            self.reglages.points_coque = sommets.chunks_exact(3).map(|p| [p[0], p[1] + decalage_masse, p[2]]).collect();
        }
    }

    /// `addTrackPartConfiguration` : maillage d'un type de pièce et son détecteur. Le décalage de départ
    /// sert au JS (`getStartTransform`), pas au moteur.
    pub fn ajouter_configuration(&mut self, id: u32, sommets: &[f32], detecteur: Option<Detecteur>, depart: Option<Vec3>) {
        let _ = depart;
        let Ok(id) = u8::try_from(id) else { return };
        self.configurations.insert(id, Configuration { sommets: sommets.to_vec(), maillage: None, detecteur });
    }

    /// `createCarModel` : construit le monde de la voiture `id` (pièces, montagne, plan `y = 0`) et la pose
    /// au départ. Une voiture du même identifiant est remplacée.
    pub fn creer_voiture(&mut self, id: u32, montagne: &[f32], decalage_montagne: Vec3, pieces: &[u8], position: Vec3, rotation: Quat) {
        let pieces = lire_pieces(pieces);
        let mut piste = Piste::nouvelle();
        for p in &pieces {
            let Some(conf) = self.configurations.get_mut(&p.id) else { continue };
            piste.ajouter_maillage(conf.maillage(), p.position(), p.orientation(), 1.0, strox::piste::MARGE_TRIANGLES);
        }
        let detecteurs = self.detecteurs(&pieces);
        if !montagne.is_empty() {
            piste.ajouter_piece_avec_marge(&triangles(montagne), decalage_montagne, [0.0, 0.0, 0.0, 1.0], 1.0, strox::piste::MARGE_MONTAGNE);
        }
        piste.ajouter_sol(0.0, 1.0);
        let sim = Simulation::avec_reglages(piste, position, rotation, self.reglages.clone());
        let mut voiture = Voiture {
            sim,
            frames: 0,
            course: Course::nouvelle(detecteurs),
            reset_precedent: false,
            miroir: Box::new([0.0; TAILLE_MIROIR]),
        };
        voiture.ecrire_miroir();
        self.voitures.insert(id, voiture);
    }

    /// Les détecteurs des pièces posées, dans l'ordre du tampon.
    fn detecteurs(&self, pieces: &[PiecePosee]) -> Vec<DetecteurPose> {
        pieces
            .iter()
            .filter_map(|p| {
                let d = self.configurations.get(&p.id)?.detecteur?;
                Some(DetecteurPose::nouveau(&d, p.ordre, p.position(), p.orientation()))
            })
            .collect()
    }

    /// Une course neuve (détecteurs posés, rien de franchi) pour le tampon de pièces `pieces`, sans
    /// voiture : sert à rejouer la détection sur une trajectoire venue d'ailleurs.
    pub fn nouvelle_course(&self, pieces: &[u8]) -> Course {
        Course::nouvelle(self.detecteurs(&lire_pieces(pieces)))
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
