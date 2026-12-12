//! F6, grand virage relevé de 90 m (163) : la route à murs de 13,1 m, inclinée en travers de 26,565 degrés
//! (même section que `releves`), balayée sur un quart de cercle de 90 m de rayon (centre en (90 ; 10)),
//! une rangée tous les 0,625 degré. La section n'a que ses 14 sommets (les deux murs, le dessus et le
//! dessous d'un seul tenant) ; les deux bouts ferment la dalle et les murs. Mesures au rayon sur l'origine.

use super::outils::{Sol, oreilles};
use super::releves::NIVEAU;
use super::{BAS, BORD, DESSUS, PROFIL_BORD};
use crate::{Materiau, Triangle};

pub fn nom(id: u32) -> Option<&'static str> {
    (id == 163).then_some("VirageRelevee90")
}

/// Rayon du virage (m) et centre (x, z).
const RAYON: f64 = 90.0;
const CENTRE: [f64; 2] = [90.0, 10.0];
/// Nombre de bandes : 144 de 0,625 degré.
const BANDES: usize = 144;
/// Retrait radial moyen (m) des rangées d origine : leurs sommets s écartent du cercle de 0 à 1,9 mm selon
/// l angle (courbe de l origine non circulaire) ; on centre l écart pour rester à moins de 1 mm.
const RETRAIT: f64 = 0.000_97;
/// Fin du dessus plat (m) : le pied intérieur des murs.
const PLAT: f64 = 5.18;

/// La section (u, h) dans le sens trigonométrique : dessous, mur droit, dessus d'un bout à l'autre, mur gauche.
fn section() -> Vec<[f64; 2]> {
    let mut p = vec![[-BORD, BAS], [BORD, BAS]];
    for &(x, y) in PROFIL_BORD.iter().rev() {
        p.push([x, y]);
    }
    p.push([PLAT, DESSUS]);
    p.push([-PLAT, DESSUS]);
    for &(x, y) in PROFIL_BORD.iter() {
        p.push([-x, y]);
    }
    p
}

/// Section inclinée (le côté +x descend) : abscisse vers le centre du virage et hauteur.
fn incline(p: [f64; 2]) -> [f64; 2] {
    let a: f64 = -super::releves::ANGLE_FIN;
    let (c, s) = (a.cos(), a.sin());
    [p[0] * c - super::releves::KAPPA_FIN * p[1] * s, p[0] * s + super::releves::KAPPA_FIN * p[1] * c + NIVEAU]
}

/// Point du solide : `xs` vers le centre du virage (m), hauteur `y`, rangée à l'angle `phi` (radians).
fn placer(phi: f64, xs: f64, y: f64) -> [f64; 3] {
    let r = RAYON - xs - RETRAIT;
    [CENTRE[0] - r * phi.cos(), y, CENTRE[1] - r * phi.sin()]
}

pub fn solide(id: u32) -> Option<Vec<(Materiau, Triangle)>> {
    if id != 163 {
        return None;
    }
    let mut s = Sol::default();
    let a = section();
    let n = a.len();
    let loc: Vec<[f64; 2]> = a.iter().map(|&p| incline(p)).collect();
    let phi = |i: usize| (i as f64) * 0.625_f64.to_radians();
    let plat = |y: f64| (y - DESSUS).abs() < 1e-9;
    for b in 0..BANDES {
        let (f0, f1) = (phi(b), phi(b + 1));
        for j in 0..n {
            let k = (j + 1) % n;
            let pt = |f: f64, i: usize| placer(f, loc[i][0], loc[i][1]);
            let (p0, q0, p1, q1) = (pt(f0, j), pt(f0, k), pt(f1, j), pt(f1, k));
            // normale vers l'extérieur de la section (sens trigonométrique : (dy, -dx)), tournée à l'angle de la bande
            let (dx, dy) = (loc[k][0] - loc[j][0], loc[k][1] - loc[j][1]);
            let fm = (f0 + f1) / 2.0;
            let vers = [dy * fm.cos(), -dx, dy * fm.sin()];
            let m = if a[j][1] < DESSUS - 1e-9 || a[k][1] < DESSUS - 1e-9 || (plat(a[j][1]) && plat(a[k][1])) { Materiau::Route } else { Materiau::Bord };
            s.tri(m, p0, q0, q1, vers);
            s.tri(m, p0, q1, p1, vers);
        }
    }
    // bouts : la dalle d'un bout à l'autre et les deux murs, sans l'intérieur sous la dalle
    let dalle = [0, 1, 2, 6, 7, 8, 9, 13];
    let mur_droit = [2, 3, 4, 5, 6];
    let mur_gauche = [9, 10, 11, 12, 13];
    for (i, sens) in [(0usize, -1.0), (BANDES, 1.0)] {
        let f = phi(i);
        // sens de la marche à l'angle f : (sin f, 0, -cos f) ; le bout de départ regarde en arrière
        let marche = [f.sin(), 0.0, -f.cos()];
        let vers = [sens * marche[0], 0.0, sens * marche[2]];
        for forme in [&dalle[..], &mur_droit[..], &mur_gauche[..]] {
            let poly: Vec<[f64; 2]> = forme.iter().map(|&q| loc[q]).collect();
            for (i0, j0, k0) in oreilles(&poly) {
                let g = |q: [f64; 2]| placer(f, q[0], q[1]);
                s.tri(Materiau::Route, g(poly[i0]), g(poly[j0]), g(poly[k0]), vers);
            }
        }
    }
    Some(s.tris)
}
