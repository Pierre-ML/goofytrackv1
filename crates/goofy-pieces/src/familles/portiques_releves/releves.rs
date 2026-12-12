//! F6, routes relevées (159, 166, 167) : la route de 13,1 m à murs, inclinée en travers. L'inclinaison
//! est une rotation de la section autour de l'axe de la route, avec une hauteur multipliée par `kappa`
//! (la section est d'abord écrasée en hauteur, puis tournée) ; sur 166 et 167 l'angle croît de 0 à
//! 26,565 degrés sur 60 m (loi mesurée rangée par rangée, symétrique autour du milieu), `kappa` baissant
//! linéairement de 1 à 0,8944. Toutes les valeurs viennent de mesures au rayon sur les pièces d'origine.

use super::outils::{Sol, oreilles, sans_doublons};
use super::{BAS, BORD, DESSUS, PROFIL_BORD};
use crate::{Materiau, Triangle};

/// Hauteur du centre de la route au-dessus du sol de la grille (m).
pub(super) const NIVEAU: f64 = 5.0;
/// Pas des colonnes sur le dessus plat (m).
const PAS_COLONNE: f64 = 0.6477;
/// Nombre de colonnes (arêtes) du dessous.
const FOND: usize = 4;
/// Angle de roulis de 166 aux rangées z = 10 - k (une rangée par mètre), k de 0 à 30 ; la seconde moitié se
/// déduit par symétrie autour du milieu (z = -20) : angle(k) = ANGLE_FIN - angle(60 - k).
const ANGLES_166: [f64; 31] = [
    0.0, 0.000_243_1, 0.000_792_4, 0.001_673_3, 0.002_927_0, 0.004_694_2, 0.006_861_6, 0.009_457_5, 0.012_510_4, 0.016_049_1, 0.020_103_3, 0.024_727_8, 0.029_929_4, 0.035_712_0, 0.042_100_7,
    0.049_117_9, 0.056_783_9, 0.065_164_4, 0.074_241_6, 0.084_015_3, 0.094_484_0, 0.105_638_7, 0.117_484_0, 0.130_062_8, 0.143_242_9, 0.156_976_0, 0.171_294_5, 0.186_016_6, 0.201_083_5, 0.216_397_5,
    0.231_824_5,
];
/// Angle final (arctangente de 1/2).
pub(super) const ANGLE_FIN: f64 = 0.463_647_609;
/// Facteur de hauteur au bout de 166 (cosinus de l'angle final).
pub(super) const KAPPA_FIN: f64 = 0.894_427_191;

pub fn nom(id: u32) -> Option<&'static str> {
    Some(match id {
        159 => "RouteRelevee20",
        166 => "TorsionRelevee60",
        167 => "TorsionRelevee60Miroir",
        _ => return None,
    })
}

/// Section de la route (profil de la route à murs) : sommets (u, y) dans le sens trigonométrique, dessus
/// plat subdivisé en colonnes.
fn anneau(saillie: f64) -> Vec<[f64; 2]> {
    let bord = BORD - 1.0;
    let n = (bord / PAS_COLONNE).floor() as i32;
    // dessous : 4 colonnes de demi-largeur BORD / 2 (relevé sur l origine)
    let mut p = vec![[-BORD, BAS]];
    for k in -1..=1 {
        p.push([k as f64 * BORD / 2.0, BAS]);
    }
    p.push([BORD + saillie, BAS]);
    for &(x, y) in PROFIL_BORD.iter().rev() {
        p.push([x, y]);
    }
    for k in (-n..=n).rev() {
        p.push([k as f64 * PAS_COLONNE, DESSUS]);
    }
    for &(x, y) in PROFIL_BORD.iter() {
        p.push([-x, y]);
    }
    sans_doublons(&p)
}

/// Une rangée : position selon z, angle de roulis (positif : le côté +x monte) et facteur de hauteur.
#[derive(Clone, Copy)]
struct Rangee {
    z: f64,
    angle: f64,
    kappa: f64,
}

/// La section de la rangée dans le repère de la pièce : hauteur écrasée par `kappa`, rotation autour de z,
/// puis montée de 5 m.
fn section(anneau: &[[f64; 2]], r: Rangee) -> Vec<[f64; 3]> {
    let (c, s) = (r.angle.cos(), r.angle.sin());
    anneau.iter().map(|p| [p[0] * c - r.kappa * p[1] * s, p[0] * s + r.kappa * p[1] * c + NIVEAU, r.z]).collect()
}

/// Diagonale des faces hors du dessus plat (arêtes 0 à 5 puis les 5 dernières de l'anneau), selon la bande
/// modulo 4 : 1 si elle va du sommet `e` de la rangée amont au sommet `e + 1` de la rangée aval. Relevé sur
/// l'origine, le motif se répète tous les 4 mètres.
const DIAGONALES_MURS: [[bool; 11]; 4] = [
    [true, true, true, true, true, true, false, false, false, false, false],
    [true, true, false, false, false, false, false, false, false, false, false],
    [true, true, true, true, true, true, true, true, true, true, false],
    [true, false, false, false, false, true, false, true, true, true, true],
];

