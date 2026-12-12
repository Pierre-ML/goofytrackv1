//! Famille F2 : routes, tuiles et virages à surface plate de PolyTrack (docs/GODOT-PISTES.md).
//!
//! Même profil de route que les pièces de Killer Loop (dessus plat à 0,21 m, bords de 0,94 m à 6,5667 m
//! de l'axe, mêmes raccords), mais géométrie écrite ici :
//! - les routes et tuiles sont des assemblages de zones planes (polygones convexes) et de rampes ;
//! - les virages sont le profil de la route balayé le long d'un arc polygonal (`balayage`) ;
//! - les reliefs (23, 24, 119) sont des boîtes posées sur la dalle.

use super::Famille;
use crate::{Materiau, Triangle};

type Tri = (Materiau, Triangle);

pub const FAMILLE: Famille = Famille { ids: IDS, nom, solide, decor, detecteur, depart };

/// Pièces au millimètre (test `pieces_standard`, écart normal : virages 36, 37, 83 : 0,5 / 0,8 / 1,3 mm ;
/// chicanes 41, 42, 164, 165 : 0,2 mm). Virages à dalles 94, 96, 97 : dalle au millimètre, bord approché à quelques
/// centimètres (voir `virage_dalles` et la tolérance `PIECES_BORD_APPROCHE` du test).
const IDS: &[u32] = &[0, 7, 8, 9, 23, 24, 25, 44, 119, 36, 37, 83, 41, 42, 164, 165, 94, 96, 97];

/// Dessus roulant (m).
const DESSUS: f64 = 0.21;
/// Dessous de la dalle (m).
const BAS: f64 = -0.000_670_090_3;
/// Bord extérieur de la route : distance à l'axe.
const BORD: f64 = 6.566_666_7;
/// Début du bord (fin du dessus plat).
const PLAT: f64 = BORD - 1.0;
/// Sommets du profil de bord, (distance à l'axe, hauteur) : rampe raide, replat à pente douce, sommet arrondi, retour symétrique.
const PROFIL: [(f64, f64); 5] = [(PLAT, DESSUS), (BORD - 0.883_333_3, 0.848), (BORD - 0.5, 0.942_011_24), (BORD - 0.116_666_7, 0.848), (BORD, DESSUS)];

/// Hauteur du dessus à la distance `u` de l'axe (la route est symétrique, `u` >= 0).
fn profil(u: f64) -> f64 {
    if u <= PROFIL[0].0 || u >= PROFIL[4].0 {
        return DESSUS;
    }
    for k in 0..4 {
        let ((u0, h0), (u1, h1)) = (PROFIL[k], PROFIL[k + 1]);
        if u <= u1 {
            return h0 + (h1 - h0) * (u - u0) / (u1 - u0);
        }
    }
    DESSUS
}

fn nom(id: u32) -> Option<&'static str> {
    Some(match id {
        0 => "RouteLarge",
        7 => "TuileDeuxCoins",
        8 => "TuileMurGaucheCoin",
        9 => "TuileMurDroiteCoin",
        23 => "DallePlinthe",
        24 => "DalleChampignon",
        25 => "DalleSimple",
        44 => "TuileQuatreCoins",
        119 => "RouteBosse",
        36 => "VirageR30",
        37 => "VirageR50",
        83 => "VirageR90",
        94 => "VirageDallesR50",
        96 => "VirageDallesR70",
        97 => "VirageDallesInterieurR50",
        41 => "ChicaneGauche60",
        42 => "ChicaneDroite60",
        164 => "ChicaneGauche80",
        165 => "ChicaneDroite80",
        _ => return None,
    })
}

fn decor(_id: u32) -> Vec<Tri> {
    Vec::new()
}

fn detecteur(_id: u32) -> Option<(i32, [f32; 3], [f32; 3])> {
    None
}

fn depart(_id: u32) -> Option<[f32; 3]> {
    None
}

