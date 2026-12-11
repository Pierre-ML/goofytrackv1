//! Géométrie de collision d'une piste, en repère monde, telle que le wasm d'origine la reçoit.
//!
//! Le wasm reçoit (voir `APPELS.md` §1.3 et §1.4) : les maillages de chaque type de pièce
//! (`addTrackPartConfiguration`, repère local de la pièce), puis, à `createCarModel`, une entrée de
//! 19 octets par pièce posée (tuile x, y, z, rotation, axe) et le maillage de la « montagne ». La pose
//! de chaque pièce se fait DANS le wasm ; ce module la reproduit :
//!
//! - position de la pièce = (tuile + minimum de la piste) × 5 m (`PART_SIZE`) ;
//! - rotation de la pièce = `face_rotation[axe][rotation]` (table des 24 orientations de polysim) ;
//! - sommet monde = rotation × sommet local + position.
//!
//! Le monde d'origine contient aussi un plan statique `y = 0` (REGLAGES.md) : `sol_y = Some(0.0)`.
//! Les sommets de la montagne sont déjà décalés de `mountainOffset` (centre de la piste, y = 0).
//!
//! Hauteur de repos sur la piste « plate » : la dalle (pièce 25) et le départ (pièce 92) ont leur dessus
//! à `y = 0,21` m (repère local), posés à `y = (0 + min_y) × 5 = 0` ; `geometrie("plate")` donne donc
//! des triangles dont le dessus est à 0,21 m. Le départ pose la voiture à `y = 0,35` (= `start_offset`),
//! soit 0,14 m au-dessus du dessus ; dans l'original, `courses/plate/repos.csv` donne `y = 0,34999` au
//! pas 0 puis `0,34408` après 5 s : la voiture se stabilise à 0,134 m au-dessus du dessus de la dalle.
//! Le test `plate_hauteur_de_repos` vérifie la cohérence (voiture au-dessus du dessus, à moins de 1,5 m),
//! et `comparer` (scénario `repos`) compare la hauteur de repos des deux moteurs.
//!
//! Le décodage de la piste, la montagne et la pose de départ réutilisent le code de `polysim`
//! (modules privés `track`, `types` et `prepared` inclus par `#[path]` : pas de copie, pas de
//! modification de `vendor/polysim`).

#![allow(dead_code, unused_imports, clippy::all)]

use std::collections::HashMap;

use anyhow::{Context, Result};

#[path = "../vendor/polysim/src/simulation/types.rs"]
mod types;
#[path = "../vendor/polysim/src/simulation/track.rs"]
mod track;
#[path = "../vendor/polysim/src/simulation/prepared.rs"]
mod prepared;

use polysim::data_reader::{TrackPart, assets};

pub type Triangle = [[f32; 3]; 3];

/// Une pièce posée, comme le wasm la reçoit : maillage du type de pièce (repère local) et pose.
#[derive(Debug, Clone)]
pub struct PiecePosee {
    /// Identifiant du type de pièce.
    pub id: u8,
    /// Tuile (x, y, z), minimum de la piste compris.
    pub tuile: [i32; 3],
    /// Origine de l'objet de collision = tuile × 5 m.
    pub position: [f32; 3],
    /// Rotation (x, y, z, w) = `face_rotation[axe][rotation]`, arrondie en f32.
    pub rotation: [f32; 4],
    /// Triangles du type de pièce, dans son repère local (partagés entre les pièces du même type).
    pub locaux: std::sync::Arc<Vec<Triangle>>,
}

/// Tout ce que le wasm reçoit comme géométrie, en repère monde.
#[derive(Debug, Clone)]
pub struct GeometriePiste {
    /// Triangles de toutes les pièces posées.
    pub triangles: Vec<Triangle>,
    /// Les mêmes pièces, une par objet de collision (repère local + pose), dans l'ordre de la piste
    /// décodée (par identifiant de type, puis ordre des blocs).
    pub pieces: Vec<PiecePosee>,
    /// Triangles de la montagne (déjà décalés de leur `mountainOffset`). Vide si la piste est trop grande.
    pub montagne: Vec<Triangle>,
    /// Triangles de la montagne dans son repère local (objet d'origine `montagne_decalage`).
    pub montagne_locale: Vec<Triangle>,
    /// `mountainOffset` : origine de l'objet montagne (rotation identité).
    pub montagne_decalage: [f32; 3],
    /// Plan statique du monde d'origine (toujours `Some(0.0)`).
    pub sol_y: Option<f32>,
    /// Position de départ passée à `createCarModel`.
    pub depart_position: [f32; 3],
    /// Quaternion de départ (x, y, z, w) passé à `createCarModel`.
    pub depart_rotation: [f32; 4],
}

