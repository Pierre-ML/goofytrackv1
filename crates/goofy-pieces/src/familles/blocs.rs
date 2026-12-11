//! Famille F4 et F5 : blocs, piliers, panneaux, poutres, murs rainurés, murs et coques courbes
//! (inventaire : docs/GODOT-PISTES.md, « Pistes officielles de PolyTrack »).
//!
//! Aucune de ces pièces n'a de détecteur ni de décalage de départ. Les formes viennent de mesures au rayon
//! et de la lecture des plans des pièces d'origine : boîtes, poteaux à chapiteau, poutres en croix, murs à
//! rainure chanfreinée (avec bosse centrale en biseau), cales triangulaires, quarts de cylindre creux, coque
//! de dôme, murs balayés le long d'une parabole. La géométrie est écrite ici (voir `blocs/forme.rs`).

mod forme;

use super::Famille;
use crate::{Materiau, Triangle};
use forme::{Forme, P};
use std::f64::consts::FRAC_PI_2;

/// Pièces refaites au critère (1 mm sur le dessus et le niveau roulant, boîtes, présence). Les quarts de pipe
/// 30 et 32 et le quart de dôme 51 sont écrits plus bas (`forme`) mais laissés hors de cette liste : leurs
/// sommets d'origine s'écartent de 0,2 à 0,4 mm du cercle de 20 m (bruit sans formule), ce qui donne jusqu'à
/// 4 mm (30, 32) et 18 mm (51) sur le dessus dans les zones presque verticales.
pub const FAMILLE: Famille = Famille {
    ids: &[
        19, 20, 21, 22, 26, 27, 28, 29, 31, 45, 46, 48, 50, 58, 59, 61, 62, 63, 64, 68, 69, 70, 101, 102, 104, 106, 107, 108, 111, 113, 114, 115, 116, 130, 168, 169, 87, 180, 181, 182, 183, 184,
    ],
    nom,
    solide,
    decor,
    detecteur,
    depart,
};

fn nom(id: u32) -> Option<&'static str> {
    Some(match id {
        19 => "PoteauChapiteau",
        20 => "PoteauFin",
        21 => "PoteauPied",
        22 => "PoteauPiedChapiteau",
        26 => "MurRainure",
        27 => "EnceinteRainuree",
        28 => "PoteauAngleRainure",
        29 => "BlocPlein",
        31 => "PanneauFin",
        45 => "PoteauPoutreDroite",
        46 => "PoteauPoutreCoude",
        48 => "PoteauPoutreCroix",
        50 => "QuartMurCirculaire",
        58 => "PanneauGrilleA",
        59 => "PanneauGrilleB",
        61 => "PanneauMotifA",
        62 => "PanneauMotifB",
        63 => "PanneauMotifC",
        64 => "PanneauMotifD",
        68 => "CaleRenversee",
        69 => "CaleRenverseeCoin",
        70 => "CaleRenverseeDemi",
        101 => "PoutreSurPied",
        102 => "PoutreSousPoteau",
        104 => "PoutreSurPiedCoude",
        106 => "PoutreSousPoteauCoude",
        107 => "PoutreSurPiedTe",
        108 => "PoutreTe",
        111 => "PoutreCroix",
        113 => "PoutreTraversePied",
        114 => "PoutreTraversePiedBas",
        115 => "PoutreTraverse",
        116 => "PoutreTraverseSousPoteau",
        130 => "PoutreEtroite",
        168 => "PoteauChapiteauIncline",
        169 => "PoteauPiedChapiteauIncline",
        30 => "QuartDePipeSurplomb",
        32 => "QuartDePipe",
        51 => "QuartDeDome",
        87 => "MurSurplombPlein",
        180 => "MurParaboleMontantDroit",
        181 => "MurParaboleMontantGauche",
        182 => "MurParaboleDescendantDroit",
        183 => "MurParaboleDescendantGauche",
        184 => "MurParaboleLongDroit",
        _ => return None,
    })
}

