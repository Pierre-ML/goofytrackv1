//! Famille F3 (pentes et rampes) des pièces des pistes officielles de PolyTrack, refaites pour Godot.
//! Même règle que les pièces de Killer Loop : mêmes dimensions que l'origine, géométrie écrite ici
//! (profils décrits par des formules d'après des mesures au rayon), aucun triangle copié.
//!
//! - F3a, pentes à murs de bord : 2, 3, 4, 13 à 18, 38, 39, 98, 147 à 150, 156 (98 et 156 : coques courbes à murs le long de la normale, `coque.rs`).
//! - F3b, pentes pleine largeur : 33, 34, 35, 85, 86, 88, 142 à 146, 151, 152 (142, 143, 144 et 156 : quart de cercle cisaillé
//!   échantillonné à pas d'arc égal depuis le bout vertical, épaisseur croissante le long de la normale, voir `courbes::coque_cisaillee`).
//! - F3c, rampes, coins et triangles : 53 à 56, 66, 67, 71 à 73, 155, 170 à 177, 188.

mod coque;
mod courbes;
mod dalle;
mod prisme;

use super::Famille;
use crate::geometrie::BAS;
use crate::{Materiau, Triangle};
use dalle::{BORD, Fond, Pente, lineaire, quadratique};
use prisme::{Sommet, extruder};

pub const FAMILLE: Famille = Famille {
    ids: &[2, 3, 4, 13, 14, 15, 16, 17, 18, 38, 39, 147, 148, 149, 150, 33, 34, 35, 85, 86, 145, 146, 151, 152, 88, 98, 142, 143, 144, 156, 53, 54, 55, 56, 66, 67, 71, 72, 73, 155, 170, 171, 173, 174, 175, 176, 177, 188],
    nom,
    solide,
    decor,
    detecteur,
    depart,
};

fn nom(id: u32) -> Option<&'static str> {
    Some(match id {
        2 => "PenteMurs2",
        3 => "PenteMurs3",
        4 => "PenteMurs4",
        13 => "PenteMurs13",
        14 => "PenteMurs14",
        15 => "PenteMurs15",
        16 => "PenteMurs16",
        17 => "PenteMurs17",
        18 => "PenteMurs18",
        38 => "PenteMurs38",
        39 => "PenteMurs39",
        147 => "PenteMurs147",
        148 => "PenteMurs148",
        149 => "PenteMurs149",
        150 => "PenteMurs150",
        33 => "PentePleine33",
        34 => "PentePleine34",
        35 => "PentePleine35",
        85 => "PentePleine85",
        86 => "PentePleine86",
        88 => "PentePleine88",
        98 => "PenteMurs98",
        156 => "PenteMurs156",
        142 => "PentePleine142",
        143 => "PentePleine143",
        144 => "PentePleine144",
        145 => "PentePleine145",
        146 => "PentePleine146",
        151 => "PentePleine151",
        152 => "PentePleine152",
        53 => "Triangle53",
        54 => "Triangle54",
        55 => "Triangle55",
        56 => "Triangle56",
        66 => "Plaque66",
        67 => "Plaque67",
        71 => "Rampe71",
        72 => "RampeCoin72",
        73 => "RampeCoin73",
        155 => "TriangleCoin155",
        170 => "RampeDiagonale170",
        171 => "RampeDiagonale171",
        173 => "RampeDiagonale173",
        174 => "RampeDiagonale174",
        175 => "RampeDiagonale175",
        176 => "RampeDiagonale176",
        177 => "RampeDiagonale177",
        188 => "TriangleCoin188",
        _ => return None,
    })
}

fn pente(x0: f64, x1: f64, mur_g: bool, mur_d: bool, profil: Vec<[f64; 2]>, fond: Fond) -> Option<Vec<(Materiau, Triangle)>> {
    Some(Pente { x0, x1, mur_g, mur_d, profil, fond }.solide())
}

