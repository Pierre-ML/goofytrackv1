//! Points de passage, arrivée et réapparition, comme le module d'origine.
//!
//! Mesuré dans le moteur d'origine (banc de `strox-ref`, pilote automatique sur summer1 et Spa : les
//! 6 franchissements tombent au même pas) :
//!
//! - après chaque pas, la boîte de la voiture (centre [`CENTRE_BOITE_VOITURE`] et demi-côtés
//!   [`DEMI_BOITE_VOITURE`], dans le repère de la position et de l'orientation publiées) est testée
//!   contre la boîte de chaque détecteur (centre et taille envoyés par `addTrackPartConfiguration`,
//!   demi-côtés = taille / 2, posée comme la pièce) ;
//! - un point de passage compte s'il porte l'ordre attendu (`nextCheckpointIndex`) : l'index avance
//!   et la voiture peut y réapparaître ;
//! - l'arrivée compte quand tous les points de passage sont franchis (index = plus grand ordre + 1) :
//!   `finishFrames` prend la valeur du compteur de pas ; ensuite plus rien ne change ;
//! - réapparition au point de passage franchi : origine de la pièce + rotation de la pièce ·
//!   [`DECALAGE_REAPPARITION`], orientation de la pièce (mesuré sur summer1 et Spa).

use strox::{Quat, Vec3};

use crate::Detecteur;

/// Centre de la boîte de détection de la voiture, repère du centre de masse (`detectorBoxCenter` du jeu).
pub const CENTRE_BOITE_VOITURE: Vec3 = [0.0, 0.48, -0.15];
/// Demi-côtés de la boîte de détection de la voiture (`detectorBoxSize` du jeu, qui sont des demi-côtés).
pub const DEMI_BOITE_VOITURE: Vec3 = [0.89, 0.22, 1.8];
/// Point de réapparition dans le repère de la pièce du point de passage.
pub const DECALAGE_REAPPARITION: Vec3 = [0.0, 0.35, -1.35];

/// Genre de détecteur : point de passage.
pub const POINT_DE_PASSAGE: i32 = 0;
/// Genre de détecteur : arrivée.
pub const ARRIVEE: i32 = 1;

/// Matrice de rotation (lignes) d'un quaternion, calculée en double ; les pièces étant tournées par
/// quarts de tour, les valeurs à moins de 1e-6 de 0 ou de ±1 sont ramenées à ces valeurs.
pub fn matrice_piece(q: Quat) -> [[f32; 3]; 3] {
    let m = matrice_f64(q.map(f64::from));
    m.map(|l| {
        l.map(|a| {
            for c in [0.0, 1.0, -1.0] {
                if (a - c).abs() < 1e-6 {
                    return c as f32;
                }
            }
            a as f32
        })
    })
}

fn matrice_f64(q: [f64; 4]) -> [[f64; 3]; 3] {
    let [x, y, z, w] = q;
    let d = x * x + y * y + z * z + w * w;
    let s = if d > 0.0 { 2.0 / d } else { 0.0 };
    let (xs, ys, zs) = (x * s, y * s, z * s);
    let (wx, wy, wz) = (w * xs, w * ys, w * zs);
    let (xx, xy, xz) = (x * xs, x * ys, x * zs);
    let (yy, yz, zz) = (y * ys, y * zs, z * zs);
    [[1.0 - (yy + zz), xy - wz, xz + wy], [xy + wz, 1.0 - (xx + zz), yz - wx], [xz - wy, yz + wx, 1.0 - (xx + yy)]]
}

/// Matrice de rotation (lignes) de l'orientation de la voiture, en `f32`.
fn matrice_voiture(q: Quat) -> [[f32; 3]; 3] {
    matrice_f64(q.map(f64::from)).map(|l| l.map(|a| a as f32))
}

fn mul(m: &[[f32; 3]; 3], v: Vec3) -> Vec3 {
    [0, 1, 2].map(|i| m[i][0] * v[0] + m[i][1] * v[1] + m[i][2] * v[2])
}

