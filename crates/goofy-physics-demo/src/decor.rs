//! Dessin de la piste et de la montagne (triangles de collision), et petits outils de dessin.

use std::collections::HashMap;

use macroquad::models::{Mesh, Vertex, draw_mesh};
use macroquad::prelude::*;

pub type Triangle = [[f32; 3]; 3];

/// Lumière du soleil (normalisée à l'usage).
const SOLEIL: Vec3 = vec3(0.45, 0.8, 0.35);
/// Triangles par maillage (65 535 sommets au plus : indices sur 16 bits).
const TRIANGLES_PAR_MAILLAGE: usize = 15_000;

/// Éclairage simple : ambiance + diffus, sans tenir compte du sens des normales (surface à deux faces).
pub fn eclairer(base: [f32; 3], n: Vec3, alpha: f32) -> Color {
    let l = (n.dot(SOLEIL.normalize())).abs();
    let k = 0.38 + 0.62 * l;
    Color::new((base[0] * k).min(1.0), (base[1] * k).min(1.0), (base[2] * k).min(1.0), alpha)
}

fn normale(t: &Triangle) -> Vec3 {
    let [a, b, c] = t.map(Vec3::from);
    (b - a).cross(c - a).normalize_or_zero()
}

/// Couleur de base d'un triangle de piste : la pente (normale) donne le relief, un damier de 5 m aide à lire la vitesse.
fn couleur_piste(t: &Triangle) -> Color {
    let n = normale(t);
    let plat = n.y.abs();
    let c = (Vec3::from(t[0]) + Vec3::from(t[1]) + Vec3::from(t[2])) / 3.0;
    let damier = if ((c.x / 5.0).floor() as i32 + (c.z / 5.0).floor() as i32) & 1 == 0 { 1.0 } else { 0.93 };
    let base = if plat > 0.97 {
        [0.44, 0.46, 0.50] // route plate
    } else if plat > 0.85 {
        [0.62, 0.55, 0.30] // pente douce
    } else if plat > 0.5 {
        [0.85, 0.42, 0.18] // pente forte
    } else {
        [0.72, 0.18, 0.18] // mur
    };
    eclairer(base.map(|v| v * damier), n, 1.0)
}

fn couleur_montagne(t: &Triangle) -> Color {
    let n = normale(t);
    let hauteur = (t[0][1] + t[1][1] + t[2][1]) / 3.0;
    let h = (hauteur / 150.0).clamp(0.0, 1.0);
    let base = [0.20 + 0.35 * h, 0.40 + 0.15 * h, 0.17 + 0.30 * h];
    eclairer(base, n, 1.0)
}

/// Un morceau de décor : son centre (x, z), son rayon et ses maillages.
struct Cellule {
    centre: Vec2,
    rayon: f32,
    maillages: Vec<Mesh>,
}

/// Décor découpé en cellules de `taille` mètres, dessinées seulement près de la caméra.
pub struct Decor {
    cellules: Vec<Cellule>,
    pub triangles: usize,
}

impl Decor {
    pub fn nouveau(triangles: &[Triangle], taille: f32, couleur: fn(&Triangle) -> Color) -> Decor {
        let mut grille: HashMap<(i32, i32), Vec<&Triangle>> = HashMap::new();
        for t in triangles {
            let (cx, cz) = ((t[0][0] + t[1][0] + t[2][0]) / 3.0, (t[0][2] + t[1][2] + t[2][2]) / 3.0);
            grille.entry(((cx / taille).floor() as i32, (cz / taille).floor() as i32)).or_default().push(t);
        }
        let mut cellules = Vec::new();
        for liste in grille.values() {
            let (mut min, mut max) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
            for t in liste {
                for s in t.iter() {
                    min = min.min(vec2(s[0], s[2]));
                    max = max.max(vec2(s[0], s[2]));
                }
            }
            let maillages = liste
                .chunks(TRIANGLES_PAR_MAILLAGE)
                .map(|morceau| {
                    let mut sommets = Vec::with_capacity(morceau.len() * 3);
                    for t in morceau {
                        let c = couleur(t);
                        for s in t.iter() {
                            sommets.push(Vertex::new(s[0], s[1], s[2], 0.0, 0.0, c));
                        }
                    }
                    Mesh { indices: (0..sommets.len() as u16).collect(), vertices: sommets, texture: None }
                })
                .collect();
            cellules.push(Cellule { centre: (min + max) / 2.0, rayon: (max - min).length() / 2.0, maillages });
        }
        Decor { cellules, triangles: triangles.len() }
    }

    pub fn piste(triangles: &[Triangle]) -> Decor {
        Decor::nouveau(triangles, 64.0, couleur_piste)
    }

    pub fn montagne(triangles: &[Triangle]) -> Decor {
        Decor::nouveau(triangles, 128.0, couleur_montagne)
    }

    /// Dessine les cellules à moins de `portee` mètres de `centre` (plan horizontal).
    pub fn dessiner(&self, centre: Vec3, portee: f32) {
        let c = vec2(centre.x, centre.z);
        for cellule in &self.cellules {
            if cellule.centre.distance(c) <= portee + cellule.rayon {
                for m in &cellule.maillages {
                    draw_mesh(m);
                }
            }
        }
    }
}

/// Tampon de triangles dessinés d'un coup (voiture, roues, sol).
#[derive(Default)]
pub struct Tampon {
    sommets: Vec<Vertex>,
    indices: Vec<u16>,
}