fn solide(id: u32) -> Option<Vec<(Materiau, Triangle)>> {
    // profils de 20 m : de 5,21 m à 0,21 m, courbe à pente nulle en bas (descente) ou en haut (montée)
    let desc20 = || quadratique(-10.0, 10.0, 5.21, 0.21, false);
    let mont20 = || quadratique(-10.0, 10.0, 0.21, 5.21, false);
    let desc40 = || quadratique(-30.0, 10.0, 10.21, 0.21, false);
    let mont40 = || quadratique(-10.0, 30.0, 0.21, 10.21, false);
    match id {
        2 => pente(-BORD, BORD, true, true, desc20(), Fond::Dalle),
        3 => pente(-BORD, BORD, true, true, mont20(), Fond::Dalle),
        4 => pente(-BORD, BORD, true, true, lineaire(-10.0, 10.0, 10.21, 0.21), Fond::Dalle),
        13 => pente(-BORD, 10.0, true, false, desc20(), Fond::Dalle),
        14 => pente(-10.0, BORD, false, true, desc20(), Fond::Dalle),
        15 => pente(-BORD, 10.0, true, false, mont20(), Fond::Dalle),
        16 => pente(-10.0, BORD, false, true, mont20(), Fond::Dalle),
        17 => pente(-BORD, 10.0, true, false, lineaire(-10.0, 10.0, 10.21, 0.21), Fond::Dalle),
        18 => pente(-10.0, BORD, false, true, lineaire(-10.0, 10.0, 10.21, 0.21), Fond::Dalle),
        38 => pente(-BORD, BORD, true, true, desc40(), Fond::Dalle),
        39 => pente(-BORD, BORD, true, true, mont40(), Fond::Dalle),
        147 => pente(-10.0, BORD, false, true, desc40(), Fond::Dalle),
        148 => pente(-BORD, 10.0, true, false, desc40(), Fond::Dalle),
        149 => pente(-10.0, BORD, false, true, mont40(), Fond::Dalle),
        150 => pente(-BORD, 10.0, true, false, mont40(), Fond::Dalle),
        33 => pente(-10.0, 10.0, false, false, desc20(), Fond::Dalle),
        34 => pente(-10.0, 10.0, false, false, mont20(), Fond::Dalle),
        35 => pente(-10.0, 10.0, false, false, lineaire(-10.0, 10.0, 10.21, 0.21), Fond::Dalle),
        85 => pente(-10.0, 10.0, false, false, quadratique(-10.0, 10.0, 5.0, 0.0, false), Fond::Plein(0.0)),
        86 => pente(-10.0, 10.0, false, false, quadratique(-10.0, 10.0, 0.0, 5.0, false), Fond::Plein(0.0)),
        145 => pente(-10.0, 10.0, false, false, desc40(), Fond::Dalle),
        146 => pente(-10.0, 10.0, false, false, mont40(), Fond::Dalle),
        151 => pente(-10.0, 10.0, false, false, quadratique(-30.0, 10.0, 10.0 + BAS, BAS, false), Fond::Plein(BAS)),
        152 => pente(-10.0, 10.0, false, false, quadratique(-10.0, 30.0, BAS, 10.0 + BAS, false), Fond::Plein(BAS)),
        88 => pente(-10.0, 10.0, false, false, courbes::quart_de_cercle(31), Fond::Plein(0.0)),
        98 => Some(courbes::coque_98().solide()),
        142 | 143 | 144 | 156 => Some(courbes::coque_cisaillee(id).solide()),
        _ => rampe(id),
    }
}

/// Hauteur du dessus des rampes de 10 m : de 10 m (z = -10) à 0 m (z = 10), pente de 0,5.
fn plan(z: f64) -> f64 {
    5.0 - 0.5 * z
}

/// Arc de 16 segments de 5,625 degrés entre (10 ; -10) et (-10 ; 10), de centre (10 ; 10) : bord courbe de 155 et 188.
fn arc20() -> Vec<[f64; 2]> {
    (0..=16)
        .map(|k| {
            let t = std::f64::consts::FRAC_PI_2 * k as f64 / 16.0;
            [10.0 - 20.0 * t.sin(), 10.0 - 20.0 * t.cos()]
        })
        .collect()
}