fn solide(id: u32) -> Option<Vec<Tri>> {
    let mut s = Solide { tris: Vec::new(), bas: BAS };
    match id {
        0 => route(&mut s),
        119 => {
            route(&mut s);
            bosse(&mut s, 5.0, false);
        }
        23 => {
            s.bas = 0.0;
            s.zone(&rect(-10.0, 10.0, -10.0, 10.0, None, &[0, 1, 2, 3]));
            bosse(&mut s, 5.0, false);
        }
        24 => {
            s.bas = 0.0;
            s.zone(&rect(-10.0, 10.0, -10.0, 10.0, None, &[0, 1, 2, 3]));
            bosse(&mut s, 4.5, true);
        }
        25 => {
            s.bas = 0.0;
            s.zone(&rect(-10.0, 10.0, -10.0, 10.0, None, &[0, 1, 2, 3]));
        }
        7 => {
            s.zone(&rect(-PLAT, PLAT, -10.0, 10.0, None, &[0, 2]));
            for sx in [1.0, -1.0] {
                s.zone(&miroir(&rect(PLAT, 10.0, -10.0, PLAT, None, &[0, 1]), sx, 1.0));
                s.zones(&coin(sx, 1.0));
            }
        }
        44 => {
            s.zone(&rect(-PLAT, PLAT, -10.0, 10.0, None, &[0, 2]));
            for sx in [1.0, -1.0] {
                s.zone(&miroir(&rect(PLAT, 10.0, -PLAT, PLAT, None, &[1]), sx, 1.0));
                for sz in [1.0, -1.0] {
                    s.zones(&coin(sx, sz));
                }
            }
        }
        8 | 9 => {
            let sx = if id == 8 { 1.0 } else { -1.0 };
            s.zone(&miroir(&rect(-PLAT, PLAT, -10.0, 10.0, None, &[0, 2]), sx, 1.0));
            s.zone(&miroir(&rect(-BORD, -PLAT, -10.0, 10.0, Some([-1.0, 0.0, 0.0]), &[0, 2, 3]), sx, 1.0));
            s.zone(&miroir(&rect(PLAT, 10.0, -10.0, PLAT, None, &[0, 1]), sx, 1.0));
            s.zones(&coin(sx, 1.0));
        }
        36 => virage(&mut s, [30.0, 10.0], 30.0, 48),
        37 => virage(&mut s, [50.0, 10.0], 50.0, 80),
        83 => virage(&mut s, [90.0, 10.0], 90.0, 144),
        94 => virage_dalles(&mut s, 50.0, 64, true),
        96 => virage_dalles(&mut s, 70.0, 96, true),
        97 => virage_dalles(&mut s, 50.0, 96, false),
        41 => chicane(&mut s, 60.0, -20.0, 68),
        42 => chicane(&mut s, 60.0, 20.0, 68),
        164 => chicane(&mut s, 80.0, -20.0, 84),
        165 => chicane(&mut s, 80.0, 20.0, 84),
        _ => return None,
    }
    Some(s.tris)
}

// ---------------------------------------------------------------------------------------------
// Zones planes

/// Zone convexe du plan (x, z) : dessus plat, ou hauteur du profil évaluée en `u = a x + b z + c`.
#[derive(Clone)]
struct Zone {
    poly: Vec<[f64; 2]>,
    u: Option<[f64; 3]>,
    /// Arêtes (i vers i+1) qui portent un mur.
    murs: Vec<usize>,
}

impl Zone {
    fn hauteur(&self, p: [f64; 2]) -> f64 {
        match self.u {
            Some([a, b, c]) => profil(a * p[0] + b * p[1] + c),
            None => DESSUS,
        }
    }
}

fn rect(x0: f64, x1: f64, z0: f64, z1: f64, u: Option<[f64; 3]>, murs: &[usize]) -> Zone {
    Zone { poly: vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]], u, murs: murs.to_vec() }
}

/// Symétrique de la zone par rapport aux plans x = 0 (`sx` = -1) et z = 0 (`sz` = -1).
fn miroir(z: &Zone, sx: f64, sz: f64) -> Zone {
    Zone {
        poly: z.poly.iter().map(|p| [p[0] * sx, p[1] * sz]).collect(),
        u: z.u.map(|[a, b, c]| [a * sx, b * sz, c]),
        murs: z.murs.clone(),
    }
}

/// Coin arrondi du quart (+x, +z) d'une tuile : le dessus s'arrête sur un chanfrein à 45 degrés, bordé par une rampe.
fn coin(sx: f64, sz: f64) -> Vec<Zone> {
    let z = vec![
        Zone { poly: vec![[PLAT, PLAT], [7.0, PLAT], [PLAT, 7.0]], u: None, murs: vec![] },
        rect(PLAT, BORD, 7.0, 10.0, Some([1.0, 0.0, 0.0]), &[1, 2]),
        rect(7.0, 10.0, PLAT, BORD, Some([0.0, 1.0, 0.0]), &[1, 2]),
        Zone { poly: vec![[7.0, PLAT], [7.0, BORD], [BORD, 7.0], [PLAT, 7.0]], u: Some([1.0, 1.0, -7.0]), murs: vec![1] },
    ];
    z.iter().map(|q| miroir(q, sx, sz)).collect()
}

/// Route droite de 20 m (z de -10 à 10), bord à gauche et à droite.
fn route(s: &mut Solide) {
    s.zone(&rect(-PLAT, PLAT, -10.0, 10.0, None, &[0, 2]));
    s.zone(&rect(PLAT, BORD, -10.0, 10.0, Some([1.0, 0.0, 0.0]), &[0, 1, 2]));
    s.zone(&rect(-BORD, -PLAT, -10.0, 10.0, Some([-1.0, 0.0, 0.0]), &[0, 2, 3]));
}

