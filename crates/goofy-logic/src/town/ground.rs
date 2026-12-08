//! The ground of apex-town.js (`ground`): the land in flat triangles coloured by what lies on it, then the water, the
//! streets and squares, the parks and the railways.

use super::data::Data;
use super::geom::{centroid, flat, flat_at, ribbon, Areas};
use super::land::{Land, GROUND};
use super::maths::{hash2, noise, shade, Col};
use super::mesh::{Builder, UP};
use super::palette as c;
use super::road::Road;
use super::style::Style;
use crate::js;
use std::collections::HashSet;

// what lies on the land, from the bottom up
const PARK_Y: f64 = 0.1;
pub const WATER_Y: f64 = 0.2;
const STREET_Y: f64 = 0.3;
const RAIL_Y: f64 = 0.4;

fn forest_shade(x: f64, z: f64, k: f64) -> Col {
    shade(c::FOREST[((hash2(js::round(x / 60.0), js::round(z / 60.0)) * 3.0).floor() as usize) % 3], k)
}

pub fn ground(b: &mut Builder, road: &Road, data: &Data, land: &Land, in_woods: &Areas, style: &Style) {
    let [cx, cz] = road.centre;
    if let Some(t) = land.terrain {
        // the circuit's own land is drawn by its road part: only the mountains beyond, coloured by height and slope
        let big = 160.0;
        let e = js::round(land.edge / big) * big;
        let ox = js::round(cx / big) * big;
        let oz = js::round(cz / big) * big;
        let colour = |y: f64, steep: f64, x: f64, z: f64| -> Col {
            let up = y - land.base;
            let n = noise(x * 0.01, z * 0.01);
            if up > 330.0 + 60.0 * n && steep < 1.3 {
                return shade(c::SNOW, 0.94 + 0.06 * n);
            }
            if steep > 0.85 || up > 230.0 + 50.0 * n {
                return shade(if hash2(js::round(x / 90.0), js::round(z / 90.0)) < 0.5 { c::ROCK } else { c::SCREE }, 0.9 + 0.15 * n);
            }
            if up > 25.0 {
                return forest_shade(x, z, 0.92 + 0.12 * n);
            }
            shade(c::MEADOW, 0.94 + 0.1 * n)
        };
        let mut x = ox - e;
        while x < ox + e {
            let mut z = oz - e;
            while z < oz + e {
                if x >= t.x0 - 1.0 && x + big <= t.x0 + (t.cols - 1.0) * t.step + 1.0 && z >= t.z0 - 1.0 && z + big <= t.z0 + (t.rows - 1.0) * t.step + 1.0 {
                    z += big;
                    continue;
                }
                // halves of 80 m near the land, for the slopes' outline
                let s = if js::hypot(x + big / 2.0 - cx, z + big / 2.0 - cz) < land.edge * 0.45 { 80.0 } else { big };
                let mut a = x;
                while a < x + big {
                    let mut bz = z;
                    while bz < z + big {
                        let corners = [[a, bz], [a + s, bz], [a + s, bz + s], [a, bz + s]];
                        let cc: Vec<[f64; 3]> = corners.iter().map(|&[px, pz]| [px, land.height(px, pz), pz]).collect();
                        for tri in [[cc[0], cc[1], cc[2]], [cc[0], cc[2], cc[3]]] {
                            let y = (tri[0][1] + tri[1][1] + tri[2][1]) / 3.0;
                            let hi = js::max(js::max(tri[0][1], tri[1][1]), tri[2][1]);
                            let lo = js::min(js::min(tri[0][1], tri[1][1]), tri[2][1]);
                            let steep = (hi - lo) / s;
                            b.tri3(tri[0], tri[1], tri[2], colour(y, steep, a, bz), UP);
                        }
                        bz += s;
                    }
                    a += s;
                }
                z += big;
            }
            x += big;
        }
        for w in &data.water {
            if let Some(area) = &w.area {
                let y = match w.y {
                    Some(y) => y,
                    None => {
                        let cen = centroid(area);
                        land.height(cen[0], cen[1]) + WATER_Y
                    }
                };
                flat_at(b, area, y, c::WATER);
            }
        }
        return;
    }
    // paved where the town is (within a block of a building, or of the road), meadows beyond
    const BLOCK: f64 = 80.0;
    let key = |v: f64| (v / BLOCK).floor() as i64;
    let mut blocks: HashSet<(i64, i64)> = HashSet::new();
    if !land.real {
        for bd in &data.buildings {
            blocks.insert((key(bd.p[0][0]), key(bd.p[0][1])));
        }
        if !style.wild {
            for p in &road.f {
                blocks.insert((key(p.p[0]), key(p.p[1])));
            }
        }
    }
    let built_up = |x: f64, z: f64| -> bool {
        let (i, j) = (key(x), key(z));
        (-1..=1).any(|a| (-1..=1).any(|bb| blocks.contains(&(i + a, j + bb))))
    };
    let in_parks = Areas::new(data.parks.iter().map(|p| p.as_slice()));
    let colour_at = |x: f64, z: f64| -> Col {
        if !land.real && land.hill(x, z) > 6.0 {
            return forest_shade(x, z, 0.9 + 0.2 * noise(x * 0.02, z * 0.02));
        }
        if built_up(x, z) {
            return c::FLOOR;
        }
        if in_woods.contains(x, z) {
            return shade(c::WOOD_FLOOR, 0.92 + 0.16 * noise(x * 0.02, z * 0.02));
        }
        if land.real && js::hypot(x - cx, z - cz) > road.reach + 500.0 && !in_parks.contains(x, z) {
            return forest_shade(x, z, 0.95 + 0.1 * noise(x * 0.02, z * 0.02));
        }
        shade(c::MEADOW, 0.94 + 0.12 * noise(x * 0.01, z * 0.01))
    };
    let cell = |b: &mut Builder, x0: f64, z0: f64, s: f64| {
        let corners = [[x0, z0], [x0 + s, z0], [x0 + s, z0 + s], [x0, z0 + s]];
        let cc: Vec<[f64; 3]> = corners.iter().map(|&[x, z]| [x, land.height(x, z), z]).collect();
        let col = colour_at(x0 + s / 2.0, z0 + s / 2.0);
        b.tri3(cc[0], cc[1], cc[2], col, UP);
        b.tri3(cc[0], cc[2], cc[3], col, UP);
    };
    // fine cells over the place itself (finer where the land has relief), 160 m cells beyond
    let fine = if land.real { 32.0 } else { 40.0 };
    let big = 160.0;
    let snap = |v: f64| js::round(v / big) * big;
    let pad = if land.real { 640.0 } else { 800.0 };
    let x0 = snap(road.bounds[0] - pad);
    let z0 = snap(road.bounds[1] - pad);
    let x1 = snap(road.bounds[2] + pad);
    let z1 = snap(road.bounds[3] + pad);
    let mut x = x0;
    while x < x1 {
        let mut z = z0;
        while z < z1 {
            cell(b, x, z, fine);
            z += fine;
        }
        x += fine;
    }
    let (ox, oz, e) = (snap(cx), snap(cz), snap(land.edge));
    let mut x = ox - e;
    while x < ox + e {
        let mut z = oz - e;
        while z < oz + e {
            if x < x0 || x >= x1 || z < z0 || z >= z1 {
                cell(b, x, z, big);
            }
            z += big;
        }
        x += big;
    }

    // what lies on the land: draped over it where it is not level
    let step = if land.real { 12.0 } else { 0.0 };
    let on = |lift: f64| -> Box<dyn Fn(f64, f64) -> f64 + '_> {
        if land.real {
            Box::new(move |x, z| land.height(x, z) + lift)
        } else {
            Box::new(move |_, _| GROUND + lift)
        }
    };
    if !land.real {
        for p in &data.parks {
            flat_at(b, p, GROUND + PARK_Y, shade(c::PARK, 0.92 + 0.16 * hash2(p[0][0], p[0][1])));
        }
    }
    for w in &data.water {
        match (&w.area, &w.line) {
            (Some(area), _) => flat(b, area, &*on(WATER_Y), c::WATER),
            (None, Some(line)) => ribbon(b, line, w.width, &*on(WATER_Y), c::WATER, step),
            _ => {}
        }
    }
    for s in &data.streets {
        match (&s.area, &s.line) {
            (Some(area), _) => flat(b, area, &*on(STREET_Y), c::SQUARE),
            (None, Some(line)) => ribbon(b, line, s.width, &*on(STREET_Y), c::STREET, step),
            _ => {}
        }
    }
    for r in &data.rails {
        ribbon(b, r, 3.4, &*on(RAIL_Y), c::RAIL, step);
    }
}