fn rampe(id: u32) -> Option<Vec<(Materiau, Triangle)>> {
    let (p, d) = (Fond::Plein(0.0), Fond::Dalle);
    // sommets (x, hauteur, z) ; les quatre moitiés de carré coupées par une diagonale
    let s = |x: f64, z: f64, h: f64| -> Sommet { [x, h, z] };
    let (a, b, c, e) = ([-10.0, -10.0], [10.0, -10.0], [10.0, 10.0], [-10.0, 10.0]);
    // dalle inclinée de 5,21 m à 0,21 m (comme 35) : triangles A (x <= z), B (x >= -z), C (x >= z), D (x <= -z)
    let dalle = |t: [[f64; 2]; 3]| vec![t.map(|q| s(q[0], q[1], 5.21 - 0.5 * q[1]))];
    let plein = |t: [[f64; 2]; 3]| vec![t.map(|q| s(q[0], q[1], plan(q[1])))];
    let (tri_a, tri_b, tri_c, tri_d) = ([a, e, c], [b, c, e], [a, b, c], [a, b, e]);
    let m = Materiau::Route;
    Some(match id {
        53 => extruder(&[[s(a[0], a[1], 5.0), s(e[0], e[1], 5.0), s(c[0], c[1], 5.0)]], &p, m),
        54 => extruder(&[[s(a[0], a[1], 5.0), s(e[0], e[1], 5.0), s(0.0, 0.0, 5.0)]], &p, m),
        55 => extruder(&[[s(a[0], a[1], 0.21), s(e[0], e[1], 0.21), s(c[0], c[1], 0.21)]], &p, m),
        56 => extruder(&[[s(a[0], a[1], 0.21), s(e[0], e[1], 0.21), s(0.0, 0.0, 0.21)]], &p, m),
        66 | 67 => {
            let (h, bas) = if id == 66 { (5.0, 4.79) } else { (0.21, 0.0) };
            extruder(&[[s(a[0], a[1], h), s(b[0], b[1], h), s(c[0], c[1], h)], [s(a[0], a[1], h), s(c[0], c[1], h), s(e[0], e[1], h)]], &Fond::Plein(bas), m)
        }
        71 => extruder(&[[s(a[0], a[1], 10.0), s(b[0], b[1], 10.0), s(c[0], c[1], 0.0)], [s(a[0], a[1], 10.0), s(c[0], c[1], 0.0), s(e[0], e[1], 0.0)]], &p, m),
        72 => extruder(&[[s(a[0], a[1], 10.0), s(b[0], b[1], 10.0), s(c[0], c[1], 0.0)], [s(a[0], a[1], 10.0), s(c[0], c[1], 0.0), s(e[0], e[1], 10.0)]], &p, m),
        73 => extruder(&[[s(a[0], a[1], 10.0), s(b[0], b[1], 0.0), s(c[0], c[1], 0.0)], [s(a[0], a[1], 10.0), s(c[0], c[1], 0.0), s(e[0], e[1], 0.0)]], &p, m),
        170 => extruder(&dalle(tri_a), &d, m),
        171 => extruder(&dalle(tri_b), &d, m),
        173 => extruder(&dalle(tri_c), &d, m),
        174 => extruder(&plein(tri_a), &p, m),
        175 => extruder(&plein(tri_b), &p, m),
        176 => extruder(&plein(tri_d), &p, m),
        177 => extruder(&plein(tri_c), &p, m),
        155 | 188 => {
            // 155 : le coin (-10 ; -10) hors du disque de rayon 20 centré en (10 ; 10) ; 188 : le disque lui-même
            let arc = arc20();
            let centre = if id == 155 { a } else { c };
            let v = |k: usize| s(arc[k][0], arc[k][1], 5.0);
            let tris: Vec<[Sommet; 3]> = if id == 155 {
                // éventail depuis le coin
                (0..16).map(|k| [s(centre[0], centre[1], 5.0), v(k), v(k + 1)]).collect()
            } else {
                // oreilles minces le long de l'arc (la tolérance des rayons sur le bord reste négligeable), puis éventail depuis le centre
                (0..8).map(|j| [v(2 * j), v(2 * j + 1), v(2 * j + 2)]).chain((0..8).map(|j| [s(centre[0], centre[1], 5.0), v(2 * j), v(2 * j + 2)])).collect()
            };
            extruder(&tris, &p, m)
        }
        _ => return None,
    })
}

fn decor(_id: u32) -> Vec<(Materiau, Triangle)> {
    Vec::new()
}

fn detecteur(_id: u32) -> Option<(i32, [f32; 3], [f32; 3])> {
    None
}

fn depart(_id: u32) -> Option<[f32; 3]> {
    None
}