fn plus(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// Une boîte orientée : centre, axes (colonnes de la rotation), demi-côtés.
#[derive(Clone, Copy, Debug)]
pub struct Boite {
    pub centre: Vec3,
    pub axes: [Vec3; 3],
    pub demi: Vec3,
}

impl Boite {
    fn depuis(centre: Vec3, m: &[[f32; 3]; 3], demi: Vec3) -> Boite {
        Boite { centre, axes: [0, 1, 2].map(|j| [m[0][j], m[1][j], m[2][j]]), demi }
    }

    /// Les deux boîtes se recoupent-elles ? (axes séparateurs : 3 + 3 + 9 produits vectoriels)
    pub fn recoupe(&self, autre: &Boite) -> bool {
        let dot = |a: Vec3, b: Vec3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let d = [autre.centre[0] - self.centre[0], autre.centre[1] - self.centre[1], autre.centre[2] - self.centre[2]];
        let separe = |l: Vec3| {
            let ra: f32 = (0..3).map(|i| self.demi[i] * dot(self.axes[i], l).abs()).sum();
            let rb: f32 = (0..3).map(|i| autre.demi[i] * dot(autre.axes[i], l).abs()).sum();
            dot(d, l).abs() > ra + rb
        };
        if self.axes.iter().chain(&autre.axes).any(|&l| separe(l)) {
            return false;
        }
        for a in &self.axes {
            for b in &autre.axes {
                let l = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
                if dot(l, l) > 1e-6 && separe(l) {
                    return false;
                }
            }
        }
        true
    }
}

/// Boîte de détection de la voiture pour une position et une orientation publiées.
pub fn boite_voiture(position: Vec3, rotation: Quat) -> Boite {
    let m = matrice_voiture(rotation);
    Boite::depuis(plus(position, mul(&m, CENTRE_BOITE_VOITURE)), &m, DEMI_BOITE_VOITURE)
}

/// Un détecteur posé sur la piste.
#[derive(Clone, Copy, Debug)]
pub struct DetecteurPose {
    pub genre: i32,
    /// Ordre du point de passage (−1 pour une arrivée ou une pièce sans ordre).
    pub ordre: i32,
    pub boite: Boite,
    /// Où la voiture réapparaît après ce point de passage.
    pub reapparition: (Vec3, Quat),
}

impl DetecteurPose {
    /// Pose le détecteur `d` d'une pièce d'origine `position` et d'orientation `rotation`.
    pub fn nouveau(d: &Detecteur, ordre: i32, position: Vec3, rotation: Quat) -> DetecteurPose {
        let m = matrice_piece(rotation);
        let boite = Boite::depuis(plus(position, mul(&m, d.centre)), &m, d.taille.map(|t| t * 0.5));
        DetecteurPose { genre: d.genre, ordre, boite, reapparition: (plus(position, mul(&m, DECALAGE_REAPPARITION)), rotation) }
    }
}

/// L'avancement d'une voiture dans la course.
#[derive(Clone, Debug)]
pub struct Course {
    pub detecteurs: Vec<DetecteurPose>,
    /// Nombre de points de passage à franchir (plus grand ordre + 1, 0 s'il n'y en a pas).
    pub nombre_points: u16,
    /// `nextCheckpointIndex`.
    pub prochain: u16,
    /// `finishFrames`.
    pub arrivee: Option<u32>,
    /// Transform de réapparition du dernier point de passage franchi (`hasCheckpointToRespawnAt`).
    pub reapparition: Option<(Vec3, Quat)>,
    /// Pour chaque point de passage franchi, dans l'ordre, le compteur de pas (`frames`) à son franchissement
    /// (sans l'arrivée) ; sert au replay.
    pub passages: Vec<u32>,
}

impl Course {
    pub fn nouvelle(detecteurs: Vec<DetecteurPose>) -> Course {
        let nombre_points = detecteurs
            .iter()
            .filter(|d| d.genre == POINT_DE_PASSAGE && d.ordre >= 0)
            .map(|d| d.ordre + 1)
            .max()
            .unwrap_or(0)
            .min(i32::from(u16::MAX)) as u16;
        Course { detecteurs, nombre_points, prochain: 0, arrivee: None, reapparition: None, passages: Vec::new() }
    }

    /// Teste les détecteurs après un pas (`frames` = compteur après ce pas).
    pub fn apres_pas(&mut self, frames: u32, position: Vec3, rotation: Quat) {
        if self.arrivee.is_some() || self.detecteurs.is_empty() {
            return;
        }
        let voiture = boite_voiture(position, rotation);
        if self.prochain < self.nombre_points {
            let attendu = i32::from(self.prochain);
            if let Some(d) = self.detecteurs.iter().find(|d| d.genre == POINT_DE_PASSAGE && d.ordre == attendu && d.boite.recoupe(&voiture)) {
                self.reapparition = Some(d.reapparition);
                self.prochain += 1;
                self.passages.push(frames);
            }
        } else if self.detecteurs.iter().any(|d| d.genre == ARRIVEE && d.boite.recoupe(&voiture)) {
            self.arrivee = Some(frames);
        }
    }
}
