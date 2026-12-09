//! Métriques de comparaison entre deux courses (l'original et le moteur Rust), pas à pas.
//!
//! Ce module ne dépend pas de `goofy-physics` : il travaille sur des [`Echantillon`] (un par pas de
//! 1 ms) que l'appelant remplit depuis l'un ou l'autre moteur.

use crate::DT;

/// L'état utile à la comparaison, après un pas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Echantillon {
    pub position: [f32; 3],
    /// Quaternion (x, y, z, w).
    pub rotation: [f32; 4],
    /// Vitesse signée le long de la voiture (négative en marche arrière), km/h.
    pub vitesse_kmh: f32,
    /// Braquage des roues avant, rad.
    pub braquage: f32,
}

/// Tolérance par défaut sur l'écart de position, en mètres.
pub const TOLERANCE_DEFAUT: f64 = 0.05;

/// Écarts pas à pas (même longueur : la plus courte des deux séries).
#[derive(Debug, Clone, Default)]
pub struct Ecarts {
    /// Distance entre les deux positions, m.
    pub position: Vec<f64>,
    /// `|v_a - v_b|`, km/h.
    pub vitesse: Vec<f64>,
    /// Angle du quaternion relatif, degrés.
    pub orientation: Vec<f64>,
    /// `|braquage_a - braquage_b|`, rad.
    pub braquage: Vec<f64>,
}

/// Écarts maximaux sur une fenêtre.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct EcartsMax {
    pub position: f64,
    pub vitesse: f64,
    pub orientation: f64,
    pub braquage: f64,
}

/// Écarts entre la série de référence `a` (l'original) et la série `b` (le moteur Rust).
pub fn ecarts(a: &[Echantillon], b: &[Echantillon]) -> Ecarts {
    let n = a.len().min(b.len());
    let mut e = Ecarts::default();
    for (x, y) in a.iter().zip(b).take(n) {
        let d: f64 = (0..3).map(|i| (x.position[i] as f64 - y.position[i] as f64).powi(2)).sum();
        e.position.push(d.sqrt());
        e.vitesse.push((x.vitesse_kmh as f64 - y.vitesse_kmh as f64).abs());
        e.orientation.push(angle_entre(x.rotation, y.rotation).to_degrees());
        e.braquage.push((x.braquage as f64 - y.braquage as f64).abs());
    }
    e
}

impl Ecarts {
    pub fn len(&self) -> usize {
        self.position.len()
    }

    pub fn est_vide(&self) -> bool {
        self.position.is_empty()
    }

    /// Plus grands écarts sur les `pas` premiers pas (toute la série s'il y en a moins).
    pub fn max_jusqu_a(&self, pas: usize) -> EcartsMax {
        let n = pas.min(self.len());
        let max = |v: &[f64]| v[..n].iter().cloned().fold(0.0, f64::max);
        EcartsMax {
            position: max(&self.position),
            vitesse: max(&self.vitesse),
            orientation: max(&self.orientation),
            braquage: max(&self.braquage),
        }
    }

    /// Plus grands écarts depuis le début jusqu'à `secondes` (1 pas = 1 ms).
    pub fn max_a(&self, secondes: f64) -> EcartsMax {
        self.max_jusqu_a((secondes / DT).round() as usize)
    }

    /// Plus grands écarts sur toute la course.
    pub fn max_fin(&self) -> EcartsMax {
        self.max_jusqu_a(self.len())
    }

    /// Premier pas où l'écart de position dépasse `tolerance` (m).
    pub fn premiere_divergence(&self, tolerance: f64) -> Option<usize> {
        self.position.iter().position(|&d| d > tolerance)
    }
}

/// Angle (rad, 0 à π) de la rotation relative entre deux quaternions (x, y, z, w).
pub fn angle_entre(a: [f32; 4], b: [f32; 4]) -> f64 {
    let a = a.map(|v| v as f64);
    let b = b.map(|v| v as f64);
    // r = a * conj(b)
    let (bx, by, bz, bw) = (-b[0], -b[1], -b[2], b[3]);
    let (ax, ay, az, aw) = (a[0], a[1], a[2], a[3]);
    let r = [
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    ];
    let v = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt();
    2.0 * v.atan2(r[3].abs())
}

/// Grandeurs de synthèse d'une série.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Metriques {
    /// Vitesse maximale, km/h.
    pub vitesse_max: f64,
    /// Temps pour passer de l'arrêt à 100 km/h, s, mesuré depuis le pas `debut` ; `None` si non atteint.
    pub zero_a_cent: Option<f64>,
    /// Rayon de virage en régime établi (2 dernières secondes), m ; `None` si pas de lacet.
    pub rayon_virage: Option<f64>,
}

/// Calcule les métriques d'une série. `debut` : premier pas avec accélérateur (départ du chrono 0 à 100).
/// `virage` : calcule aussi le rayon de virage.
pub fn metriques(serie: &[Echantillon], debut: Option<usize>, virage: bool) -> Metriques {
    let vitesse_max = serie.iter().map(|e| e.vitesse_kmh as f64).fold(0.0, f64::max);
    let zero_a_cent = debut.and_then(|d| {
        serie.get(d..)?.iter().position(|e| e.vitesse_kmh >= 100.0).map(|k| k as f64 * DT)
    });
    Metriques { vitesse_max, zero_a_cent, rayon_virage: if virage { rayon_virage(serie) } else { None } }
}

