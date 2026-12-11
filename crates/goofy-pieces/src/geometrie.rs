//! Géométrie des pièces : dalles de 20 m (zones convexes dans le plan x, z), profil de bord extrudé,
//! chanfreins des coins, portique. Tout est décrit à la main d'après les mesures ; rien n'est copié.
//!
//! Une pièce est une dalle fermée : dessus (plat à 0,21 m ou profil de bord), dessous plat, murs sur le
//! pourtour. Une « zone » est un polygone convexe du plan (x, z) ; sa hauteur est soit plate, soit le
//! profil de bord évalué en `u = a x + b z + c` (distance au bord, mesurée selon l'axe ou la diagonale).

pub type Triangle = [[f32; 3]; 3];

/// Matériaux d'affichage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Materiau {
    Route,
    Bord,
    Blanc,
    Depart,
    Passage,
    Arrivee,
}

impl Materiau {
    pub const TOUS: [Materiau; 6] = [Materiau::Route, Materiau::Bord, Materiau::Blanc, Materiau::Depart, Materiau::Passage, Materiau::Arrivee];

    pub fn nom(self) -> &'static str {
        match self {
            Materiau::Route => "Route",
            Materiau::Bord => "Bords",
            Materiau::Blanc => "Blanc",
            Materiau::Depart => "Depart",
            Materiau::Passage => "PointDePassage",
            Materiau::Arrivee => "Arrivee",
        }
    }

    /// Couleur sRGB : gris foncé pour la route, couleurs du jeu du mod pour le départ (`#4aa3ff`),
    /// le point de passage (`#ffb020`) et l'arrivée (`#ff3d3d`).
    pub fn couleur(self) -> [u8; 3] {
        match self {
            Materiau::Route => [0x3a, 0x3a, 0x40],
            Materiau::Bord => [0xd6, 0xd6, 0xda],
            Materiau::Blanc => [0xf2, 0xf2, 0xf2],
            Materiau::Depart => [0x4a, 0xa3, 0xff],
            Materiau::Passage => [0xff, 0xb0, 0x20],
            Materiau::Arrivee => [0xff, 0x3d, 0x3d],
        }
    }
}

type Tri = (Materiau, Triangle);

/// Dessus roulant (m).
pub const DESSUS: f64 = 0.21;
/// Dessous de la dalle (m).
pub const BAS: f64 = -0.000_670_090_3;
/// Bord extérieur du profil de bord : à 1 m du début de la rampe.
const BORD: f64 = 6.566_666_7;
/// Sommets du profil de bord, (u, hauteur) : rampe raide, replat à pente douce, sommet arrondi, retour symétrique.
const PROFIL: [(f64, f64); 5] = [(BORD - 1.0, DESSUS), (BORD - 0.883_333_3, 0.848), (BORD - 0.5, 0.942_011_24), (BORD - 0.116_666_7, 0.848), (BORD, DESSUS)];
/// Hauteur du dessus de la poutre du portique et de son dessous.
const POUTRE_HAUT: f64 = 4.914_911_7;
const POUTRE_BAS: f64 = 4.1435;
/// Demi-épaisseur (selon z) du portique, qui est un voile mince.
const DEMI_EPAISSEUR: f64 = 0.1065;

/// Hauteur du dessus pour la coordonnée de profil `u`.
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

#[derive(Clone)]
struct Zone {
    /// Polygone convexe (x, z).
    poly: Vec<[f64; 2]>,
    /// `u = a x + b z + c` ; `None` : dessus plat.
    u: Option<[f64; 3]>,
    /// Indices des arêtes (i vers i+1) qui portent un mur.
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
}

impl Solide {
    /// Ajoute un triangle dont la normale doit regarder du côté de `vers`.
    fn tri(&mut self, m: Materiau, a: [f64; 3], b: [f64; 3], c: [f64; 3], vers: [f64; 3]) {
        let n = cross(sub(b, a), sub(c, a));
        if dot(n, n) < 1e-18 {
            return;
        }
        let (b, c) = if dot(n, vers) < 0.0 { (c, b) } else { (b, c) };
        let f = |p: [f64; 3]| [p[0] as f32, p[1] as f32, p[2] as f32];
        self.tris.push((m, [f(a), f(b), f(c)]));
    }

    /// Polygone convexe (éventeil) à hauteurs données.
    fn eventail(&mut self, m: Materiau, pts: &[[f64; 3]], vers: [f64; 3]) {
        for k in 1..pts.len().saturating_sub(1) {
            self.tri(m, pts[0], pts[k], pts[k + 1], vers);
        }
    }

