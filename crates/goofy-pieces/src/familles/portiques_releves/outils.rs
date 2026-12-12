//! Outils de géométrie de la famille : triangles à normale orientée, prismes extrudés (selon z) d'un
//! polygone du plan (x, y), triangulation par oreilles. Tout est calculé ici, rien n'est copié.

use crate::{Materiau, Triangle};

pub type Tri = (Materiau, Triangle);

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Liste de triangles avec leur matériau d'affichage.
#[derive(Default)]
pub struct Sol {
    pub tris: Vec<Tri>,
}

impl Sol {
    /// Ajoute un triangle dont la normale regarde du côté de `vers` (ignoré s'il est dégénéré).
    pub fn tri(&mut self, m: Materiau, a: [f64; 3], b: [f64; 3], c: [f64; 3], vers: [f64; 3]) {
        let n = cross(sub(b, a), sub(c, a));
        if dot(n, n) < 1e-18 {
            return;
        }
        let (b, c) = if dot(n, vers) < 0.0 { (c, b) } else { (b, c) };
        let f = |p: [f64; 3]| [p[0] as f32, p[1] as f32, p[2] as f32];
        self.tris.push((m, [f(a), f(b), f(c)]));
    }

    /// Polygone convexe à plat ou gauche, en éventail.
    pub fn eventail(&mut self, m: Materiau, pts: &[[f64; 3]], vers: [f64; 3]) {
        for k in 1..pts.len().saturating_sub(1) {
            self.tri(m, pts[0], pts[k], pts[k + 1], vers);
        }
    }

    /// Prisme : polygone simple (x, y) dans le sens trigonométrique, extrudé de `z0` à `z1`. `mat` donne le
    /// matériau de la face latérale portée par l'arête (p, q) ; les deux bouts prennent `bouts`.
    pub fn prisme_z(&mut self, poly: &[[f64; 2]], z0: f64, z1: f64, mat: impl Fn([f64; 2], [f64; 2]) -> Materiau, bouts: Option<Materiau>) {
        let poly = &sans_doublons(poly);
        for (i, j, k) in oreilles(poly).into_iter().filter(|_| bouts.is_some()) {
            for (z, vers) in [(z1, 1.0), (z0, -1.0)] {
                let f = |q: [f64; 2]| [q[0], q[1], z];
                self.tri(bouts.unwrap(), f(poly[i]), f(poly[j]), f(poly[k]), [0.0, 0.0, vers]);
            }
        }
        for i in 0..poly.len() {
            let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
            let vers = [q[1] - p[1], -(q[0] - p[0]), 0.0];
            let m = mat(p, q);
            let (a0, b0) = ([p[0], p[1], z0], [q[0], q[1], z0]);
            let (a1, b1) = ([p[0], p[1], z1], [q[0], q[1], z1]);
            self.tri(m, a0, b0, b1, vers);
            self.tri(m, a0, b1, a1, vers);
        }
    }

    /// Dalle droite : rectangle `x0..x1` x `y0..y1`, extrudé de `z0` à `z1`.
    pub fn boite(&mut self, x: (f64, f64), y: (f64, f64), z: (f64, f64), m: Materiau) {
        let poly = [[x.0, y.0], [x.1, y.0], [x.1, y.1], [x.0, y.1]];
        self.prisme_z(&poly, z.0, z.1, |_, _| m, Some(m));
    }
}

/// Triangulation par oreilles d'un polygone simple dans le sens trigonométrique.
pub fn oreilles(poly: &[[f64; 2]]) -> Vec<(usize, usize, usize)> {
    let mut reste: Vec<usize> = (0..poly.len()).collect();
    let mut tris = Vec::new();
    let aire = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    while reste.len() > 3 {
        let n = reste.len();
        let mut trouve = false;
        for i in 0..n {
            let (a, b, c) = (reste[(i + n - 1) % n], reste[i], reste[(i + 1) % n]);
            if aire(poly[a], poly[b], poly[c]).abs() <= 1e-12 {
                // sommet aligné avec ses voisins : il disparaît sans triangle
                reste.remove(i);
                trouve = true;
                break;
            }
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
        assert!(trouve, "polygone non triangulable : {:?}", reste.iter().map(|&k| poly[k]).collect::<Vec<_>>());
    }
    tris.push((reste[0], reste[1], reste[2]));
    tris
}

/// Le polygone sans sommets consécutifs confondus (y compris le dernier et le premier).
pub fn sans_doublons(poly: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut v: Vec<[f64; 2]> = Vec::new();
    for &p in poly {
        if v.last().is_none_or(|q| (q[0] - p[0]).abs() > 1e-9 || (q[1] - p[1]).abs() > 1e-9) {
            v.push(p);
        }
    }
    while v.len() > 1 && (v[0][0] - v[v.len() - 1][0]).abs() <= 1e-9 && (v[0][1] - v[v.len() - 1][1]).abs() <= 1e-9 {
        v.pop();
    }
    v
}
