//! The height of the land: the game's own hills, sampled finer and roughened with noise, the range behind them,
//! and the Riviera's coast.

use std::f64::consts::PI;

use super::noise::{catmull, fbm, noise, ridged};
use crate::js;

/// Metres between two rings of the original mountains.
pub const RING: f64 = 100.0;
/// The original spans 7 rings.
pub const RINGS: usize = 7;
/// Extra range drawn behind them.
pub const BACKDROP_RINGS: f64 = 9.0;

/// Riviera: the sea fills a wide bay on one side of the track (towards +z), the hills dropping to a beach.
pub const SEA_ANGLE: f64 = PI / 2.0;
pub const SEA_HALF: f64 = 75.0 * PI / 180.0;
pub const SEA_Y: f64 = 1.5;

/// The game's mountain mesh read back: a polar grid of `sectors` slices around the track, `RINGS` rings of quads.
pub struct Original {
    pub sectors: usize,
    /// Heights, `RINGS + 1` per sector (the ring edges).
    heights: Vec<f64>,
    /// Distance from the centre to the first ring.
    pub radius: f64,
}

impl Original {
    /// Reads the positions (x, y, z per vertex, 6 vertices per quad) of the game's mesh. `None` when it is not such a
    /// grid (then the game keeps its own mountains).
    pub fn read(p: &[f64]) -> Option<Self> {
        if !p.len().is_multiple_of(18) {
            return None;
        }
        let quads = p.len() / 18;
        if !quads.is_multiple_of(RINGS) || quads / RINGS < 3 {
            return None;
        }
        let sectors = quads / RINGS;
        let mut heights = Vec::with_capacity(sectors * (RINGS + 1));
        for e in 0..sectors {
            for k in 0..RINGS {
                heights.push(p[(e * RINGS + k) * 18 + 1]);
            }
            heights.push(p[(e * RINGS + RINGS - 1) * 18 + 5 * 3 + 1]);
        }
        Some(Original { sectors, heights, radius: js::hypot(p[0], p[2]) })
    }

    /// The height at ring edge `k` (clamped) of sector `e` (any integer, wrapped around the track).
    fn at(&self, e: f64, k: f64) -> f64 {
        let sector = (e as i64).rem_euclid(self.sectors as i64) as usize;
        let ring = js::max(0.0, js::min(RINGS as f64, k)) as usize;
        self.heights[sector * (RINGS + 1) + ring]
    }

    /// Skyline: a few broad summits around the horizon.
    fn summit(angle: f64) -> f64 {
        0.35 + 0.65 * noise(js::cos(angle) * 2.3 + 11.0, js::sin(angle) * 2.3 + 4.0)
    }

    /// The land's height at a polar position around the track's centre: 0 on the plain, the original hills (smoothed with
    /// splines, then roughened) out to `RINGS` rings, then the far range.
    pub fn height(&self, angle: f64, rho: f64) -> f64 {
        let x = js::cos(angle) * rho;
        let z = js::sin(angle) * rho;
        let v = (rho - self.radius) / RING;
        if v <= 0.0 {
            return 0.0;
        }
        if v < RINGS as f64 {
            let sectors = self.sectors as f64;
            let u = angle / (2.0 * PI) * sectors;
            let e = u.floor();
            let k = v.floor();
            let tu = u - e;
            let tv = v - k;
            let col = |j: f64| catmull(self.at(e - 1.0, k + j), self.at(e, k + j), self.at(e + 1.0, k + j), self.at(e + 2.0, k + j), tu);
            let base = js::max(0.0, catmull(col(-1.0), col(0.0), col(1.0), col(2.0), tv));
            let rough = (fbm(x / 70.0, z / 70.0) - 0.5) * 0.7 + (fbm(x / 23.0, z / 23.0) - 0.5) * 0.25;
            return js::max(0.0, base * (1.0 + rough) + js::min(1.0, base / 25.0) * (ridged(x / 110.0, z / 110.0) - 0.35) * 14.0) * js::min(1.0, v * 3.0);
        }
        let w = (v - RINGS as f64) / BACKDROP_RINGS; // 0..1 across the far range
        if w >= 1.0 {
            return 0.0;
        }
        let bump = js::pow(js::sin(PI * w), 0.8);
        bump * Self::summit(angle) * (150.0 + 190.0 * ridged(x / 330.0, z / 330.0)) * (0.75 + 0.5 * fbm(x / 120.0, z / 120.0))
    }
}

/// The Riviera's coast: the sea in a bay on one side of the track, a beach, hills dropping to it.
pub struct Coast {
    radius: f64,
}

impl Coast {
    pub fn new(radius: f64) -> Self {
        Coast { radius }
    }

    /// 1 in the middle of the bay, 0 on the headlands.
    fn bay(angle: f64) -> f64 {
        let d = js::atan2(js::sin(angle - SEA_ANGLE), js::cos(angle - SEA_ANGLE)).abs();
        let t = js::max(0.0, js::min(1.0, (d - SEA_HALF * 0.65) / (SEA_HALF * 0.55)));
        1.0 - t * t * (3.0 - 2.0 * t)
    }

