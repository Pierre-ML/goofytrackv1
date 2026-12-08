//! The ground: a grid of triangles clipped against the shoreline, quay walls into the water, the sea.
//! Port of `terrain()` in apex-monaco.js.

use super::geo::{height, Geo};
use super::maths::{fbm, hash2, hypot3, max, or1, round, shade, Col, V3};
use super::mesh::{Builder, UP};
use super::palette as C;
use super::road::Road;

/// Quay walls go down to here.
pub const QUAY_FOOT: f64 = -9.0;
/// Sea level (the game's plain is at -5).
pub const WATER_Y: f64 = -2.5;

/// A corner of a terrain triangle: its point and its distance from the shore.
#[derive(Clone, Copy)]
struct Corner {
    p: V3,
    s: f64,
}

struct Terrain<'a> {
    road: &'a Road,
    geo: &'a Geo,
}

impl Terrain<'_> {
    fn colour_at(&self, a: V3, b: V3, c: V3) -> Col {
        let (road, geo) = (self.road, self.geo);
        let x = (a[0] + b[0] + c[0]) / 3.0;
        let y = (a[1] + b[1] + c[1]) / 3.0;
        let z = (a[2] + b[2] + c[2]) / 3.0;
        let ux = b[0] - a[0];
        let uy = b[1] - a[1];
        let uz = b[2] - a[2];
        let vx = c[0] - a[0];
        let vy = c[1] - a[1];
        let vz = c[2] - a[2];
        let nx = uy * vz - uz * vy;
        let ny = uz * vx - ux * vz;
        let nz = ux * vy - uy * vx;
        let flat = ny.abs() / or1(hypot3(nx, ny, nz));
        let k = 0.95 + 0.1 * hash2(x * 0.31, z * 0.31);
        let d = road.dist(x, z);
        let shore = geo.land(x, z);
        let rock = geo.rock_sd(x, z);
        if flat < 0.72 {
            // cliffs and terrace walls; bare rock higher up
            let alt = hash2(round(y / 11.0), round(x / 40.0)) > 0.5;
            if road.dist(x, z) < 190.0 && geo.rock_sd(x, z) < -20.0 {
                // retaining walls in town
                return shade(if alt { C::QUAY_WALL } else { C::RETAINING }, k);
            }
            return shade(
                if y > 160.0 {
                    if alt {
                        C::ROCK
                    } else {
                        C::ROCK_DARK
                    }
                } else if alt {
                    C::CLIFF
                } else {
                    C::CLIFF_DARK
                },
                k,
            );
        }
        if y > 700.0 {
            return shade(C::SUMMIT, k);
        }
        if y > 420.0 {
            return shade(if flat > 0.9 { C::MEADOW } else { C::ROCK }, k);
        }
        if rock > 4.0 {
            return shade(if fbm(x / 30.0, z / 30.0) > 0.55 { C::LAWN } else { C::PLAZA }, k);
        }
        let in_town = d < 170.0 && y - road.town_level(x, z) < 6.0;
        if in_town || d < 40.0 {
            if shore < 14.0 {
                return shade(C::QUAY, k);
            }
            if d < 12.0 {
                return shade(C::PAVEMENT, k);
            }
            if d < 21.0 {
                return shade(C::SIDEWALK, k);
            }
            return shade(if fbm(x / 60.0, z / 60.0) > 0.66 { C::LAWN } else { C::TOWN }, k);
        }
        shade(if fbm(x / 70.0, z / 70.0) > 0.5 { C::GRASS } else { C::MEADOW }, k)
    }

    fn sample(&self, x: f64, z: f64) -> Corner {
        let s = self.geo.land(x, z);
        Corner {
            p: [x, if s > 0.0 { height(self.road, self.geo, x, z) } else { 0.0 }, z],
            s,
        }
    }

    /// A triangle of the grid, clipped against the shoreline; the cut gets a quay wall down into the water.
    fn emit(&self, b: &mut Builder, corners: [Corner; 3]) {
        let inside = corners.iter().filter(|c| c.s > 0.0).count();
        if inside == 0 {
            return;
        }
        if inside == 3 {
            let col = self.colour_at(corners[0].p, corners[1].p, corners[2].p);
            b.tri3(corners[0].p, corners[1].p, corners[2].p, col, UP);
            return;
        }
        let mut poly: Vec<V3> = Vec::with_capacity(4);
        let mut cut: Vec<V3> = Vec::with_capacity(2);
        for i in 0..3 {
            let a = corners[i];
            let c = corners[(i + 1) % 3];
            if a.s > 0.0 {
                poly.push(a.p);
            }
            if (a.s > 0.0) != (c.s > 0.0) {
                let t = a.s / (a.s - c.s);
                let x = a.p[0] + (c.p[0] - a.p[0]) * t;
                let z = a.p[2] + (c.p[2] - a.p[2]) * t;
                let p = [x, max(height(self.road, self.geo, x, z), 0.0), z];
                poly.push(p);
                cut.push(p);
            }
        }
        for i in 1..poly.len().saturating_sub(1) {
            let col = self.colour_at(poly[0], poly[i], poly[i + 1]);
            b.tri3(poly[0], poly[i], poly[i + 1], col, UP);
        }
        if cut.len() == 2 {
            // quay wall, facing the sea
            let (p, q) = (cut[0], cut[1]);
            let mx = (p[0] + q[0]) / 2.0;
            let mz = (p[2] + q[2]) / 2.0;
            let ex = q[0] - p[0];
            let ez = q[2] - p[2];
            let l = or1(super::maths::hypot(ex, ez));
            let mut nx = -ez / l;
            let mut nz = ex / l;
            if self.geo.land(mx + nx * 2.0, mz + nz * 2.0) > 0.0 {
                nx = -nx;
                nz = -nz;
            }
            b.quad(
                [p[0], p[1], p[2]],
                [q[0], q[1], q[2]],
                [q[0], QUAY_FOOT, q[2]],
                [p[0], QUAY_FOOT, p[2]],
                shade(C::QUAY_WALL, 0.95 + 0.1 * hash2(mx, mz)),
                [nx, 0.0, nz],
            );
        }
    }

    /// A grid of squares split in two triangles; `skip` tells the squares (by their centre) that are left out.
    #[allow(clippy::too_many_arguments)]
    fn grid(&self, b: &mut Builder, x0: f64, x1: f64, z0: f64, z1: f64, step: f64, skip: impl Fn(f64, f64) -> bool) -> Vec<Vec<Corner>> {
        let cols = round((x1 - x0) / step) as usize;
        let rows = round((z1 - z0) / step) as usize;
        let mut s: Vec<Vec<Corner>> = Vec::with_capacity(cols + 1);
        for i in 0..=cols {
            let col: Vec<Corner> = (0..=rows)
                .map(|j| self.sample(x0 + i as f64 * step, z0 + j as f64 * step))
                .collect();
            s.push(col);
        }
        for i in 0..cols {
            for j in 0..rows {
                if skip(x0 + (i as f64 + 0.5) * step, z0 + (j as f64 + 0.5) * step) {
                    continue;
                }
                let (a, bb, c, d) = (s[i][j], s[i + 1][j], s[i + 1][j + 1], s[i][j + 1]);
                if (i + j) % 2 == 0 {
                    self.emit(b, [a, bb, c]);
                    self.emit(b, [a, c, d]);
                } else {
                    self.emit(b, [a, bb, d]);
                    self.emit(b, [bb, c, d]);
                }
            }
        }
        s
    }
}

