//! The mesh builder of apex-town.js (as in apex-monaco.js): flat triangles, one colour per vertex.

use super::maths::{lin, Col, V3};
use crate::js;

/// Triangles go in as three corners and a display colour (stored linear, as the JavaScript does); `done` gives the
/// positions, the flat normals and the colours.
pub struct Builder {
    p: Vec<f32>,
    k: Vec<f32>,
    last: Option<(Col, Col)>, // the last colour converted: the same one comes many times in a row
}

/// A finished mesh: three arrays of 3 floats per vertex, 9 per triangle.
#[derive(Default)]
pub struct Mesh {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub colors: Vec<f32>,
}

impl Builder {
    pub fn new() -> Builder {
        Builder { p: Vec::with_capacity(1 << 20), k: Vec::with_capacity(1 << 20), last: None }
    }

    pub fn tri(&mut self, a: V3, b: V3, c: V3, col: Col) {
        let l = match self.last {
            Some((from, to)) if from == col => to,
            _ => {
                let to = lin(col);
                self.last = Some((col, to));
                to
            }
        };
        for v in [a, b, c] {
            self.p.extend(v.iter().map(|&x| x as f32));
            self.k.extend(l.iter().map(|&x| x as f32));
        }
    }

    /// A triangle wound so that it faces `towards`.
    pub fn tri3(&mut self, a: V3, b: V3, c: V3, col: Col, towards: V3) {
        if facing(a, b, c, towards) {
            self.tri(a, b, c, col);
        } else {
            self.tri(a, c, b, col);
        }
    }

    pub fn quad(&mut self, a: V3, b: V3, c: V3, d: V3, col: Col, towards: V3) {
        self.tri3(a, b, c, col, towards);
        self.tri3(a, c, d, col, towards);
    }

    /// The flat normal of every triangle, from the stored (f32) positions.
    pub fn done(self) -> Mesh {
        let n = self.p.len();
        let pos = &self.p;
        let mut normals = vec![0f32; n];
        let mut i = 0;
        while i < n {
            let d = |k: usize| pos[i + k] as f64;
            let (ux, uy, uz) = (d(3) - d(0), d(4) - d(1), d(5) - d(2));
            let (vx, vy, vz) = (d(6) - d(0), d(7) - d(1), d(8) - d(2));
            let mut nx = uy * vz - uz * vy;
            let mut ny = uz * vx - ux * vz;
            let mut nz = ux * vy - uy * vx;
            let h = js::hypot3(nx, ny, nz).unwrap_or_else(|| (nx * nx + ny * ny + nz * nz).sqrt());
            let l = if h == 0.0 || h.is_nan() { 1.0 } else { h };
            nx /= l;
            ny /= l;
            nz /= l;
            for k in (0..9).step_by(3) {
                normals[i + k] = nx as f32;
                normals[i + k + 1] = ny as f32;
                normals[i + k + 2] = nz as f32;
            }
            i += 9;
        }
        Mesh { positions: self.p, normals, colors: self.k }
    }
}

impl Default for Builder {
    fn default() -> Self {
        Builder::new()
    }
}

fn facing(a: V3, b: V3, c: V3, towards: V3) -> bool {
    let (ux, uy, uz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
    let (vx, vy, vz) = (c[0] - a[0], c[1] - a[1], c[2] - a[2]);
    (uy * vz - uz * vy) * towards[0] + (uz * vx - ux * vz) * towards[1] + (ux * vy - uy * vx) * towards[2] >= 0.0
}

pub const UP: V3 = [0.0, 1.0, 0.0];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quad_facing_up_has_up_normals() {
        let mut b = Builder::new();
        b.quad([0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [10.0, 0.0, 10.0], [0.0, 0.0, 10.0], [0.5, 0.5, 0.5], UP);
        let m = b.done();
        assert_eq!(m.positions.len(), 18);
        for v in m.normals.chunks(3) {
            assert_eq!(v, [0.0, 1.0, 0.0]);
        }
        assert!((m.colors[0] as f64 - 0.5f64.powf(2.2)).abs() < 1e-6);
    }

    #[test]
    fn a_degenerate_triangle_keeps_a_zero_normal() {
        let mut b = Builder::new();
        b.tri([1.0, 1.0, 1.0], [1.0, 1.0, 1.0], [1.0, 1.0, 1.0], [1.0, 1.0, 1.0]);
        assert_eq!(b.done().normals, vec![0.0; 9]);
    }
}
