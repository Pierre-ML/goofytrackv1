//! Forme de collision du châssis : l'enveloppe convexe (`btConvexHullShape`) de 48 points du
//! moteur d'origine, marge 0,02.
//!
//! Points = sommets du maillage `Collision` de `car.glb` (16 triangles non indexés, dans l'ordre
//! du fichier), décalés de +0,6 en y (`massOffset`) : l'origine du corps est le centre de masse.
//! Valeurs lues dans les actifs de polysim et vérifiées identiques, bit pour bit, à
//! `m_unscaledPoints` dans la mémoire du wasm d'origine.

use crate::maths::{Transform, V3, boite_transformee, v3};

/// Les 48 points de l'enveloppe, repère du châssis (+x = gauche, +y = haut, +z = avant).
pub const POINTS_COQUE: [[f32; 3]; 48] = [
    [-0.75323707, 0.5672532, -1.857268],
    [-0.16806357, 0.97836757, -0.5776124],
    [0.75323695, 0.5672532, -1.857268],
    [-0.16806357, 0.97836757, -0.5776124],
    [0.16806339, 0.97836757, -0.5776124],
    [0.75323695, 0.5672532, -1.857268],
    [0.75323695, 0.5672532, -1.857268],
    [0.16806339, 0.97836757, -0.5776124],
    [0.75323725, 0.49174345, 1.5797449],
    [0.75323725, 0.49174345, 1.5797449],
    [0.16806339, 0.97836757, -0.5776124],
    [-0.75323707, 0.49174345, 1.5797429],
    [0.16806339, 0.97836757, -0.5776124],
    [-0.16806357, 0.97836757, -0.5776124],
    [-0.75323707, 0.49174345, 1.5797429],
    [-0.16806357, 0.97836757, -0.5776124],
    [-0.75323707, 0.5672532, -1.857268],
    [-0.75323707, 0.49174345, 1.5797429],
    [-0.75323707, 0.49174345, 1.5797429],
    [-0.75323707, 0.5672532, -1.857268],
    [-0.75323707, 0.25400198, 1.5797429],
    [-0.75323707, 0.25400198, 1.5797429],
    [-0.75323707, 0.5672532, -1.857268],
    [-0.75323707, 0.25400198, -1.857268],
    [-0.75323707, 0.25400198, -1.857268],
    [-0.75323707, 0.5672532, -1.857268],
    [-5.9604645e-8, 0.25400198, -1.9763006],
    [-0.75323707, 0.5672532, -1.857268],
    [0.75323695, 0.5672532, -1.857268],
    [-5.9604645e-8, 0.25400198, -1.9763006],
    [-5.9604645e-8, 0.25400198, -1.9763006],
    [0.75323695, 0.5672532, -1.857268],
    [0.75323695, 0.25400198, -1.857268],
    [0.75323695, 0.5672532, -1.857268],
    [0.75323725, 0.49174345, 1.5797449],
    [0.75323695, 0.25400198, -1.857268],
    [0.75323695, 0.25400198, -1.857268],
    [0.75323725, 0.49174345, 1.5797449],
    [0.75323695, 0.25400198, 1.5797429],
    [0.75323695, 0.25400198, 1.5797429],
    [0.75323725, 0.49174345, 1.5797449],
    [-1.1920929e-7, 0.25400135, 1.6698905],
    [0.75323725, 0.49174345, 1.5797449],
    [-0.75323707, 0.49174345, 1.5797429],
    [-1.1920929e-7, 0.25400135, 1.6698905],
    [-0.75323707, 0.49174345, 1.5797429],
    [-0.75323707, 0.25400198, 1.5797429],
    [-1.1920929e-7, 0.25400135, 1.6698905],
];

/// Marge de collision de l'enveloppe (`setMargin(0.02)`).
pub const MARGE_COQUE: f32 = 0.02;
/// Marge avec laquelle Bullet a calculé la boîte englobante locale mise en cache (défaut 0,04,
/// avant `setMargin`).
pub const MARGE_BOITE_CACHE: f32 = 0.04;
/// `gContactBreakingThreshold` de Bullet.
pub const SEUIL_RUPTURE_GLOBAL: f32 = 0.02;

/// Enveloppe convexe prête à l'emploi.
#[derive(Clone, Debug)]
pub struct Coque {
    pub points: Vec<V3>,
    pub marge: f32,
    /// `m_localAabbMin` / `m_localAabbMax` (calculées avec la marge de 0,04).
    pub boite_min: V3,
    pub boite_max: V3,
    /// Seuil de rupture des contacts (`getContactBreakingThreshold(0.02)`).
    pub seuil_rupture: f32,
    /// Normales des faces (triangles du maillage), pour le calcul de pénétration profonde.
    pub normales: Vec<V3>,
    /// Arêtes des faces.
    pub aretes: Vec<V3>,
}

