//! Pentes qui ne dépendent que de z : un profil en z (sommets `(z, hauteur du dessus au centre)`), des
//! murs de bord facultatifs, et un dessous qui est soit parallèle au dessus (dalle mince), soit plat (plein).
//! Tout est décrit à la main d'après les mesures au rayon ; rien n'est copié des pièces d'origine.

use crate::geometrie::{BAS, DESSUS};
use crate::{Materiau, Triangle};

pub type Tri = (Materiau, Triangle);

/// Épaisseur verticale d'une dalle mince (dessus de la route moins dessous).
pub const EP: f64 = DESSUS - BAS;
/// Bord extérieur des routes à murs (x = ±BORD).
pub const BORD: f64 = 6.566_664_7;
/// Profil du mur de bord : (distance au bord extérieur, surélévation au-dessus de la route), symétrique.
const MUR: [(f64, f64); 5] = [(0.0, 0.0), (0.116_456, 0.637_747), (0.5, 0.732_012), (0.883_543, 0.637_747), (1.0, 0.0)];

/// Surélévation du mur à la distance `d` du bord extérieur (0 au-delà du mur).
fn mur(d: f64) -> f64 {
    if d <= MUR[0].0 || d >= MUR[4].0 {
        return 0.0;
    }
    for k in 0..4 {
        let ((d0, w0), (d1, w1)) = (MUR[k], MUR[k + 1]);
        if d <= d1 {
            return w0 + (w1 - w0) * (d - d0) / (d1 - d0);
        }
    }
    0.0
}

#[derive(Clone, PartialEq)]
pub enum Fond {
    /// Dessous parallèle au dessus, à `EP` en dessous (dalle mince).
    Dalle,
    /// Dessous plat à la hauteur donnée.
    Plein(f64),
}

pub struct Pente {
    pub x0: f64,
    pub x1: f64,
    /// Mur de bord le long de x0 / de x1.
    pub mur_g: bool,
    pub mur_d: bool,
    /// Sommets du profil, z croissant : (z, hauteur du dessus au centre de la route).
    pub profil: Vec<[f64; 2]>,
    pub fond: Fond,
}

/// Profil quadratique sur [z0, z1] (un sommet par mètre) : de `ha` à `hb`, pente nulle du côté `plat_a` ou `plat_b`.
pub fn quadratique(z0: f64, z1: f64, ha: f64, hb: f64, plat_a: bool) -> Vec<[f64; 2]> {
    let n = (z1 - z0).round() as usize;
    (0..=n)
        .map(|k| {
            let z = z0 + (z1 - z0) * k as f64 / n as f64;
            let h = if plat_a {
                let t = (z - z0) / (z1 - z0);
                ha + (hb - ha) * t * t
            } else {
                let t = (z1 - z) / (z1 - z0);
                hb + (ha - hb) * t * t
            };
            [z, h]
        })
        .collect()
}

/// Profil linéaire (un seul segment) de `ha` à `hb`.
pub fn lineaire(z0: f64, z1: f64, ha: f64, hb: f64) -> Vec<[f64; 2]> {
    vec![[z0, ha], [z1, hb]]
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

/// Accumulateur de triangles orientés vers l'extérieur.
pub struct Sortie {
    pub tris: Vec<Tri>,
}

impl Sortie {
    pub fn new() -> Sortie {
        Sortie { tris: Vec::new() }
    }

    /// Triangle dont la normale doit regarder du côté de `vers` ; les triangles dégénérés sont ignorés.
    pub fn tri(&mut self, m: Materiau, a: [f64; 3], b: [f64; 3], c: [f64; 3], vers: [f64; 3]) {
        let n = cross(sub(b, a), sub(c, a));
        if dot(n, n) < 1e-14 {
            return;
        }
        let (b, c) = if dot(n, vers) < 0.0 { (c, b) } else { (b, c) };
        let f = |p: [f64; 3]| [p[0] as f32, p[1] as f32, p[2] as f32];
        self.tris.push((m, [f(a), f(b), f(c)]));
    }

    /// Quadrilatère plan a-b-c-d (deux triangles).
    pub fn quad(&mut self, m: Materiau, a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3], vers: [f64; 3]) {
        self.tri(m, a, b, c, vers);
        self.tri(m, a, c, d, vers);
    }
}