/// The ground and the sea, into `b`.
pub fn build(road: &Road, geo: &Geo, b: &mut Builder) {
    let t = Terrain { road, geo };
    let bd = &road.bounds;
    let (min_x, max_x, min_z, max_z) = (bd.min_x, bd.max_x, bd.min_z, bd.max_z);
    let fx0 = ((min_x - 600.0) / 100.0).floor() * 100.0;
    let fx1 = ((max_x + 500.0) / 100.0).ceil() * 100.0;
    let fz0 = ((min_z - 600.0) / 100.0).floor() * 100.0;
    let fz1 = ((max_z + 700.0) / 100.0).ceil() * 100.0;
    let s = t.grid(b, fx0, fx1, fz0, fz1, 9.0, |_, _| false);
    // skirts under the edges of the fine grid hide the seams with the coarse one
    let edge = |b: &mut Builder, a: Corner, c: Corner, out: V3| {
        if a.s > 0.0 && c.s > 0.0 {
            b.quad(
                a.p,
                c.p,
                [c.p[0], c.p[1] - 60.0, c.p[2]],
                [a.p[0], a.p[1] - 60.0, a.p[2]],
                C::MEADOW,
                out,
            );
        }
    };
    for i in 0..s.len() - 1 {
        edge(b, s[i][0], s[i + 1][0], [0.0, 0.0, -1.0]);
        edge(b, s[i][s[i].len() - 1], s[i + 1][s[i].len() - 1], [0.0, 0.0, 1.0]);
    }
    for j in 0..s[0].len() - 1 {
        edge(b, s[0][j], s[0][j + 1], [-1.0, 0.0, 0.0]);
        edge(b, s[s.len() - 1][j], s[s.len() - 1][j + 1], [1.0, 0.0, 0.0]);
    }
    let r = 9000.0;
    let step = 150.0;
    let cx = (min_x + max_x) / 2.0;
    let cz = (min_z + max_z) / 2.0;
    t.grid(
        b,
        ((cx - r) / step).floor() * step,
        ((cx + r) / step).ceil() * step,
        ((cz - r) / step).floor() * step,
        ((cz + r) / step).ceil() * step,
        step,
        |x, z| x - step / 2.0 >= fx0 && x + step / 2.0 <= fx1 && z - step / 2.0 >= fz0 && z + step / 2.0 <= fz1,
    );
    let w = 14000.0; // the sea, out to the horizon
    b.quad(
        [cx - w, WATER_Y, cz - w],
        [cx + w, WATER_Y, cz - w],
        [cx + w, WATER_Y, cz + w],
        [cx - w, WATER_Y, cz + w],
        C::SEA,
        UP,
    );
}
