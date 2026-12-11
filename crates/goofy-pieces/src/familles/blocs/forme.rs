//! Outils de construction des pièces de la famille « blocs » : boîtes et unions de boîtes (surface
//! extérieure seulement), enveloppes convexes, balayage d'une section polygonale le long d'un chemin,
//! coque de dôme. Tout est calculé en f64 puis converti en f32 ; les triangles sont orientés vers
//! l'extérieur.

use crate::Triangle;

pub type P = [f64; 3];

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: P, b: P) -> P {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: P, k: f64) -> P {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn cross(a: P, b: P) -> P {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Un ensemble de triangles (plusieurs solides fermés qui peuvent se recouvrir).
#[derive(Default)]
pub struct Forme {
    tris: Vec<[P; 3]>,
}

impl Forme {
    pub fn nouvelle() -> Forme {
        Forme::default()
    }

    /// Les triangles en f32.
    pub fn triangles(&self) -> Vec<Triangle> {
        let f = |p: P| [p[0] as f32, p[1] as f32, p[2] as f32];
        self.tris.iter().map(|t| [f(t[0]), f(t[1]), f(t[2])]).collect()
    }

    /// Triangle dont la normale regarde du côté de `vers` ; ignoré s'il est dégénéré.
    pub fn tri(&mut self, a: P, b: P, c: P, vers: P) {
        let n = cross(sub(b, a), sub(c, a));
        if dot(n, n) < 1e-18 {
            return;
        }
        if dot(n, vers) < 0.0 {
            self.tris.push([a, c, b]);
        } else {
            self.tris.push([a, b, c]);
        }
    }

    /// Une boîte alignée sur les axes.
    pub fn boite(&mut self, min: P, max: P) {
        self.union_boites(&[(min, max)]);
    }

    /// L'union de boîtes alignées sur les axes : seules les faces extérieures sont produites (les faces
    /// cachées entre deux boîtes disparaissent), fusionnées en rectangles.
    pub fn union_boites(&mut self, boites: &[(P, P)]) {
        let coupes: Vec<Vec<f64>> = (0..3)
            .map(|a| {
                let mut v: Vec<f64> = boites.iter().flat_map(|b| [b.0[a], b.1[a]]).collect();
                v.sort_by(|x, y| x.partial_cmp(y).unwrap());
                v.dedup_by(|x, y| (*x - *y).abs() < 1e-9);
                v
            })
            .collect();
        let n = [coupes[0].len() - 1, coupes[1].len() - 1, coupes[2].len() - 1];
        let plein = |i: isize, j: isize, k: isize| -> bool {
            if i < 0 || j < 0 || k < 0 || i as usize >= n[0] || j as usize >= n[1] || k as usize >= n[2] {
                return false;
            }
            let c = [
                (coupes[0][i as usize] + coupes[0][i as usize + 1]) / 2.0,
                (coupes[1][j as usize] + coupes[1][j as usize + 1]) / 2.0,
                (coupes[2][k as usize] + coupes[2][k as usize + 1]) / 2.0,
            ];
            boites.iter().any(|b| (0..3).all(|a| c[a] > b.0[a] && c[a] < b.1[a]))
        };
        for a in 0..3 {
            let (b, c) = ((a + 1) % 3, (a + 2) % 3);
            for plan in 0..=n[a] {
                for signe in [1.0f64, -1.0] {
                    // cellules (ib, ic) du plan dont la face regarde dans le sens `signe`
                    let mut presente = vec![vec![false; n[c]]; n[b]];
                    for (ib, ligne) in presente.iter_mut().enumerate() {
                        for (ic, cell) in ligne.iter_mut().enumerate() {
                            let idx = |pa: isize| {
                                let mut t = [0isize; 3];
                                t[a] = pa;
                                t[b] = ib as isize;
                                t[c] = ic as isize;
                                plein(t[0], t[1], t[2])
                            };
                            let (bas, haut) = (idx(plan as isize - 1), idx(plan as isize));
                            *cell = if signe > 0.0 { bas && !haut } else { haut && !bas };
                        }
                    }
                    // fusion gloutonne en rectangles
                    for ib in 0..n[b] {
                        for ic in 0..n[c] {
                            if !presente[ib][ic] {
                                continue;
                            }
                            let mut jc = ic;
                            while jc < n[c] && presente[ib][jc] {
                                jc += 1;
                            }
                            let mut jb = ib + 1;
                            while jb < n[b] && (ic..jc).all(|x| presente[jb][x]) {
                                jb += 1;
                            }
                            for row in presente.iter_mut().take(jb).skip(ib) {
                                for cell in row.iter_mut().take(jc).skip(ic) {
                                    *cell = false;
                                }
                            }
                            let pt = |vb: f64, vc: f64| {
                                let mut p = [0.0; 3];
                                p[a] = coupes[a][plan];
                                p[b] = vb;
                                p[c] = vc;
                                p
                            };
                            let (b0, b1, c0, c1) = (coupes[b][ib], coupes[b][jb], coupes[c][ic], coupes[c][jc]);
                            let mut vers = [0.0; 3];
                            vers[a] = signe;
                            let (p0, p1, p2, p3) = (pt(b0, c0), pt(b1, c0), pt(b1, c1), pt(b0, c1));
                            self.tri(p0, p1, p2, vers);
                            self.tri(p0, p2, p3, vers);
                        }
                    }
                }
            }
        }
    }

    /// Enveloppe convexe d'un petit nuage de points (chaque face est un polygone plan).
    pub fn enveloppe(&mut self, pts: &[P]) {
        let eps = 1e-7;
        let n = pts.len();
        let mut vues: Vec<Vec<usize>> = Vec::new();
        for i in 0..n {
            for j in i + 1..n {
                for k in j + 1..n {
                    let nm = cross(sub(pts[j], pts[i]), sub(pts[k], pts[i]));
                    let l = dot(nm, nm).sqrt();
                    if l < 1e-9 {
                        continue;
                    }
                    let nm = scale(nm, 1.0 / l);
                    let (mut dessus, mut dessous) = (false, false);
                    let mut plan = Vec::new();
                    for (m, p) in pts.iter().enumerate() {
                        let d = dot(nm, sub(*p, pts[i]));
                        if d > eps {
                            dessus = true;
                        } else if d < -eps {
                            dessous = true;
                        } else {
                            plan.push(m);
                        }
                    }
                    if dessus && dessous {
                        continue;
                    }
                    if vues.contains(&plan) {
                        continue;
                    }
                    vues.push(plan.clone());
                    // normale vers l'extérieur
                    let nm = if dessus { scale(nm, -1.0) } else { nm };
                    // polygone : points triés par angle autour de leur centre dans le plan
                    let c = scale(plan.iter().fold([0.0; 3], |s, &m| add(s, pts[m])), 1.0 / plan.len() as f64);
                    let u0 = sub(pts[plan[0]], c);
                    let u = if dot(u0, u0) > 1e-18 { scale(u0, 1.0 / dot(u0, u0).sqrt()) } else { sub(pts[j], pts[i]) };
                    let v = cross(nm, u);
                    let mut ang: Vec<(f64, usize)> = plan.iter().map(|&m| {
                        let d = sub(pts[m], c);
                        (dot(d, v).atan2(dot(d, u)), m)
                    }).collect();
                    ang.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
                    for w in 1..ang.len().saturating_sub(1) {
                        self.tri(pts[ang[0].1], pts[ang[w].1], pts[ang[w + 1].1], nm);
                    }
                }
            }
        }
    }

    /// Balaye une section polygonale (plane, éventuellement concave) le long de `stations` : le point (u, v)
    /// de la section est à `eu * u + ev * v + station`. Solide fermé par deux bouchons.
    pub fn balayage(&mut self, section: &[[f64; 2]], eu: P, ev: P, stations: &[P]) {
        let mut s = section.to_vec();
        if aire(&s) < 0.0 {
            s.reverse();
        }
        let n = cross(eu, ev);
        let pt = |q: [f64; 2], t: P| add(add(scale(eu, q[0]), scale(ev, q[1])), t);
        for w in stations.windows(2) {
            let d = sub(w[1], w[0]);
            let sgn = if dot(d, n) >= 0.0 { 1.0 } else { -1.0 };
            for i in 0..s.len() {
                let (p, q) = (s[i], s[(i + 1) % s.len()]);
                let e = sub(pt(q, [0.0; 3]), pt(p, [0.0; 3]));
                let vers = scale(cross(e, d), sgn);
                let (a0, b0, a1, b1) = (pt(p, w[0]), pt(q, w[0]), pt(p, w[1]), pt(q, w[1]));
                self.tri(a0, b0, b1, vers);
                self.tri(a0, b1, a1, vers);
            }
        }
        let premier = sub(stations[1], stations[0]);
        let dernier = sub(stations[stations.len() - 1], stations[stations.len() - 2]);
        for (st, vers) in [(stations[0], scale(premier, -1.0)), (stations[stations.len() - 1], dernier)] {
            for (i, j, k) in oreilles(&s) {
                self.tri(pt(s[i], st), pt(s[j], st), pt(s[k], st), vers);
            }
        }
    }

    /// Coque d'un quart de dôme : sphères de rayons `r_ext` et `r_int` centrées en `centre`, moitié haute
    /// (y >= centre.y), azimut sur le quart de plan (-x, -z) ; `n_pol` pas en hauteur, `n_azi` pas en azimut.
    /// Fermée par le bord bas et les deux tranches.
    pub fn coque_dome(&mut self, centre: P, r_ext: f64, r_int: f64, n_pol: usize, n_azi: usize) {
        let pos = |r: f64, i: usize, j: usize| -> P {
            let th = (i as f64) / (n_pol as f64) * std::f64::consts::FRAC_PI_2;
            let ph = (j as f64) / (n_azi as f64) * std::f64::consts::FRAC_PI_2;
            let rho = r * th.cos();
            [centre[0] - rho * ph.cos(), centre[1] + r * th.sin(), centre[2] - rho * ph.sin()]
        };
        for (r, sens) in [(r_ext, 1.0), (r_int, -1.0)] {
            for i in 0..n_pol {
                for j in 0..n_azi {
                    let (a, b, c, d) = (pos(r, i, j), pos(r, i + 1, j), pos(r, i + 1, j + 1), pos(r, i, j + 1));
                    let milieu = scale(add(add(a, b), add(c, d)), 0.25);
                    let vers = scale(sub(milieu, centre), sens);
                    self.tri(a, b, d, vers);
                    self.tri(b, c, d, vers);
                }
            }
        }
        // tranches (azimut 0 : plan z = centre.z ; azimut max : plan x = centre.x) et bord bas
        for i in 0..n_pol {
            for (j, vers) in [(0, [0.0, 0.0, 1.0]), (n_azi, [1.0, 0.0, 0.0])] {
                let (a, b, c, d) = (pos(r_ext, i, j), pos(r_ext, i + 1, j), pos(r_int, i + 1, j), pos(r_int, i, j));
                self.tri(a, b, c, vers);
                self.tri(a, c, d, vers);
            }
        }
        for j in 0..n_azi {
            let (a, b, c, d) = (pos(r_ext, 0, j), pos(r_ext, 0, j + 1), pos(r_int, 0, j + 1), pos(r_int, 0, j));
            self.tri(a, b, c, [0.0, -1.0, 0.0]);
            self.tri(a, c, d, [0.0, -1.0, 0.0]);
        }
    }
}

/// Aire signée (positive dans le sens trigonométrique).
fn aire(p: &[[f64; 2]]) -> f64 {
    let mut s = 0.0;
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        s += a[0] * b[1] - b[0] * a[1];
    }
    s / 2.0
}

/// Triangulation par oreilles d'un polygone simple dans le sens trigonométrique.
fn oreilles(poly: &[[f64; 2]]) -> Vec<(usize, usize, usize)> {
    let mut reste: Vec<usize> = (0..poly.len()).collect();
    let mut tris = Vec::new();
    let air = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    while reste.len() > 3 {
        let n = reste.len();
        let mut trouve = false;
        for i in 0..n {
            let (a, b, c) = (reste[(i + n - 1) % n], reste[i], reste[(i + 1) % n]);
            if air(poly[a], poly[b], poly[c]) <= 1e-12 {
                continue;
            }
            let dedans = reste.iter().any(|&k| {
                k != a && k != b && k != c && air(poly[a], poly[b], poly[k]) >= -1e-12 && air(poly[b], poly[c], poly[k]) >= -1e-12 && air(poly[c], poly[a], poly[k]) >= -1e-12
            });
            if !dedans {
                tris.push((a, b, c));
                reste.remove(i);
                trouve = true;
                break;
            }
        }
        if !trouve {
            // sommet aligné : on l'enlève sans triangle
            let n = reste.len();
            let i = (0..n).find(|&i| air(poly[reste[(i + n - 1) % n]], poly[reste[i]], poly[reste[(i + 1) % n]]).abs() <= 1e-12).expect("polygone non triangulable");
            reste.remove(i);
        }
    }
    if reste.len() == 3 {
        tris.push((reste[0], reste[1], reste[2]));
    }
    tris
}
