//! What the circuit builders share (tools/make_circuit.js and tools/make_monaco.js have the same road builder,
//! the first one started as a copy of the second): the line's helpers (resampling, rounding of corners, radius,
//! widths), the mesh made of triangles by mesh and by material, and the constants of the road.

use crate::js::{self, hypot2};

pub type V3 = [f64; 3];
/// A point of the line: [x, z, u], u being the position along the GPS line.
pub type Pt = [f64; 3];

pub const KERB: f64 = 0.8; // kerb width
pub const WALL: f64 = 0.6;
pub const WALL_H: f64 = 1.3;
pub const SPACING: f64 = 3.0; // metres between two cross-sections of the ribbon
pub const WIDEN: f64 = 4.0; // in the tight corners the road is up to this much wider, on the outside
pub const GAP: f64 = 3.2; // room between the outer faces of the barriers of two stretches that run side by side
pub const GRID: f64 = 5.0; // track parts sit on a 5 m grid, heights too
pub const LEVEL: f64 = 1.0; // grid height of the start line: 5 m above the game's plain
pub const OUTSIDE: f64 = KERB + WALL; // from the edge of the asphalt to the back of the barrier

pub fn ease(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

/// The metres of the lap, closed.
pub fn length_of(pts: &[Pt]) -> f64 {
    let mut s = 0.0;
    for (i, q) in pts.iter().enumerate() {
        let p = &pts[(i + 1) % pts.len()];
        s += hypot2(q[0] - p[0], q[1] - p[1]);
    }
    s
}

pub fn resample(pts: &[Pt], spacing: f64) -> Vec<Pt> {
    let total = length_of(pts);
    let count = js::math_round(total / spacing) as usize;
    let step = total / count as f64;
    let mut out = Vec::with_capacity(count);
    let len = pts.len();
    let (mut i, mut acc) = (0usize, 0.0f64);
    let mut a = pts[0];
    let mut b = pts[1 % len];
    let mut seg = hypot2(b[0] - a[0], b[1] - a[1]);
    for k in 0..count {
        let want = k as f64 * step;
        while acc + seg < want {
            acc += seg;
            i += 1;
            a = pts[i % len];
            b = pts[(i + 1) % len];
            seg = hypot2(b[0] - a[0], b[1] - a[1]);
        }
        let t = if seg > 0.0 { (want - acc) / seg } else { 0.0 };
        out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]);
    }
    out
}

/// The last point's u is near `n_gps`, the first one's is 0: neighbours across the start line are averaged with care.
pub fn near(u: f64, reference: f64, n_gps: f64) -> f64 {
    if u - reference > n_gps / 2.0 {
        u - n_gps
    } else if reference - u > n_gps / 2.0 {
        u + n_gps
    } else {
        u
    }
}

/// `((v % n) + n) % n` on numbers
pub fn wrap(v: f64, n: f64) -> f64 {
    ((v % n) + n) % n
}

pub fn average(pts: &[&Pt], weights: &[f64], n_gps: f64) -> Pt {
    let reference = pts[weights.len() >> 1][2];
    let (mut x, mut z, mut u, mut w) = (0.0, 0.0, 0.0, 0.0);
    for (k, p) in pts.iter().enumerate() {
        x += p[0] * weights[k];
        z += p[1] * weights[k];
        u += near(p[2], reference, n_gps) * weights[k];
        w += weights[k];
    }
    [x / w, z / w, wrap(u / w, n_gps)]
}

pub fn smooth(mut pts: Vec<Pt>, passes: usize, n_gps: f64) -> Vec<Pt> {
    for _ in 0..passes {
        let n = pts.len();
        let next: Vec<Pt> = (0..n).map(|i| average(&[&pts[(i + n - 1) % n], &pts[i], &pts[(i + 1) % n]], &[1.0, 2.0, 1.0], n_gps)).collect();
        pts = next;
    }
    pts
}

pub fn chaikin(pts: &[Pt], n_gps: f64) -> Vec<Pt> {
    let mut out = Vec::with_capacity(pts.len() * 2);
    for (i, a) in pts.iter().enumerate() {
        let b = &pts[(i + 1) % pts.len()];
        out.push(average(&[a, b], &[3.0, 1.0], n_gps));
        out.push(average(&[a, b], &[1.0, 3.0], n_gps));
    }
    out
}

/// Distance along the road between two cross-sections, in metres.
pub fn along_road(i: usize, j: usize, n: usize) -> f64 {
    let d = i.abs_diff(j);
    (d.min(n - d)) as f64 * SPACING
}