// ---------------------------------------------------------------------------------------------
// Outils de maillage

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

struct Solide {
    tris: Vec<Tri>,
    /// Hauteur du dessous de la dalle.
    bas: f64,
}

impl Solide {
    /// Ajoute un triangle dont la normale regarde du côté de `vers` (les triangles dégénérés sont ignorés).
    fn tri(&mut self, m: Materiau, a: [f64; 3], b: [f64; 3], c: [f64; 3], vers: [f64; 3]) {
        let n = cross(sub(b, a), sub(c, a));
        if dot(n, n) < 1e-18 {
            return;
        }
        let (b, c) = if dot(n, vers) < 0.0 { (c, b) } else { (b, c) };
        let f = |p: [f64; 3]| [p[0] as f32, p[1] as f32, p[2] as f32];
        self.tris.push((m, [f(a), f(b), f(c)]));
    }

    /// Polygone convexe en éventail.
    fn eventail(&mut self, m: Materiau, pts: &[[f64; 3]], vers: [f64; 3]) {
        for k in 1..pts.len().saturating_sub(1) {
            self.tri(m, pts[0], pts[k], pts[k + 1], vers);
        }
    }

    /// Quadrilatère plan a b c d (dans cet ordre autour du contour).
    fn quad(&mut self, m: Materiau, a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3], vers: [f64; 3]) {
        self.tri(m, a, b, c, vers);
        self.tri(m, a, c, d, vers);
    }

    fn zones(&mut self, zs: &[Zone]) {
        for z in zs {
            self.zone(z);
        }
    }

    fn zone(&mut self, z: &Zone) {
        let haut = [0.0, 1.0, 0.0];
        // dessus
        match z.u {
            None => {
                let pts: Vec<[f64; 3]> = z.poly.iter().map(|p| [p[0], DESSUS, p[1]]).collect();
                self.eventail(Materiau::Route, &pts, haut);
            }
            Some([a, b, c]) => {
                // une bande par segment du profil : dans chacune, la hauteur est un plan
                let mut bornes = vec![f64::NEG_INFINITY];
                bornes.extend(PROFIL.iter().map(|p| p.0));
                bornes.push(f64::INFINITY);
                for w in bornes.windows(2) {
                    let mut p = z.poly.clone();
                    if w[0].is_finite() {
                        p = coupe(&p, [a, b, c - w[0]]);
                    }
                    if w[1].is_finite() {
                        p = coupe(&p, [-a, -b, w[1] - c]);
                    }
                    if p.len() < 3 {
                        continue;
                    }
                    let mat = if w[0] >= PLAT { Materiau::Bord } else { Materiau::Route };
                    let pts: Vec<[f64; 3]> = p.iter().map(|q| [q[0], z.hauteur(*q), q[1]]).collect();
                    self.eventail(mat, &pts, haut);
                }
            }
        }
        // dessous
        let pts: Vec<[f64; 3]> = z.poly.iter().map(|p| [p[0], self.bas, p[1]]).collect();
        self.eventail(Materiau::Route, &pts, [0.0, -1.0, 0.0]);
        // murs
        let n = z.poly.len() as f64;
        let centre = [z.poly.iter().map(|p| p[0]).sum::<f64>() / n, z.poly.iter().map(|p| p[1]).sum::<f64>() / n];
        for &i in &z.murs {
            let (p, q) = (z.poly[i], z.poly[(i + 1) % z.poly.len()]);
            let mut ts = vec![0.0, 1.0];
            if let Some([a, b, c]) = z.u {
                let (ua, ub) = (a * p[0] + b * p[1] + c, a * q[0] + b * q[1] + c);
                if (ub - ua).abs() > 1e-12 {
                    for (u, _) in PROFIL {
                        let t = (u - ua) / (ub - ua);
                        if t > 1e-9 && t < 1.0 - 1e-9 {
                            ts.push(t);
                        }
                    }
                }
            }
            ts.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let dehors = [(p[0] + q[0]) / 2.0 - centre[0], 0.0, (p[1] + q[1]) / 2.0 - centre[1]];
            for w in ts.windows(2) {
                let pt = |t: f64| [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
                let (a, b) = (pt(w[0]), pt(w[1]));
                let (ha, hb) = (z.hauteur(a), z.hauteur(b));
                self.quad(Materiau::Route, [a[0], self.bas, a[1]], [b[0], self.bas, b[1]], [b[0], hb, b[1]], [a[0], ha, a[1]], dehors);
            }
        }
    }

    /// Boîte [x0, x1] x [y0, y1] x [z0, z1] sans dessous ni dessus (les parois seulement).
    fn parois(&mut self, m: Materiau, x: [f64; 2], y: [f64; 2], z: [f64; 2]) {
        let c = [(x[0] + x[1]) / 2.0, (y[0] + y[1]) / 2.0, (z[0] + z[1]) / 2.0];
        let pt = |a: f64, b: f64, h: f64| [a, h, b];
        let coins = [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]];
        for i in 0..4 {
            let (p, q) = (coins[i], coins[(i + 1) % 4]);
            let dehors = [(p[0] + q[0]) / 2.0 - c[0], 0.0, (p[1] + q[1]) / 2.0 - c[2]];
            self.quad(m, pt(p[0], p[1], y[0]), pt(q[0], q[1], y[0]), pt(q[0], q[1], y[1]), pt(p[0], p[1], y[1]), dehors);
        }
    }

    /// Rectangle horizontal à la hauteur `y`, tourné vers le haut ou vers le bas.
    fn horizontal(&mut self, m: Materiau, x: [f64; 2], z: [f64; 2], y: f64, haut: bool) {
        let v = if haut { 1.0 } else { -1.0 };
        self.quad(m, [x[0], y, z[0]], [x[1], y, z[0]], [x[1], y, z[1]], [x[0], y, z[1]], [0.0, v, 0.0]);
    }
}

