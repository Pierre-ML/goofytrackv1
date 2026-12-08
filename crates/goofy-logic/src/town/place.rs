//! The town of apex-town.js (`town`): the buildings on their footprints, the landmarks, the trees and forests, the lines
//! painted across the road, the grandstands, the pit lane and the plane trees and lamps of the detailed towns.
//!
//! Everything is drawn in the order of the JavaScript, as the generator's numbers are drawn in that order.

use super::building::{building, rich_building, Look, Rich, Roof, FLOOR};
use super::data::{Building, Data, Mark, Pit};
use super::geom::{bounds_of, centroid, flat_at, in_poly, signed_area, Areas};
use super::land::{Land, GROUND};
use super::maths::{clamp, hash2, or, pick_index, shade, Col, Rng, P2, V3};
use super::mesh::{Builder, UP};
use super::palette as c;
use super::props::{ball, circle, cone, fir, lamp, plane_tree, prism, tower, tree, Look as FirLook};
use super::road::Road;
use super::style::{self, Arch, Opts, Style};
use crate::js;
use std::collections::HashMap;

const ROCK_HEIGHT: f64 = 13.0; // Montbéliard: the castle's rock above the lower town
const CELL: f64 = 24.0;
const GARAGE: f64 = 13.0;

/// What was drawn.
#[derive(Default, Clone, Copy)]
pub struct Stats {
    pub buildings: f64,
    pub detailed: f64,
    pub trees: f64,
    pub firs: f64,
    pub stands: f64,
    pub rocks: f64,
    pub lamps: f64,
    pub garages: f64,
}

struct Rock {
    c: P2,
    upper: f64,
    foot: f64,
}

type Grid<'a> = HashMap<(i64, i64), Vec<&'a [P2]>>;

/// What the places to plant and to build are checked against.
struct Ctx<'a> {
    road: &'a Road,
    data: &'a Data,
    land: &'a Land<'a>,
    style: &'a Style,
    rock: Option<Rock>,
    /// a coarse map of the buildings (and of the spins), for whatever is planted afterwards
    grid: Grid<'a>,
    water_areas: Areas<'a>,
    water_lines: Vec<(&'a [P2], f64)>,
    sand_at: HashMap<i64, [f64; 2]>,
}

fn cell_range(lo: f64, hi: f64) -> std::ops::RangeInclusive<i64> {
    (lo / CELL).floor() as i64..=(hi / CELL).floor() as i64
}

fn add_to_grid<'a>(grid: &mut Grid<'a>, p: &'a [P2]) {
    let [x0, z0, x1, z1] = bounds_of(p);
    for i in cell_range(x0, x1) {
        for j in cell_range(z0, z1) {
            grid.entry((i, j)).or_default().push(p);
        }
    }
}

