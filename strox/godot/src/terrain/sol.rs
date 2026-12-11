//! Le sol : un maillage en anneaux rectangulaires emboîtés autour de l'emprise de la piste. L'anneau 0 touche le
//! bord d'un « trou » (l'emprise agrandie de `MARGE`, où le sol plat de la scène reste affiché) ; les anneaux
//! suivants s'en éloignent par pas de plus en plus grands (fin près de la piste, grossier au loin). Les sommets sont
//! partagés (maillage indexé, normales lissées, couleurs de sommets).

use super::relief::{Emprise, MARGE, Relief};

/// Jusqu'où le sol s'étend au-delà du trou, en mètres.
const PORTEE: f32 = 3600.0;
/// Pas radial près du trou, et son augmentation par mètre de distance.
const PAS_DEPART: f32 = 3.0;
const PAS_CROISSANT: f32 = 0.014;
/// Écart maximal des sommets le long d'un anneau, au bord extérieur.
const ECART_EXTERIEUR: f32 = 28.0;

/// Un maillage indexé : sommets, normales, couleurs linéaires (trois nombres chacun), triangles (trois indices).
#[derive(Default, Debug, Clone, PartialEq)]
pub struct MaillageIndexe {
    pub positions: Vec<[f32; 3]>,
    pub normales: Vec<[f32; 3]>,
    pub couleurs: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
}

fn sous(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// Produit vectoriel `(c - a) × (b - a)` : la normale de la face avant d'un triangle (a, b, c) dont le sens est
/// celui de Godot (les aiguilles d'une montre vues de face).
fn normale_face(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    let (u, v) = (sous(c, a), sous(b, a));
    [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
}

/// Le sol autour de `relief.emprise`, couleurs comprises. `sommets_par_ligne` = nombre de sommets par anneau.
pub fn construire(relief: &Relief) -> MaillageIndexe {
    let trou: Emprise = relief.emprise.agrandie(MARGE);
    let (largeur, profondeur) = (trou.max[0] - trou.min[0], trou.max[1] - trou.min[1]);
    // décalages des anneaux par rapport au trou
    let mut decalages = vec![0.0f32];
    while *decalages.last().unwrap() < PORTEE {
        let o = *decalages.last().unwrap();
        decalages.push(o + PAS_DEPART + PAS_CROISSANT * o);
    }
    // sommets par côté : assez pour que l'écart du dernier anneau ne dépasse pas ECART_EXTERIEUR
    let par_cote = |longueur: f32| (((longueur + 2.0 * PORTEE) / ECART_EXTERIEUR).ceil() as usize).clamp(8, 360);
    let (sx, sz) = (par_cote(largeur), par_cote(profondeur));
    let p = 2 * (sx + sz);

    let mut m = MaillageIndexe::default();
    m.positions.reserve(p * decalages.len());
    for &o in &decalages {
        let (x0, x1, z0, z1) = (trou.min[0] - o, trou.max[0] + o, trou.min[1] - o, trou.max[1] + o);
        for i in 0..p {
            let (x, z) = if i < sx {
                (x0 + (x1 - x0) * i as f32 / sx as f32, z0)
            } else if i < sx + sz {
                (x1, z0 + (z1 - z0) * (i - sx) as f32 / sz as f32)
            } else if i < 2 * sx + sz {
                (x1 - (x1 - x0) * (i - sx - sz) as f32 / sx as f32, z1)
            } else {
                (x0, z1 - (z1 - z0) * (i - 2 * sx - sz) as f32 / sz as f32)
            };
            m.positions.push([x, relief.hauteur(x, z), z]);
        }
    }
    // triangles (de face vus d'en haut, normale vers le haut)
    let anneaux = decalages.len();
    m.indices.reserve((anneaux - 1) * p * 6);
    let mut normales = vec![[0.0f32; 3]; m.positions.len()];
    for k in 0..anneaux - 1 {
        for i in 0..p {
            let j = (i + 1) % p;
            let (a, b) = ((k * p + i) as u32, (k * p + j) as u32);
            let (c, d) = (((k + 1) * p + i) as u32, ((k + 1) * p + j) as u32);
            for tri in [[a, b, d], [a, d, c]] {
                let pos = |n: u32| m.positions[n as usize];
                let n = normale_face(pos(tri[0]), pos(tri[1]), pos(tri[2]));
                let tri = if n[1] >= 0.0 { tri } else { [tri[0], tri[2], tri[1]] };
                let n = [n[0] * n[1].signum(), n[1].abs(), n[2] * n[1].signum()];
                for s in tri {
                    for c in 0..3 {
                        normales[s as usize][c] += n[c];
                    }
                }
                m.indices.extend_from_slice(&tri);
            }
        }
    }
    for n in &mut normales {
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-12);
        *n = [n[0] / l, n[1] / l, n[2] / l];
    }
    m.couleurs = m.positions.iter().zip(&normales).map(|(q, n)| relief.couleur(q[0], q[2], q[1], 1.0 - n[1])).collect();
    m.normales = normales;
    m
}
