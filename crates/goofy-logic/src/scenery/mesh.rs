//! The drawn mesh: flat-shaded triangles, with a colour (already multiplied by its shade) at each vertex.

use super::palette::Rgb;
use crate::js;

/// A point.
pub type V3 = [f64; 3];

/// Positions and colours, three floats per vertex, three vertices per triangle. Computed in double precision and
/// stored in single, as the `Float32Array` the JavaScript filled.
#[derive(Default)]
pub struct Mesh {
    pub positions: Vec<f32>,
    pub colors: Vec<f32>,
}

/// A block standing on `y0`, up to `y1`, `hw` and `hd` the half sizes, turned by `turn` around the vertical axis.
#[derive(Clone, Copy)]
pub struct BoxSpec {
    pub x: f64,
    pub z: f64,
    pub y0: f64,
    pub y1: f64,
    pub hw: f64,
    pub hd: f64,
    pub turn: f64,
}

/// A block's frame: its centre and its turn, to place points on and around it.
pub struct Block {
    x: f64,
    z: f64,
    ca: f64,
    sa: f64,
    /// The base's corners (u, v), in order.
    pub c: [[f64; 2]; 4],
}

impl Block {
    /// The point at (`u`, `v`) in the block's own axes, at height `y`.
    pub fn p(&self, u: f64, v: f64, y: f64) -> V3 {
        [self.x + u * self.ca - v * self.sa, y, self.z + u * self.sa + v * self.ca]
    }
}

impl Mesh {
    pub fn with_capacity(triangles: usize) -> Self {
        Mesh { positions: Vec::with_capacity(triangles * 9), colors: Vec::with_capacity(triangles * 9) }
    }

    /// A triangle of one colour, darkened or lightened by `shade`.
    pub fn tri(&mut self, a: V3, b: V3, c: V3, color: Rgb, shade: f64) {
        for p in [a, b, c] {
            self.positions.extend(p.map(|v| v as f32));
            self.colors.extend(color.map(|v| (v * shade) as f32));
        }
    }

    pub fn quad(&mut self, a: V3, b: V3, c: V3, d: V3, color: Rgb, shade: f64) {
        self.tri(a, b, c, color, shade);
        self.tri(a, c, d, color, shade);
    }

    /// The four sides of a block (no top, no bottom); returns its frame.
    pub fn block(&mut self, spec: BoxSpec, color: Rgb, shade: f64) -> Block {
        let BoxSpec { x, z, y0, y1, hw, hd, turn } = spec;
        let block = Block { x, z, ca: js::cos(turn), sa: js::sin(turn), c: [[-hw, -hd], [hw, -hd], [hw, hd], [-hw, hd]] };
        for i in 0..4 {
            let [u0, v0] = block.c[i];
            let [u1, v1] = block.c[(i + 1) % 4];
            self.quad(block.p(u0, v0, y0), block.p(u0, v0, y1), block.p(u1, v1, y1), block.p(u1, v1, y0), color, shade * (if i % 2 == 1 { 0.9 } else { 1.0 }));
        }
        block
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_triangle_adds_nine_floats_of_each() {
        let mut m = Mesh::default();
        m.tri([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 0.5, 0.25], 0.5);
        assert_eq!(m.positions.len(), 9);
        assert_eq!(m.colors, vec![0.5, 0.25, 0.125, 0.5, 0.25, 0.125, 0.5, 0.25, 0.125]);
    }

    #[test]
    fn a_block_has_four_sides_of_two_triangles() {
        let mut m = Mesh::default();
        let b = m.block(BoxSpec { x: 10.0, z: 20.0, y0: 0.0, y1: 3.0, hw: 2.0, hd: 1.0, turn: 0.0 }, [1.0; 3], 1.0);
        assert_eq!(m.positions.len(), 4 * 2 * 9);
        assert_eq!(b.p(0.0, 0.0, 5.0), [10.0, 5.0, 20.0]);
    }
}