impl Coque {
    pub fn nouvelle(points: &[[f32; 3]], marge: f32) -> Coque {
        let points: Vec<V3> = points.iter().map(|p| V3::de(*p)).collect();
        // recalcLocalAabb : sommets d'appui selon ±x, ±y, ±z, plus la marge (0,04 à ce moment).
        let mut boite_min = V3::ZERO;
        let mut boite_max = V3::ZERO;
        for i in 0..3 {
            let mut d = V3::ZERO;
            d.set(i, 1.0);
            boite_max.set(i, appui(&points, d).get(i) + MARGE_BOITE_CACHE);
            d.set(i, -1.0);
            boite_min.set(i, appui(&points, d).get(i) - MARGE_BOITE_CACHE);
        }
        let mut coque = Coque { points, marge, boite_min, boite_max, seuil_rupture: 0.0, normales: Vec::new(), aretes: Vec::new() };
        // getAngularMotionDisc : sphère englobante de la boîte (identité) + distance du centre.
        let (min, max) = coque.boite(&Transform::IDENTITE);
        let rayon = (max - min).length() * 0.5;
        let centre = (min + max) * 0.5;
        coque.seuil_rupture = (rayon + centre.length()) * SEUIL_RUPTURE_GLOBAL;
        for t in coque.points.chunks(3) {
            if t.len() == 3 {
                let n = (t[1] - t[0]).cross(t[2] - t[0]);
                if n.length2() > 1e-12 {
                    coque.normales.push(n.normalise());
                }
                for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                    let e = t[b] - t[a];
                    if e.length2() > 1e-12 {
                        coque.aretes.push(e);
                    }
                }
            }
        }
        coque
    }

    /// Boîte englobante monde (`btPolyhedralConvexAabbCachingShape::getAabb`).
    pub fn boite(&self, t: &Transform) -> (V3, V3) {
        boite_transformee(self.boite_min, self.boite_max, self.marge, t)
    }

    /// Point d'appui sans marge (`localGetSupportingVertexWithoutMargin`), repère local.
    #[inline]
    pub fn appui_sans_marge(&self, dir: V3) -> V3 {
        appui(&self.points, dir)
    }

    /// Point d'appui avec marge (`localGetSupportingVertex`), repère local.
    pub fn appui_avec_marge(&self, dir: V3) -> V3 {
        let mut p = self.appui_sans_marge(dir);
        if self.marge != 0.0 {
            let mut n = dir;
            if n.length2() < f32::EPSILON * f32::EPSILON {
                n = v3(-1.0, -1.0, -1.0);
            }
            p += n.normalise() * self.marge;
        }
        p
    }

    /// Inertie locale d'une masse `masse` (`btPolyhedralConvexShape::calculateLocalInertia`,
    /// boîte englobante + marge).
    pub fn inertie_locale(&self, masse: f32) -> V3 {
        let (min, max) = self.boite(&Transform::IDENTITE);
        let demi = (max - min) * 0.5;
        let lx = 2.0 * (demi.x + self.marge);
        let ly = 2.0 * (demi.y + self.marge);
        let lz = 2.0 * (demi.z + self.marge);
        let (x2, y2, z2) = (lx * lx, ly * ly, lz * lz);
        let m = masse * 0.08333333;
        v3(y2 + z2, x2 + z2, x2 + y2) * m
    }
}

/// `btVector3::maxDot` : premier point de produit scalaire maximal.
fn appui(points: &[V3], dir: V3) -> V3 {
    let mut meilleur = f32::NEG_INFINITY;
    let mut indice = 0;
    for (i, p) in points.iter().enumerate() {
        let d = p.dot(dir);
        if d > meilleur {
            meilleur = d;
            indice = i;
        }
    }
    points.get(indice).copied().unwrap_or(V3::ZERO)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boite_cache_conforme_au_moteur_d_origine() {
        let c = Coque::nouvelle(&POINTS_COQUE, MARGE_COQUE);
        // valeurs lues dans la mémoire du wasm (REGLAGES.md)
        let attendu_min = v3(-0.79324, 0.21400, -2.01630);
        let attendu_max = v3(0.79324, 1.01837, 1.70989);
        assert!((c.boite_min - attendu_min).length() < 2e-5, "{:?}", c.boite_min);
        assert!((c.boite_max - attendu_max).length() < 2e-5, "{:?}", c.boite_max);
    }

    #[test]
    fn inertie_conforme_au_moteur_d_origine() {
        let c = Coque::nouvelle(&POINTS_COQUE, MARGE_COQUE);
        let i = c.inertie_locale(400.0);
        let attendu = [508.973f32, 575.474, 118.641];
        for k in 0..3 {
            assert!((i.get(k) - attendu[k]).abs() / attendu[k] < 1e-4, "{i:?}");
        }
    }

    #[test]
    fn appui_avec_marge() {
        let c = Coque::nouvelle(&POINTS_COQUE, MARGE_COQUE);
        let p = c.appui_avec_marge(v3(0.0, -1.0, 0.0));
        assert!((p.y - (0.25400135 - 0.02)).abs() < 1e-6);
    }
}