/// Les arguments de `createCarModel`, tels que le worker du jeu (et polysim) les envoie au moteur.
#[derive(Debug, Clone)]
pub struct DonneesCreation {
    /// Sommets de la montagne (repère local, 9 flottants par triangle). Vide si la piste est trop grande
    /// ou si un circuit apporte son terrain.
    pub montagne: Vec<f32>,
    /// `mountainOffset`.
    pub montagne_decalage: [f32; 3],
    /// Tampon des pièces posées : 19 octets par pièce (APPELS.md §1.4).
    pub pieces: Vec<u8>,
    pub depart_position: [f32; 3],
    pub depart_rotation: [f32; 4],
}

/// Les données de `createCarModel` pour la piste `code_piste`, calculées par le code de polysim.
pub fn donnees_creation(code_piste: &str) -> Result<DonneesCreation> {
    let preparee = prepared::PreparedTrack::from_export_string(code_piste.trim()).context("préparation de la piste")?;
    Ok(DonneesCreation {
        montagne: preparee.mountain.vertices.clone(),
        montagne_decalage: preparee.mountain.offset,
        pieces: preparee.track_bytes.clone(),
        depart_position: preparee.start.position,
        depart_rotation: preparee.start.quaternion,
    })
}

/// Calcule la géométrie de la piste `code_piste` (code d'export PolyTrack).
pub fn geometrie(code_piste: &str) -> Result<GeometriePiste> {
    let code = code_piste.trim();
    let info = track::decode_track(code).context("décodage du code de la piste")?;
    let preparee = prepared::PreparedTrack::from_export_string(code).context("préparation de la piste")?;

    let par_id: HashMap<u8, &TrackPart> = assets().track_parts.iter().map(|p| (p.id as u8, p)).collect();
    let mut triangles = Vec::new();
    let mut pieces = Vec::new();
    for partie in &info.parts {
        let Some(modele) = par_id.get(&partie.id) else { continue };
        let locaux: std::sync::Arc<Vec<Triangle>> = std::sync::Arc::new(
            modele.vertices.chunks_exact(9).map(|t| [[t[0], t[1], t[2]], [t[3], t[4], t[5]], [t[6], t[7], t[8]]]).collect(),
        );
        for bloc in &partie.blocks {
            let q = types::face_rotation(bloc.dir, bloc.rotation);
            let tuile = [bloc.x as i32 + info.min_x, bloc.y as i32 + info.min_y, bloc.z as i32 + info.min_z];
            let pos = tuile.map(|t| t as f64 * types::PART_SIZE as f64);
            pieces.push(PiecePosee {
                id: partie.id,
                tuile,
                position: pos.map(|v| v as f32),
                rotation: [q[0] as f32, q[1] as f32, q[2] as f32, q[3] as f32],
                locaux: locaux.clone(),
            });
            for tri in modele.vertices.chunks_exact(9) {
                let mut t = [[0f32; 3]; 3];
                for (k, s) in tri.chunks_exact(3).enumerate() {
                    let r = appliquer_quaternion([s[0] as f64, s[1] as f64, s[2] as f64], q);
                    t[k] = [(r[0] + pos[0]) as f32, (r[1] + pos[1]) as f32, (r[2] + pos[2]) as f32];
                }
                triangles.push(t);
            }
        }
    }

    let off = preparee.mountain.offset;
    let montagne_locale: Vec<Triangle> =
        preparee.mountain.vertices.chunks_exact(9).map(|t| [[t[0], t[1], t[2]], [t[3], t[4], t[5]], [t[6], t[7], t[8]]]).collect();
    let montagne = montagne_locale.iter().map(|t| t.map(|s| [s[0] + off[0], s[1] + off[1], s[2] + off[2]])).collect();

    Ok(GeometriePiste {
        triangles,
        pieces,
        montagne,
        montagne_locale,
        montagne_decalage: off,
        sol_y: Some(0.0),
        depart_position: preparee.start.position,
        depart_rotation: preparee.start.quaternion,
    })
}

/// Rotation d'un vecteur par un quaternion (x, y, z, w), comme `Vector3.applyQuaternion` de Three.js.
fn appliquer_quaternion(v: [f64; 3], q: [f64; 4]) -> [f64; 3] {
    let [x, y, z] = v;
    let [qx, qy, qz, qw] = q;
    let tx = 2.0 * (qy * z - qz * y);
    let ty = 2.0 * (qz * x - qx * z);
    let tz = 2.0 * (qx * y - qy * x);
    [
        x + qw * tx + qy * tz - qz * ty,
        y + qw * ty + qz * tx - qx * tz,
        z + qw * tz + qx * ty - qy * tx,
    ]
}

