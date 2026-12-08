//! The mesh builder: flat triangles, one colour per vertex (linear RGB), flat normals computed at the end.

use super::maths::{hypot3, or1, Col, V3};
use crate::js;

pub const UP: V3 = [0.0, 1.0, 0.0];
pub const DOWN: V3 = [0.0, -1.0, 0.0];

/// The arrays of a finished mesh, ready for three.js.
pub struct Part {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub colors: Vec<f32>,
}

#[derive(Default)]
pub struct Builder {
    p: Vec<f32>,
    k: Vec<f32>,
    // `lin` of the last colour: the same colour comes back for whole runs of triangles
    last: Option<(Col, [f64; 3])>,
}

fn lin(c: Col) -> [f64; 3] {
    [js::pow(c[0], 2.2), js::pow(c[1], 2.2), js::pow(c[2], 2.2)]
}

impl Builder {
    pub fn new() -> Builder {
        Builder::default()
    }

    pub fn tri(&mut self, a: V3, b: V3, c: V3, col: Col) {
        let l = match self.last {
            Some((last, l)) if last == col => l,
            _ => {
                let l = lin(col);
                self.last = Some((col, l));
                l
            }
        };
        for v in [a, b, c] {
            self.p.extend([v[0] as f32, v[1] as f32, v[2] as f32]);
            self.k.extend([l[0] as f32, l[1] as f32, l[2] as f32]);
        }
    }

    /// The visible side of a triangle faces `towards`.
    fn facing(a: V3, b: V3, c: V3, towards: V3) -> bool {
        let ux = b[0] - a[0];
        let uy = b[1] - a[1];
        let uz = b[2] - a[2];
        let vx = c[0] - a[0];
        let vy = c[1] - a[1];
        let vz = c[2] - a[2];
        (uy * vz - uz * vy) * towards[0] + (uz * vx - ux * vz) * towards[1] + (ux * vy - uy * vx) * towards[2] >= 0.0
    }

    pub fn tri3(&mut self, a: V3, b: V3, c: V3, col: Col, towards: V3) {
        if Self::facing(a, b, c, towards) {
            self.tri(a, b, c, col);
        } else {
            self.tri(a, c, b, col);
        }
    }

    pub fn quad(&mut self, a: V3, b: V3, c: V3, d: V3, col: Col, towards: V3) {
        self.tri3(a, b, c, col, towards);
        self.tri3(a, c, d, col, towards);
    }

    /// A quad seen from both sides.
    pub fn both(&mut self, a: V3, b: V3, c: V3, d: V3, col: Col) {
        self.tri(a, b, c, col);
        self.tri(a, c, d, col);
        self.tri(a, c, b, col);
        self.tri(a, d, c, col);
    }

    /// Flat normals, one per triangle, so that the page does not have to compute them.
    pub fn done(self) -> Part {
        let n = self.p.len();
        let positions = self.p;
        let mut normals = vec![0.0f32; n];
        let at = |i: usize| f64::from(positions[i]);
        for i in (0..n).step_by(9) {
            let ux = at(i + 3) - at(i);
            let uy = at(i + 4) - at(i + 1);
            let uz = at(i + 5) - at(i + 2);
            let vx = at(i + 6) - at(i);
            let vy = at(i + 7) - at(i + 1);
            let vz = at(i + 8) - at(i + 2);
            let mut nx = uy * vz - uz * vy;
            let mut ny = uz * vx - ux * vz;
            let mut nz = ux * vy - uy * vx;
            let l = or1(hypot3(nx, ny, nz));
            nx /= l;
            ny /= l;
            nz /= l;
            for k in (0..9).step_by(3) {
                normals[i + k] = nx as f32;
                normals[i + k + 1] = ny as f32;
                normals[i + k + 2] = nz as f32;
            }
        }
        Part {
            positions,
            normals,
            colors: self.k,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quad_faces_the_given_side() {
        let mut b = Builder::new();
        b.quad(
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 1.0],
            [0.0, 0.0, 1.0],
            [0.5, 0.5, 0.5],
            UP,
        );
        let part = b.done();
        assert_eq!(part.positions.len(), 18);
        for v in part.normals.chunks(3) {
            assert_eq!(v, [0.0, 1.0, 0.0]);
        }
        let mut b = Builder::new();
        b.quad(
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 1.0],
            [0.0, 0.0, 1.0],
            [0.5, 0.5, 0.5],
            DOWN,
        );
        for v in b.done().normals.chunks(3) {
            assert_eq!(v, [0.0, -1.0, 0.0]);
        }
    }

    #[test]
    fn colours_are_linear() {
        let mut b = Builder::new();
        b.tri([0.0; 3], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.5]);
        let part = b.done();
        assert_eq!(part.colors[0], 1.0);
        assert_eq!(part.colors[1], 0.0);
        assert!((part.colors[2] - 0.5f64.powf(2.2) as f32).abs() < 1e-6);
    }

    #[test]
    fn both_makes_four_triangles() {
        let mut b = Builder::new();
        b.both([0.0; 3], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0], [1.0; 3]);
        assert_eq!(b.done().positions.len(), 4 * 9);
    }
}
