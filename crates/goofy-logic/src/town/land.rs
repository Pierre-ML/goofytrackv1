//! The land (`Land` of apex-town.js): its height anywhere. The real relief where the map has it, the road's own height
//! beside the road (the road was smoothed and its slopes capped: the land joins it over 90 m), and invented wooded hills
//! beyond the map. Forest Speedway has land of its own (a 10 m lattice) and mountains beyond it.

use super::data::{Data, Relief, Terrain};
use super::maths::{clamp, fbm, noise, or, smooth, P2};
use super::road::Road;
use super::style::Style;
use crate::js;

/// The land beside the road, just under it.
pub const GROUND: f64 = -0.5;

pub struct Land<'a> {
    road: &'a Road,
    /// the heights come from the map's relief
    pub real: bool,
    pub hills_from: f64,
    pub edge: f64,
    /// Forest Speedway's own land
    pub terrain: Option<&'a Terrain>,
    pub base: f64,
    relief: Option<&'a Relief>,
    hills: f64,
    mountains: bool,
    centre: P2,
}

fn at(h: &[f64], i: f64) -> f64 {
    if i >= 0.0 && i < h.len() as f64 {
        h[i as usize]
    } else {
        f64::NAN
    }
}

impl<'a> Land<'a> {
    pub fn new(road: &'a Road, data: &'a Data, style: &Style) -> Land<'a> {
        let hills_from = road.reach + 700.0;
        let mut land = Land {
            road,
            real: false,
            hills_from,
            edge: road.reach + 2900.0,
            terrain: None,
            base: 0.0,
            relief: None,
            hills: style.hills,
            mountains: style.mountains,
            centre: road.centre,
        };
        if let Some(t) = &data.terrain {
            let (tx1, tz1) = (t.x0 + (t.cols - 1.0) * t.step, t.z0 + (t.rows - 1.0) * t.step);
            land.terrain = Some(t);
            land.hills_from = 0.0;
            land.edge = js::max(tx1 - t.x0, tz1 - t.z0) / 2.0 + 3200.0;
            land.base = t.border;
        } else if let Some(r) = &data.relief {
            land.relief = Some(r);
            land.real = true;
        }
        land
    }

    /// Is a point on the circuit's own lattice? (Forest Speedway)
    pub fn inside(&self, x: f64, z: f64) -> bool {
        match self.terrain {
            Some(t) => {
                let (tx1, tz1) = (t.x0 + (t.cols - 1.0) * t.step, t.z0 + (t.rows - 1.0) * t.step);
                x >= t.x0 && x <= tx1 && z >= t.z0 && z <= tz1
            }
            None => false,
        }
    }

    /// The heights of the lattice, cut in triangles as the road part cuts it.
    fn lattice(t: &Terrain, x: f64, z: f64) -> f64 {
        let u = (x - t.x0) / t.step;
        let v = (z - t.z0) / t.step;
        let a = clamp(u.floor(), 0.0, t.cols - 2.0);
        let b = clamp(v.floor(), 0.0, t.rows - 2.0);
        let (fu, fv) = (u - a, v - b);
        let h00 = at(&t.h, a * t.rows + b);
        let h10 = at(&t.h, (a + 1.0) * t.rows + b);
        let h01 = at(&t.h, a * t.rows + b + 1.0);
        let h11 = at(&t.h, (a + 1.0) * t.rows + b + 1.0);
        if fu >= fv {
            h00 + (h10 - h00) * fu + (h11 - h10) * fv
        } else {
            h00 + (h11 - h01) * fu + (h01 - h00) * fv
        }
    }

    /// Ridges of sharp noise, rising from 150 m beyond the land to 1.5 km, taller further out.
    fn mountains_at(t: &Terrain, x: f64, z: f64) -> f64 {
        let (tx1, tz1) = (t.x0 + (t.cols - 1.0) * t.step, t.z0 + (t.rows - 1.0) * t.step);
        let out = js::hypot(js::max(js::max(t.x0 - x, 0.0), x - tx1), js::max(js::max(t.z0 - z, 0.0), z - tz1));
        let k = smooth(150.0, 1500.0, out);
        if k <= 0.0 {
            return 0.0;
        }
        let ridge = 1.0 - (2.0 * noise(x * 0.0016 + 4.4, z * 0.0016 + 1.9) - 1.0).abs();
        let bumps = fbm(x * 0.004 + 2.2, z * 0.004 + 6.1);
        k * (110.0 + 420.0 * ridge * ridge * (0.6 + 0.4 * smooth(1500.0, 3000.0, out)) + 90.0 * bumps)
    }

    /// The real relief at a place, back in the map's frame.
    fn real_at(r: &Relief, x: f64, z: f64) -> f64 {
        let scale = or(r.scale, 1.0);
        let zero = or(r.start_height, 0.0);
        let mx = r.origin[0] + x * r.cos + z * r.sin;
        let mz = r.origin[1] - x * r.sin + z * r.cos;
        let u = clamp((mx - r.x0) / r.step, 0.0, r.cols - 1.001);
        let v = clamp((mz - r.z0) / r.step, 0.0, r.rows - 1.001);
        let (i, j) = (u.floor(), v.floor());
        let (fu, fv) = (u - i, v - j);
        let a = at(&r.h, i * r.rows + j);
        let b = at(&r.h, (i + 1.0) * r.rows + j);
        let c = at(&r.h, i * r.rows + j + 1.0);
        let d = at(&r.h, (i + 1.0) * r.rows + j + 1.0);
        ((a * (1.0 - fu) + b * fu) * (1.0 - fv) + (c * (1.0 - fu) + d * fu) * fv) * scale - zero
    }

    /// Height of the invented hills on the horizon (0 near the place).
    pub fn hill(&self, x: f64, z: f64) -> f64 {
        if let Some(t) = self.terrain {
            return if self.inside(x, z) { 0.0 } else { self.height(x, z) - t.border };
        }
        let r = js::hypot(x - self.centre[0], z - self.centre[1]);
        let k = smooth(self.hills_from, self.hills_from + 900.0, r);
        if k <= 0.0 {
            0.0
        } else {
            k * self.hills * (60.0 + 150.0 * fbm(x * 0.0011 + 3.1, z * 0.0011 + 8.7)) * (0.55 + 0.45 * smooth(self.hills_from + 500.0, self.edge, r))
        }
    }

    pub fn height(&self, x: f64, z: f64) -> f64 {
        if let Some(t) = self.terrain {
            return if self.inside(x, z) { Self::lattice(t, x, z) } else { t.border + if self.mountains { Self::mountains_at(t, x, z) } else { 0.0 } };
        }
        match self.relief {
            None => GROUND + self.hill(x, z),
            Some(r) => {
                let (d, y) = self.road.near(x, z, 2);
                let land = Self::real_at(r, x, z) + GROUND;
                if d == f64::INFINITY {
                    land
                } else {
                    y + GROUND + (land - y - GROUND) * smooth(11.0, 90.0, d)
                }
            }
        }
    }
}