impl Tampon {
    pub fn triangle(&mut self, a: Vec3, b: Vec3, c: Vec3, couleur: Color) {
        let i = self.sommets.len() as u16;
        for p in [a, b, c] {
            self.sommets.push(Vertex::new(p.x, p.y, p.z, 0.0, 0.0, couleur));
        }
        self.indices.extend([i, i + 1, i + 2]);
    }

    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, couleur: Color) {
        self.triangle(a, b, c, couleur);
        self.triangle(a, c, d, couleur);
    }

    /// Triangle éclairé selon sa propre normale.
    pub fn triangle_eclaire(&mut self, a: Vec3, b: Vec3, c: Vec3, base: [f32; 3], alpha: f32) {
        let n = (b - a).cross(c - a).normalize_or_zero();
        self.triangle(a, b, c, eclairer(base, n, alpha));
    }

    pub fn vider_dessiner(&mut self) {
        if !self.indices.is_empty() {
            let m = Mesh { vertices: std::mem::take(&mut self.sommets), indices: std::mem::take(&mut self.indices), texture: None };
            draw_mesh(&m);
            self.sommets = m.vertices;
            self.indices = m.indices;
            self.sommets.clear();
            self.indices.clear();
        }
    }
}

/// Sol (plan y = h) en damier de 10 m autour de `centre`.
pub fn dessiner_sol(tampon: &mut Tampon, centre: Vec3, hauteur: f32) {
    const CASE: f32 = 10.0;
    const N: i32 = 30;
    let (ix, iz) = ((centre.x / CASE).floor() as i32, (centre.z / CASE).floor() as i32);
    for i in ix - N..ix + N {
        for j in iz - N..iz + N {
            let g = if (i + j) & 1 == 0 { 0.30 } else { 0.27 };
            let (x0, z0) = (i as f32 * CASE, j as f32 * CASE);
            tampon.quad(
                vec3(x0, hauteur, z0),
                vec3(x0, hauteur, z0 + CASE),
                vec3(x0 + CASE, hauteur, z0 + CASE),
                vec3(x0 + CASE, hauteur, z0),
                Color::new(g * 0.8, g * 1.2, g * 0.8, 1.0),
            );
        }
    }
    tampon.vider_dessiner();
}

/// Voiture : coque convexe (16 triangles) et 4 roues, dessinées dans le repère du monde.
pub struct ParamVoiture<'a> {
    pub position: Vec3,
    pub rotation: Quat,
    pub braquage: f32,
    pub suspension: [f32; 4],
    pub contacts: [bool; 4],
    /// Rotation des roues (rad) pour l'animation.
    pub rotation_roues: f32,
    pub couleur: [f32; 3],
    pub alpha: f32,
    pub reglages: &'a goofy_physics::Reglages,
}

pub fn dessiner_voiture(tampon: &mut Tampon, p: &ParamVoiture) {
    let vers_monde = |l: Vec3| p.position + p.rotation * l;
    // coque : triangles non indexés
    for t in p.reglages.points_coque.chunks_exact(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|v| vers_monde(Vec3::from(v)));
        tampon.triangle_eclaire(a, b, c, p.couleur, p.alpha);
    }
    // roues : cylindre centré sur attache + direction × longueur de suspension
    const SEGMENTS: usize = 14;
    const DEMI_LARGEUR: f32 = 0.14;
    for (i, r) in p.reglages.roues.iter().enumerate() {
        let centre = Vec3::from(r.attache) + Vec3::from(r.direction) * p.suspension[i];
        let braquage = if r.avant { Quat::from_rotation_y(p.braquage) } else { Quat::IDENTITY };
        let essieu = Vec3::from(r.essieu).normalize();
        let mut points = [[Vec3::ZERO; 2]; SEGMENTS];
        for (k, pt) in points.iter_mut().enumerate() {
            let a = p.rotation_roues + k as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
            // cercle dans le plan (y, z) du châssis (essieu le long de x)
            let radial = vec3(0.0, a.sin() * r.rayon, a.cos() * r.rayon);
            for (s, cote) in [-1.0f32, 1.0].into_iter().enumerate() {
                pt[s] = vers_monde(centre + braquage * (radial + essieu * (cote * DEMI_LARGEUR)));
            }
        }
        let pneu = if p.contacts[i] { [0.10, 0.10, 0.11] } else { [0.30, 0.30, 0.34] };
        let cote_a = vers_monde(centre + braquage * (essieu * -DEMI_LARGEUR));
        let cote_b = vers_monde(centre + braquage * (essieu * DEMI_LARGEUR));
        for k in 0..SEGMENTS {
            let l = (k + 1) % SEGMENTS;
            let teinte = if k % 2 == 0 { pneu } else { pneu.map(|v| v + 0.08) };
            let n = (points[k][1] - points[k][0]).cross(points[l][0] - points[k][0]).normalize_or_zero();
            tampon.quad(points[k][0], points[k][1], points[l][1], points[l][0], eclairer(teinte, n, p.alpha));
            tampon.triangle_eclaire(cote_a, points[k][0], points[l][0], [0.55, 0.55, 0.58], p.alpha);
            tampon.triangle_eclaire(cote_b, points[l][1], points[k][1], [0.55, 0.55, 0.58], p.alpha);
        }
    }
}
