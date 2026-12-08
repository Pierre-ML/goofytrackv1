//! The circuit's road (`circuit(data)` of apex-town.js): its cross-sections, with the nearest one to any place found
//! through a grid of 60 m boxes.

use super::data::Fine;
use super::geom::bounds_of;
use super::maths::P2;
use crate::js;
use std::collections::HashMap;

const BOX: f64 = 60.0;

pub struct Road {
    pub f: Vec<Fine>,
    pub n: usize,
    pub centre: P2,
    pub reach: f64,
    /// `[x0, z0, x1, z1]`
    pub bounds: [f64; 4],
    boxes: HashMap<(i64, i64), Vec<u32>>,
}

/// Distance to the road and the unit direction towards its nearest point (`d` is infinite where there is none).
#[derive(Clone, Copy)]
pub struct Towards {
    pub d: f64,
    pub x: f64,
    pub z: f64,
}

/// A cross-section: its row, the unit tangent and the unit left-hand normal.
#[derive(Clone, Copy)]
pub struct Frame {
    pub p: Fine,
    pub t: P2,
    pub n: P2,
}

fn cell(v: f64) -> i64 {
    (v / BOX).floor() as i64
}

impl Road {
    pub fn new(fine: &[Fine]) -> Road {
        let n = fine.len();
        let (mut cx, mut cz) = (0.0, 0.0);
        for p in fine {
            cx += p.p[0];
            cz += p.p[1];
        }
        cx /= n as f64;
        cz /= n as f64;
        let mut reach = 0.0;
        for p in fine {
            reach = js::max(reach, js::hypot(p.p[0] - cx, p.p[1] - cz));
        }
        // the road's points in 60 m boxes: the nearest one to any place, without looking at them all
        let mut boxes: HashMap<(i64, i64), Vec<u32>> = HashMap::new();
        for (i, p) in fine.iter().enumerate() {
            boxes.entry((cell(p.p[0]), cell(p.p[1]))).or_default().push(i as u32);
        }
        let pts: Vec<P2> = fine.iter().map(|p| [p.p[0], p.p[1]]).collect();
        Road { f: fine.to_vec(), n, centre: [cx, cz], reach, bounds: bounds_of(&pts), boxes }
    }

    /// The nearest point within `rings` boxes: its squared distance and its index.
    fn nearest_in(&self, x: f64, z: f64, rings: i64) -> (f64, Option<usize>) {
        let (bi, bj) = (cell(x), cell(z));
        let mut d = f64::INFINITY;
        let mut best = None;
        for i in bi - rings..=bi + rings {
            for j in bj - rings..=bj + rings {
                if let Some(list) = self.boxes.get(&(i, j)) {
                    for &k in list {
                        let p = &self.f[k as usize].p;
                        let q = (p[0] - x) * (p[0] - x) + (p[1] - z) * (p[1] - z);
                        if q < d {
                            d = q;
                            best = Some(k as usize);
                        }
                    }
                }
            }
        }
        (d, best)
    }

    /// `{ d, y }` of the nearest point within `rings` * 60 m, else d = Infinity (and y = 0).
    pub fn near(&self, x: f64, z: f64, rings: i64) -> (f64, f64) {
        let (d, best) = self.nearest_in(x, z, rings);
        (d.sqrt(), best.map_or(0.0, |k| self.f[k].p[2]))
    }

    pub fn dist(&self, x: f64, z: f64) -> f64 {
        self.near(x, z, 2).0
    }

    /// Distance to the road within `rings` * 60 m, and the unit direction towards its nearest point.
    pub fn towards(&self, x: f64, z: f64, rings: i64) -> Towards {
        match self.nearest_in(x, z, rings) {
            (_, None) => Towards { d: f64::INFINITY, x: 0.0, z: 0.0 },
            (q, Some(best)) => {
                let d = q.sqrt();
                let l = if d == 0.0 || d.is_nan() { 1.0 } else { d };
                Towards { d, x: (self.f[best].p[0] - x) / l, z: (self.f[best].p[1] - z) / l }
            }
        }
    }

    /// The index of the nearest cross-section, over the whole road.
    pub fn nearest(&self, x: f64, z: f64) -> usize {
        let mut best = 0;
        let mut d = f64::INFINITY;
        for (i, p) in self.f.iter().enumerate() {
            let q = (p.p[0] - x) * (p.p[0] - x) + (p.p[1] - z) * (p.p[1] - z);
            if q < d {
                d = q;
                best = i;
            }
        }
        best
    }

    /// Position, unit tangent and unit left-hand normal at a cross-section.
    pub fn frame(&self, i: usize) -> Frame {
        let n = self.n;
        let a = self.f[(i + n - 1) % n].p;
        let b = self.f[(i + 1) % n].p;
        let h = js::hypot(b[0] - a[0], b[1] - a[1]);
        let l = if h == 0.0 || h.is_nan() { 1.0 } else { h };
        let t = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
        Frame { p: self.f[i], t, n: [-t[1], t[0]] }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn straight() -> Road {
        // a road along z, every 4 m, 100 points, 7.5 m half widths
        let fine: Vec<Fine> = (0..100).map(|i| Fine { p: [0.0, i as f64 * 4.0, 2.0, 7.5, 7.5, f64::NAN, f64::NAN], len: 5 }).collect();
        Road::new(&fine)
    }

    #[test]
    fn distance_and_direction() {
        let r = straight();
        let (d, y) = r.near(10.0, 100.0, 2);
        assert!((d - 10.0).abs() < 1e-9 && y == 2.0);
        let t = r.towards(10.0, 100.0, 2);
        assert!((t.x + 1.0).abs() < 1e-9 && t.z.abs() < 1e-9);
        assert!(r.dist(5000.0, 0.0).is_infinite());
        assert_eq!(r.towards(5000.0, 0.0, 2).x, 0.0);
        assert_eq!(r.nearest(3.0, 41.0), 10);
    }

    #[test]
    fn frames() {
        let r = straight();
        let f = r.frame(5);
        assert_eq!(f.t, [0.0, 1.0]);
        assert_eq!(f.n, [-1.0, 0.0]);
    }
}
