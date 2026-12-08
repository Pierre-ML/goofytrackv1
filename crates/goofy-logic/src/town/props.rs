//! The props of apex-town.js (`Props`): prisms, cones, towers, trees, firs, faceted balls and lamps. Every random
//! number is drawn in the order of the JavaScript.

use super::geom::{flat_at, signed_area};
use super::maths::{shade, Col, Rng, P2, V3};
use super::mesh::Builder;
use super::palette as c;
use super::style::Tower;
use crate::js;
use std::sync::OnceLock;

/// A prism on any footprint, from y0 to y1, with a flat lid.
pub fn prism(b: &mut Builder, p: &[P2], y0: f64, y1: f64, wall: Col, lid: Option<Col>) {
    let ccw = signed_area(p) > 0.0;
    for (i, a) in p.iter().enumerate() {
        let bb = p[(i + 1) % p.len()];
        let out = if ccw { [bb[1] - a[1], 0.0, -(bb[0] - a[0])] } else { [-(bb[1] - a[1]), 0.0, bb[0] - a[0]] };
        b.quad([a[0], y0, a[1]], [bb[0], y0, bb[1]], [bb[0], y1, bb[1]], [a[0], y1, a[1]], wall, out);
    }
    if let Some(lid) = lid {
        flat_at(b, p, y1, lid);
    }
}

pub fn circle(x: f64, z: f64, r: f64, sides: usize, turn: f64) -> Vec<P2> {
    (0..sides)
        .map(|k| {
            let a = turn + k as f64 * 2.0 * std::f64::consts::PI / sides as f64;
            [x + js::cos(a) * r, z + js::sin(a) * r]
        })
        .collect()
}

pub fn cone(b: &mut Builder, p: &[P2], y0: f64, apex: V3, col: Col) {
    let ccw = signed_area(p) > 0.0;
    for (i, a) in p.iter().enumerate() {
        let bb = p[(i + 1) % p.len()];
        let out = if ccw { [bb[1] - a[1], 0.5, -(bb[0] - a[0])] } else { [-(bb[1] - a[1]), 0.5, bb[0] - a[0]] };
        b.tri3([a[0], y0, a[1]], [bb[0], y0, bb[1]], apex, shade(col, 0.92 + 0.16 * (i % 2) as f64), out);
    }
}

/// A tower: round or square shaft, then a pointed roof, a flat top or a spire of its own.
pub fn tower(b: &mut Builder, x: f64, z: f64, base: f64, t: &Tower) {
    let sides = if t.round { 10 } else { 4 };
    let turn = if t.round { 0.0 } else { std::f64::consts::PI / 4.0 + t.turn };
    let top = base + t.height;
    prism(b, &circle(x, z, t.radius, sides, turn), base - 3.0, top, t.wall, t.flat_top);
    if t.roof != 0.0 {
        cone(b, &circle(x, z, t.radius * 1.1, sides, turn), top, [x, top + t.roof, z], t.top);
    }
    if let Some(s) = &t.spire {
        let sides = if s.sides == 0 { 8 } else { s.sides };
        cone(b, &circle(x, z, s.radius, sides, 0.4), top, [x, top + s.height, z], s.wall);
    }
}

/// A round tree: a trunk and a faceted crown.
pub fn tree(b: &mut Builder, rng: &mut Rng, x: f64, z: f64, y: f64, size: f64) {
    let h = size * (0.9 + 0.5 * rng.next());
    let r = h * 0.42;
    let col = c::LEAVES[(rng.next() * c::LEAVES.len() as f64).floor() as usize % c::LEAVES.len()];
    let turn = rng.next() * 6.0;
    prism(b, &circle(x, z, 0.22 * size / 5.0, 4, 0.0), y, y + h * 0.45, c::TRUNK, None);
    let ring = circle(x, z, r, 6, turn);
    cone(b, &ring, y + h * 0.55, [x, y + h * 1.25, z], col);
    for k in 0..6 {
        let (a, bb) = (ring[k], ring[(k + 1) % 6]);
        b.tri3([a[0], y + h * 0.55, a[1]], [bb[0], y + h * 0.55, bb[1]], [x, y + h * 0.28, z], shade(col, 0.8), [a[0] - x, -1.0, a[1] - z]);
    }
}

/// How a fir is seen: from close by (`Trunk`, on a trunk), from afar (`Grounded`, reaching down to the ground), or
/// the ordinary way.
#[derive(Clone, Copy, PartialEq)]
pub enum Look {
    Plain,
    Trunk,
    Grounded,
}

/// A fir: a cone of needles over the ground.
pub fn fir(b: &mut Builder, rng: &mut Rng, x: f64, z: f64, y: f64, h: f64, look: Look) {
    let col = c::FOREST[((rng.next() * 3.0).floor() as usize) % 3];
    if look == Look::Trunk {
        let turn = rng.next() * 6.0;
        prism(b, &circle(x, z, 0.25 + h * 0.012, 3, turn), y - 0.4, y + h * 0.32, c::TRUNK, None);
        let turn = rng.next() * 6.0;
        cone(b, &circle(x, z, h * 0.3, 5, turn), y + h * 0.22, [x, y + h, z], col);
        return;
    }
    let turn = rng.next() * 6.0;
    cone(b, &circle(x, z, h * 0.3, 5, turn), if look == Look::Grounded { y - 0.3 } else { y + h * 0.15 }, [x, y + h, z], col);
}