    fn zone(&mut self, z: &Zone, bord: bool) {
        let mat = if bord { Materiau::Bord } else { Materiau::Route };
        // dessus
        match z.u {
            None => {
                let pts: Vec<[f64; 3]> = z.poly.iter().map(|p| [p[0], DESSUS, p[1]]).collect();
                self.eventail(mat, &pts, [0.0, 1.0, 0.0]);
            }
            Some([a, b, c]) => {
                // une bande par segment du profil : dans chacune la hauteur est un plan
                let mut bornes = vec![f64::NEG_INFINITY];
                bornes.extend(PROFIL.iter().map(|p| p.0));
                bornes.push(f64::INFINITY);
                for w in bornes.windows(2) {
                    let (lo, hi) = (w[0], w[1]);
                    let mut p = z.poly.clone();
                    if lo.is_finite() {
                        p = coupe(&p, [a, b, c - lo]);
                    }
                    if hi.is_finite() {
                        p = coupe(&p, [-a, -b, hi - c]);
                    }
                    if p.len() < 3 {
                        continue;
                    }
                    let pts: Vec<[f64; 3]> = p.iter().map(|q| [q[0], z.hauteur(*q), q[1]]).collect();
                    self.eventail(mat, &pts, [0.0, 1.0, 0.0]);
                }
            }
        }
        // dessous
        let pts: Vec<[f64; 3]> = z.poly.iter().map(|p| [p[0], BAS, p[1]]).collect();
        self.eventail(Materiau::Route, &pts, [0.0, -1.0, 0.0]);
        // murs
        let n = z.poly.len() as f64;
        let centre = [z.poly.iter().map(|p| p[0]).sum::<f64>() / n, z.poly.iter().map(|p| p[1]).sum::<f64>() / n];
        for &i in &z.murs {
            let (p, q) = (z.poly[i], z.poly[(i + 1) % z.poly.len()]);
            // coupes de l'arête aux sommets du profil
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
            let mid = [(p[0] + q[0]) / 2.0 - centre[0], 0.0, (p[1] + q[1]) / 2.0 - centre[1]];
            for w in ts.windows(2) {
                let pt = |t: f64| [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
                let (a, b) = (pt(w[0]), pt(w[1]));
                let (ha, hb) = (z.hauteur(a), z.hauteur(b));
                let (a0, b0) = ([a[0], BAS, a[1]], [b[0], BAS, b[1]]);
                let (a1, b1) = ([a[0], ha, a[1]], [b[0], hb, b[1]]);
                self.tri(Materiau::Route, a0, b0, b1, mid);
                self.tri(Materiau::Route, a0, b1, a1, mid);
            }
        }
    }

    /// Prisme : polygone simple (x, y) dans le sens trigonométrique, extrudé de -`DEMI_EPAISSEUR` à +`DEMI_EPAISSEUR` selon z.
    fn prisme(&mut self, m: Materiau, poly: &[[f64; 2]]) {
        for (i, j, k) in oreilles(poly) {
            for (z, vers) in [(DEMI_EPAISSEUR, 1.0), (-DEMI_EPAISSEUR, -1.0)] {
                let f = |q: [f64; 2]| [q[0], q[1], z];
                self.tri(m, f(poly[i]), f(poly[j]), f(poly[k]), [0.0, 0.0, vers]);
            }
        }
        for i in 0..poly.len() {
            let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
            let vers = [q[1] - p[1], -(q[0] - p[0]), 0.0];
            let (a0, b0) = ([p[0], p[1], -DEMI_EPAISSEUR], [q[0], q[1], -DEMI_EPAISSEUR]);
            let (a1, b1) = ([p[0], p[1], DEMI_EPAISSEUR], [q[0], q[1], DEMI_EPAISSEUR]);
            self.tri(m, a0, b0, b1, vers);
            self.tri(m, a0, b1, a1, vers);
        }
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

/// Triangulation par oreilles d'un polygone simple dans le sens trigonométrique.
fn oreilles(poly: &[[f64; 2]]) -> Vec<(usize, usize, usize)> {
    let mut reste: Vec<usize> = (0..poly.len()).collect();
    let mut tris = Vec::new();
    let aire = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    while reste.len() > 3 {
        let n = reste.len();
        let mut trouve = false;
        for i in 0..n {
            let (a, b, c) = (reste[(i + n - 1) % n], reste[i], reste[(i + 1) % n]);
            if aire(poly[a], poly[b], poly[c]) <= 1e-12 {
                continue;
            }
            let dedans = reste.iter().any(|&k| {
                k != a && k != b && k != c && aire(poly[a], poly[b], poly[k]) > 1e-12 && aire(poly[b], poly[c], poly[k]) > 1e-12 && aire(poly[c], poly[a], poly[k]) > 1e-12
            });
            if !dedans {
                tris.push((a, b, c));
                reste.remove(i);
                trouve = true;
                break;
            }
        }
        assert!(trouve, "polygone non triangulable");
    }
    tris.push((reste[0], reste[1], reste[2]));
    tris
}

/// Portique : un voile mince (selon z) qui part des bords de la route, monte en rampe, passe en poutre.
fn portique(s: &mut Solide, m: Materiau) {
    let haut = |x: f64| 1.2383 + 8.6575 * (x + 6.1); // dessus de la rampe
    let bas = |y: f64| -5.94 + (y - 0.7839) / 8.6575; // x de la rampe du dessous à la hauteur y
    let (xl, xm, xs) = (-6.1715, bas(0.55), -5.764);
    let moitie = [[xl, 0.55], [xm, 0.55], [bas(POUTRE_BAS), POUTRE_BAS]];
    let mut p: Vec<[f64; 2]> = moitie.to_vec();
    // côté droit : symétrique par rapport à x = 10
    for q in moitie.iter().rev() {
        p.push([20.0 - q[0], q[1]]);
    }
    p.push([20.0 - xl, haut(xl)]);
    p.push([20.0 - xs, haut(xs)]);
    p.push([20.0 - xs, POUTRE_HAUT]);
    p.push([xs, POUTRE_HAUT]);
    p.push([xs, haut(xs)]);
    p.push([xl, haut(xl)]);
    s.prisme(m, &p);
}

/// Zones d'un côté droit ou gauche de route droite : la bande x de `x0` à `x1` en profil `u`.
fn route_large(s: &mut Solide) {
    // dalle plate de -5,5667 à 25,5667 ; bords à -6,5667 et 26,5667
    let b = BORD - 1.0;
    s.zone(&rect(-b, 20.0 + b, -10.0, 10.0, None, &[0, 2]), false);
    s.zone(&rect(-BORD, -b, -10.0, 10.0, Some([-1.0, 0.0, 0.0]), &[0, 2, 3]), true);
    s.zone(&rect(20.0 + b, 20.0 + BORD, -10.0, 10.0, Some([1.0, 0.0, -20.0]), &[0, 1, 2]), true);
}

pub(crate) fn solide(id: u32) -> Option<Vec<Tri>> {
    let mut s = Solide { tris: Vec::new() };
    let b = BORD - 1.0; // début du bord
    match id {
        10 => {
            s.zone(&rect(-10.0, b, -10.0, 10.0, None, &[0, 2, 3]), false);
            s.zone(&rect(b, BORD, -10.0, 10.0, Some([1.0, 0.0, 0.0]), &[0, 1, 2]), true);
        }
        12 => {
            // coin arrondi côté extérieur : bords selon x et z, raccordés par un chanfrein de 45 degrés
            s.zone(&Zone { poly: vec![[10.0, -b], [10.0, 10.0], [-b, 10.0], [-b, -5.0], [-5.0, -b]], u: None, murs: vec![0, 1] }, false);
            s.zone(&rect(-BORD, -b, -5.0, 10.0, Some([-1.0, 0.0, 0.0]), &[2, 3]), true);
            s.zone(&rect(-5.0, 10.0, -BORD, -b, Some([0.0, -1.0, 0.0]), &[0, 1]), true);
            s.zone(&Zone { poly: vec![[-b, -5.0], [-BORD, -5.0], [-5.0, -BORD], [-5.0, -b]], u: Some([-1.0, -1.0, -5.0]), murs: vec![1] }, true);
        }
        11 => {
            // tuile pleine : coin intérieur (7 ; 7) creusé, bords selon x et z raccordés par un chanfrein
            s.zone(&rect(-10.0, b, -10.0, 10.0, None, &[0, 2, 3]), false);
            s.zone(&rect(b, 10.0, -10.0, b, None, &[0, 1]), false);
            s.zone(&Zone { poly: vec![[b, b], [7.0, b], [b, 7.0]], u: None, murs: vec![] }, false);
            s.zone(&rect(b, BORD, 7.0, 10.0, Some([1.0, 0.0, 0.0]), &[1, 2]), true);
            s.zone(&rect(7.0, 10.0, b, BORD, Some([0.0, 1.0, 0.0]), &[1, 2]), true);
            s.zone(&Zone { poly: vec![[7.0, b], [7.0, BORD], [BORD, 7.0], [b, 7.0]], u: Some([1.0, 1.0, -7.0]), murs: vec![1] }, true);
        }
        91 => route_large(&mut s),
        65 => {
            route_large(&mut s);
            portique(&mut s, Materiau::Passage);
        }
        74 => {
            route_large(&mut s);
            portique(&mut s, Materiau::Arrivee);
        }
        _ => return None,
    }
    Some(s.tris)
}

/// Décors d'affichage seulement (hors collision) : ligne de départ et d'arrivée.
pub(crate) fn decor(id: u32) -> Vec<Tri> {
    let mut s = Solide { tris: Vec::new() };
    let mut ligne = |m: Materiau, z0: f64, z1: f64| {
        let y = DESSUS + 0.003;
        let (x0, x1) = (BORD - 1.0, 20.0 + BORD - 1.0);
        let pts = [[-x0, y, z0], [x1, y, z0], [x1, y, z1], [-x0, y, z1]];
        s.eventail(m, &pts, [0.0, 1.0, 0.0]);
    };
    match id {
        91 => ligne(Materiau::Depart, -0.3, 0.3),
        74 => {
            ligne(Materiau::Blanc, -0.9, -0.3);
            ligne(Materiau::Arrivee, 0.3, 0.9);
        }
        _ => {}
    }
    s.tris
}
