//! Polygons of apex-town.js: area, centroid, containment, ear clipping, flat polygons and ribbons on the land.

use super::maths::{Col, P2};
use super::mesh::{Builder, UP};
use crate::js;

pub fn signed_area(p: &[P2]) -> f64 {
    let mut s = 0.0;
    for (i, q) in p.iter().enumerate() {
        let r = p[(i + 1) % p.len()];
        s = s + q[0] * r[1] - r[0] * q[1];
    }
    s / 2.0
}

pub fn centroid(p: &[P2]) -> P2 {
    let (mut x, mut z) = (0.0, 0.0);
    for q in p {
        x += q[0];
        z += q[1];
    }
    [x / p.len() as f64, z / p.len() as f64]
}

/// `[x0, z0, x1, z1]`
pub fn bounds_of(p: &[P2]) -> [f64; 4] {
    let (mut x0, mut x1, mut z0, mut z1) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for q in p {
        x0 = js::min(x0, q[0]);
        x1 = js::max(x1, q[0]);
        z0 = js::min(z0, q[1]);
        z1 = js::max(z1, q[1]);
    }
    [x0, z0, x1, z1]
}

pub fn in_poly(x: f64, z: f64, p: &[P2]) -> bool {
    let mut c = false;
    if p.is_empty() {
        return c;
    }
    let mut j = p.len() - 1;
    for i in 0..p.len() {
        let (a, b) = (p[i], p[j]);
        if (a[1] > z) != (b[1] > z) && x < (b[0] - a[0]) * (z - a[1]) / (b[1] - a[1]) + a[0] {
            c = !c;
        }
        j = i;
    }
    c
}

/// Is a point inside one of many polygons? (their boxes are checked first)
pub struct Areas<'a> {
    list: Vec<(&'a [P2], [f64; 4])>,
}

impl<'a> Areas<'a> {
    pub fn new<I: IntoIterator<Item = &'a [P2]>>(polygons: I) -> Areas<'a> {
        Areas { list: polygons.into_iter().map(|p| (p, bounds_of(p))).collect() }
    }

    pub fn contains(&self, x: f64, z: f64) -> bool {
        self.list.iter().any(|(p, b)| x >= b[0] && x <= b[2] && z >= b[1] && z <= b[3] && in_poly(x, z, p))
    }
}

fn cross(a: P2, b: P2, c: P2) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// Triangles of a simple polygon (ear clipping), as index triples.
pub fn triangulate(p: &[P2]) -> Vec<[usize; 3]> {
    let n = p.len();
    let mut out = Vec::new();
    if n < 3 {
        return out;
    }
    let mut idx: Vec<usize> = (0..n).collect();
    if signed_area(p) < 0.0 {
        idx.reverse();
    }
    let inside = |q: P2, a: P2, b: P2, c: P2| cross(a, b, q) >= 0.0 && cross(b, c, q) >= 0.0 && cross(c, a, q) >= 0.0;
    let mut guard = 0usize;
    while idx.len() > 3 && {
        guard += 1;
        guard - 1 < 4 * n
    } {
        let mut cut = false;
        for i in 0..idx.len() {
            let m = idx.len();
            let (ia, ib, ic) = (idx[(i + m - 1) % m], idx[i], idx[(i + 1) % m]);
            let (a, b, c) = (p[ia], p[ib], p[ic]);
            if cross(a, b, c) <= 1e-9 {
                continue; // reflex or flat corner
            }
            let ear = !idx.iter().any(|&j| j != ia && j != ib && j != ic && inside(p[j], a, b, c));
            if !ear {
                continue;
            }
            out.push([ia, ib, ic]);
            idx.remove(i);
            cut = true;
            break;
        }
        if !cut {
            break; // not a simple polygon: a fan will do
        }
    }
    for i in 1..idx.len().saturating_sub(1) {
        out.push([idx[0], idx[i], idx[i + 1]]);
    }
    out
}

/// A polygon lying flat at height `y(x, z)` (a constant where the land is level).
pub fn flat(b: &mut Builder, p: &[P2], y: &dyn Fn(f64, f64) -> f64, col: Col) {
    for [a, bb, c] in triangulate(p) {
        b.tri3([p[a][0], y(p[a][0], p[a][1]), p[a][1]], [p[bb][0], y(p[bb][0], p[bb][1]), p[bb][1]], [p[c][0], y(p[c][0], p[c][1]), p[c][1]], col, UP);
    }
}