/// Rayon de virage : moyenne sur les 2 dernières secondes de (vitesse horizontale / lacet), m.
pub fn rayon_virage(serie: &[Echantillon]) -> Option<f64> {
    let debut = serie.len().saturating_sub(2000).max(1);
    let mut vh = 0.0;
    let mut lacet = 0.0;
    let mut n = 0.0;
    for i in debut..serie.len() {
        let (p, q) = (&serie[i - 1], &serie[i]);
        let dx = (q.position[0] - p.position[0]) as f64 / DT;
        let dz = (q.position[2] - p.position[2]) as f64 / DT;
        vh += (dx * dx + dz * dz).sqrt();
        lacet += vitesse_lacet(p.rotation, q.rotation).abs();
        n += 1.0;
    }
    if n == 0.0 || lacet / n < 1e-6 { None } else { Some((vh / n) / (lacet / n)) }
}

/// Composante verticale (monde) de la vitesse angulaire entre deux quaternions successifs, rad/s.
fn vitesse_lacet(q0: [f32; 4], q1: [f32; 4]) -> f64 {
    let a = q0.map(|v| v as f64);
    let b = q1.map(|v| v as f64);
    // r = b * conj(a)
    let (ax, ay, az, aw) = (-a[0], -a[1], -a[2], a[3]);
    let (bx, by, bz, bw) = (b[0], b[1], b[2], b[3]);
    let mut r = [
        bw * ax + bx * aw + by * az - bz * ay,
        bw * ay - bx * az + by * aw + bz * ax,
        bw * az + bx * ay - by * ax + bz * aw,
        bw * aw - bx * ax - by * ay - bz * az,
    ];
    if r[3] < 0.0 {
        r = r.map(|v| -v);
    }
    let s = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt();
    if s < 1e-15 {
        return 0.0;
    }
    let angle = 2.0 * s.atan2(r[3]);
    r[1] / s * angle / DT
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(x: f32, v: f32) -> Echantillon {
        Echantillon { position: [x, 0.0, 0.0], rotation: [0.0, 0.0, 0.0, 1.0], vitesse_kmh: v, braquage: 0.0 }
    }

    fn lacet(angle: f64) -> [f32; 4] {
        [0.0, (angle / 2.0).sin() as f32, 0.0, (angle / 2.0).cos() as f32]
    }

    #[test]
    fn series_identiques_sans_ecart() {
        let s: Vec<_> = (0..100).map(|i| e(i as f32 * 0.01, i as f32)).collect();
        let d = ecarts(&s, &s);
        assert_eq!(d.max_fin(), EcartsMax::default());
        assert_eq!(d.premiere_divergence(TOLERANCE_DEFAUT), None);
    }

    #[test]
    fn ecarts_et_divergence() {
        let a: Vec<_> = (0..3000).map(|i| e(i as f32 * 0.001, 10.0)).collect();
        // la série b dérive de 0,1 mm par pas à partir du pas 1000
        let b: Vec<_> = (0..3000)
            .map(|i| e(i as f32 * 0.001 + (i.max(1000) - 1000) as f32 * 1e-4, 12.0))
            .collect();
        let d = ecarts(&a, &b);
        assert_eq!(d.len(), 3000);
        assert!(d.max_a(1.0).position < 1e-6);
        assert!((d.max_a(1.0).vitesse - 2.0).abs() < 1e-9);
        assert!((d.max_fin().position - 0.1999).abs() < 1e-3);
        // 0,05 m dépassé après 500 pas de dérive
        let k = d.premiere_divergence(0.05).unwrap();
        assert!((1500..1503).contains(&k), "k = {k}");
        // séries de longueurs différentes : la plus courte gagne
        assert_eq!(ecarts(&a[..10], &b).len(), 10);
    }

    #[test]
    fn angle_relatif() {
        let a = lacet(0.0);
        let b = lacet(0.5);
        assert!((angle_entre(a, b) - 0.5).abs() < 1e-6);
        // q et -q sont la même rotation
        assert!(angle_entre(b, b.map(|v| -v)) < 1e-6);
        let d = ecarts(
            &[Echantillon { position: [0.0; 3], rotation: a, vitesse_kmh: 0.0, braquage: 0.1 }],
            &[Echantillon { position: [0.0; 3], rotation: b, vitesse_kmh: 0.0, braquage: 0.3 }],
        );
        assert!((d.orientation[0] - 0.5f64.to_degrees()).abs() < 1e-4);
        assert!((d.braquage[0] - 0.2).abs() < 1e-6);
    }

    #[test]
    fn zero_a_cent_et_vitesse_max() {
        // 1 km/h par pas : 100 km/h atteint au pas 99 depuis le départ
        let s: Vec<_> = (0..200).map(|i| e(0.0, (i + 1) as f32)).collect();
        let m = metriques(&s, Some(0), false);
        assert_eq!(m.vitesse_max, 200.0);
        assert!((m.zero_a_cent.unwrap() - 0.099).abs() < 1e-9);
        assert_eq!(metriques(&s[..50], Some(0), false).zero_a_cent, None);
        assert_eq!(metriques(&s, None, false).zero_a_cent, None);
    }

    #[test]
    fn rayon_d_un_cercle() {
        // cercle de rayon 20 m à 10 m/s : lacet 0,5 rad/s
        let (r, v) = (20.0f64, 10.0f64);
        let w = v / r;
        let s: Vec<_> = (0..4000)
            .map(|i| {
                let t = i as f64 * DT;
                Echantillon {
                    position: [(r * (w * t).sin()) as f32, 0.0, (r * (w * t).cos()) as f32],
                    rotation: lacet(w * t),
                    vitesse_kmh: 36.0,
                    braquage: 0.0,
                }
            })
            .collect();
        let m = metriques(&s, None, true);
        // positions en f32 : tolérance large
        assert!((m.rayon_virage.unwrap() - 20.0).abs() < 1.0, "{:?}", m.rayon_virage);
        assert_eq!(rayon_virage(&s[..1]), None);
    }
}