impl GeometriePiste {
    /// Plus grande hauteur `y` des triangles de piste dont l'emprise (x, z) contient `(x, z)` et dont
    /// le dessus est tourné vers le haut ; `None` si aucun. Sert à mesurer la hauteur du sol sous un point.
    pub fn hauteur_sous(&self, x: f32, z: f32) -> Option<f32> {
        let mut meilleur: Option<f32> = None;
        for t in &self.triangles {
            // normale vers le haut ?
            let u = [t[1][0] - t[0][0], t[1][1] - t[0][1], t[1][2] - t[0][2]];
            let w = [t[2][0] - t[0][0], t[2][1] - t[0][1], t[2][2] - t[0][2]];
            let ny = u[2] * w[0] - u[0] * w[2];
            // aire signée dans le plan (x, z), coordonnées barycentriques
            let (ax, az) = (t[0][0], t[0][2]);
            let det = (t[1][2] - t[2][2]) * (ax - t[2][0]) + (t[2][0] - t[1][0]) * (az - t[2][2]);
            if det.abs() < 1e-9 || ny.abs() < 1e-9 {
                continue;
            }
            let a = ((t[1][2] - t[2][2]) * (x - t[2][0]) + (t[2][0] - t[1][0]) * (z - t[2][2])) / det;
            let b = ((t[2][2] - t[0][2]) * (x - t[2][0]) + (t[0][0] - t[2][0]) * (z - t[2][2])) / det;
            let c = 1.0 - a - b;
            let e = -1e-6;
            if a >= e && b >= e && c >= e {
                let y = a * t[0][1] + b * t[1][1] + c * t[2][1];
                meilleur = Some(meilleur.map_or(y, |m: f32| m.max(y)));
            }
        }
        meilleur
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pistes;

    #[test]
    fn plate_hauteur_de_repos() {
        let p = pistes::plate(15).unwrap();
        let g = geometrie(&p.code).unwrap();
        assert!(!g.triangles.is_empty());
        assert_eq!(g.sol_y, Some(0.0));
        let [x, y, z] = g.depart_position;
        let dessus = g.hauteur_sous(x, z).expect("un triangle sous la voiture");
        println!("départ {:?}, dessus de la piste sous la voiture : {dessus}", g.depart_position);
        // la voiture est posée au-dessus du dessus de la piste, de quelques dizaines de centimètres
        assert!(y > dessus && y - dessus < 1.5, "y = {y}, dessus = {dessus}");
        // même départ que celui que polysim envoie au wasm
        let ps = polysim::simulation::PreparedTrack::from_export_string(&p.code).unwrap();
        assert_eq!(ps.start_position(), g.depart_position);
        // quaternion unitaire
        let n: f32 = g.depart_rotation.iter().map(|v| v * v).sum();
        assert!((n - 1.0).abs() < 1e-5);
    }

    #[test]
    fn plate_triangles_en_repere_monde() {
        let p = pistes::plate(15).unwrap();
        let g = geometrie(&p.code).unwrap();
        // 15 x 15 pièces de 20 m : emprise de 300 m, centrée sur l'origine (min = -tuile du milieu)
        let (mut xmin, mut xmax) = (f32::MAX, f32::MIN);
        for t in &g.triangles {
            for v in t {
                xmin = xmin.min(v[0]);
                xmax = xmax.max(v[0]);
            }
        }
        assert!((xmax - xmin - 300.0).abs() < 1.0, "emprise {}", xmax - xmin);
        assert!(!g.montagne.is_empty());
    }
}

/// Piste de `strox` construite comme le monde d'origine : un objet de collision par pièce posée
/// (maillage du type de pièce en repère local + pose, marge 0,01), la montagne (repère local, origine
/// `mountainOffset`, marge 0,02), puis le plan `y = 0`. Même construction que `comparer` (voir son en-tête).
pub fn construire_piste(geo: &GeometriePiste) -> strox::Piste {
    let mut piste = strox::Piste::nouvelle();
    for p in &geo.pieces {
        piste.ajouter_piece(&p.locaux, p.position, p.rotation, 1.0);
    }
    if !geo.montagne_locale.is_empty() {
        piste.ajouter_piece_avec_marge(&geo.montagne_locale, geo.montagne_decalage, [0.0, 0.0, 0.0, 1.0], 1.0, strox::piste::MARGE_MONTAGNE);
    }
    if let Some(y) = geo.sol_y {
        piste.ajouter_sol(y, 1.0);
    }
    piste
}