/// A polygon lying flat at a constant height.
pub fn flat_at(b: &mut Builder, p: &[P2], y: f64, col: Col) {
    flat(b, p, &|_, _| y, col);
}

/// A ribbon of a given width along a line, lying on the land; corners are filled with a hexagon.
/// Where the land is not level (step > 0) the line is cut into short pieces that follow it.
pub fn ribbon(b: &mut Builder, line: &[P2], width: f64, y: &dyn Fn(f64, f64) -> f64, col: Col, step: f64) {
    let h = width / 2.0;
    let mut pts: Vec<P2> = line.to_vec();
    if step > 0.0 {
        pts = Vec::new();
        for (i, a) in line.iter().enumerate() {
            if i + 1 == line.len() {
                pts.push(*a);
                continue;
            }
            let bb = line[i + 1];
            let n = js::max(1.0, (js::hypot(bb[0] - a[0], bb[1] - a[1]) / step).ceil());
            let mut k = 0.0;
            while k < n {
                pts.push([a[0] + (bb[0] - a[0]) * k / n, a[1] + (bb[1] - a[1]) * k / n]);
                k += 1.0;
            }
        }
    }
    let ys: Vec<f64> = pts.iter().map(|p| y(p[0], p[1])).collect();
    for i in 0..pts.len().saturating_sub(1) {
        let (a, bb) = (pts[i], pts[i + 1]);
        let l = js::hypot(bb[0] - a[0], bb[1] - a[1]);
        if l < 0.05 {
            continue;
        }
        let nx = -(bb[1] - a[1]) / l * h;
        let nz = (bb[0] - a[0]) / l * h;
        b.quad(
            [a[0] + nx, ys[i], a[1] + nz],
            [a[0] - nx, ys[i], a[1] - nz],
            [bb[0] - nx, ys[i + 1], bb[1] - nz],
            [bb[0] + nx, ys[i + 1], bb[1] + nz],
            col,
            UP,
        );
    }
    // the corners of the hexagon: the same for every point
    let corners: Vec<(f64, f64)> = (0..6).map(|k| (js::cos(k as f64 * std::f64::consts::PI / 3.0), js::sin(k as f64 * std::f64::consts::PI / 3.0))).collect();
    for i in 1..pts.len().saturating_sub(1) {
        if step > 0.0 && i % 2 == 1 {
            continue;
        }
        let p = pts[i];
        let ring: Vec<[f64; 3]> = corners.iter().map(|&(c, s)| [p[0] + c * h, ys[i], p[1] + s * h]).collect();
        for k in 1..5 {
            b.tri3(ring[0], ring[k], ring[k + 1], col, UP);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn area_and_centroid() {
        let sq = [[0.0, 0.0], [4.0, 0.0], [4.0, 2.0], [0.0, 2.0]];
        assert_eq!(signed_area(&sq), 8.0);
        assert_eq!(centroid(&sq), [2.0, 1.0]);
        assert_eq!(bounds_of(&sq), [0.0, 0.0, 4.0, 2.0]);
        assert!(in_poly(1.0, 1.0, &sq) && !in_poly(5.0, 1.0, &sq));
    }

    #[test]
    fn triangulates_a_concave_polygon() {
        // an L: 6 corners, 4 triangles, the area is kept
        let l = [[0.0, 0.0], [4.0, 0.0], [4.0, 2.0], [2.0, 2.0], [2.0, 4.0], [0.0, 4.0]];
        let t = triangulate(&l);
        assert_eq!(t.len(), 4);
        let area: f64 = t.iter().map(|&[a, b, c]| signed_area(&[l[a], l[b], l[c]]).abs()).sum();
        assert!((area - 12.0).abs() < 1e-9);
    }

    #[test]
    fn a_ribbon_has_quads_and_corners() {
        let mut b = Builder::new();
        ribbon(&mut b, &[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]], 2.0, &|_, _| 0.0, [0.5; 3], 0.0);
        // 2 quads (2 triangles each) and one hexagon (4 triangles)
        assert_eq!(b.done().positions.len(), 9 * 8);
    }
}
