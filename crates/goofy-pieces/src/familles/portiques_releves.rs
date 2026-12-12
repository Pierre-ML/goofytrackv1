//! Portiques (départs, points de passage, arrivées) et virages relevés des pistes officielles.
//!
//! F1, portiques : 5, 6, 52 (route étroite de 13,1 m, murs des deux côtés), 75, 76, 77, 78 (dalle plate de
//! 20 ou 40 m) et 92, 93 (départ plat). F6, virages relevés : 159, 166, 167 (module `releves`) et 163 (module `virage`).
//! Les chiffres viennent de mesures au rayon sur les pièces d'origine (profil du portique, détecteur,
//! décalage de départ, voir `strox/ref/tests/pieces_standard.rs`) ; la géométrie est écrite ici.

use super::Famille;
use crate::{Materiau, Triangle};
use outils::Sol;

mod outils;
mod releves;
mod virage;

pub const FAMILLE: Famille = Famille {
    ids: &[5, 6, 52, 75, 76, 77, 78, 92, 93, 159, 163, 166, 167],
    nom,
    solide,
    decor,
    detecteur,
    depart,
};

/// Dessus roulant (m).
const DESSUS: f64 = 0.21;
/// Dessous de la route à murs (m).
const BAS: f64 = -0.000_670_090_3;
/// Bord extérieur de la route étroite (demi-largeur 13,13 m).
const BORD: f64 = 6.566_665;
/// Profil du bord de droite : (x, hauteur), du début de la rampe au bord extérieur.
const PROFIL_BORD: [(f64, f64); 5] = [(5.566_664_8, DESSUS), (5.683_121, 0.847_745_8), (6.066_664_9, 0.942_011_2), (6.450_208_9, 0.847_745_7), (BORD, DESSUS)];
/// Dessus et dessous de la poutre du portique.
const POUTRE_HAUT: f64 = 4.914_911_7;
const POUTRE_BAS: f64 = 4.1435;
/// Demi-épaisseur (selon z) du portique : un voile mince.
const DEMI_EPAISSEUR: f64 = 0.1065;
/// Demi-longueur des pièces (selon z).
const DEMI_Z: f64 = 10.0;

/// Pied gauche d'un portique, en mètres dans le repère de la pièce ; le pied droit en est le symétrique par
/// rapport à x = centre. `bas_gauche` et `bas_droit` sont les deux coins du pied (dans le sol), `bas_fin`
/// le point où le dessous de la rampe rejoint le dessous de la poutre, `haut_debut` le haut de la face
/// extérieure du pied, `haut_fin` le point où le dessus de la rampe s'arrête contre la poutre.
struct Pied {
    bas_gauche: [f64; 2],
    bas_droit: [f64; 2],
    bas_fin: [f64; 2],
    haut_debut: [f64; 2],
    haut_fin: [f64; 2],
}

/// Rampes de pente 8,6573 (portiques des routes de 13,1 m, pied de 0,55 m dans le bord de route).
fn pied_etroit() -> Pied {
    let haut = |x: f64| 1.23828 + 8.6573 * (x + 6.1);
    let bas = |y: f64| -5.8 + (y - 1.99589) / 8.6573;
    let xl = -6.1715;
    let xs = -6.1 + (POUTRE_BAS - 1.23828) / 8.6573;
    Pied { bas_gauche: [xl, 0.55], bas_droit: [bas(0.55), 0.55], bas_fin: [bas(POUTRE_BAS), POUTRE_BAS], haut_debut: [xl, haut(xl)], haut_fin: [xs, POUTRE_BAS] }
}

/// Rampes de pente 9,6702 (portiques des dalles plates de 20 et 40 m, pied au bord de la dalle).
fn pied_dalle() -> Pied {
    let haut = |x: f64| 2.10715 + 9.6702 * (x + 9.8);
    let bas = |y: f64| -9.6 + (y - 1.98638) / 9.6702;
    let xs = -9.8 + (POUTRE_BAS - 2.10715) / 9.6702;
    let y0 = haut(-10.0);
    Pied { bas_gauche: [-10.0, y0], bas_droit: [bas(y0), y0], bas_fin: [bas(POUTRE_BAS), POUTRE_BAS], haut_debut: [-10.0, haut(-10.0)], haut_fin: [xs, POUTRE_BAS] }
}

/// Portique symétrique par rapport à x = `centre` : deux rampes jointes par une poutre.
fn portique(s: &mut Sol, m: Materiau, centre: f64, g: &Pied) {
    let sym = |q: [f64; 2]| [2.0 * centre - q[0], q[1]];
    let mut p = vec![g.bas_gauche, g.bas_droit, g.bas_fin, sym(g.bas_fin), sym(g.bas_droit), sym(g.bas_gauche)];
    p.push(sym(g.haut_debut));
    p.push(sym(g.haut_fin));
    p.push([sym(g.haut_fin)[0], POUTRE_HAUT]);
    p.push([g.haut_fin[0], POUTRE_HAUT]);
    p.push(g.haut_fin);
    p.push(g.haut_debut);
    s.prisme_z(&p, -DEMI_EPAISSEUR, DEMI_EPAISSEUR, |_, _| m, Some(m));
}

