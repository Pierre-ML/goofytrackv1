//! What stands on the ground: the shared state of the town (mesh, random generator, occupied cells) and the props
//! (prisms, trees, palms, boulders). Port of `Props()` and the occupancy of `town()` in apex-monaco.js.

use std::collections::HashSet;

use super::geo::{height, Geo};
use super::maths::{cos, hypot3, min, shade, sin, Col, Rng, V2, V3};
use super::mesh::{Builder, DOWN, UP};
use super::palette as C;
use super::road::Road;

/// Roads keep this far from anything that stands (barriers end at 8.9 m).
pub const ROAD_CLEAR: f64 = 15.5;
/// Occupancy grid, metres.
const CELL: f64 = 2.0;

/// What was built, for the console.
#[derive(Default, Clone, Copy)]
pub struct Stats {
    pub buildings: f64,
    pub trees: f64,
    pub yachts: f64,
    pub garages: f64,
}

/// Where a footprint can stand: the lowest and the highest ground under it.
#[derive(Clone, Copy)]
pub struct Base {
    pub lo: f64,
    pub hi: f64,
}

pub struct Ctx<'a> {
    pub road: &'a Road,
    pub geo: &'a Geo,
    pub b: Builder,
    pub rnd: Rng,
    pub stats: Stats,
    occupied: HashSet<i64>,
    /// the vertices of the icosahedron, unit length, and its faces
    ico: [V3; 12],
}

const ICO_FACES: [[usize; 3]; 20] = [
    [0, 11, 5],
    [0, 5, 1],
    [0, 1, 7],
    [0, 7, 10],
    [0, 10, 11],
    [1, 5, 9],
    [5, 11, 4],
    [11, 10, 2],
    [10, 7, 6],
    [7, 1, 8],
    [3, 9, 4],
    [3, 4, 2],
    [3, 2, 6],
    [3, 6, 8],
    [3, 8, 9],
    [4, 9, 5],
    [2, 4, 11],
    [6, 2, 10],
    [8, 6, 7],
    [9, 8, 1],
];

/// A rectangle centred on (cx, cz), half sizes `hw` along u and `hd` across.
pub fn rect(cx: f64, cz: f64, ux: f64, uz: f64, hw: f64, hd: f64) -> [V2; 4] {
    let vx = -uz;
    let vz = ux;
    [
        [cx - ux * hw - vx * hd, cz - uz * hw - vz * hd],
        [cx + ux * hw - vx * hd, cz + uz * hw - vz * hd],
        [cx + ux * hw + vx * hd, cz + uz * hw + vz * hd],
        [cx - ux * hw + vx * hd, cz - uz * hw + vz * hd],
    ]
}

/// A regular polygon.
pub fn ring(cx: f64, cz: f64, r: f64, sides: usize, phase: f64) -> Vec<V2> {
    (0..sides)
        .map(|i| {
            let a = phase + i as f64 / sides as f64 * 2.0 * std::f64::consts::PI;
            [cx + cos(a) * r, cz + sin(a) * r]
        })
        .collect()
}

/// A small square (or rectangle) footprint given by two opposite corners' worth of half size, as the trees and palms use.
pub fn cell4(x: f64, z: f64, h: f64) -> [V2; 4] {
    [[x - h, z - h], [x + h, z - h], [x + h, z + h], [x - h, z + h]]
}