/// Garde la partie du polygone convexe où `a x + b z + c >= 0` (Sutherland-Hodgman).
fn coupe(poly: &[[f64; 2]], [a, b, c]: [f64; 3]) -> Vec<[f64; 2]> {
    let f = |p: [f64; 2]| a * p[0] + b * p[1] + c;
    let mut sortie = Vec::new();
    for i in 0..poly.len() {
        let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
        let (fp, fq) = (f(p), f(q));
        if fp >= 0.0 {
            sortie.push(p);
        }
        if (fp > 0.0 && fq < 0.0) || (fp < 0.0 && fq > 0.0) {
            let t = fp / (fp - fq);
            sortie.push([p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]);
        }
    }
    sortie
}

// ---------------------------------------------------------------------------------------------
// Reliefs centraux (23, 24, 119)

/// Socle de 3 x 3 m et 0,5 m de haut au centre de la dalle, colonne de 2 x 2 m jusqu'à `haut` ; avec `toit`,
/// la colonne s'arrête à `haut` et porte une plaque de 3 x 3 m et 0,5 m d'épaisseur (dessus à `haut` + 0,5 m).
fn bosse(s: &mut Solide, haut: f64, toit: bool) {
    let (socle, demi, col) = (0.71, 1.5, 1.0);
    // socle : dessus en anneau autour de la colonne
    s.parois(Materiau::Route, [-demi, demi], [DESSUS, socle], [-demi, demi]);
    for (x, z) in [([-demi, demi], [col, demi]), ([-demi, demi], [-demi, -col]), ([col, demi], [-col, col]), ([-demi, -col], [-col, col])] {
        s.horizontal(Materiau::Route, x, z, socle, true);
    }
    if toit {
        s.parois(Materiau::Route, [-col, col], [socle, haut], [-col, col]);
        let (bas, dessus) = (haut, haut + 0.5);
        s.parois(Materiau::Route, [-demi, demi], [bas, dessus], [-demi, demi]);
        s.horizontal(Materiau::Route, [-demi, demi], [-demi, demi], dessus, true);
        for (x, z) in [([-demi, demi], [col, demi]), ([-demi, demi], [-demi, -col]), ([col, demi], [-col, col]), ([-demi, -col], [-col, col])] {
            s.horizontal(Materiau::Route, x, z, bas, false);
        }
    } else {
        s.parois(Materiau::Route, [-col, col], [socle, haut], [-col, col]);
        s.horizontal(Materiau::Route, [-col, col], [-col, col], haut, true);
    }
}

// ---------------------------------------------------------------------------------------------
// Virages

/// Distances à l'axe des sommets du profil, de gauche à droite, avec leurs hauteurs.
fn coupe_route() -> Vec<(f64, f64)> {
    let mut v: Vec<(f64, f64)> = PROFIL.iter().rev().map(|&(u, h)| (-u, h)).collect();
    v.extend(PROFIL.iter().map(|&(u, h)| (u, h)));
    v
}

/// Diagonales des quadrilatères du dessus des virages (36, 37, 83), relevées sur l'origine : un motif de période
/// 4 anneaux, propre à chaque segment de la coupe (de gauche à droite : rampe, replat, sommet, replat, route,
/// replat, sommet, replat, rampe), le même pour les trois rayons. `false` : diagonale de (anneau k, sommet j) à
/// (k + 1, j + 1) ; `true` : de (k, j + 1) à (k + 1, j). La surface ne change pas, mais les points de contact de
/// la coque contre un bord en dépendent (un point de plus ou de moins dans le jeu de contacts).
const MOTIF_VIRAGE: [[bool; 4]; 9] = [
    [false, true, false, true],
    [false, true, false, true],
    [false, true, false, true],
    [true, true, false, true],
    [false, false, true, true],
    [false, true, false, false],
    [true, true, false, false],
    [true, true, false, false],
    [true, true, false, false],
];