/// Route de 13,1 m à murs des deux côtés, dessus plat à 0,21 m entre les bords. Les deux bouts sont fermés
/// comme à l'origine : une dalle pleine sur toute la largeur et, au-dessus, un polygone par mur (pas de
/// face au-dessus de la route entre les murs).
fn route_etroite(s: &mut Sol) {
    let mut p = vec![[-BORD, BAS], [BORD, BAS]];
    for &(x, y) in PROFIL_BORD.iter().rev() {
        p.push([x, y]);
    }
    for &(x, y) in PROFIL_BORD.iter() {
        p.push([-x, y]);
    }
    s.prisme_z(&p, -DEMI_Z, DEMI_Z, |a, b| if a[1] < DESSUS + 1e-9 && b[1] < DESSUS + 1e-9 { Materiau::Route } else { Materiau::Bord }, None);
    for (z, vers) in [(DEMI_Z, [0.0, 0.0, 1.0]), (-DEMI_Z, [0.0, 0.0, -1.0])] {
        let f = |q: [f64; 2]| [q[0], q[1], z];
        s.eventail(Materiau::Route, &[f([-BORD, BAS]), f([BORD, BAS]), f([BORD, DESSUS]), f([-BORD, DESSUS])], vers);
        for signe in [1.0, -1.0] {
            let mur: Vec<[f64; 3]> = PROFIL_BORD.iter().map(|&(x, y)| f([signe * x, y])).collect();
            s.eventail(Materiau::Bord, &mur, vers);
        }
    }
}

/// Dalle plate de 20 m de profondeur, de `x0` à `x1`, dessus à 0,21 m.
fn dalle(s: &mut Sol, x0: f64, x1: f64) {
    s.boite((x0, x1), (0.0, DESSUS), (-DEMI_Z, DEMI_Z), Materiau::Route);
}

/// Genre du portique d'une pièce : le matériau d'affichage de sa poutre.
fn genre(id: u32) -> Option<Materiau> {
    match id {
        52 | 75 | 77 => Some(Materiau::Passage),
        6 | 76 | 78 => Some(Materiau::Arrivee),
        _ => None,
    }
}

fn nom(id: u32) -> Option<&'static str> {
    Some(match id {
        5 => "DepartRoute",
        6 => "ArriveeRoute",
        52 => "PassageRoute",
        75 => "PassageDalle20",
        76 => "ArriveeDalle20",
        77 => "PassageDalle40",
        78 => "ArriveeDalle40",
        92 => "DepartDalle20",
        93 => "DepartDalle40",
        _ => return releves::nom(id).or_else(|| virage::nom(id)),
    })
}

fn solide(id: u32) -> Option<Vec<(Materiau, Triangle)>> {
    let mut s = Sol::default();
    match id {
        5 => route_etroite(&mut s),
        6 | 52 => {
            route_etroite(&mut s);
            portique(&mut s, genre(id)?, 0.0, &pied_etroit());
        }
        75 | 76 => {
            dalle(&mut s, -10.0, 10.0);
            portique(&mut s, genre(id)?, 0.0, &pied_dalle());
        }
        77 | 78 => {
            dalle(&mut s, -10.0, 30.0);
            portique(&mut s, genre(id)?, 10.0, &pied_dalle());
        }
        92 => dalle(&mut s, -10.0, 10.0),
        93 => dalle(&mut s, -10.0, 30.0),
        163 => return virage::solide(id),
        _ => return releves::solide(id),
    }
    Some(s.tris)
}

/// Étendue en x de la ligne de départ ou d'arrivée : toute la route ou toute la dalle.
fn etendue_ligne(id: u32) -> Option<(f64, f64)> {
    match id {
        5 | 6 => Some((-(BORD - 1.0), BORD - 1.0)),
        75 | 76 | 92 => Some((-10.0, 10.0)),
        77 | 78 | 93 => Some((-10.0, 30.0)),
        _ => None,
    }
}

fn decor(id: u32) -> Vec<(Materiau, Triangle)> {
    let Some((x0, x1)) = etendue_ligne(id) else { return Vec::new() };
    let mut s = Sol::default();
    let mut ligne = |m: Materiau, z0: f64, z1: f64| {
        let y = DESSUS + 0.003;
        s.eventail(m, &[[x0, y, z0], [x1, y, z0], [x1, y, z1], [x0, y, z1]], [0.0, 1.0, 0.0]);
    };
    match id {
        5 | 92 | 93 => ligne(Materiau::Depart, -0.3, 0.3),
        6 | 76 | 78 => {
            ligne(Materiau::Blanc, -0.9, -0.3);
            ligne(Materiau::Arrivee, 0.3, 0.9);
        }
        _ => {}
    }
    s.tris
}

/// Genre (0 point de passage, 1 arrivée), centre, taille : identiques à l'origine.
fn detecteur(id: u32) -> Option<(i32, [f32; 3], [f32; 3])> {
    Some(match id {
        52 => (0, [0.0, 2.2, 0.0], [10.5, 3.8, 1.0]),
        6 => (1, [0.0, 2.2, 0.0], [10.5, 3.8, 2.0]),
        75 => (0, [0.0, 2.2, 0.0], [18.25, 3.8, 1.0]),
        76 => (1, [0.0, 2.2, 0.0], [18.25, 3.8, 2.0]),
        77 => (0, [10.0, 2.2, 0.0], [38.25, 3.8, 1.0]),
        78 => (1, [10.0, 2.2, 0.0], [38.25, 3.8, 2.0]),
        _ => return None,
    })
}

/// Décalage de départ de la voiture : identique à l'origine.
fn depart(id: u32) -> Option<[f32; 3]> {
    match id {
        5 | 92 => Some([0.0, 0.35, 1.35]),
        93 => Some([-10.0, 0.35, 1.35]),
        _ => None,
    }
}