impl Pente {
    /// Abscisses des cassures de la coupe en x.
    pub fn coupes(&self) -> Vec<f64> {
        let mut xs = vec![self.x0];
        if self.mur_g {
            xs.extend(MUR[1..].iter().map(|&(d, _)| self.x0 + d));
        }
        if self.mur_d {
            xs.extend(MUR[1..].iter().rev().map(|&(d, _)| self.x1 - d));
        }
        xs.push(self.x1);
        xs.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
        xs
    }

    /// Surélévation du dessus en x.
    pub fn mur(&self, x: f64) -> f64 {
        let g = if self.mur_g { mur(x - self.x0) } else { 0.0 };
        let d = if self.mur_d { mur(self.x1 - x) } else { 0.0 };
        g.max(d)
    }

    /// Profil du dessous.
    fn dessous(&self) -> Vec<[f64; 2]> {
        let (z0, z1) = (self.profil[0][0], self.profil[self.profil.len() - 1][0]);
        match &self.fond {
            Fond::Dalle => self.profil.iter().map(|&[z, h]| [z, h - EP]).collect(),
            Fond::Plein(y) => vec![[z0, *y], [z1, *y]],
        }
    }

    pub fn solide(&self) -> Vec<Tri> {
        let mut s = Sortie::new();
        let xs = self.coupes();
        let p = &self.profil;
        let bas = self.dessous();
        let haut = [0.0, 1.0, 0.0];
        // dessus, une bande par segment du profil
        for w in p.windows(2) {
            let ([za, ha], [zb, hb]) = (w[0], w[1]);
            for c in xs.windows(2) {
                let (xa, xb) = (c[0], c[1]);
                let (wa, wb) = (self.mur(xa), self.mur(xb));
                let m = if wa > 0.0 || wb > 0.0 { Materiau::Bord } else { Materiau::Route };
                s.quad(m, [xa, ha + wa, za], [xb, ha + wb, za], [xb, hb + wb, zb], [xa, hb + wa, zb], haut);
            }
        }
        // dessous, une bande par segment de son profil
        for w in bas.windows(2) {
            let ([za, ha], [zb, hb]) = (w[0], w[1]);
            s.quad(Materiau::Route, [self.x0, ha, za], [self.x1, ha, za], [self.x1, hb, zb], [self.x0, hb, zb], [0.0, -1.0, 0.0]);
        }
        // flancs en x0 et x1 : entre le dessous et le dessus, aux z des deux profils
        let mut zs: Vec<f64> = p.iter().chain(bas.iter()).map(|q| q[0]).collect();
        zs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        zs.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
        for (x, vers) in [(self.x0, [-1.0, 0.0, 0.0]), (self.x1, [1.0, 0.0, 0.0])] {
            let m = self.mur(x);
            for w in zs.windows(2) {
                let (za, zb) = (w[0], w[1]);
                s.quad(Materiau::Route, [x, interpole(&bas, za), za], [x, interpole(&bas, zb), zb], [x, interpole(p, zb) + m, zb], [x, interpole(p, za) + m, za], vers);
            }
        }
        // extrémités en z
        for (z, vers) in [(p[0][0], [0.0, 0.0, -1.0]), (p[p.len() - 1][0], [0.0, 0.0, 1.0])] {
            let (h, b) = (interpole(p, z), interpole(&bas, z));
            for c in xs.windows(2) {
                let (xa, xb) = (c[0], c[1]);
                s.quad(Materiau::Route, [xa, b, z], [xb, b, z], [xb, h + self.mur(xb), z], [xa, h + self.mur(xa), z], vers);
            }
        }
        s.tris
    }
}

/// Hauteur d'un profil polygonal en z.
fn interpole(p: &[[f64; 2]], z: f64) -> f64 {
    for w in p.windows(2) {
        if z <= w[1][0] + 1e-9 {
            let t = if w[1][0] > w[0][0] { ((z - w[0][0]) / (w[1][0] - w[0][0])).clamp(0.0, 1.0) } else { 0.0 };
            return w[0][1] + (w[1][1] - w[0][1]) * t;
        }
    }
    p[p.len() - 1][1]
}