fn motif_virage(k: usize, j: usize) -> bool {
    MOTIF_VIRAGE[j][k % 4]
}

/// Route balayée le long d'un arc polygonal de `n` segments, du point (O.x - R, O.z) vers (O.x, O.z - R)
/// (angle de 180 à 270 degrés autour du centre `o`) ; l'axe passe par les sommets du polygone. Dans l'origine, les
/// anneaux tombent aux mêmes angles mais sont rentrés de 0 à 1,1 mm (R 50) d'un anneau à l'autre, motif symétrique
/// autour du milieu sans loi retrouvée (ni polygone régulier plus fin, ni courbe de Bézier comme les chicanes) : le
/// rayon refait est rentré d'une constante, 1,25e-5 R.
fn virage(s: &mut Solide, o: [f64; 2], r: f64, n: usize) {
    let anneaux: Vec<([f64; 2], [f64; 2])> = (0..=n)
        .map(|k| {
            let a = (180.0 + 90.0 * k as f64 / n as f64).to_radians();
            let dir = [a.cos(), a.sin()];
            { let re = r * (1.0 - 1.25e-5); ([o[0] + re * dir[0], o[1] + re * dir[1]], dir) }
        })
        .collect();
    balayage(s, &anneaux, &motif_virage);
}

/// Balaye la coupe de la route le long d'une suite d'anneaux (point de l'axe, direction latérale).
fn balayage(s: &mut Solide, anneaux: &[([f64; 2], [f64; 2])], motif: &dyn Fn(usize, usize) -> bool) {
    balayage_coupe(s, anneaux, &coupe_route(), [true, true], motif);
}

/// Balayage d'une coupe quelconque (`murs` : un mur vertical au premier et/ou au dernier point de la coupe).
fn balayage_coupe(s: &mut Solide, anneaux: &[([f64; 2], [f64; 2])], coupe: &[(f64, f64)], murs: [bool; 2], motif: &dyn Fn(usize, usize) -> bool) {
    let pt = |a: &([f64; 2], [f64; 2]), d: f64, h: f64| [a.0[0] + a.1[0] * d, h, a.0[1] + a.1[1] * d];
    let (g, dr) = (coupe[0].0, coupe[coupe.len() - 1].0);
    for (k, w) in anneaux.windows(2).enumerate() {
        let (a, b) = (&w[0], &w[1]);
        // dessus
        for (j, c) in coupe.windows(2).enumerate() {
            let (d0, h0) = c[0];
            let (d1, h1) = c[1];
            let mat = if d0.abs().max(d1.abs()) > PLAT + 1e-9 && d0.abs().min(d1.abs()) >= PLAT - 1e-9 { Materiau::Bord } else { Materiau::Route };
            let (p0, p1, p2, p3) = (pt(a, d0, h0), pt(a, d1, h1), pt(b, d1, h1), pt(b, d0, h0));
            if motif(k, j) {
                s.quad(mat, p1, p2, p3, p0, [0.0, 1.0, 0.0]);
            } else {
                s.quad(mat, p0, p1, p2, p3, [0.0, 1.0, 0.0]);
            }
        }
        // dessous
        s.quad(Materiau::Route, pt(a, g, s.bas), pt(a, dr, s.bas), pt(b, dr, s.bas), pt(b, g, s.bas), [0.0, -1.0, 0.0]);
        // murs de part et d'autre
        for (i, (d, h, signe)) in [(g, coupe[0].1, -1.0), (dr, coupe[coupe.len() - 1].1, 1.0)].into_iter().enumerate() {
            if !murs[i] {
                continue;
            }
            let vers = [a.1[0] * signe, 0.0, a.1[1] * signe];
            s.quad(Materiau::Route, pt(a, d, s.bas), pt(b, d, s.bas), pt(b, d, h), pt(a, d, h), vers);
        }
    }
    // bouts
    for (an, signe) in [(&anneaux[0], -1.0), (&anneaux[anneaux.len() - 1], 1.0)] {
        let (a, b) = (anneaux[0].0, anneaux[1].0);
        let (c, d) = (anneaux[anneaux.len() - 2].0, anneaux[anneaux.len() - 1].0);
        let t = if signe < 0.0 { [a[0] - b[0], 0.0, a[1] - b[1]] } else { [d[0] - c[0], 0.0, d[1] - c[1]] };
        for c in coupe.windows(2) {
            let (d0, h0) = c[0];
            let (d1, h1) = c[1];
            s.quad(Materiau::Route, pt(an, d0, s.bas), pt(an, d1, s.bas), pt(an, d1, h1), pt(an, d0, h0), t);
        }
    }
}

