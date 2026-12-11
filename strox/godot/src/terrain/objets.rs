//! Ce qui pousse sur le sol : forêts de pins, cyprès et pins parasols, rochers, cactus. Des formes à facettes
//! (peu de triangles, normales par face) posées sur des cellules tirées au hasard de façon déterministe : le tirage
//! d'une cellule ne dépend que de sa position et de la graine, pas de l'ordre de visite.

use super::bruit::Hasard;
use super::relief::{Environnement, MARGE, Relief, lisse, lineaire};

/// Des triangles à plat : neuf nombres par triangle pour les positions, les normales et les couleurs (linéaires).
#[derive(Default, Debug, Clone, PartialEq)]
pub struct Soupe {
    pub positions: Vec<f32>,
    pub normales: Vec<f32>,
    pub couleurs: Vec<f32>,
}

type V = [f32; 3];

fn sous(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn ajoute(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn mul(a: V, k: f32) -> V {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn croise(u: V, v: V) -> V {
    [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
}
fn scalaire(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

impl Soupe {
    pub fn sommets(&self) -> usize {
        self.positions.len() / 3
    }

    /// Un triangle, orienté pour que sa face avant regarde du côté de `vers` (un vecteur « vers l'extérieur »).
    /// Les couleurs sont celles des trois sommets.
    pub fn triangle(&mut self, a: V, b: V, c: V, couleurs: [V; 3], vers: V) {
        let mut n = croise(sous(c, a), sous(b, a));
        let (b, c, cb, cc) = if scalaire(n, vers) >= 0.0 { (b, c, couleurs[1], couleurs[2]) } else {
            n = mul(n, -1.0);
            (c, b, couleurs[2], couleurs[1])
        };
        let l = scalaire(n, n).sqrt();
        if l < 1e-9 {
            return;
        }
        let n = mul(n, 1.0 / l);
        for (p, col) in [(a, couleurs[0]), (b, cb), (c, cc)] {
            self.positions.extend_from_slice(&p);
            self.normales.extend_from_slice(&n);
            self.couleurs.extend_from_slice(&col);
        }
    }

    /// Un cône à `cotes` côtés (sans fond) : base à `pied` (rayons rx, rz), sommet à `pied + hauteur`.
    fn cone(&mut self, pied: V, rayon: f32, hauteur: f32, cotes: usize, c_bas: V, c_haut: V, tourne: f32) {
        let sommet = [pied[0], pied[1] + hauteur, pied[2]];
        for i in 0..cotes {
            let (a0, a1) = (tourne + i as f32 / cotes as f32 * std::f32::consts::TAU, tourne + (i + 1) as f32 / cotes as f32 * std::f32::consts::TAU);
            let p0 = [pied[0] + rayon * a0.cos(), pied[1], pied[2] + rayon * a0.sin()];
            let p1 = [pied[0] + rayon * a1.cos(), pied[1], pied[2] + rayon * a1.sin()];
            let (mx, mz) = ((p0[0] + p1[0]) * 0.5 - pied[0], (p0[2] + p1[2]) * 0.5 - pied[2]);
            self.triangle(p0, p1, sommet, [c_bas, c_bas, c_haut], [mx, 0.3 * rayon, mz]);
        }
    }

    /// Un prisme droit vertical (tronc, bras de cactus), côtés seulement, `cotes` faces, rayon bas et haut.
    fn prisme(&mut self, pied: V, r_bas: f32, r_haut: f32, hauteur: f32, cotes: usize, c_bas: V, c_haut: V) {
        let haut = [pied[0], pied[1] + hauteur, pied[2]];
        for i in 0..cotes {
            let (a0, a1) = (i as f32 / cotes as f32 * std::f32::consts::TAU, (i + 1) as f32 / cotes as f32 * std::f32::consts::TAU);
            let (b0, b1) = ([pied[0] + r_bas * a0.cos(), pied[1], pied[2] + r_bas * a0.sin()], [pied[0] + r_bas * a1.cos(), pied[1], pied[2] + r_bas * a1.sin()]);
            let (h0, h1) = ([haut[0] + r_haut * a0.cos(), haut[1], haut[2] + r_haut * a0.sin()], [haut[0] + r_haut * a1.cos(), haut[1], haut[2] + r_haut * a1.sin()]);
            let am = (a0 + a1) * 0.5;
            let dehors = [am.cos(), 0.0, am.sin()];
            self.triangle(b0, b1, h1, [c_bas, c_bas, c_haut], dehors);
            self.triangle(b0, h1, h0, [c_bas, c_haut, c_haut], dehors);
        }
        // le dessus (fermé, pour un bras ou un tronc vu d'en haut)
        for i in 0..cotes {
            let (a0, a1) = (i as f32 / cotes as f32 * std::f32::consts::TAU, (i + 1) as f32 / cotes as f32 * std::f32::consts::TAU);
            let (h0, h1) = ([haut[0] + r_haut * a0.cos(), haut[1], haut[2] + r_haut * a0.sin()], [haut[0] + r_haut * a1.cos(), haut[1], haut[2] + r_haut * a1.sin()]);
            self.triangle(h0, h1, haut, [c_haut; 3], [0.0, 1.0, 0.0]);
        }
    }

    /// Un rocher : une pyramide à base de quatre points irréguliers et à sommet décentré, enfoncée dans le sol.
    fn rocher(&mut self, centre: V, rayon: f32, h: &mut Hasard, couleur: V) {
        let haut = rayon * h.entre(0.45, 0.85);
        let sommet = [centre[0] + rayon * h.entre(-0.2, 0.2), centre[1] + haut, centre[2] + rayon * h.entre(-0.2, 0.2)];
        let tourne = h.entre(0.0, std::f32::consts::TAU);
        let mut base = [[0.0f32; 3]; 5];
        for (i, b) in base.iter_mut().take(5).enumerate() {
            let a = tourne + i as f32 / 5.0 * std::f32::consts::TAU;
            let r = rayon * h.entre(0.7, 1.15);
            *b = [centre[0] + r * a.cos(), centre[1] - rayon * 0.15, centre[2] + r * a.sin()];
        }
        let sombre = mul(couleur, 0.7);
        for i in 0..5 {
            let (p0, p1) = (base[i], base[(i + 1) % 5]);
            let teinte = h.entre(0.88, 1.08);
            let c = mul(couleur, teinte);
            self.triangle(p0, p1, sommet, [sombre, sombre, c], sous(mul(ajoute(p0, p1), 0.5), centre));
        }
    }
}

/// Une couleur sRGB avec une variation aléatoire de luminosité, en linéaire.
fn teinte(c: V, h: &mut Hasard, variation: f32) -> V {
    lineaire(mul(c, 1.0 + h.entre(-variation, variation)))
}

/// Ce qui est semé : le nombre de sommets maximal, et les décomptes.
#[derive(Default, Debug, Clone, Copy, PartialEq)]
pub struct Decomptes {
    pub arbres: usize,
    pub rochers: usize,
    pub cactus: usize,
}

/// Une passe de semis : des cellules de `taille` mètres, entre `d_min` et `d_max` de l'emprise.
struct Passe {
    id: u32,
    taille: f32,
    d_min: f32,
    d_max: f32,
    /// Taille des arbres de cette passe (les lointains sont plus gros pour rester visibles).
    echelle: f32,
}

/// Les sommets au plus pour tous les objets d'un terrain.
pub const SOMMETS_MAX: usize = 520_000;

pub fn semer(relief: &Relief, graine: u32) -> (Soupe, Decomptes) {
    let mut soupe = Soupe::default();
    let mut compte = Decomptes::default();
    let env = relief.env;
    let d_min_pres = MARGE + 18.0;
    // les arbres : une passe fine près de la piste, une passe plus large et plus grosse au loin
    let passes = [
        Passe { id: 1, taille: 14.0, d_min: d_min_pres, d_max: 450.0, echelle: 1.0 },
        Passe { id: 2, taille: 30.0, d_min: 450.0, d_max: 1500.0, echelle: 2.2 },
    ];
    if relief.limite_arbres() > 0.0 {
        for passe in &passes {
            semer_arbres(relief, graine, passe, &mut soupe, &mut compte);
        }
    }
    semer_rochers(relief, graine, &mut soupe, &mut compte);
    if env == Environnement::Desert {
        semer_cactus(relief, graine, &mut soupe, &mut compte);
    }
    (soupe, compte)
}

/// Visite les cellules d'une passe : appelle `f(x, z, hasard, d)` pour chaque cellule dont le point tiré est dans
/// l'anneau [d_min, d_max] autour de l'emprise. La taille des cellules grossit si l'emprise est vaste, pour que leur
/// nombre reste borné.
fn cellules(relief: &Relief, graine: u32, passe: &Passe, cellules_max: f32, mut f: impl FnMut(f32, f32, &mut Hasard, f32)) {
    let zone = relief.emprise.agrandie(passe.d_max);
    let aire = (zone.max[0] - zone.min[0]) * (zone.max[1] - zone.min[1]);
    let taille = passe.taille.max((aire / cellules_max).sqrt());
    let (i0, i1) = ((zone.min[0] / taille).floor() as i32, (zone.max[0] / taille).ceil() as i32);
    let (j0, j1) = ((zone.min[1] / taille).floor() as i32, (zone.max[1] / taille).ceil() as i32);
    for i in i0..i1 {
        for j in j0..j1 {
            let mut h = Hasard::nouveau(graine.wrapping_add(passe.id.wrapping_mul(0x2545_F491)), i, j);
            let (x, z) = ((i as f32 + h.suivant()) * taille, (j as f32 + h.suivant()) * taille);
            let d = relief.emprise.distance(x, z);
            if d < passe.d_min || d > passe.d_max {
                continue;
            }
            f(x, z, &mut h, d);
        }
    }
}

fn semer_arbres(relief: &Relief, graine: u32, passe: &Passe, soupe: &mut Soupe, compte: &mut Decomptes) {
    let env = relief.env;
    let limite = relief.limite_arbres();
    cellules(relief, graine, passe, 16_000.0, |x, z, h, _d| {
        if soupe.sommets() > SOMMETS_MAX - 60_000 {
            return;
        }
        let y = relief.hauteur(x, z);
        let n = relief.normale(x, z);
        // bosquets : le bruit lent décide, la pente et l'altitude bornent
        let densite = lisse(-0.05, 0.3, relief.bosquet(x, z)) * (1.0 - lisse(limite - 80.0, limite + 40.0, y)) * (1.0 - lisse(0.45, 0.65, 1.0 - n[1]));
        let tirage = h.suivant();
        let (taille, variante) = (h.entre(0.75, 1.25) * passe.echelle, h.suivant());
        let (a, b) = (h.suivant(), h.suivant());
        if tirage >= densite * 0.9 {
            return;
        }
        let pied = [x, y - 0.5, z];
        match env {
            Environnement::Ete | Environnement::Hiver => pin(soupe, pied, taille, variante, env, passe.id == 2, a, b),
            Environnement::Riviera => {
                if variante < 0.35 { cypres(soupe, pied, taille, a) } else { parasol(soupe, pied, taille, a) }
            }
            Environnement::Desert => {}
        }
        compte.arbres += 1;
    });
}

/// Un pin : un tronc court et trois étages de cônes (deux au loin) ; en hiver l'étage du haut est blanc.
fn pin(soupe: &mut Soupe, pied: V, taille: f32, variante: f32, env: Environnement, loin: bool, a: f32, b: f32) {
    let mut h = Hasard::nouveau(0xC0FFEE, (a * 1.0e6) as i32, (b * 1.0e6) as i32);
    let (vert_bas, vert_haut) = match env {
        Environnement::Hiver => ([0.14, 0.27, 0.25], [0.19, 0.34, 0.30]),
        _ => ([0.12, 0.30, 0.16], [0.20, 0.42, 0.21]),
    };
    let sombre = teinte(vert_bas, &mut h, 0.12);
    let clair = teinte(vert_haut, &mut h, 0.12);
    let neige = lineaire([0.93, 0.96, 1.0]);
    let tronc = lineaire([0.30, 0.21, 0.14]);
    let hauteur = (7.0 + 3.0 * variante) * taille;
    let r = 2.4 * taille * (0.9 + 0.2 * variante);
    let t = h.entre(0.0, 1.0);
    if !loin {
        soupe.prisme(pied, 0.28 * taille, 0.2 * taille, hauteur * 0.35, 3, tronc, tronc);
        let etages = [(0.22, 1.0, 0.48), (0.42, 0.78, 0.4), (0.62, 0.55, 0.36)];
        for (k, (depart, rayon, haut)) in etages.iter().enumerate() {
            let couleur_haut = if env == Environnement::Hiver && k == 2 { neige } else { clair };
            let couleur_bas = if env == Environnement::Hiver && k >= 1 { mul(neige, 0.9) } else { sombre };
            soupe.cone([pied[0], pied[1] + hauteur * depart, pied[2]], r * rayon, hauteur * haut, 6, couleur_bas, couleur_haut, t);
        }
    } else {
        let haut = if env == Environnement::Hiver { neige } else { clair };
        soupe.cone([pied[0], pied[1] + hauteur * 0.1, pied[2]], r * 0.95, hauteur * 0.62, 5, sombre, clair, t);
        soupe.cone([pied[0], pied[1] + hauteur * 0.5, pied[2]], r * 0.62, hauteur * 0.5, 5, sombre, haut, t);
    }
}

/// Un cyprès : une aiguille sombre.
fn cypres(soupe: &mut Soupe, pied: V, taille: f32, a: f32) {
    let mut h = Hasard::nouveau(0xC1B0, (a * 1.0e6) as i32, 3);
    let sombre = teinte([0.10, 0.20, 0.11], &mut h, 0.15);
    let clair = teinte([0.16, 0.28, 0.14], &mut h, 0.15);
    soupe.cone([pied[0], pied[1], pied[2]], 1.1 * taille, 10.0 * taille, 5, sombre, clair, a);
}

/// Un pin parasol : un tronc et un large dôme aplati.
fn parasol(soupe: &mut Soupe, pied: V, taille: f32, a: f32) {
    let mut h = Hasard::nouveau(0xBA7A501, (a * 1.0e6) as i32, 7);
    let tronc = lineaire([0.42, 0.31, 0.22]);
    let sombre = teinte([0.18, 0.30, 0.15], &mut h, 0.12);
    let clair = teinte([0.26, 0.38, 0.18], &mut h, 0.12);
    soupe.prisme(pied, 0.3 * taille, 0.22 * taille, 5.5 * taille, 4, tronc, tronc);
    soupe.cone([pied[0], pied[1] + 5.0 * taille, pied[2]], 3.6 * taille, 2.2 * taille, 6, sombre, clair, a);
}

fn semer_rochers(relief: &Relief, graine: u32, soupe: &mut Soupe, compte: &mut Decomptes) {
    let env = relief.env;
    let passes = [
        Passe { id: 11, taille: 26.0, d_min: MARGE + 12.0, d_max: 500.0, echelle: 1.0 },
        Passe { id: 12, taille: 60.0, d_min: 500.0, d_max: 1700.0, echelle: 4.0 },
    ];
    let (gris, intensite) = match env {
        Environnement::Ete => ([0.47, 0.45, 0.40], 0.35),
        Environnement::Hiver => ([0.42, 0.46, 0.55], 0.35),
        Environnement::Desert => ([0.66, 0.44, 0.30], 0.9),
        Environnement::Riviera => ([0.70, 0.67, 0.60], 0.5),
    };
    for passe in &passes {
        cellules(relief, graine, passe, 6_000.0, |x, z, h, _d| {
            if soupe.sommets() > SOMMETS_MAX - 20_000 {
                return;
            }
            let y = relief.hauteur(x, z);
            let n = relief.normale(x, z);
            let pente = 1.0 - n[1];
            let densite = intensite * (0.12 + 0.9 * lisse(0.08, 0.3, pente)) * (0.4 + 0.6 * lisse(-0.3, 0.4, relief.bosquet(x + 500.0, z)));
            let (tirage, taille, teinte_r) = (h.suivant(), h.entre(0.9, 3.0) * passe.echelle, h.entre(-0.12, 0.12));
            if tirage >= densite * 0.6 {
                return;
            }
            let c = lineaire(mul(gris, 1.0 + teinte_r));
            soupe.rocher([x, y - 0.1 * taille, z], taille, h, c);
            compte.rochers += 1;
        });
    }
}

fn semer_cactus(relief: &Relief, graine: u32, soupe: &mut Soupe, compte: &mut Decomptes) {
    let passe = Passe { id: 21, taille: 34.0, d_min: MARGE + 25.0, d_max: 600.0, echelle: 1.0 };
    cellules(relief, graine, &passe, 5_000.0, |x, z, h, _d| {
        if soupe.sommets() > SOMMETS_MAX - 10_000 {
            return;
        }
        let y = relief.hauteur(x, z);
        let n = relief.normale(x, z);
        let densite = lisse(-0.2, 0.35, relief.bosquet(x - 400.0, z + 90.0)) * (1.0 - lisse(0.15, 0.3, 1.0 - n[1])) * (1.0 - lisse(60.0, 140.0, y));
        let (tirage, taille) = (h.suivant(), h.entre(0.8, 1.4));
        if tirage >= densite * 0.45 {
            return;
        }
        let vert_bas = lineaire([0.20, 0.36, 0.17]);
        let vert_haut = lineaire([0.28, 0.46, 0.22]);
        let pied = [x, y - 0.2, z];
        let haut = 4.2 * taille;
        soupe.prisme(pied, 0.38 * taille, 0.32 * taille, haut, 5, vert_bas, vert_haut);
        soupe.cone([pied[0], pied[1] + haut, pied[2]], 0.32 * taille, 0.5 * taille, 5, vert_haut, vert_haut, 0.0);
        // deux bras : un tronçon horizontal qui part du tronc, puis un tronçon vertical
        for (cote, hauteur_bras) in [(1.0f32, 0.45), (-1.0, 0.62)] {
            let base = [pied[0] + cote * 0.3 * taille, pied[1] + haut * hauteur_bras, pied[2]];
            let coude = [base[0] + cote * 1.0 * taille, base[1], base[2]];
            // le tronçon horizontal est dessiné par un prisme fin couché (approché par trois marches)
            for k in 0..3 {
                let p = [base[0] + cote * 0.4 * taille * k as f32, base[1] - 0.12 * taille, base[2]];
                soupe.prisme(p, 0.17 * taille, 0.17 * taille, 0.28 * taille, 4, vert_bas, vert_bas);
            }
            soupe.prisme([coude[0], coude[1] - 0.12 * taille, coude[2]], 0.17 * taille, 0.13 * taille, haut * 0.38, 4, vert_bas, vert_haut);
        }
        compte.cactus += 1;
    });
}