impl Ctx<'_> {
    /// Where things stand: on the land, on the rock, or nowhere (the rock's slope).
    fn base_at(&self, x: f64, z: f64) -> Option<f64> {
        if let Some(r) = &self.rock {
            let d = js::hypot(x - r.c[0], z - r.c[1]);
            if d < r.upper {
                return Some(ROCK_HEIGHT);
            }
            if d < r.foot {
                return None;
            }
        }
        Some(self.land.height(x, z))
    }

    fn built(&self, x: f64, z: f64, margin: f64) -> bool {
        for i in cell_range(x - margin, x + margin) {
            for j in cell_range(z - margin, z + margin) {
                if let Some(list) = self.grid.get(&(i, j)) {
                    for p in list {
                        if in_poly(x, z, p) {
                            return true;
                        }
                        if margin > 0.0 && p.iter().any(|q| js::hypot(q[0] - x, q[1] - z) < margin) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    fn wet(&self, x: f64, z: f64) -> bool {
        self.water_areas.contains(x, z) || self.water_lines.iter().any(|(line, width)| line.iter().any(|q| js::hypot(q[0] - x, q[1] - z) < width / 2.0 + 3.0))
    }

    fn on_street(&self, x: f64, z: f64) -> bool {
        self.data.streets.iter().any(|s| s.line.as_ref().is_some_and(|line| line.iter().any(|q| js::hypot(q[0] - x, q[1] - z) < s.width / 2.0 + 2.0)))
    }

    /// How far from the road the forest stays: past the barrier, and past the gravel traps where there are some.
    fn clear(&self, x: f64, z: f64) -> bool {
        if !self.style.wild {
            return self.road.dist(x, z) >= 17.0;
        }
        let k = self.road.nearest(x, z);
        let f = self.road.frame(k);
        let s = if (x - f.p.p[0]) * f.n[0] + (z - f.p.p[1]) * f.n[1] > 0.0 { 1 } else { 0 };
        let g = self.sand_at.get(&(k as i64));
        if f.p.len > 5 {
            return self.road.dist(x, z) >= f.p.p[5 + s] + 5.0; // the faces of the barriers are known: past them
        }
        self.road.dist(x, z) >= f.p.p[3 + s] + g.map_or(0.0, |g| g[s]) + 8.0
    }

    /// How steep the land is at a place (rise over run, the steepest way).
    fn steep_at(&self, x: f64, z: f64) -> f64 {
        let h = self.land.height(x, z);
        js::max((self.land.height(x + 4.0, z) - h).abs(), (self.land.height(x, z + 4.0) - h).abs()) / 4.0
    }
}

/// A gate: two piers and a lintel, across the nearest stretch of road.
fn arch(b: &mut Builder, road: &Road, at: P2, base: f64, a: &Arch) {
    let f = road.frame(road.nearest(at[0], at[1]));
    let (ux, uz, vx, vz) = (f.n[0], f.n[1], f.t[0], f.t[1]);
    let mut pier = |u0: f64, u1: f64, y0: f64, y1: f64| {
        let pts: Vec<P2> = [[u0, -a.depth / 2.0], [u1, -a.depth / 2.0], [u1, a.depth / 2.0], [u0, a.depth / 2.0]].iter().map(|&[u, v]| [at[0] + ux * u + vx * v, at[1] + uz * u + vz * v]).collect();
        prism(b, &pts, y0, y1, a.wall, Some(a.wall));
    };
    pier(-a.width / 2.0, -a.width / 4.0, base, base + a.height);
    pier(a.width / 4.0, a.width / 2.0, base, base + a.height);
    pier(-a.width / 4.0, a.width / 4.0, base + a.height * 0.62, base + a.height);
}

/// Does the footprint of a building stand where the map names a landmark?
fn same(a: &[P2], b: &[P2]) -> bool {
    !a.is_empty() && a.len() == b.len() && a[0][0] == b[0][0] && a[0][1] == b[0][1]
}

/// What a detailed town makes of a building: what it is, and how much of it is drawn.
#[allow(clippy::too_many_arguments)]
fn rich_style(road: &Road, style: &Style, r: &style::Rich, cen: P2, area: f64, h: f64, floors: f64, bd: &Building, base: f64, foot: f64) -> Rich {
    let from = road.towards(cen[0], cen[1], 6);
    let d = from.d;
    let tier = if d < r.near {
        2
    } else if d < r.far {
        1
    } else {
        0
    };
    // the blocks of the old town come as one footprint for several houses: as tall as a house, not a shed
    let mut floors = floors;
    if bd.levels == 0.0 && bd.height == 0.0 && area >= 2500.0 && area < r.plain_area {
        floors = 3.0 + (h * 2.0).floor() + style.floors;
    }
    let pick = |list: &[Col], k: f64| list[pick_index(hash2(cen[0] * k, cen[1] * (k + 0.3)) * list.len() as f64, list.len())];
    let kind = if area >= r.plain_area {
        0
    } else if floors >= 4.0 && hash2(cen[1] * 0.53, cen[0] * 0.61) < r.stone_share {
        1
    } else {
        2
    };
    let height = clamp(floors, 1.0, 30.0) * FLOOR + 0.6;
    let make = |wall: Col, roof: Roof, tiles: Col, look: Look| Rich {
        height,
        base,
        foot,
        wall,
        roof,
        tiles,
        pitch: 0.0,
        glazed: false,
        chimneys: false,
        dormer: [0.0; 3],
        dormer_roof: [0.0; 3],
        look,
        tier,
        from,
        near: r.near,
    };
    if kind == 0 {
        let wall = c::PLAIN[pick_index(h * 3.0, 3)];
        let look = Look {
            glass: c::GLASS,
            sill: shade(wall, 1.05),
            band: shade(wall, 0.9),
            bay: 3.4,
            window_width: 2.0,
            window_height: 1.5,
            shops: true,
            balconies: false,
            dormers: false,
            dormer_every: 1,
            shutter: None,
        };
        return make(wall, Roof::Flat, [0.0; 3], look);
    }
    if kind == 1 {
        let wall = pick(&r.stone, 0.71);
        let tiles = pick(&[c::SLATE, [0.34, 0.36, 0.41], [0.28, 0.30, 0.34]], 0.37);
        let look = Look {
            glass: c::PANE,
            sill: shade(wall, 1.07),
            band: shade(wall, 1.08),
            bay: 3.0,
            window_width: 1.25,
            window_height: 2.1,
            shops: true,
            balconies: true,
            dormers: true,
            dormer_every: 1,
            shutter: None,
        };
        let mut o = make(wall, Roof::Mansard, tiles, look);
        o.dormer = shade(wall, 1.02);
        o.dormer_roof = c::SLATE;
        return o;
    }
    let wall = style.walls[pick_index(hash2(cen[1] * 0.9, cen[0] * 0.7) * style.walls.len() as f64, style.walls.len())];
    let tiles = style.tiles[pick_index(h * style.tiles.len() as f64, style.tiles.len())];
    let glazed = hash2(cen[0] * 0.13, cen[1] * 0.17) < r.glazed;
    let shutter = if hash2(cen[0] * 0.29, cen[1] * 0.31) < 0.7 { Some(pick(&c::SHUTTERS, 0.43)) } else { None };
    let dormers = hash2(cen[0] * 0.47, cen[1] * 0.19) < 0.4;
    let look = Look {
        glass: c::PANE,
        sill: [0.86, 0.82, 0.74],
        band: shade(wall, 1.08),
        bay: 2.9,
        window_width: 1.05,
        window_height: 1.65,
        shops: true,
        balconies: false,
        dormers,
        dormer_every: 2,
        shutter,
    };
    let mut o = make(wall, Roof::Hip, tiles, look);
    o.pitch = style.steep / 0.3;
    o.glazed = glazed;
    o.chimneys = true;
    o.dormer = shade(wall, 1.02);
    o.dormer_roof = tiles;
    o
}

/// The spots of a church's towers on its footprint: at the ends of its long side, at its west end, at its middle,
/// or at the end of the long side that is nearest to the front.
fn tower_spots(p: &[P2], cen: P2, t: &style::Tower, west: P2) -> Vec<P2> {
    // the two ends of the footprint's long side; a church has its towers at one end, or one tower in the west
    let mut far = [0usize, 1];
    let mut d = 0.0;
    for i in 0..p.len() {
        for j in i + 1..p.len() {
            let q = js::hypot(p[i][0] - p[j][0], p[i][1] - p[j][1]);
            if q > d {
                d = q;
                far = [i, j];
            }
        }
    }
    let toward = |e: P2, k: f64| [e[0] + (cen[0] - e[0]) * k, e[1] + (cen[1] - e[1]) * k];
    match t.at {
        "centre" => vec![cen],
        "west" => {
            let mut best = p[0];
            for q in p {
                if q[0] * west[0] + q[1] * west[1] > best[0] * west[0] + best[1] * west[1] {
                    best = *q;
                }
            }
            vec![toward(best, 0.22)]
        }
        at => {
            let ends: Vec<P2> = if at == "ends" {
                far.iter().map(|&i| p[i]).collect()
            } else {
                let a = p[far[0]];
                let next = p[(far[0] + 1) % p.len()];
                let prev = p[(far[0] + p.len() - 1) % p.len()];
                vec![a, if js::hypot(next[0] - a[0], next[1] - a[1]) < js::hypot(prev[0] - a[0], prev[1] - a[1]) { next } else { prev }]
            };
            ends.iter().map(|&e| toward(e, 0.12)).collect()
        }
    }
}

/// The lines painted across the road, in one colour or checkered.
enum Paint {
    One(Col),
    /// the colour of lane k: alternating, starting from the given row
    Checker(usize),
}

fn across(b: &mut Builder, road: &Road, i: usize, depth: f64, along: f64, col: Paint, lanes: usize) {
    let f = road.frame(i);
    let g = road.frame((i + 1) % road.n);
    let [x, z, y, left, right] = [f.p.p[0], f.p.p[1], f.p.p[2], f.p.p[3], f.p.p[4]];
    let yy = y + 0.03;
    let h = js::hypot(g.p.p[0] - x, g.p.p[1] - z);
    let slope = (g.p.p[2] - y) / if h == 0.0 || h.is_nan() { 1.0 } else { h };
    let at = |u: f64, v: f64| -> V3 { [x + f.n[0] * u + f.t[0] * v, yy + slope * v, z + f.n[1] * u + f.t[1] * v] };
    let n = lanes.max(1);
    let w = (left + right) / n as f64;
    for k in 0..n {
        let u0 = -right + k as f64 * w;
        let u1 = u0 + w;
        let colour = match col {
            Paint::One(col) => col,
            Paint::Checker(r) => {
                if (k + r) % 2 == 1 {
                    c::START_LINE
                } else {
                    c::BLACK
                }
            }
        };
        b.quad(at(u0, along), at(u1, along), at(u1, along + depth), at(u0, along + depth), colour, UP);
    }
}

/// A grandstand: 26 m long, six rows rising away from the road.
#[allow(clippy::too_many_arguments)]
fn stand(b: &mut Builder, land: &Land, x: f64, z: f64, y: f64, ux: f64, uz: f64, nx: f64, nz: f64) {
    let floor = js::min(y + GROUND, land.height(x + nx * 6.0, z + nz * 6.0)) - 1.0;
    for r in 0..6 {
        let rf = r as f64;
        let d0 = rf * 1.1;
        let d1 = d0 + 1.1;
        let y1 = y + 1.2 + rf * 0.75;
        let col = c::SEATS[r % 2];
        let p = |s: f64, d: f64| [x + ux * s + nx * d, z + uz * s + nz * d];
        let (a, bb, cc, e) = (p(-13.0, d0), p(13.0, d0), p(13.0, d1), p(-13.0, d1));
        b.quad([a[0], y1, a[1]], [bb[0], y1, bb[1]], [cc[0], y1, cc[1]], [e[0], y1, e[1]], col, UP);
        let low = if r == 0 { floor } else { y1 - 0.75 };
        b.quad([a[0], low, a[1]], [bb[0], low, bb[1]], [bb[0], y1, bb[1]], [a[0], y1, a[1]], if r == 0 { c::STAND_FRAME } else { shade(col, 0.8) }, [-nx, 0.0, -nz]);
    }
    let back = [x + nx * 6.6, z + nz * 6.6];
    b.quad(
        [back[0] - ux * 13.0, floor, back[1] - uz * 13.0],
        [back[0] + ux * 13.0, floor, back[1] + uz * 13.0],
        [back[0] + ux * 13.0, y + 6.0, back[1] + uz * 13.0],
        [back[0] - ux * 13.0, y + 6.0, back[1] - uz * 13.0],
        c::STAND_FRAME,
        [nx, 0.0, nz],
    );
}

/// The pit lane (Forest Speedway): the garages' fronts, each in its team's colours, an awning over the lane, the teams'
/// boxes and the fast lane's line painted on it, and the pit wall's stands between it and the road.
fn pit_lane(b: &mut Builder, road: &Road, pit: &Pit, stats: &mut Stats) {
    const TEAMS: [Col; 10] = [
        [0.78, 0.08, 0.08],
        [0.10, 0.22, 0.62],
        [0.96, 0.50, 0.06],
        [0.04, 0.42, 0.30],
        [0.72, 0.74, 0.77],
        [0.95, 0.80, 0.08],
        [0.38, 0.14, 0.55],
        [0.10, 0.55, 0.76],
        [0.92, 0.92, 0.92],
        [0.16, 0.16, 0.18],
    ];
    let side = pit.side;
    if pit.full.len() < 2 || road.n == 0 {
        return;
    }
    let frames: Vec<_> = pit.full.iter().map(|&i| road.frame(i % road.n)).collect();
    // a point beside the pit lane: `along` metres from its start, `u` metres from the road's centreline on its side
    let mut lengths = vec![0.0];
    for k in 1..frames.len() {
        let prev = lengths[k - 1];
        lengths.push(prev + js::hypot(frames[k].p.p[0] - frames[k - 1].p.p[0], frames[k].p.p[1] - frames[k - 1].p.p[1]));
    }
    let total = lengths[lengths.len() - 1];
    // x, z, y and the normal at a distance along the pit lane
    let frame_at = |d: f64| -> (f64, f64, f64, P2) {
        let mut k = 1;
        while k < frames.len() - 1 && lengths[k] < d {
            k += 1;
        }
        let (a, bb) = (&frames[k - 1], &frames[k]);
        let span = lengths[k] - lengths[k - 1];
        let t = clamp((d - lengths[k - 1]) / or(span, 1.0), 0.0, 1.0);
        (a.p.p[0] + (bb.p.p[0] - a.p.p[0]) * t, a.p.p[1] + (bb.p.p[1] - a.p.p[1]) * t, a.p.p[2] + (bb.p.p[2] - a.p.p[2]) * t, a.n)
    };
    let at = |d: f64, u: f64, y: f64| -> V3 {
        let f = frame_at(d);
        [f.0 + f.3[0] * side * u, f.2 + y, f.1 + f.3[1] * side * u]
    };
    let out = |d: f64| -> V3 {
        let f = frame_at(d);
        [f.3[0] * side, 0.0, f.3[1] * side]
    };
    let towards_road = |d: f64| -> V3 {
        let o = out(d);
        [-o[0], 0.0, -o[2]]
    };
    // a flat rectangle between two distances and two offsets, at a height over the road, facing `facing`
    #[allow(clippy::too_many_arguments)]
    let panel = |b: &mut Builder, d0: f64, d1: f64, u0: f64, u1: f64, y0: f64, y1: f64, col: Col, facing: V3| b.quad(at(d0, u0, y0), at(d1, u0, y0), at(d1, u1, y1), at(d0, u1, y1), col, facing);
    let wall = |b: &mut Builder, d0: f64, d1: f64, u: f64, y0: f64, y1: f64, col: Col, facing: V3| b.quad(at(d0, u, y0), at(d1, u, y0), at(d1, u, y1), at(d0, u, y1), col, facing);
    // the garages of tools/pit_lane.js (an endurance race gives each driver one): [from, to, team]
    let f = pit.front - 0.06;
    let garages: Vec<[f64; 3]> = match &pit.garages {
        Some(g) => g.clone(),
        None => (0..((total - 6.0) / GARAGE).floor().max(0.0) as usize)
            .map(|k| {
                let k = k as f64;
                [3.0 + k * GARAGE, 3.0 + k * GARAGE + GARAGE - 1.2, (k / 2.0).floor()]
            })
            .collect(),
    };
    let n = garages.len();
    for [d0, d1, t] in garages {
        let m = (d0 + d1) / 2.0;
        let ti = t as usize;
        let team = match &pit.teams {
            Some(teams) if !teams.is_empty() => teams[ti % teams.len()],
            _ => TEAMS[ti % TEAMS.len()],
        };
        let face = towards_road(m);
        wall(b, d0 + 0.6, d1 - 0.6, f, 0.0, 4.4, shade(team, 0.32), face); // the open door, the garage lit in its colours
        wall(b, d0 + 0.6, d1 - 0.6, f - 0.02, 0.0, 0.6, shade(team, 0.55), face); // its floor
        wall(b, d0 + 0.6, d1 - 0.6, f - 0.03, 3.7, 3.9, [0.95, 0.93, 0.85], face); // the lights along its ceiling
        wall(b, d0 + 2.5, d1 - 2.5, f - 0.03, 1.2, 2.4, shade(team, 0.55), face); // the team's screens on its back wall
        wall(b, d0, d1, f - 0.02, 4.6, 5.6, team, face); // the team's band over the door
        for e in [d0, d1 - 0.5] {
            wall(b, e, e + 0.5, f - 0.04, 0.0, 4.6, shade(team, 0.8), face);
        }
        // the box painted on the working lane in front of it
        let (u0, u1, yy) = (pit.outer - 6.2, pit.outer - 0.6, 0.03);
        panel(b, d0 + 1.0, d1 - 1.0, u0, u0 + 0.18, yy, yy, c::START_LINE, UP);
        panel(b, d0 + 1.0, d0 + 1.18, u0, u1, yy, yy, c::START_LINE, UP);
        panel(b, d1 - 1.18, d1 - 1.0, u0, u1, yy, yy, c::START_LINE, UP);
        panel(b, d0 + 1.18, d1 - 1.18, u0 + 0.18, u0 + 0.6, yy, yy, team, UP);
    }
    // hospitality over the garages: a band of glass the whole length, and an awning over the working lane
    wall(b, 0.0, total, f, 5.9, 8.2, c::GLASS, towards_road(total / 2.0));
    panel(b, 0.0, total, pit.front, pit.outer - 5.0, 8.9, 8.9, [0.86, 0.87, 0.88], UP);
    panel(b, 0.0, total, pit.front, pit.outer - 5.0, 8.6, 8.6, [0.60, 0.61, 0.63], [0.0, -1.0, 0.0]);
    wall(b, 0.0, total, pit.outer - 5.0, 8.6, 8.9, [0.78, 0.10, 0.10], towards_road(total / 2.0));
    // the line between the fast lane and the working lane, in dashes
    let mut d = 2.0;
    while d + 3.0 < total {
        panel(b, d, d + 3.0, pit.outer - 6.4, pit.outer - 6.2, 0.03, 0.03, c::START_LINE, UP);
        d += 6.0;
    }
    // the pit wall's stands: under a low roof by the pit lane, a desk and screens per team
    let mut u_road = f64::NEG_INFINITY;
    for &i in &pit.full {
        u_road = js::max(u_road, road.f[i % road.n].p[if side > 0.0 { 6 } else { 5 }]);
    }
    let u_road = u_road + 1.4;
    let u_lane = pit.inner - 1.3;
    let mut d = 4.0;
    while d + 8.0 < total {
        let e = d + 20.0;
        let team = TEAMS[((d / 26.0).floor() as usize) % TEAMS.len()];
        for [a, u] in [[d, u_lane - 2.8], [e, u_lane - 2.8], [d, u_lane], [e, u_lane]] {
            let p = at(a, u, 0.0);
            prism(b, &circle(p[0], p[2], 0.12, 4, 0.0), p[1] - 0.3, p[1] + 3.0, c::STAND_FRAME, None);
        }
        panel(b, d - 0.5, e + 0.5, u_lane - 3.2, u_lane + 0.4, 3.0, 3.0, [0.92, 0.92, 0.92], UP);
        panel(b, d - 0.5, e + 0.5, u_lane - 3.2, u_lane + 0.4, 2.8, 2.8, team, [0.0, -1.0, 0.0]);
        wall(b, d - 0.5, e + 0.5, u_lane + 0.4, 2.6, 3.0, team, out(d));
        panel(b, d + 1.0, e - 1.0, u_lane - 1.6, u_lane - 0.6, 1.0, 1.0, [0.30, 0.31, 0.33], UP); // the desk
        wall(b, d + 1.0, e - 1.0, u_lane - 0.6, 0.0, 1.0, [0.30, 0.31, 0.33], out(d));
        let mut q = d + 2.0;
        while q + 1.6 < e - 1.0 {
            wall(b, q, q + 1.6, u_lane - 1.2, 1.1, 2.1, [0.08, 0.12, 0.22], out(d)); // screens facing the lane
            q += 2.6;
        }
        d += 26.0;
    }
    // stacks of tyres at the ends of the pit wall
    for d in [1.0, total - 3.0] {
        for k in 0..3 {
            let p = at(d + k as f64 * 0.9, (u_road + u_lane) / 2.0, 0.0);
            prism(b, &circle(p[0], p[2], 0.36, 8, 0.0), p[1], p[1] + 1.1, c::BLACK, Some([0.18, 0.18, 0.2]));
        }
    }
    stats.garages = n as f64;
}

/// Draws the town; the random numbers come from `rng`, in the order of the JavaScript.
pub fn town(b: &mut Builder, rng: &mut Rng, road: &Road, data: &Data, land: &Land, style: &Style, in_woods: &Areas) -> Stats {
    let mut stats = Stats::default();
    let west: P2 = match data.north {
        Some(n) => [n[1], -n[0]],
        None => [-1.0, 0.0],
    };

    // ---- Montbéliard: the castle's rock, a faceted mound under the castle, kept off the road
    let mut rock = None;
    if let Some(Mark::Poly(p)) = style.rock.and_then(|k| data.landmark(k)) {
        let cen = centroid(p);
        let mut reach = f64::NEG_INFINITY;
        for q in p {
            reach = js::max(reach, js::hypot(q[0] - cen[0], q[1] - cen[1]));
        }
        let top = reach + 14.0;
        let foot = js::min(top + 26.0, road.dist(cen[0], cen[1]) - 13.0);
        if foot > top * 0.6 {
            let upper = js::min(top, foot - 8.0);
            let ring_top = circle(cen[0], cen[1], upper, 14, 0.3);
            let ring_foot = circle(cen[0], cen[1], foot, 14, 0.3);
            for (i, a) in ring_top.iter().enumerate() {
                let j = (i + 1) % 14;
                let (bb, fa, fb) = (ring_top[j], ring_foot[i], ring_foot[j]);
                let col = if i % 2 == 1 { c::ROCK } else { c::ROCK_DARK };
                b.quad([fa[0], GROUND, fa[1]], [fb[0], GROUND, fb[1]], [bb[0], ROCK_HEIGHT, bb[1]], [a[0], ROCK_HEIGHT, a[1]], col, [a[0] - cen[0], 1.0, a[1] - cen[1]]);
            }
            flat_at(b, &ring_top, ROCK_HEIGHT, c::PARK);
            rock = Some(Rock { c: cen, upper, foot });
        }
    }

    // ---- who stands where: a coarse map of the buildings, for whatever is planted afterwards
    let mut grid: Grid = HashMap::new();
    for bd in &data.buildings {
        add_to_grid(&mut grid, &bd.p);
    }
    for p in &data.spins {
        add_to_grid(&mut grid, p); // under the spins (make_circuit.js) nothing grows either
    }
    let ctx = Ctx {
        road,
        data,
        land,
        style,
        rock,
        grid,
        water_areas: Areas::new(data.water.iter().filter_map(|w| w.area.as_deref())),
        water_lines: data.water.iter().filter_map(|w| w.line.as_deref().map(|l| (l, w.width))).collect(),
        sand_at: data.sand.iter().map(|t| (t[0] as i64, [t[1], t[2]])).collect(),
    };
    let foot = if land.real { 4.0 } else { 0.0 }; // walls go down into sloping land

    // ---- buildings
    for bd in &data.buildings {
        let p = &bd.p;
        let cen = centroid(p);
        let area = signed_area(p).abs();
        let Some(base) = ctx.base_at(cen[0], cen[1]) else { continue };
        let h = hash2(cen[0] * 0.37, cen[1] * 0.41);
        let near = road.dist(cen[0], cen[1]) < style.detail;
        let key = style.landmarks.iter().position(|(k, _)| matches!(data.landmark(k), Some(Mark::Poly(q)) if same(p, q)));
        // a tower or a gate the map has as a footprint of its own: it is built on it, in place of a house
        if let Some(ki) = key {
            let sp = &style.landmarks[ki].1;
            if sp.tower.is_some() || sp.arch.is_some() {
                if let Some(t) = &sp.tower {
                    tower(b, cen[0], cen[1], base, t);
                } else if let Some(a) = &sp.arch {
                    arch(b, road, cen, base, a);
                }
                continue;
            }
        }
        let guess = (if area < 70.0 {
            2.0
        } else if area < 260.0 {
            2.0 + (h * 2.2).floor()
        } else if area < 900.0 {
            3.0 + (h * 2.0).floor()
        } else if area < 2500.0 {
            2.0 + (h * 3.0).floor()
        } else {
            2.0
        }) + if (70.0..2500.0).contains(&area) { style.floors } else { 0.0 };
        let floors = if bd.levels != 0.0 {
            bd.levels
        } else if bd.height != 0.0 {
            js::round(bd.height / FLOOR)
        } else {
            guess
        };
        let o: Opts = if let Some(ki) = key {
            style.landmarks[ki].1.clone()
        } else if bd.kind == 1 {
            // a grandstand: its seats seen from above
            Opts { height: or(bd.height, 8.0), wall: c::STAND_FRAME, flat_roof: true, lid: Some(c::SEATS[pick_index(h * 2.0, 2)]), ..Default::default() }
        } else {
            let big = area >= 1100.0 || p.len() > 14;
            let mut o = Opts {
                height: clamp(floors, 1.0, 30.0) * FLOOR + 0.6,
                wall: if big { c::PLAIN[pick_index(h * 3.0, 3)] } else { style.walls[pick_index(hash2(cen[1] * 0.9, cen[0] * 0.7) * style.walls.len() as f64, style.walls.len())] },
                flat_roof: big,
                tiles: style.tiles[pick_index(h * style.tiles.len() as f64, style.tiles.len())],
                rise: clamp(area.sqrt() * style.steep, 1.8, 3.5 + 12.0 * style.steep),
                windows: near,
                ..Default::default()
            };
            if bd.kind == 2 {
                o = Opts { height: 12.0, wall: c::STONE, flat_roof: false, rise: 5.0, tiles: c::SLATE, ..o };
            }
            if bd.kind == 3 {
                o = Opts { height: 9.0, wall: c::STONE, flat_roof: false, rise: 3.0, tiles: c::SLATE, windows: true, ..o };
            }
            o
        };
        let rich = match (&style.rich, key, bd.kind) {
            (Some(r), None, 0) => Some(rich_style(road, style, r, cen, area, h, floors, bd, base, foot)),
            _ => None,
        };
        let detailed = match &rich {
            Some(r) => {
                rich_building(b, rng, road, p, r);
                r.tier != 0
            }
            None => {
                building(b, p, &o, base, foot);
                o.windows
            }
        };
        stats.buildings += 1.0;
        if detailed {
            stats.detailed += 1.0;
        }
        if rich.is_some() {
            continue;
        }
        if let Some(f) = &o.fleche {
            cone(b, &circle(cen[0], cen[1], f.radius, 8, 0.0), base + o.height + o.rise, [cen[0], base + f.height, cen[1]], f.wall);
        }
        if let Some(t) = &o.towers {
            for s in tower_spots(p, cen, t, west) {
                tower(b, s[0], s[1], base, t);
            }
        }
    }
    // ---- landmarks the map only has as a point
    for (key, o) in &style.landmarks {
        let Some(Mark::At(at)) = data.landmark(key) else { continue };
        let Some(base) = ctx.base_at(at[0], at[1]) else { continue };
        if let Some(t) = &o.tower {
            tower(b, at[0], at[1], base, t);
        }
        if let Some(a) = &o.arch {
            arch(b, road, *at, base, a);
        }
    }

    // ---- trees: in the parks, along the wide rivers; forests where the map has them; firs on the invented hills
    let plant = |b: &mut Builder, rng: &mut Rng, stats: &mut Stats, x: f64, z: f64, size: f64| {
        if road.dist(x, z) < 13.0 || ctx.built(x, z, 2.5) || ctx.wet(x, z) {
            return;
        }
        let Some(y) = ctx.base_at(x, z) else { return };
        tree(b, rng, x, z, y, size);
        stats.trees += 1.0;
    };
    if !land.real {
        for p in &data.parks {
            let [x0, z0, x1, z1] = bounds_of(p);
            let mut x = x0;
            while x <= x1 {
                let mut z = z0;
                while z <= z1 {
                    let tx = x + (rng.next() - 0.5) * 7.0;
                    let tz = z + (rng.next() - 0.5) * 7.0;
                    if rng.next() < 0.7 && in_poly(tx, tz, p) {
                        plant(b, rng, &mut stats, tx, tz, 6.5);
                    }
                    z += 11.0;
                }
                x += 11.0;
            }
        }
    }
    for w in &data.water {
        let Some(line) = &w.line else { continue };
        if w.width < 15.0 {
            continue;
        }
        for i in 0..line.len().saturating_sub(1) {
            let (a, bb) = (line[i], line[i + 1]);
            let l = js::hypot(bb[0] - a[0], bb[1] - a[1]);
            if l < 1.0 {
                continue;
            }
            let mut s = rng.next() * 16.0;
            while s < l {
                for side in [-1.0, 1.0] {
                    let o = side * (w.width / 2.0 + 5.0 + rng.next() * 3.0);
                    plant(b, rng, &mut stats, a[0] + (bb[0] - a[0]) * s / l - (bb[1] - a[1]) / l * o, a[1] + (bb[1] - a[1]) * s / l + (bb[0] - a[0]) / l * o, 7.5);
                }
                s += 16.0;
            }
        }
    }
    for p in &data.woods {
        let [x0, z0, x1, z1] = bounds_of(p);
        let gap = 15.0;
        let mut x = x0;
        while x <= x1 && stats.firs < 30000.0 {
            let mut z = z0;
            while z <= z1 {
                let tx = x + (rng.next() - 0.5) * 11.0;
                let tz = z + (rng.next() - 0.5) * 11.0;
                z += gap;
                if !in_poly(tx, tz, p) || road.dist(tx, tz) < 17.0 || (road.dist(tx, tz) < 80.0 && !ctx.clear(tx, tz)) || ctx.built(tx, tz, 3.0) || ctx.on_street(tx, tz) {
                    continue;
                }
                if land.terrain.is_some() {
                    // the circuit's own land: not in the lake, not on the rock
                    if ctx.wet(tx, tz) || ctx.steep_at(tx, tz) > 0.8 {
                        continue;
                    }
                    let height = 12.0 + rng.next() * 10.0;
                    let look = if road.near(tx, tz, 7).0 < 420.0 { FirLook::Trunk } else { FirLook::Grounded };
                    fir(b, rng, tx, tz, land.height(tx, tz), height, look);
                    stats.firs += 1.0;
                    continue;
                }
                let height = 12.0 + rng.next() * 10.0;
                fir(b, rng, tx, tz, land.height(tx, tz) - 0.5, height, FirLook::Plain);
                stats.firs += 1.0;
            }
            x += gap;
        }
    }
    if let (Some(t), true) = (land.terrain, style.mountains) {
        // firs on the mountains' lower slopes, up to the tree line; boulders on the circuit's own steep land
        let [cx, cz] = road.centre;
        for _ in 0..9000 {
            let a = rng.next() * 2.0 * std::f64::consts::PI;
            let r = rng.next() * land.edge;
            let (x, z) = (cx + js::cos(a) * r, cz + js::sin(a) * r);
            if land.inside(x, z) {
                continue;
            }
            let up = land.height(x, z) - land.base;
            if !(2.0..=210.0).contains(&up) || ctx.steep_at(x, z) > 0.75 {
                continue;
            }
            let height = 14.0 + rng.next() * 12.0;
            fir(b, rng, x, z, land.height(x, z), height, FirLook::Grounded);
            stats.firs += 1.0;
        }
        let rocks = [[0.62, 0.59, 0.54], [0.55, 0.53, 0.49], [0.50, 0.48, 0.45]];
        for _ in 0..2600 {
            let x = t.x0 + rng.next() * (t.cols - 1.0) * t.step;
            let z = t.z0 + rng.next() * (t.rows - 1.0) * t.step;
            let steep = ctx.steep_at(x, z);
            let r1 = rng.next();
            let r2 = rng.next();
            let size = 1.2 + r1 * r2 * 5.0;
            if steep < 0.45 && rng.next() > 0.06 {
                continue; // mostly where the land is steep, a few in the meadows
            }
            if (road.dist(x, z) < 80.0 && !ctx.clear(x, z)) || ctx.wet(x, z) || ctx.built(x, z, 4.0) || road.dist(x, z) < 16.0 {
                continue;
            }
            let rx = size * (1.0 + rng.next() * 0.5);
            let ry = size * (0.6 + rng.next() * 0.3);
            ball(b, rng, x, land.height(x, z) + size * 0.25, z, rx, ry, size, &rocks);
            stats.rocks += 1.0;
        }
    }
    if !land.real && land.terrain.is_none() && style.hills > 0.0 {
        let [cx, cz] = road.centre;
        for _ in 0..2600 {
            let a = rng.next() * 2.0 * std::f64::consts::PI;
            let r1 = rng.next();
            let r2 = rng.next();
            let r = land.hills_from + 150.0 + r1 * r2 * 1500.0;
            let (x, z) = (cx + js::cos(a) * r, cz + js::sin(a) * r);
            let h = land.hill(x, z);
            if h > 5.0 {
                let height = 11.0 + rng.next() * 9.0;
                fir(b, rng, x, z, GROUND + h - 0.5, height, FirLook::Plain);
                stats.firs += 1.0;
            }
        }
    }

    // ---- lines painted across the road: start, checkpoints, finish. They follow the road exactly; the track
    // parts keep their own copy under the asphalt (tools/make_circuit.js)
    let gate_index = |g: P2| road.nearest(g[0] * 5.0, g[1] * 5.0);
    across(b, road, 0, 0.6, -0.3, Paint::One(c::START_LINE), 1);
    for g in &data.checkpoints {
        across(b, road, gate_index(*g), 1.0, -0.5, Paint::One(c::CHECKPOINT), 1);
    }
    {
        let i = gate_index(data.finish);
        for r in 0..2 {
            across(b, road, i, 0.9, r as f64 * 0.9 - 0.9, Paint::Checker(r), 10);
        }
    }
    // the grid painted behind the start line (a straight, level stretch): a box per car, a bar in front of it and a
    // short line down each side, staggered as apex-room.js places the cars, the pole nearest the line
    if let Some(g) = &data.grid {
        let f = road.frame(0);
        let [x, z, y] = [f.p.p[0], f.p.p[1], f.p.p[2]];
        let yy = y + 0.03;
        let at = |u: f64, v: f64| -> V3 { [x + f.n[0] * u + f.t[0] * v, yy, z + f.n[1] * u + f.t[1] * v] };
        let paint = |b: &mut Builder, u0: f64, u1: f64, v0: f64, v1: f64| b.quad(at(u0, v0), at(u1, v0), at(u1, v1), at(u0, v1), c::START_LINE, UP);
        let mut k = 0.0;
        while k < g.slots {
            let d = -(g.first + k * g.gap);
            let u = if k % 2.0 == 0.0 { g.side } else { -g.side };
            paint(b, u - 1.6, u + 1.6, d + 2.4, d + 2.75);
            for e in [-1.6, 1.6] {
                paint(b, u + e - 0.12, u + e + 0.12, d - 2.6, d + 2.75);
            }
            k += 1.0;
        }
    }

    // ---- grandstands, where the place leaves room beside a straight
    let mut last_stand = -100.0;
    let mut stands: Vec<[f64; 4]> = Vec::new(); // [x, z, ux, uz] of each one's middle
    let most = js::max(8.0, js::round(road.n as f64 / 90.0));
    let mut i = 10;
    while i < road.n && stats.stands < most {
        let ii = i;
        i += 6;
        if ii as f64 - last_stand < 40.0 {
            continue;
        }
        let f = road.frame(ii);
        let before = road.frame((ii + road.n - 5) % road.n);
        let after = road.frame((ii + 5) % road.n);
        if before.t[0] * after.t[0] + before.t[1] * after.t[1] < 0.995 || (after.p.p[2] - before.p.p[2]).abs() > 1.2 {
            continue; // on the level straights only
        }
        for side in [1.0, -1.0] {
            let off = if f.p.len > 5 { f.p.p[if side > 0.0 { 6 } else { 5 }] + 4.0 } else { (if side > 0.0 { f.p.p[3] } else { f.p.p[4] }) + 5.5 };
            let (nx, nz) = (f.n[0] * side, f.n[1] * side);
            let (x, z) = (f.p.p[0] + nx * off, f.p.p[1] + nz * off);
            let mut free = true;
            let mut s = -13.0;
            while s <= 13.0 && free {
                let mut d = 0.0;
                while d <= 7.0 && free {
                    let (px, pz) = (x + f.t[0] * s + nx * d, z + f.t[1] * s + nz * d);
                    let base = ctx.base_at(px, pz);
                    if ctx.built(px, pz, 2.0) || ctx.wet(px, pz) || road.dist(px, pz) < off - 6.5 || base.is_none() || (ctx.rock.is_some() && base == Some(ROCK_HEIGHT)) || in_woods.contains(px, pz) {
                        free = false;
                    }
                    d += 3.5;
                }
                s += 6.5;
            }
            if !free {
                continue;
            }
            stand(b, land, x, z, f.p.p[2], f.t[0], f.t[1], nx, nz);
            stats.stands += 1.0;
            last_stand = ii as f64;
            stands.push([x + nx * 3.3, z + nz * 3.3, f.t[0], f.t[1]]);
            break;
        }
    }

    // ---- the pit lane (Forest Speedway)
    if let Some(pit) = &data.pit {
        pit_lane(b, road, pit, &mut stats);
    }

    // ---- detailed towns: plane trees and lamps along the road, where the pavement is free
    if let Some(r) = &style.rich {
        let in_stand = |x: f64, z: f64| stands.iter().any(|&[sx, sz, ux, uz]| ((x - sx) * ux + (z - sz) * uz).abs() < 15.5 && (-(x - sx) * uz + (z - sz) * ux).abs() < 6.0);
        // a street crossing the road (not one running along it, which the road was laid on)
        let crossing = |x: f64, z: f64, tx: f64, tz: f64| {
            data.streets.iter().any(|s| {
                s.line.as_ref().is_some_and(|line| {
                    line.iter().enumerate().any(|(k, q)| {
                        let Some(rr) = line.get(k + 1) else { return false };
                        let (lx, lz) = (rr[0] - q[0], rr[1] - q[1]);
                        let l2 = lx * lx + lz * lz;
                        if l2 < 0.01 {
                            return false;
                        }
                        let u = clamp(((x - q[0]) * lx + (z - q[1]) * lz) / l2, 0.0, 1.0);
                        let d = js::hypot(q[0] + lx * u - x, q[1] + lz * u - z);
                        d < s.width / 2.0 + 2.0 && (lx * tx + lz * tz).abs() / l2.sqrt() < 0.75
                    })
                })
            })
        };
        // (x, z, y, nx, nz) of a free spot beside the road
        let spot = |i: usize, side: f64, extra: f64, margin: f64| -> Option<[f64; 5]> {
            let f = road.frame(i);
            let edge = if side > 0.0 { f.p.p[3] } else { f.p.p[4] };
            let off = edge + extra;
            let (nx, nz) = (f.n[0] * side, f.n[1] * side);
            let (x, z) = (f.p.p[0] + nx * off, f.p.p[1] + nz * off);
            if road.dist(x, z) < off - 1.0 || ctx.built(x, z, margin) || ctx.wet(x, z) || in_stand(x, z) || crossing(x, z, f.t[0], f.t[1]) {
                return None;
            }
            ctx.base_at(x, z).map(|y| [x, z, y, nx, nz])
        };
        let mut i = 0;
        while i < road.n {
            for side in [1.0, -1.0] {
                let Some(s) = spot(i, side, 5.5, 3.0) else { continue };
                plane_tree(b, rng, s[0], s[1], s[2]);
                stats.trees += 1.0;
            }
            i += r.trees;
        }
        let (mut i, mut k) = (r.lamps / 2, 0usize);
        while i < road.n {
            let side = if k % 2 == 1 { 1.0 } else { -1.0 };
            if let Some(s) = spot(i, side, 2.4, 1.5) {
                lamp(b, s[0], s[1], s[2], -s[3], -s[4]);
                stats.lamps += 1.0;
            }
            i += r.lamps;
            k += 1;
        }
    }
    stats
}