/// Radius of the circle through a point and its neighbours k cross-sections away.
pub fn radius_at(pts: &[Pt], i: usize, k: usize) -> f64 {
    let n = pts.len();
    let a = pts[(i + n - k) % n];
    let b = pts[i];
    let c = pts[(i + k) % n];
    let ab = hypot2(b[0] - a[0], b[1] - a[1]);
    let bc = hypot2(c[0] - b[0], c[1] - b[1]);
    let ca = hypot2(a[0] - c[0], a[1] - c[1]);
    let area = ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).abs() / 2.0;
    if area < 1e-9 {
        f64::INFINITY
    } else {
        ab * bc * ca / (4.0 * area)
    }
}

pub fn circle_at(pts: &[Pt], i: usize, k: usize) -> Option<[f64; 2]> {
    let n = pts.len();
    let a = pts[(i + n - k) % n];
    let b = pts[i];
    let c = pts[(i + k) % n];
    let d = 2.0 * (a[0] * (b[1] - c[1]) + b[0] * (c[1] - a[1]) + c[0] * (a[1] - b[1]));
    if d.abs() < 1e-9 {
        return None;
    }
    let s = |p: &Pt| p[0] * p[0] + p[1] * p[1];
    Some([
        (s(&a) * (b[1] - c[1]) + s(&b) * (c[1] - a[1]) + s(&c) * (a[1] - b[1])) / d,
        (s(&a) * (c[0] - b[0]) + s(&b) * (a[0] - c[0]) + s(&c) * (b[0] - a[0])) / d,
    ])
}