impl<'a> Ctx<'a> {
    pub fn new(road: &'a Road, geo: &'a Geo, seed: u32) -> Ctx<'a> {
        let t = (1.0 + 5.0f64.sqrt()) / 2.0;
        let raw: [V3; 12] = [
            [-1.0, t, 0.0],
            [1.0, t, 0.0],
            [-1.0, -t, 0.0],
            [1.0, -t, 0.0],
            [0.0, -1.0, t],
            [0.0, 1.0, t],
            [0.0, -1.0, -t],
            [0.0, 1.0, -t],
            [t, 0.0, -1.0],
            [t, 0.0, 1.0],
            [-t, 0.0, -1.0],
            [-t, 0.0, 1.0],
        ];
        let ico = raw.map(|p| {
            let l = hypot3(p[0], p[1], p[2]);
            [p[0] / l, p[1] / l, p[2] / l]
        });
        Ctx {
            road,
            geo,
            b: Builder::new(),
            rnd: Rng::new(seed),
            stats: Stats::default(),
            occupied: HashSet::new(),
            ico,
        }
    }

    pub fn rnd(&mut self) -> f64 {
        self.rnd.next()
    }

    /// The height of the ground at a point.
    pub fn height(&self, x: f64, z: f64) -> f64 {
        height(self.road, self.geo, x, z)
    }

    // ------------------------------------------------------------------ occupancy
    // a 2 m grid: a cell belongs to a footprint (a convex polygon, grown by `pad`) if its centre is inside

    fn cells_of(corners: &[V2], pad: f64) -> Vec<i64> {
        let len = corners.len() as f64;
        let mut sx = corners[0][0];
        let mut sz = corners[0][1];
        for c in &corners[1..] {
            sx += c[0];
            sz += c[1];
        }
        let cx = sx / len;
        let cz = sz / len;
        let edges: Vec<[f64; 4]> = (0..corners.len())
            .map(|i| {
                let a = corners[i];
                let b = corners[(i + 1) % corners.len()];
                let ex = b[0] - a[0];
                let ez = b[1] - a[1];
                let l = super::maths::or1(super::maths::hypot(ex, ez));
                let mut nx = ez / l;
                let mut nz = -ex / l;
                if (cx - a[0]) * nx + (cz - a[1]) * nz > 0.0 {
                    nx = -nx;
                    nz = -nz;
                }
                [a[0], a[1], nx, nz]
            })
            .collect();
        let (mut min_x, mut max_x, mut min_z, mut max_z) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
        for c in corners {
            min_x = min(min_x, c[0]);
            max_x = super::maths::max(max_x, c[0]);
            min_z = min(min_z, c[1]);
            max_z = super::maths::max(max_z, c[1]);
        }
        let mut out = Vec::new();
        let x1 = ((max_x + pad) / CELL).floor() as i64;
        let z1 = ((max_z + pad) / CELL).floor() as i64;
        let mut x = ((min_x - pad) / CELL).floor() as i64;
        while x <= x1 {
            let mut z = ((min_z - pad) / CELL).floor() as i64;
            while z <= z1 {
                let px = (x as f64 + 0.5) * CELL;
                let pz = (z as f64 + 0.5) * CELL;
                // (written so that a NaN counts as inside, like the JavaScript's `if (... > pad) ok = false`)
                if edges
                    .iter()
                    .all(|e| ((px - e[0]) * e[2] + (pz - e[1]) * e[3]).partial_cmp(&pad) != Some(std::cmp::Ordering::Greater))
                {
                    out.push((x + 32768) * 65536 + z + 32768);
                }
                z += 1;
            }
            x += 1;
        }
        out
    }

    pub fn claim(&mut self, corners: &[V2], pad: f64) {
        for k in Self::cells_of(corners, pad) {
            self.occupied.insert(k);
        }
    }

    pub fn free(&self, corners: &[V2], pad: f64) -> bool {
        Self::cells_of(corners, pad).iter().all(|k| !self.occupied.contains(k))
    }

    /// Can a footprint stand here? Returns its base heights.
    pub fn site(&self, corners: &[V2], clear_road: f64, shore: f64, slope: f64) -> Option<Base> {
        let n = corners.len();
        let mut probes: Vec<V2> = corners.to_vec();
        probes.push([(corners[0][0] + corners[2][0]) / 2.0, (corners[0][1] + corners[2][1]) / 2.0]);
        for (i, c) in corners.iter().enumerate() {
            let d = corners[(i + 1) % n];
            probes.push([(c[0] + d[0]) / 2.0, (c[1] + d[1]) / 2.0]);
        }
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        for [x, z] in probes {
            if self.road.dist(x, z) < clear_road || self.geo.land(x, z) < shore {
                return None;
            }
            let h = self.height(x, z);
            lo = min(lo, h);
            hi = super::maths::max(hi, h);
        }
        if hi - lo > slope {
            None
        } else {
            Some(Base { lo, hi })
        }
    }

    // ------------------------------------------------------------------ props

    /// A vertical prism over a convex footprint: walls coloured `col`, a `top` and a `bottom` when given.
    pub fn prism(&mut self, corners: &[V2], y0: f64, y1: f64, col: Col, top: Option<Col>, bottom: Option<Col>) {
        let len = corners.len() as f64;
        let mut sx = 0.0;
        let mut sz = 0.0;
        for c in corners {
            sx += c[0];
            sz += c[1];
        }
        let cx = sx / len;
        let cz = sz / len;
        for i in 0..corners.len() {
            let a = corners[i];
            let b = corners[(i + 1) % corners.len()];
            self.b.quad(
                [a[0], y0, a[1]],
                [b[0], y0, b[1]],
                [b[0], y1, b[1]],
                [a[0], y1, a[1]],
                shade(col, if i % 2 == 1 { 0.96 } else { 1.0 }),
                [(a[0] + b[0]) / 2.0 - cx, 0.0, (a[1] + b[1]) / 2.0 - cz],
            );
        }
        if let Some(top) = top {
            for i in 1..corners.len().saturating_sub(1) {
                self.b.tri3(
                    [corners[0][0], y1, corners[0][1]],
                    [corners[i][0], y1, corners[i][1]],
                    [corners[i + 1][0], y1, corners[i + 1][1]],
                    top,
                    UP,
                );
            }
        }
        if let Some(bottom) = bottom {
            for i in 1..corners.len().saturating_sub(1) {
                self.b.tri3(
                    [corners[0][0], y0, corners[0][1]],
                    [corners[i][0], y0, corners[i][1]],
                    [corners[i + 1][0], y0, corners[i + 1][1]],
                    bottom,
                    DOWN,
                );
            }
        }
    }

    /// A prism with its top the colour of its walls.
    pub fn block(&mut self, corners: &[V2], y0: f64, y1: f64, col: Col) {
        self.prism(corners, y0, y1, col, Some(col), None);
    }

    /// A faceted ball (icosahedron), for tree crowns and boulders; the radius of each vertex is jittered.
    #[allow(clippy::too_many_arguments)]
    pub fn ball(&mut self, x: f64, y: f64, z: f64, rx: f64, ry: f64, rz: f64, cols: &[Col], jitter: f64) {
        let mut v = [[0.0; 3]; 12];
        for (k, p) in self.ico.iter().enumerate() {
            let j = 1.0 + (self.rnd.next() - 0.5) * jitter;
            v[k] = [x + p[0] * rx * j, y + p[1] * ry * j, z + p[2] * rz * j];
        }
        for (i, f) in ICO_FACES.iter().enumerate() {
            let (a, b, c) = (v[f[0]], v[f[1]], v[f[2]]);
            let m = [
                (a[0] + b[0] + c[0]) / 3.0 - x,
                (a[1] + b[1] + c[1]) / 3.0 - y,
                (a[2] + b[2] + c[2]) / 3.0 - z,
            ];
            self.b.tri3(
                a,
                b,
                c,
                shade(cols[i % cols.len()], 0.9 + 0.2 * (if m[1] > 0.0 { 1.0 } else { 0.0 })),
                m,
            );
        }
    }

    /// A round tree; `far` ones (on the hills) get a five-sided crown, half the triangles.
    pub fn tree(&mut self, x: f64, z: f64, base: f64, size: f64, far: bool) {
        let h = (2.2 + self.rnd() * 1.4) * size;
        let r = (2.4 + self.rnd() * 1.6) * size;
        let phase = self.rnd();
        let s = ring(x, z, 0.35 * size, if far { 3 } else { 4 }, phase);
        self.prism(&s, base - 0.5, base + h + 0.5, C::TRUNK, None, None);
        let pick = (self.rnd() * C::LEAVES.len() as f64).floor() as usize;
        let col = C::LEAVES[pick];
        if !far {
            self.ball(
                x,
                base + h + r * 0.8,
                z,
                r,
                r * 0.9,
                r,
                &[col, shade(col, 0.92), shade(col, 1.06)],
                0.18,
            );
            return;
        }
        let y = base + h + r * 0.8;
        let spin = self.rnd() * 6.0;
        let rim = ring(x, z, r, 5, spin);
        let top = [x, y + r * 0.9, z];
        let bottom = [x, y - r * 0.8, z];
        for k in 0..5 {
            let a = [rim[k][0], y, rim[k][1]];
            let b = [rim[(k + 1) % 5][0], y, rim[(k + 1) % 5][1]];
            let out = [(a[0] + b[0]) / 2.0 - x, 0.0, (a[2] + b[2]) / 2.0 - z];
            self.b.tri3(a, b, top, shade(col, 1.04), [out[0], 1.0, out[2]]);
            self.b.tri3(a, b, bottom, shade(col, 0.88), [out[0], -1.0, out[2]]);
        }
    }

    pub fn palm(&mut self, x: f64, z: f64, base: f64) {
        let tall = 7.0 + self.rnd() * 4.0;
        let lean = (self.rnd() - 0.5) * 0.14;
        let la = self.rnd() * std::f64::consts::PI * 2.0;
        let top_x = x + cos(la) * tall * lean;
        let top_z = z + sin(la) * tall * lean;
        let top_y = base + tall;
        let lo = ring(x, z, 0.32, 5, 0.0);
        let hi = ring(top_x, top_z, 0.22, 5, 0.0);
        for i in 0..5 {
            let k = (i + 1) % 5;
            self.b.quad(
                [lo[i][0], base - 0.5, lo[i][1]],
                [lo[k][0], base - 0.5, lo[k][1]],
                [hi[k][0], top_y, hi[k][1]],
                [hi[i][0], top_y, hi[i][1]],
                C::TRUNK,
                [lo[i][0] - x, 0.0, lo[i][1] - z],
            );
        }
        let fronds = 7;
        let spin = self.rnd() * std::f64::consts::PI;
        for f in 0..fronds {
            let a = spin + f as f64 / fronds as f64 * 2.0 * std::f64::consts::PI;
            let ca = cos(a);
            let sa = sin(a);
            let reach = 3.4 + self.rnd() * 1.0;
            let mid = [top_x + ca * reach * 0.55, top_y + 0.7, top_z + sa * reach * 0.55];
            let tip = [top_x + ca * reach, top_y - 1.5, top_z + sa * reach];
            let wx = -sa * 0.75;
            let wz = ca * 0.75;
            let col = C::FROND[f % 2];
            let top = [top_x, top_y + 0.2, top_z];
            let m1 = [mid[0] + wx, mid[1], mid[2] + wz];
            let m2 = [mid[0] - wx, mid[1], mid[2] - wz];
            self.b.tri3(top, m1, m2, col, UP);
            self.b.tri3(m1, tip, m2, col, UP);
            self.b.tri3(top, m2, m1, shade(col, 0.7), DOWN);
            self.b.tri3(m2, tip, m1, shade(col, 0.7), DOWN);
        }
    }

    pub fn boulder(&mut self, x: f64, z: f64, y: f64, size: f64) {
        let rx = size * (0.9 + self.rnd() * 0.4);
        let ry = size * (0.6 + self.rnd() * 0.3);
        let rz = size * (0.9 + self.rnd() * 0.4);
        self.ball(x, y, z, rx, ry, rz, &C::BOULDER, 0.4);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_has_the_right_corners() {
        let r = rect(10.0, 20.0, 1.0, 0.0, 3.0, 2.0);
        assert_eq!(r[0], [7.0, 18.0]);
        assert_eq!(r[2], [13.0, 22.0]);
    }

    #[test]
    fn ring_is_round() {
        for p in ring(5.0, 5.0, 2.0, 8, 0.3) {
            let d = ((p[0] - 5.0).powi(2) + (p[1] - 5.0).powi(2)).sqrt();
            assert!((d - 2.0).abs() < 1e-12);
        }
    }

    #[test]
    fn cells_of_a_square() {
        let sq = rect(0.0, 0.0, 1.0, 0.0, 4.0, 4.0);
        // 8 m by 8 m: 4 by 4 cells of 2 m
        assert_eq!(Ctx::cells_of(&sq, 0.0).len(), 16);
        // grown by 2 m: 6 by 6 cells
        assert_eq!(Ctx::cells_of(&sq, 2.0).len(), 36);
    }
}