/// Nombre de segments du polygone qui approche la courbe de Bézier d'une chicane (pas régulier en paramètre).
const CHICANE_POLYGONE: usize = 64;
/// Diagonales des quadrilatères du dessus des chicanes à gauche (41, 164), relevées sur l'origine comme
/// [`MOTIF_VIRAGE`] (période 4 anneaux depuis le bout z = 10) : celui des virages, segments 3 et 5 échangés.
/// Les chicanes à droite (42, 165) en sont le miroir.
const MOTIF_CHICANE: [[bool; 4]; 9] = [
    [false, true, false, true],
    [false, true, false, true],
    [false, true, false, true],
    [false, true, false, false],
    [false, false, true, true],
    [true, true, false, true],
    [true, true, false, false],
    [true, true, false, false],
    [true, true, false, false],
];

/// Longueur des poignées de la courbe de Bézier d'une chicane, le long de z (m), pour 60 comme pour 80 m.
const CHICANE_POIGNEE: f64 = 30.0;

/// Chicane en S de (0 ; 10) à (`dx` ; 10 - `dz`), construction relevée sur l'origine (41, 42, 164, 165) :
/// 1. l'axe est une courbe de Bézier cubique aux poignées de 30 m le long de z (tangente le long de z aux deux
///    bouts, symétrique par rotation de 180 degrés autour du milieu) ;
/// 2. la courbe est remplacée par le polygone de ses 65 points à pas régulier en paramètre (64 segments) ;
/// 3. chaque sommet du polygone reçoit une direction : la bissectrice des deux côtés qui s'y joignent (aux deux
///    bouts, la tangente de la courbe) ;
/// 4. les `n` + 1 anneaux de la route sont posés à pas régulier en longueur d'arc le long du polygone (sur ses
///    côtés, pas sur la courbe), et tournés selon l'angle interpolé linéairement entre les directions des deux
///    sommets du côté où ils tombent.
/// Écart à l'origine : position des anneaux 0,02 mm, angle 0,0001 degré. Une courbe lissée (Bézier échantillonnée
/// finement, ou anneaux tournés selon la tangente exacte) laissait 2 à 4 mm d'écart en dents de scie le long de
/// la route : c'est la marque du polygone de 64 côtés.
fn chicane(s: &mut Solide, dz: f64, dx: f64, n: usize) {
    let p = [[0.0, 10.0], [0.0, 10.0 - CHICANE_POIGNEE], [dx, 10.0 - dz + CHICANE_POIGNEE], [dx, 10.0 - dz]];
    let bezier = |t: f64| -> [f64; 2] {
        let u = 1.0 - t;
        let c = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
        [0, 1].map(|k| (0..4).map(|i| c[i] * p[i][k]).sum())
    };
    let m = CHICANE_POLYGONE;
    let poly: Vec<[f64; 2]> = (0..=m).map(|i| bezier(i as f64 / m as f64)).collect();
    let unitaire = |a: [f64; 2], b: [f64; 2]| {
        let v = [b[0] - a[0], b[1] - a[1]];
        let l = (v[0] * v[0] + v[1] * v[1]).sqrt();
        [v[0] / l, v[1] / l]
    };
    // angle de la direction de chaque sommet (bissectrice ; aux bouts, tangente le long de -z)
    let angles: Vec<f64> = (0..=m)
        .map(|i| {
            let d = if i == 0 || i == m {
                [0.0, -1.0]
            } else {
                let (a, b) = (unitaire(poly[i - 1], poly[i]), unitaire(poly[i], poly[i + 1]));
                [a[0] + b[0], a[1] + b[1]]
            };
            d[1].atan2(d[0])
        })
        .collect();
    let mut cumul = vec![0.0f64; m + 1];
    for i in 1..=m {
        let (a, b) = (poly[i - 1], poly[i]);
        cumul[i] = cumul[i - 1] + ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
    }
    let total = cumul[m];
    let anneaux: Vec<([f64; 2], [f64; 2])> = (0..=n)
        .map(|k| {
            let cible = total * k as f64 / n as f64;
            let i = cumul.partition_point(|&c| c < cible).clamp(1, m);
            let f = ((cible - cumul[i - 1]) / (cumul[i] - cumul[i - 1])).clamp(0.0, 1.0);
            let (a, b) = (poly[i - 1], poly[i]);
            let q = [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f];
            let angle = angles[i - 1] + (angles[i] - angles[i - 1]) * f;
            let v = [angle.cos(), angle.sin()];
            (q, [v[1], -v[0]])
        })
        .collect();
    // chicane à droite : le miroir de la chicane à gauche (segments de la coupe inversés, diagonales retournées)
    let motif = |k: usize, j: usize| if dx < 0.0 { MOTIF_CHICANE[j][k % 4] } else { !MOTIF_CHICANE[8 - j][k % 4] };
    balayage(s, &anneaux, &motif);
}

