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

/// Pièces au niveau du millimètre. Les virages 36, 37 et 83 sont codés (`virage`) mais laissés dehors : leurs sommets d'origine
/// s'écartent de l'arc exact de 0,1 à 1,1 mm (en rampe, 5,5 mm de hauteur par mm de décalage), ce qu'un arc calculé ne reproduit pas.
const IDS: &[u32] = &[0, 7, 8, 9, 23, 24, 25, 44, 119];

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

/// Route balayée le long d'un arc polygonal de `n` segments, du point (O.x - R, O.z) vers (O.x, O.z - R)
/// (angle de 180 à 270 degrés autour du centre `o`) ; l'axe passe par les sommets du polygone.
fn virage(s: &mut Solide, o: [f64; 2], r: f64, n: usize) {
    let anneaux: Vec<([f64; 2], [f64; 2])> = (0..=n)
        .map(|k| {
            let a = (180.0 + 90.0 * k as f64 / n as f64).to_radians();
            let dir = [a.cos(), a.sin()];
            { let re = r * (1.0 - 1.25e-5); ([o[0] + re * dir[0], o[1] + re * dir[1]], dir) }
        })
        .collect();
    balayage(s, &anneaux);
}

/// Balaye la coupe de la route le long d'une suite d'anneaux (point de l'axe, direction latérale).
fn balayage(s: &mut Solide, anneaux: &[([f64; 2], [f64; 2])]) {
    let coupe = coupe_route();
    let pt = |a: &([f64; 2], [f64; 2]), d: f64, h: f64| [a.0[0] + a.1[0] * d, h, a.0[1] + a.1[1] * d];
    let (g, dr) = (coupe[0].0, coupe[coupe.len() - 1].0);
    for w in anneaux.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        // dessus
        for c in coupe.windows(2) {
            let (d0, h0) = c[0];
            let (d1, h1) = c[1];
            let mat = if d0.abs().max(d1.abs()) > PLAT + 1e-9 && d0.abs().min(d1.abs()) >= PLAT - 1e-9 { Materiau::Bord } else { Materiau::Route };
            s.quad(mat, pt(a, d0, h0), pt(a, d1, h1), pt(b, d1, h1), pt(b, d0, h0), [0.0, 1.0, 0.0]);
        }
        // dessous
        s.quad(Materiau::Route, pt(a, g, s.bas), pt(a, dr, s.bas), pt(b, dr, s.bas), pt(b, g, s.bas), [0.0, -1.0, 0.0]);
        // murs de part et d'autre
        for (d, h, signe) in [(g, coupe[0].1, -1.0), (dr, coupe[coupe.len() - 1].1, 1.0)] {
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