    /// Distance from the track's centre to the shore: close in the middle of the bay, receding to the headlands (infinite
    /// where there is no sea).
    pub fn shore(&self, angle: f64) -> f64 {
        let b = Self::bay(angle);
        if b < 0.03 {
            f64::INFINITY
        } else {
            self.radius + 70.0 + (1.0 - b) * 1300.0 + 45.0 * (noise(js::cos(angle) * 3.0 + 7.0, js::sin(angle) * 3.0 + 2.0) - 0.5)
        }
    }

    pub fn is_sea(&self, angle: f64, rho: f64) -> bool {
        rho > self.shore(angle)
    }

    /// The height with the coast: the sea level beyond the shore, the hills lowered in the bay and ramping down to the beach.
    fn height(&self, raw: &Original, angle: f64, rho: f64) -> f64 {
        let s = self.shore(angle);
        if rho > s {
            return SEA_Y;
        }
        let b = Self::bay(angle);
        let h = raw.height(angle, rho) * (1.0 - 0.85 * b);
        if s == f64::INFINITY {
            return h;
        }
        let t = js::max(0.0, js::min(1.0, (rho - self.radius) / js::max(1.0, s - self.radius)));
        let ramp = (SEA_Y + 0.5) * t; // up from the plain to the beach
        js::max(ramp, js::min(h, ramp + (s - rho) * 0.32))
    }
}

/// The land: the height field, with the coast in the Riviera.
pub struct Landscape {
    pub original: Original,
    pub coast: Option<Coast>,
}

impl Landscape {
    pub fn new(original: Original, riviera: bool) -> Self {
        let coast = if riviera { Some(Coast::new(original.radius)) } else { None };
        Landscape { original, coast }
    }

    pub fn height(&self, angle: f64, rho: f64) -> f64 {
        match &self.coast {
            Some(coast) => coast.height(&self.original, angle, rho),
            None => self.original.height(angle, rho),
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A ring like the game's: `sectors` slices, 7 rings, heights 0 on the first and last edges, random between.
    pub fn ring(sectors: usize, radius: f64) -> Vec<f64> {
        let mut seed = 0x1234_5678u32;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            f64::from(seed) / 4294967296.0
        };
        let heights: Vec<Vec<f64>> = (0..sectors).map(|_| (0..8).map(|n| if n == 0 || n == 7 { 0.0 } else { (next() * 100.0).round() }).collect()).collect();
        let mut p = Vec::new();
        for e in 0..sectors {
            let (t, i) = (e as f64 / sectors as f64 * PI * 2.0, (e + 1) as f64 / sectors as f64 * PI * 2.0);
            let (r, o) = (&heights[e], &heights[(e + 1) % sectors]);
            for k in 0..7 {
                let (a, c) = (radius + 100.0 * k as f64, radius + 100.0 * (k + 1) as f64);
                let v = [
                    (t, a, r[k]), (i, a, o[k]), (i, c, o[k + 1]),
                    (t, a, r[k]), (i, c, o[k + 1]), (t, c, r[k + 1]),
                ];
                for (angle, rho, y) in v {
                    p.extend([angle.cos() * rho, y, angle.sin() * rho]);
                }
            }
        }
        p
    }

    #[test]
    fn reads_a_ring() {
        let o = Original::read(&ring(26, 260.0)).unwrap();
        assert_eq!(o.sectors, 26);
        assert!((o.radius - 260.0).abs() < 1e-9);
        assert_eq!(o.heights.len(), 26 * 8);
        assert_eq!(o.heights[0], 0.0);
        assert_eq!(o.heights[7], 0.0);
    }

    #[test]
    fn refuses_what_is_not_a_ring() {
        assert!(Original::read(&[]).is_none());
        assert!(Original::read(&vec![0.0; 18 * 7 * 2]).is_none()); // two sectors
        assert!(Original::read(&vec![0.0; 18 * 7 * 3 + 3]).is_none()); // not whole quads
        assert!(Original::read(&vec![0.0; 18 * 7 * 3 + 18]).is_none()); // quads not a multiple of the rings
        assert!(Original::read(&vec![1.0; 18 * 7 * 3]).is_some());
    }

    #[test]
    fn plain_is_flat_and_hills_are_not() {
        let o = Original::read(&ring(26, 260.0)).unwrap();
        let l = Landscape::new(o, false);
        assert_eq!(l.height(1.0, 100.0), 0.0);
        assert_eq!(l.height(1.0, 260.0), 0.0);
        let top = (0..2000).map(|i| l.height(f64::from(i) * 0.00314, 260.0 + 350.0)).fold(0.0, f64::max);
        assert!(top > 20.0, "hills expected, got {top}");
        assert_eq!(l.height(2.0, 260.0 + 100.0 * 17.0), 0.0); // beyond the far range
    }

    #[test]
    fn coast_has_a_sea_towards_plus_z_only() {
        let c = Coast::new(300.0);
        assert!(c.shore(SEA_ANGLE).is_finite());
        assert_eq!(c.shore(-SEA_ANGLE), f64::INFINITY);
        assert!(c.is_sea(SEA_ANGLE, 5000.0));
        assert!(!c.is_sea(-SEA_ANGLE, 5000.0));
        let l = Landscape::new(Original::read(&ring(26, 300.0)).unwrap(), true);
        assert_eq!(l.height(SEA_ANGLE, 9000.0), SEA_Y);
    }
}