// ---------------------------------------------------------------------------------------------
// Virages à dalles (94, 96, 97) : un mur en arc sur un côté, de l'autre côté des dalles de 20 m
//
// Relevé sur l'origine (la dalle est refaite au millimètre, le bord seulement approché) :
// - 94 (R 50, 702 triangles), 96 (R 70, 1038), 97 (R 50, mur à l'intérieur, 1038) : un seul bord (le demi-profil de
//   la route : sommets à 5,18 / 5,5667 m de l'axe à 0,21 m, 5,683 et 6,45 m à 0,8477 m, 6,0667 m à 0,942 m, 6,5667 m
//   à 0,21 et -0,0007 m), balayé en anneaux rigides (largeur de chaque anneau exacte au centième de mm) ;
// - les anneaux tombent sur une grille de 64 (94) ou 96 (96, 97) pas réguliers en longueur d'arc, sauf les pas
//   2 mod 4 qui manquent (49 et 73 anneaux) ; leur orientation suit l'angle du pas à 0,02 degré près ;
// - le dessus plat est un seul polygone à 0,21 m : la ligne des sommets à 5,18 m et l'escalier des dalles gardées,
//   les carrés de 20 m de la grille qui touchent le côté plat du bord, sauf ceux dont le centre est à plus de 10 m du
//   rayon d'axe de l'autre côté (94 et 97 : (0 ; 0), (0 ; -20), (20 ; -20), (20 ; -40), (40 ; -40) ; 96 : (0 ; 0),
//   (0 ; -20), (0 ; -40), (20 ; -40), (20 ; -60), (40 ; -60), (60 ; -60)), coupés par le bord ; ses 5 coins d'escalier
//   sont à 0,21 et 0 m (le dessous est un polygone entre ces coins à 0 m et le pied du bord à -0,0007 m) ;
// - mais chaque anneau est décalé vers le centre du virage de 0 à 26 mm (94) ou 0 à 39 mm (96, 97), d'un anneau à
//   l'autre, sans suite simple : ni sagitta d'un polygone (régulier en angle, en paramètre de Bézier ou en longueur,
//   de 2 à 200 côtés), ni rééchantillonnage d'un chemin. Les décalages de 96 (R 70) et de 97 (R 50) sont les mêmes au
//   centième de mm, anneau par anneau : ils ne viennent donc pas de la courbe mais de la bande droite de départ, et
//   ne se recalculent pas à partir de quelques paramètres. Le bord refait est donc posé sur le cercle exact, rentré
//   d'un décalage constant (`DALLES_DECALAGE_PAR_PAS`), avec les mêmes pas manquants que l'origine.

/// Décalage du bord d'un virage à dalles vers le centre, par pas d'anneau (m) : la meilleure loi simple trouvée.
/// L'origine décale ses anneaux de 0 à 0,4 mm fois le nombre de pas (26 mm pour 64 pas, 39 mm pour 96), sauf les
/// deux anneaux de bout, posés juste ; un décalage constant à mi-chemin divise par deux l'écart maximal.
const DALLES_DECALAGE_PAR_PAS: f64 = 0.000_2;

/// Anneaux d'un quart de cercle de rayon `r` autour de `o`, de 180 à 270 degrés, `n` segments, tous rentrés de
/// `rentre` vers le centre sauf les deux anneaux de bout. Comme dans l'origine, les pas 2 mod 4 n'ont pas d'anneau
/// (le bord y est une corde de deux pas, plus rentrée au milieu).
fn anneaux_arc(o: [f64; 2], r: f64, n: usize, rentre: f64) -> Vec<([f64; 2], [f64; 2])> {
    (0..=n)
        .filter(|k| k % 4 != 2)
        .map(|k| {
            let a = (180.0 + 90.0 * k as f64 / n as f64).to_radians();
            let dir = [a.cos(), a.sin()];
            let re = if k == 0 || k == n { r } else { r - rentre };
            ([o[0] + re * dir[0], o[1] + re * dir[1]], dir)
        })
        .collect()
}