/// Vrai si la diagonale de la face de l'arête `e` de l'anneau, dans la bande `bande`, va du sommet `e` de la
/// rangée amont au sommet `e + 1` de la rangée aval. Relevé sur l'origine : sur le dessus plat une parité
/// de bande, avec les trois dernières colonnes inversées et la première (à gauche) décalée.
fn diagonale_directe(bande: usize, e: usize, colonnes: usize) -> bool {
    let fond = FOND;
    if e < fond {
        return e < 1; // dessous : la première colonne à gauche, relevé sur l origine
    }
    let e = e - fond + 1; // numérotation des relevés : 0 dessous, 1 chute, 2 à 5 mur, 6 à 23 dessus

    let (pair, r) = (bande % 2 == 0, bande % 4);
    if e >= 6 && e < 6 + colonnes {
        // colonne j, de gauche à droite (l'anneau va de droite à gauche)
        let j = colonnes - 1 - (e - 6);
        return if j == colonnes - 1 {
            true
        } else if j >= colonnes - 3 {
            !pair
        } else if j == 0 {
            pair || r == 3
        } else {
            pair
        };
    }
    DIAGONALES_MURS[r][if e < 6 { e } else { e - colonnes }]
}

/// Solide balayé entre les rangées (z décroissant), fermé par deux bouts.
fn balayage(s: &mut Sol, rangees: &[Rangee], saillie: f64, bouts: bool) {
    let a = anneau(saillie);
    let sections: Vec<Vec<[f64; 3]>> = rangees.iter().map(|&r| section(&a, r)).collect();
    let n = a.len();
    let colonnes = n - 10 - FOND;
    for (bande, w) in sections.windows(2).enumerate() {
        for j in 0..n {
            let k = (j + 1) % n;
            let (p0, q0, p1, q1) = (w[0][j], w[0][k], w[1][j], w[1][k]);
            // normale vers l'extérieur de l'anneau (sens trigonométrique : (dy, -dx))
            let vers = [q0[1] - p0[1], -(q0[0] - p0[0]), 0.0];
            let plat = |y: f64| (y - DESSUS).abs() < 1e-9;
            let m = if a[j][1] < DESSUS - 1e-9 || a[k][1] < DESSUS - 1e-9 || (plat(a[j][1]) && plat(a[k][1])) { Materiau::Route } else { Materiau::Bord };
            if diagonale_directe(bande, j, colonnes) {
                s.tri(m, p0, q0, q1, vers);
                s.tri(m, p0, q1, p1, vers);
            } else {
                s.tri(m, p0, q0, p1, vers);
                s.tri(m, q0, q1, p1, vers);
            }
        }
    }
    // bouts (relevé sur l origine) : la dalle mince du corps de la route sur toute la largeur, plus les deux
    // murs ; l intérieur de chaque mur sous la dalle n existe pas
    let _ = bouts;
    let dalle: Vec<usize> = (0..=FOND).chain([FOND + 1, FOND + 5, FOND + 6, n - 6, n - 5, n - 1]).collect();
    let mur_droit: Vec<usize> = (FOND + 1..=FOND + 5).collect();
    let mur_gauche: Vec<usize> = (n - 5..n).collect();
    for (idx, vers) in [(0usize, [0.0, 0.0, 1.0]), (sections.len() - 1, [0.0, 0.0, -1.0])] {
        for forme in [&dalle, &mur_droit, &mur_gauche] {
            let poly: Vec<[f64; 2]> = forme.iter().map(|&q| [sections[idx][q][0], sections[idx][q][1]]).collect();
            let z = sections[idx][0][2];
            for (i, j, k) in oreilles(&poly) {
                let f = |q: [f64; 2]| [q[0], q[1], z];
                s.tri(Materiau::Route, f(poly[i]), f(poly[j]), f(poly[k]), vers);
            }
        }
    }
}

pub fn solide(id: u32) -> Option<Vec<(Materiau, Triangle)>> {
    let mut s = Sol::default();
    match id {
        159 => {
            let r = |z| Rangee { z, angle: -0.463_619_8, kappa: 0.894_419 };
            balayage(&mut s, &[r(10.0), r(-10.0)], 0.0, true);
        }
        166 | 167 => {
            let rangees: Vec<Rangee> = (0..=60)
                .map(|k| {
                    let angle = if k <= 30 { ANGLES_166[k] } else { ANGLE_FIN - ANGLES_166[60 - k] };
                    Rangee { z: 10.0 - k as f64, angle, kappa: 1.0 - k as f64 / 60.0 * (1.0 - KAPPA_FIN) }
                })
                .collect();
            balayage(&mut s, &rangees, 0.0, false);
            if id == 167 {
                // 167 est le symétrique exact de 166 (x devient -x, le sens des triangles s'inverse)
                for (_, t) in s.tris.iter_mut() {
                    for v in t.iter_mut() {
                        v[0] = -v[0];
                    }
                    t.swap(1, 2);
                }
            }
        }
        _ => return None,
    }
    Some(s.tris)
}