fn solide(id: u32) -> Option<Vec<(Materiau, Triangle)>> {
    let f = forme(id)?;
    Some(f.triangles().into_iter().map(|t| (Materiau::Bord, t)).collect())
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

type Boite = (P, P);

/// Boîte (x0, x1, y0, y1, z0, z1).
fn b(x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z1: f64) -> Boite {
    ([x0, y0, z0], [x1, y1, z1])
}

fn union(boites: &[Boite]) -> Forme {
    let mut f = Forme::nouvelle();
    f.union_boites(boites);
    f
}

fn forme(id: u32) -> Option<Forme> {
    Some(match id {
        // poteaux et blocs
        19 => union(&[b(-1.0, 1.0, 0.0, 4.5, -1.0, 1.0), b(-1.5, 1.5, 4.5, 5.0, -1.5, 1.5)]),
        20 => union(&[b(-1.0, 1.0, 0.0, 5.0, -1.0, 1.0)]),
        21 => union(&[b(-1.5, 1.5, 0.0, 0.5, -1.5, 1.5), b(-1.0, 1.0, 0.5, 5.0, -1.0, 1.0)]),
        22 => union(&[b(-1.5, 1.5, 0.0, 0.5, -1.5, 1.5), b(-1.0, 1.0, 0.5, 4.5, -1.0, 1.0), b(-1.5, 1.5, 4.5, 5.0, -1.5, 1.5)]),
        29 => union(&[b(-10.0, 10.0, 0.0, 5.0, -10.0, 10.0)]),
        // panneaux de 20 x 5 m, 0,21 m d'épaisseur (les motifs des 58 à 64 ne sont que de la triangulation)
        31 | 58 | 59 | 61 | 62 | 63 | 64 => union(&[b(-10.0, 10.0, 0.0, 5.0, -10.0, -9.79)]),
        130 => union(&[b(-0.98, 0.98, 0.0, 5.0, -10.0, 10.0)]),
        // poteaux et poutres en croix
        45 => union(&[b(-1.0, 1.0, 0.0, 5.0, -1.0, 1.0), POUTRE_Z]),
        46 => union(&[b(-1.0, 1.0, 0.0, 5.0, -1.0, 1.0), POUTRE_Z, b(-1.0, 10.0, 1.5, 3.5, -1.0, 1.0)]),
        48 => union(&[b(-1.0, 1.0, 0.0, 5.0, -1.0, 1.0), b(-1.0, 1.0, 1.5, 3.5, -10.0, 10.0), POUTRE_X]),
        101 => union(&[b(-1.0, 1.0, 0.0, 3.5, -1.0, 1.0), POUTRE_Z]),
        102 => union(&[POUTRE_Z, b(-1.0, 1.0, 3.5, 5.0, -1.0, 1.0)]),
        104 => union(&[b(-1.0, 1.0, 0.0, 3.5, -1.0, 1.0), POUTRE_Z, b(-1.0, 10.0, 1.5, 3.5, -1.0, 1.0)]),
        106 => union(&[POUTRE_Z, b(-1.0, 1.0, 3.5, 5.0, -1.0, 1.0), b(-1.0, 10.0, 1.5, 3.5, -1.0, 1.0)]),
        107 => union(&[b(-1.0, 1.0, 0.0, 3.5, -1.0, 1.0), POUTRE_Z, POUTRE_X]),
        108 => union(&[POUTRE_Z, POUTRE_X]),
        111 => union(&[b(-1.0, 1.0, 1.5, 3.5, -10.0, 10.0), POUTRE_X]),
        113 => union(&[b(-1.0, 1.0, 0.0, 5.0, -1.0, 1.0), POUTRE_X]),
        114 => union(&[b(-1.0, 1.0, 0.0, 3.5, -1.0, 1.0), POUTRE_X]),
        115 => union(&[POUTRE_X]),
        116 => union(&[POUTRE_X, b(-1.0, 1.0, 3.5, 5.0, -1.0, 1.0)]),
        // poteaux à chapiteau incliné
        168 => poteau_incline(false),
        169 => poteau_incline(true),
        // cales renversées : dessus plat à 10 m, dessous incliné de 0 à 10 m
        68 => hull(&[[-10.0, 0.0, -10.0], [-10.0, 10.0, -10.0], [-10.0, 10.0, 10.0], [10.0, 0.0, -10.0], [10.0, 10.0, -10.0], [10.0, 10.0, 10.0]]),
        69 => cale_renversee_coin(),
        70 => hull(&[[-10.0, 0.0, -10.0], [-10.0, 10.0, -10.0], [-10.0, 10.0, 10.0], [10.0, 10.0, -10.0], [10.0, 10.0, 10.0]]),
        // murs à rainure
        26 => {
            let mut f = Forme::nouvelle();
            mur_rainure(&mut f, -10.0, 10.0, &|u, t, y| [u, y, 10.0 - t]);
            f
        }
        27 => enceinte(),
        28 => poteau_angle(),
        // quarts de cylindre
        50 => quart_mur_circulaire(),
        87 => mur_surplomb_plein(),
        30 => quart_de_pipe(true),
        32 => quart_de_pipe(false),
        51 => {
            let mut f = Forme::nouvelle();
            f.coque_dome([10.0, 0.0, 10.0], R_EXT, R_INT, 32, 16);
            f
        }
        // murs balayés le long d'une parabole : (côté, hauteur au départ, longueur, descendant)
        180 => mur_parabole(1.0, 0.0, 20.0, false),
        181 => mur_parabole(-1.0, 0.0, 20.0, false),
        182 => mur_parabole(1.0, 5.0, 20.0, true),
        183 => mur_parabole(-1.0, 5.0, 20.0, true),
        184 => mur_parabole(1.0, 0.0, 40.0, false),
        _ => return None,
    })
}

const POUTRE_Z: Boite = ([-1.0, 1.5, -10.0], [1.0, 3.5, 1.0]);
const POUTRE_X: Boite = ([-10.0, 1.5, -1.0], [10.0, 3.5, 1.0]);

fn hull(pts: &[P]) -> Forme {
    let mut f = Forme::nouvelle();
    f.enveloppe(pts);
    f
}

/// Réunion de deux cales renversées (68 selon z et selon x) : dessus plat à 10 m, dessous formé de deux plans
/// inclinés qui se rejoignent sur la diagonale. Surface extérieure seulement (sans face interne).
fn cale_renversee_coin() -> Forme {
    let mut f = Forme::nouvelle();
    let (a, b, c, d) = ([-10.0, 0.0, -10.0], [-10.0, 0.0, 10.0], [10.0, 0.0, -10.0], [10.0, 0.0, 10.0]);
    let haut = |p: P| [p[0], 10.0, p[2]];
    // dessus et côtés verticaux
    f.tri(haut(a), haut(b), haut(c), [0.0, 1.0, 0.0]);
    f.tri(haut(b), haut(c), haut(d), [0.0, 1.0, 0.0]);
    f.tri(a, haut(a), haut(b), [-1.0, 0.0, 0.0]);
    f.tri(a, haut(b), b, [-1.0, 0.0, 0.0]);
    f.tri(a, c, haut(c), [0.0, 0.0, -1.0]);
    f.tri(a, haut(c), haut(a), [0.0, 0.0, -1.0]);
    f.tri(c, haut(c), haut(d), [1.0, 0.0, 0.0]);
    f.tri(b, haut(b), haut(d), [0.0, 0.0, 1.0]);
    // dessous : plan incliné selon z (côté x >= z) et plan incliné selon x (côté z >= x), arête commune a - haut(d)
    f.tri(a, c, haut(d), [0.0, -0.894, 0.447]);
    f.tri(a, b, haut(d), [0.447, -0.894, 0.0]);
    f
}

/// Poteau de 2 x 2 m à chapiteau de 3 x 3 m dont le dessus est incliné (de 4,25 à 5,75 m) ; avec pied de
/// 3 x 3 m sur 0,5 m si `pied`.
fn poteau_incline(pied: bool) -> Forme {
    let mut f = Forme::nouvelle();
    let bas = if pied { 0.5 } else { 0.0 };
    if pied {
        f.boite([-1.5, 0.0, -1.5], [1.5, 0.5, 1.5]);
    }
    // fût : dessus dans le plan du dessous du chapiteau, y = 4,5 - z / 2
    let mut fut = Vec::new();
    for x in [-1.0, 1.0] {
        for z in [-1.0, 1.0] {
            fut.push([x, bas, z]);
            fut.push([x, 4.5 - z / 2.0, z]);
        }
    }
    f.enveloppe(&fut);
    // chapiteau : dalle de 3 x 3 m, 0,5 m d'épaisseur verticale, dessous en y = 4,5 - z / 2
    let mut cap = Vec::new();
    for x in [-1.5, 1.5] {
        for z in [-1.5, 1.5] {
            cap.push([x, 4.5 - z / 2.0, z]);
            cap.push([x, 5.0 - z / 2.0, z]);
        }
    }
    f.enveloppe(&cap);
    f
}

/// Profondeur de la rainure (m) à la hauteur `y` : chanfrein de 1,5 à 2,1 m, fond de 2,1 à 4,1 m, chanfrein de
/// 4,1 à 4,4 m.
fn profondeur(y: f64) -> f64 {
    if y <= 1.5 || y >= 4.4 {
        0.0
    } else if y < 2.1 {
        0.5 * (y - 1.5) / 0.6
    } else if y <= 4.1 {
        0.5
    } else {
        0.5 * (4.4 - y) / 0.3
    }
}

/// Hauteurs où la profondeur de la rainure change de pente.
const PALIERS: [f64; 6] = [0.0, 1.5, 2.1, 4.1, 4.4, 5.0];

/// Mur rainuré de 1 m d'épaisseur sur 5 m de haut, `u` de `u0` à `u1`, rainure de 0,5 m de profondeur dans la
/// face avant (t = 0), interrompue au centre (u = 0) par une bosse à bouts en biseau de 45 degrés. `place(u, t, y)`
/// donne le point du monde (t : distance à la face avant, de 0 à 1).
fn mur_rainure(f: &mut Forme, u0: f64, u1: f64, place: &dyn Fn(f64, f64, f64) -> P) {
    let ext = |profil: &[(f64, f64)]| -> Vec<P> { [u0, u1].iter().flat_map(|&u| profil.iter().map(move |&(t, y)| place(u, t, y))).collect() };
    // partie arrière, sous la rainure et au-dessus
    f.enveloppe(&ext(&[(0.5, 0.0), (1.0, 0.0), (1.0, 5.0), (0.5, 5.0)]));
    f.enveloppe(&ext(&[(0.5, 0.0), (0.0, 0.0), (0.0, 1.5), (0.5, 2.1)]));
    f.enveloppe(&ext(&[(0.5, 5.0), (0.0, 5.0), (0.0, 4.4), (0.5, 4.1)]));
    // bosse centrale
    let mut bosse = Vec::new();
    for s in [-1.0, 1.0] {
        for y in [1.5, 4.4] {
            bosse.push(place(0.5 * s, 0.0, y));
        }
        for y in [2.1, 4.1] {
            bosse.push(place(1.0 * s, 0.5, y));
        }
    }
    f.enveloppe(&bosse);
}

/// Prisme de coupe horizontale variable : `empreinte(y)` donne le rectangle (x0, x1, z0, z1) à la hauteur y ;
/// un tronc de pyramide par palier de hauteur.
fn par_paliers(f: &mut Forme, empreinte: &dyn Fn(f64) -> [f64; 4]) {
    for w in PALIERS.windows(2) {
        let mut pts = Vec::new();
        for y in [w[0], w[1]] {
            let e = empreinte(y);
            for x in [e[0], e[1]] {
                for z in [e[2], e[3]] {
                    pts.push([x, y, z]);
                }
            }
        }
        f.enveloppe(&pts);
    }
}

/// Enceinte de 20 x 20 m : deux murs rainurés en L (+z et +x), joints dans le coin par un pilier dont la coupe
/// se rétrécit avec la rainure (les deux rainures s'arrêtent en biseau sur la diagonale).
fn enceinte() -> Forme {
    let mut f = Forme::nouvelle();
    mur_rainure(&mut f, -10.0, 9.0, &|u, t, y| [u, y, 10.0 - t]);
    mur_rainure(&mut f, -10.0, 9.0, &|u, t, y| [10.0 - t, y, u]);
    par_paliers(&mut f, &|y| {
        let c = 10.0 - profondeur(y);
        [9.0, c, 9.0, c]
    });
    f
}

/// Poteau d'angle de 1 x 1 m : le même coin, mais les deux rainures s'y creusent ensemble (encoche carrée).
fn poteau_angle() -> Forme {
    let mut f = Forme::nouvelle();
    par_paliers(&mut f, &|y| [9.0, 10.0 - profondeur(y), 9.0, 10.0]);
    par_paliers(&mut f, &|y| [9.0, 10.0, 9.0, 10.0 - profondeur(y)]);
    f
}

/// Rayons des coques courbes : la face extérieure a 0,00067 m de plus que le rayon nominal de 20 m.
const R_EXT: f64 = 20.000_67;
const R_INT: f64 = 19.79;

/// Quart de couronne de 20 m de rayon extérieur autour de (x = 10, z = 10), 0,21 m d'épaisseur, 5 m de haut,
/// en 16 pas.
fn quart_mur_circulaire() -> Forme {
    let n = 16;
    let pt = |r: f64, i: usize| {
        let a = i as f64 / n as f64 * FRAC_PI_2;
        [10.0 - r * a.cos(), 10.0 - r * a.sin()]
    };
    let mut section: Vec<[f64; 2]> = (0..=n).map(|i| pt(20.0, i)).collect();
    section.extend((0..=n).rev().map(|i| pt(19.79, i)));
    let mut f = Forme::nouvelle();
    f.balayage(&section, [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], &[[0.0; 3], [0.0, 5.0, 0.0]]);
    f
}

/// Bloc de 20 m de haut : sa face avant est un quart de cercle de 20 m (centre z = 10, y = 0) en 31 pas, qui
/// monte contre le mur en z = -10 puis revient en surplomb ; sections en (z, y), balayées sur x de -10 à 10.
fn mur_surplomb_plein() -> Forme {
    let n = 31;
    let mut section: Vec<[f64; 2]> = (0..=n)
        .map(|i| {
            let a = i as f64 / n as f64 * FRAC_PI_2;
            [10.0 - 20.0 * a.cos(), 20.0 * a.sin()]
        })
        .collect();
    section.push([-10.0, 20.0]);
    let mut f = Forme::nouvelle();
    f.balayage(&section, [0.0, 0.0, 1.0], [0.0, 1.0, 0.0], &[[-10.0, 0.0, 0.0], [10.0, 0.0, 0.0]]);
    f
}

/// Quart de pipe creux de 0,21 m d'épaisseur sur 20 m de large, en 32 pas. `surplomb` : quart de cercle de
/// centre (z = 10, y = 0), mur vertical en z = -10 qui se couche au-dessus de la piste ; sinon rampe de centre
/// (z = 10, y = 20) qui part du sol en z = 10 et se redresse en mur en z = -10.
fn quart_de_pipe(surplomb: bool) -> Forme {
    let n = 32;
    let pt = |r: f64, i: usize| {
        let a = i as f64 / n as f64 * FRAC_PI_2;
        if surplomb {
            [10.0 - r * a.cos(), r * a.sin()]
        } else {
            [10.0 - r * a.sin(), 20.0 - r * a.cos()]
        }
    };
    let mut section: Vec<[f64; 2]> = (0..=n).map(|i| pt(R_EXT, i)).collect();
    section.extend((0..=n).rev().map(|i| pt(R_INT, i)));
    let mut f = Forme::nouvelle();
    f.balayage(&section, [0.0, 0.0, 1.0], [0.0, 1.0, 0.0], &[[-10.0, 0.0, 0.0], [10.0, 0.0, 0.0]]);
    f
}

/// Mur rainuré de 5 m de haut balayé le long de z (de 10 à 10 - `longueur`, un pas de 1 m) : le pied suit la parabole
/// `(10 - z)^2 / (4 * longueur)` à partir de la hauteur `depart` (qui monte, ou qui descend si `descendant`).
/// Le mur fait 1 m d'épaisseur côté `cote` (+1 : x de 9 à 10 ; -1 : de -10 à -9), rainure sur la face extérieure.
fn mur_parabole(cote: f64, depart: f64, longueur: f64, descendant: bool) -> Forme {
    let k = 1.0 / (4.0 * longueur);
    let n = longueur as usize;
    // section (x, y) : mur de 5 m de haut, rainure sur la face extérieure
    let prof = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.5), (0.5, 2.1), (0.5, 4.1), (1.0, 4.4), (1.0, 5.0), (0.0, 5.0)];
    // (distance à la face intérieure, y) -> x
    let section: Vec<[f64; 2]> = prof.iter().map(|&(d, y)| [cote * (9.0 + d), y]).collect();
    let stations: Vec<P> = (0..=n)
        .map(|i| {
            let z = 10.0 - i as f64;
            let c = (10.0 - z) * (10.0 - z) * k;
            let y = if descendant { depart - c } else { depart + c };
            [0.0, y, z]
        })
        .collect();
    let mut f = Forme::nouvelle();
    f.balayage(&section, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], &stations);
    f
}