const ICO_F: [[usize; 3]; 20] = [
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

/// The unit vertices of the icosahedron.
fn ico_v() -> &'static [V3; 12] {
    static V: OnceLock<[V3; 12]> = OnceLock::new();
    V.get_or_init(|| {
        let t = (1.0 + 5f64.sqrt()) / 2.0;
        let raw: [V3; 12] = [[-1.0, t, 0.0], [1.0, t, 0.0], [-1.0, -t, 0.0], [1.0, -t, 0.0], [0.0, -1.0, t], [0.0, 1.0, t], [0.0, -1.0, -t], [0.0, 1.0, -t], [t, 0.0, -1.0], [t, 0.0, 1.0], [-t, 0.0, -1.0], [-t, 0.0, 1.0]];
        raw.map(|p| {
            let l = js::hypot3(p[0], p[1], p[2]).unwrap_or_else(|| (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt());
            [p[0] / l, p[1] / l, p[2] / l]
        })
    })
}

/// A faceted ball (icosahedron), for the crowns of the plane trees and the boulders.
#[allow(clippy::too_many_arguments)]
pub fn ball(b: &mut Builder, rng: &mut Rng, x: f64, y: f64, z: f64, rx: f64, ry: f64, rz: f64, cols: &[Col]) {
    let v: Vec<V3> = ico_v()
        .iter()
        .map(|p| {
            let k = 0.91 + rng.next() * 0.18;
            [x + p[0] * rx * k, y + p[1] * ry * k, z + p[2] * rz * k]
        })
        .collect();
    for (i, f) in ICO_F.iter().enumerate() {
        let (a, bb, cc) = (v[f[0]], v[f[1]], v[f[2]]);
        let m = [(a[0] + bb[0] + cc[0]) / 3.0 - x, (a[1] + bb[1] + cc[1]) / 3.0 - y, (a[2] + bb[2] + cc[2]) / 3.0 - z];
        b.tri3(a, bb, cc, shade(cols[i % cols.len()], if m[1] > 0.0 { 1.12 } else { 0.96 }), m);
    }
}

/// A plane tree of the boulevards: a pale trunk and a round crown.
pub fn plane_tree(b: &mut Builder, rng: &mut Rng, x: f64, z: f64, y: f64) {
    let h = 4.6 + rng.next() * 1.4;
    let r = 3.4 + rng.next() * 1.2;
    let col = c::LEAVES[(rng.next() * c::LEAVES.len() as f64).floor() as usize % c::LEAVES.len()];
    let turn = rng.next() * 6.0;
    prism(b, &circle(x, z, 0.32, 5, turn), y - 0.5, y + h + r * 0.4, [0.62, 0.58, 0.48], None);
    ball(b, rng, x, y + h + r * 0.75, z, r, r * 0.85, r, &[col, shade(col, 0.94), shade(col, 1.05)]);
}

/// A street lamp: a pole, an arm over the road (ux, uz) and its lantern.
pub fn lamp(b: &mut Builder, x: f64, z: f64, y: f64, ux: f64, uz: f64) {
    let hh = 7.5;
    let (hx, hz) = (x + ux * 1.6, z + uz * 1.6);
    prism(b, &circle(x, z, 0.13, 4, 0.0), y - 0.3, y + hh, c::LAMP, Some(c::LAMP));
    prism(
        b,
        &[[x - uz * 0.08, z + ux * 0.08], [hx - uz * 0.08, hz + ux * 0.08], [hx + uz * 0.08, hz - ux * 0.08], [x + uz * 0.08, z - ux * 0.08]],
        y + hh - 0.25,
        y + hh - 0.1,
        c::LAMP,
        Some(c::LAMP),
    );
    prism(b, &circle(hx, hz, 0.32, 4, 0.0), y + hh - 0.75, y + hh - 0.25, c::LAMP_GLASS, Some(c::LAMP));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_prism_with_a_lid() {
        let mut b = Builder::new();
        prism(&mut b, &circle(0.0, 0.0, 1.0, 4, 0.0), 0.0, 2.0, [0.5; 3], Some([0.2; 3]));
        // four walls (2 triangles) and a lid (2 triangles)
        assert_eq!(b.done().positions.len(), 9 * 10);
    }

    #[test]
    fn the_icosahedron_is_unit() {
        for p in ico_v() {
            assert!(((p[0] * p[0] + p[1] * p[1] + p[2] * p[2]) - 1.0).abs() < 1e-12);
        }
    }

    #[test]
    fn a_fir_draws_one_random_number_for_its_colour_and_one_per_circle() {
        let mut b = Builder::new();
        let mut a = Rng::new(7.0);
        fir(&mut b, &mut a, 0.0, 0.0, 0.0, 12.0, Look::Plain);
        let mut r = Rng::new(7.0);
        r.next();
        r.next();
        assert_eq!(a.next(), r.next());
        let mut a = Rng::new(7.0);
        fir(&mut b, &mut a, 0.0, 0.0, 0.0, 12.0, Look::Trunk);
        let mut r = Rng::new(7.0);
        for _ in 0..3 {
            r.next();
        }
        assert_eq!(a.next(), r.next());
    }
}