/// Virage à dalles de rayon d'axe `r` autour de `o` = (r ; 10). `mur_dehors` : le mur en arc est sur le bord extérieur
/// (rayon r + BORD) et les dalles sont à l'intérieur du cercle (94, 96) ; sinon le mur est sur le bord intérieur
/// (rayon r - BORD) et les dalles sont à l'extérieur du cercle (97). Les dalles sont les carrés de 20 m de la grille
/// qui touchent le côté plat du bord, sauf ceux dont le centre est à plus de 10 m du rayon d'axe du côté opposé
/// (mesuré sur l'origine) ; le dessus plat s'arrête au bas du bord.
fn virage_dalles(s: &mut Solide, r: f64, n: usize, mur_dehors: bool) {
    let o = [r, 10.0];
    let anneaux = anneaux_arc(o, r, n, DALLES_DECALAGE_PAR_PAS * n as f64);
    let signe = if mur_dehors { 1.0 } else { -1.0 };
    // coupe du mur : du côté du mur (mur au premier point si intérieur, au dernier si extérieur) vers le plat
    let profil_mur: Vec<(f64, f64)> = if mur_dehors {
        PROFIL.to_vec()
    } else {
        PROFIL.iter().rev().map(|&(u, h)| (-u, h)).collect()
    };
    balayage_coupe(s, &anneaux, &profil_mur, if mur_dehors { [false, true] } else { [true, false] }, &|_, _| false);
    // sommets du polygone du plat, aux anneaux
    let plat: Vec<[f64; 2]> = anneaux.iter().map(|(p, d)| [p[0] + d[0] * signe * PLAT, p[1] + d[1] * signe * PLAT]).collect();
    // demi-plans : (a, b, c) avec a x + b z + c >= 0 côté dessus plat du mur (intérieur si mur dehors, extérieur sinon)
    let plans: Vec<[f64; 3]> = plat
        .windows(2)
        .map(|w| {
            let (p, q) = (w[0], w[1]);
            let (mut a, mut b) = (q[1] - p[1], p[0] - q[0]);
            let l = (a * a + b * b).sqrt();
            a /= l;
            b /= l;
            let mut c = -(a * p[0] + b * p[1]);
            // orienter vers le centre `o` (intérieur du cercle)
            if a * o[0] + b * o[1] + c < 0.0 {
                a = -a;
                b = -b;
                c = -c;
            }
            [a, b, c]
        })
        .collect();
    let present = |cx: f64, cz: f64| -> bool {
        // distances au centre : du centre du carré, de son point le plus proche, de son coin le plus loin
        let d = ((cx - o[0]).powi(2) + (cz - o[1]).powi(2)).sqrt();
        let proche = ((cx - o[0]).abs() - 10.0).max(0.0).hypot(((cz - o[1]).abs() - 10.0).max(0.0));
        let loin = ((cx - o[0]).abs() + 10.0).hypot((cz - o[1]).abs() + 10.0);
        let garde = if mur_dehors { d > r - 10.0 && proche < r + PLAT } else { d < r + 10.0 && loin > r - PLAT };
        garde && cx - 10.0 >= -10.0 - 1e-9 && cx + 10.0 <= r + 1e-9 && cz + 10.0 <= 10.0 + 1e-9 && cz - 10.0 >= -r - 1e-9
    };
    let mut cx = 0.0;
    while cx + 10.0 <= r + 1e-9 {
        let mut cz = 0.0;
        while cz - 10.0 >= -r - 1e-9 {
            if present(cx, cz) {
                let carre = vec![[cx - 10.0, cz - 10.0], [cx + 10.0, cz - 10.0], [cx + 10.0, cz + 10.0], [cx - 10.0, cz + 10.0]];
                let mut morceaux: Vec<Vec<[f64; 2]>> = Vec::new();
                if mur_dehors {
                    let mut p = carre.clone();
                    for pl in &plans {
                        p = coupe(&p, *pl);
                    }
                    morceaux.push(p);
                } else {
                    // carré moins le disque : morceaux convexes (dehors du plan i, dedans des plans précédents)
                    let mut dedans = carre.clone();
                    for pl in &plans {
                        let moins = [-pl[0], -pl[1], -pl[2]];
                        morceaux.push(coupe(&dedans, moins));
                        dedans = coupe(&dedans, *pl);
                    }
                }
                for p in morceaux.into_iter().filter(|p| p.len() >= 3) {
                    // murs : arêtes sur un bord de dalle dont la dalle voisine est absente
                    let mut murs = Vec::new();
                    for i in 0..p.len() {
                        let (a, b) = (p[i], p[(i + 1) % p.len()]);
                        let sur = |v: f64, w: f64| (a[0] - v).abs() < 1e-7 && (b[0] - v).abs() < 1e-7 && w == 0.0;
                        let surz = |v: f64| (a[1] - v).abs() < 1e-7 && (b[1] - v).abs() < 1e-7;
                        let voisin = if sur(cx - 10.0, 0.0) {
                            Some((cx - 20.0, cz))
                        } else if sur(cx + 10.0, 0.0) {
                            Some((cx + 20.0, cz))
                        } else if surz(cz - 10.0) {
                            Some((cx, cz - 20.0))
                        } else if surz(cz + 10.0) {
                            Some((cx, cz + 20.0))
                        } else {
                            None
                        };
                        if let Some((vx, vz)) = voisin {
                            if !present(vx, vz) {
                                murs.push(i);
                            }
                        }
                    }
                    s.zone(&Zone { poly: p, u: None, murs });
                }
            }
            cz -= 20.0;
        }
        cx += 20.0;
    }
}