/// Unit tangent at a point, from the points `reach` away on either side.
pub fn tangent_at(pts: &[Pt], i: usize, reach: usize) -> [f64; 2] {
    let n = pts.len();
    let a = pts[(i + n - reach) % n];
    let b = pts[(i + reach) % n];
    let l = hypot2(b[0] - a[0], b[1] - a[1]);
    [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
}

/// Width of the asphalt on each side of the centreline at every cross-section, [left, right]: in the tight
/// corners the outside edge moves out. The inside of a corner never moves (its barrier would fold over itself).
pub fn half_widths(pts: &[Pt], road_half: f64) -> Vec<[f64; 2]> {
    let n = pts.len();
    let r: Vec<f64> = (0..n).map(|i| radius_at(pts, i, 4)).collect();
    let tangent = |i: usize| -> [f64; 2] {
        let a = pts[(i + n - 2) % n];
        let b = pts[(i + 2) % n];
        let l = hypot2(b[0] - a[0], b[1] - a[1]);
        let l = if l == 0.0 { 1.0 } else { l };
        [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
    };
    let mut w: Vec<[f64; 2]> = (0..n)
        .map(|i| {
            let mut m = f64::INFINITY;
            for o in -6i64..=6 {
                m = js::min(m, r[((i as i64 + o + n as i64) % n as i64) as usize]);
            }
            let extra = WIDEN * (1.0 - ease(js::min(1.0, js::max(0.0, (m - 18.0) / 30.0))));
            let a = tangent((i + n - 5) % n);
            let b = tangent((i + 5) % n);
            let right = a[0] * b[1] - a[1] * b[0] > 0.0; // turning right: the outside is on the left
            if right {
                [road_half + extra, road_half]
            } else {
                [road_half, road_half + extra]
            }
        })
        .collect();
    for _ in 0..3 {
        let prev = w.clone();
        for i in 0..n {
            for k in 0..2 {
                w[i][k] = (prev[(i + n - 2) % n][k] + prev[(i + n - 1) % n][k] + prev[i][k] + prev[(i + 1) % n][k] + prev[(i + 2) % n][k]) / 5.0;
            }
        }
    }
    w
}

// ------------------------------------------------------------------ the mesh

/// A material name and its triangle positions.
pub type Material = (String, Vec<f64>);

/// mesh name -> material name -> positions, in the order they were first used.
#[derive(Default)]
pub struct Parts {
    pub meshes: Vec<(String, Vec<Material>)>,
}

impl Parts {
    pub fn has(&self, mesh: &str) -> bool {
        self.meshes.iter().any(|(m, _)| m == mesh)
    }

    pub fn tri(&mut self, mesh: &str, material: &str, a: V3, b: V3, c: V3) {
        let mi = match self.meshes.iter().position(|(m, _)| m == mesh) {
            Some(i) => i,
            None => {
                self.meshes.push((mesh.to_string(), Vec::new()));
                self.meshes.len() - 1
            }
        };
        let mats = &mut self.meshes[mi].1;
        let ki = match mats.iter().position(|(m, _)| m == material) {
            Some(i) => i,
            None => {
                mats.push((material.to_string(), Vec::new()));
                mats.len() - 1
            }
        };
        mats[ki].1.extend_from_slice(&[a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2]]);
    }

    #[allow(clippy::too_many_arguments)]
    /// Quad whose visible side faces `towards`.
    pub fn quad(&mut self, mesh: &str, material: &str, a: V3, b: V3, c: V3, d: V3, towards: V3) {
        let (ux, uy, uz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
        let (vx, vy, vz) = (d[0] - a[0], d[1] - a[1], d[2] - a[2]);
        let n = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
        if n[0] * towards[0] + n[1] * towards[1] + n[2] * towards[2] >= 0.0 {
            self.tri(mesh, material, a, b, c);
            self.tri(mesh, material, a, c, d);
        } else {
            self.tri(mesh, material, a, c, b);
            self.tri(mesh, material, a, d, c);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn box_(&mut self, mesh: &str, material: &str, x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64) {
        let p = |x: f64, y: f64, z: f64| [x, y, z];
        self.quad(mesh, material, p(x0, y1, z0), p(x1, y1, z0), p(x1, y1, z1), p(x0, y1, z1), [0.0, 1.0, 0.0]);
        self.quad(mesh, material, p(x0, y0, z0), p(x1, y0, z0), p(x1, y0, z1), p(x0, y0, z1), [0.0, -1.0, 0.0]);
        self.quad(mesh, material, p(x0, y0, z0), p(x0, y1, z0), p(x0, y1, z1), p(x0, y0, z1), [-1.0, 0.0, 0.0]);
        self.quad(mesh, material, p(x1, y0, z0), p(x1, y1, z0), p(x1, y1, z1), p(x1, y0, z1), [1.0, 0.0, 0.0]);
        self.quad(mesh, material, p(x0, y0, z0), p(x1, y0, z0), p(x1, y1, z0), p(x0, y1, z0), [0.0, 0.0, -1.0]);
        self.quad(mesh, material, p(x0, y0, z1), p(x1, y0, z1), p(x1, y1, z1), p(x0, y1, z1), [0.0, 0.0, 1.0]);
    }

    /// The number of triangles of a mesh (`Object.values(parts[mesh]).reduce((s, a) => s + a.length / 9, 0)`).
    pub fn triangles(&self, mesh: &str) -> usize {
        self.meshes.iter().find(|(m, _)| m == mesh).map(|(_, v)| v.iter().map(|(_, p)| p.len() / 9).sum()).unwrap_or(0)
    }
}

/// `Math.sign(x) || 1`
pub fn sign_or_1(x: f64) -> f64 {
    let s = js::sign(x);
    if s == 0.0 || s.is_nan() {
        1.0
    } else {
        s
    }
}

/// A 3-vector's helpers (the stunt pen and the spins of Forest Speedway).
pub mod v3 {
    use super::V3;
    use crate::js::hypot;

    pub fn add(a: V3, b: V3, k: f64) -> V3 {
        [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
    }
    pub fn cross(a: V3, b: V3) -> V3 {
        [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
    }
    pub fn dot(a: V3, b: V3) -> f64 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }
    pub fn unit(a: V3) -> V3 {
        let l = hypot(&[a[0], a[1], a[2]]);
        let l = if l == 0.0 { 1.0 } else { l };
        [a[0] / l, a[1] / l, a[2] / l]
    }
    pub fn neg(a: V3) -> V3 {
        [-a[0], -a[1], -a[2]]
    }
}

/// A cross-section of the road ribbon.
#[derive(Clone, Debug)]
pub struct Section {
    /// unit tangent [x, z]
    pub t: [f64; 2],
    /// unit vector across the road
    pub n: V3,
    /// centre [x, z]
    pub q: [f64; 2],
    /// height of the centre
    pub h: f64,
    /// asphalt width on the left and on the right
    pub half: [f64; 2],
    /// gravel trap beyond the kerb, left and right
    pub gravel: [f64; 2],
    /// run-off beyond the kerb (gravel and grass, up to the face of the barrier), left and right
    pub runoff: [f64; 2],
}

impl Section {
    /// The point at offset `u` across the road and height `y` over the road's.
    pub fn at(&self, u: f64, y: f64) -> V3 {
        [self.q[0] + self.n[0] * u, y + self.h, self.q[1] + self.n[2] * u]
    }
    fn side(&self, s: f64) -> f64 {
        self.half[if s < 0.0 { 0 } else { 1 }]
    }
    /// edge of the asphalt
    pub fn e(&self, s: f64) -> f64 {
        self.side(s)
    }
    /// of the kerb
    pub fn k(&self, s: f64) -> f64 {
        self.side(s) + KERB
    }
    /// of the gravel
    pub fn sd(&self, s: f64) -> f64 {
        self.side(s) + KERB + self.gravel[if s < 0.0 { 0 } else { 1 }]
    }
    /// of the run-off (the face of the barrier)
    pub fn g(&self, s: f64) -> f64 {
        self.side(s) + KERB + self.runoff[if s < 0.0 { 0 } else { 1 }]
    }
    /// back of the barrier
    pub fn w(&self, s: f64) -> f64 {
        self.side(s) + OUTSIDE + self.runoff[if s < 0.0 { 0 } else { 1 }]
    }
}
