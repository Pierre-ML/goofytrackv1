//! The land of a circuit drawn by hand (the second half of tools/make_circuit.js's design part).
//!
//! The land round the circuit is part of the road part: it is drawn with it and, above all, solid, so that a car
//! thrown over a barrier lands on the grass it sees instead of falling through the scenery. A grid of 40 m cells
//! over the circuit and far round it, cut into 10 m cells near the road (the coarse cells next to fine ones are
//! fanned from their middle, through every point of their edges: no cracks). Its height: the road's own beside
//! the road (just under it, where the verges and barriers stand), rising or dropping to the hills further away
//! (rock where they are steep), level round the paddock, a lake in the loop. Wherever the land would still come up
//! through the road, its run-off, the pit lane or under the bridge's deck, it is dug down. The heights are written
//! in the json (`terrain`), for apex-town.js to plant the trees on, and the lake's level with its outline.

use crate::js::{self, fix, hypot, hypot2, n, nums, obj};
use crate::pit_lane::{self, Pit};
use crate::road::{ease, Parts, Pt, Section, GRID, OUTSIDE, WIDEN, V3, WALL};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

pub const DECK: f64 = 1.2; // thickness of the bridge's deck
pub const ROOF: f64 = 7.5; // the tunnel's roof over the road

/// Where the circuit's frame stands in the map's: the start line at the origin, the road leaving it towards -z.
#[derive(Clone, Copy)]
pub struct Frame {
    pub origin: [f64; 2],
    pub cos_a: f64,
    pub sin_a: f64,
}

impl Frame {
    pub fn to_game(&self, x: f64, z: f64) -> [f64; 2] {
        let dx = x - self.origin[0];
        let dz = z - self.origin[1];
        [dx * self.cos_a - dz * self.sin_a, dx * self.sin_a + dz * self.cos_a]
    }
}

/// What a spin stands over, seen from above.
pub struct SpinArea {
    pub c: [f64; 2],
    pub t: [f64; 2],
    pub n: [f64; 2],
    pub along: f64,
    pub wide: f64,
    pub y: f64,
}

pub struct Mountain {
    pub at: [f64; 2],
    pub height: f64,
    pub radius: f64,
}

pub struct LandIn<'a> {
    pub line: &'a [Pt],
    pub height: &'a [f64],
    pub section: &'a [Section],
    pub hidden: &'a [bool],
    pub on_bridge: &'a [bool],
    pub on_tunnel: &'a [bool],
    pub pit: Option<&'a Pit>,
    /// the pit lane's offset and half width (for how far the land is looked at)
    pub pit_reach: f64,
    pub pit_at: &'a [Option<f64>],
    pub spin_areas: &'a [SpinArea],
    pub start_level: f64,
    pub hills: f64,
    pub mountains: &'a [Mountain],
    pub first_height: f64,
    pub paddock: Option<[f64; 4]>,
    pub lake: Option<Vec<[f64; 2]>>,
    pub tunnel: bool,
    pub road_half: f64,
    pub most_runoff: f64,
    pub frame: Frame,
    pub mesh: &'a str,
}

pub struct LandOut {
    pub terrain: Value,
    pub lake_level: Option<f64>,
}

fn hash2(x: f64, y: f64) -> f64 {
    let s = js::sin(x * 127.1 + y * 311.7) * 43758.5453123;
    s - s.floor()
}

fn noise(x: f64, y: f64) -> f64 {
    let xi = x.floor();
    let yi = y.floor();
    let xf = x - xi;
    let yf = y - yi;
    let u = xf * xf * (3.0 - 2.0 * xf);
    let v = yf * yf * (3.0 - 2.0 * yf);
    let a = hash2(xi, yi);
    let b = hash2(xi + 1.0, yi);
    let c = hash2(xi, yi + 1.0);
    let d = hash2(xi + 1.0, yi + 1.0);
    a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v
}

fn fbm(x: f64, y: f64) -> f64 {
    noise(x, y) * 0.55 + noise(x * 2.1 + 5.2, y * 2.1 + 1.3) * 0.30 + noise(x * 4.3 + 9.1, y * 4.3 + 7.7) * 0.15
}

fn smooth(a: f64, b: f64, v: f64) -> f64 {
    ease(js::min(1.0, js::max(0.0, (v - a) / (b - a))))
}

fn in_poly(x: f64, z: f64, p: &[[f64; 2]]) -> bool {
    let mut c = false;
    let mut j = p.len() - 1;
    for i in 0..p.len() {
        let a = p[i];
        let b = p[j];
        if (a[1] > z) != (b[1] > z) && x < (b[0] - a[0]) * (z - a[1]) / (b[1] - a[1]) + a[0] {
            c = !c;
        }
        j = i;
    }
    c
}

fn to_edge(x: f64, z: f64, p: &[[f64; 2]]) -> f64 {
    let mut d = f64::INFINITY;
    for (i, a) in p.iter().enumerate() {
        let b = p[(i + 1) % p.len()];
        let lx = b[0] - a[0];
        let lz = b[1] - a[1];
        let q = lx * lx + lz * lz;
        let t = js::max(0.0, js::min(1.0, ((x - a[0]) * lx + (z - a[1]) * lz) / if q == 0.0 { 1.0 } else { q }));
        d = js::min(d, hypot2(a[0] + lx * t - x, a[1] + lz * t - z));
    }
    d
}

const BOX: f64 = 30.0;
const WEIGHTS: [[f64; 3]; 7] =
    [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.5, 0.5, 0.0], [0.0, 0.5, 0.5], [0.5, 0.0, 0.5], [1.0 / 3.0, 1.0 / 3.0, 1.0 / 3.0]];

struct Land<'a> {
    i: &'a LandIn<'a>,
    boxes: HashMap<(i64, i64), Vec<usize>>,
    fine: f64,
    sub: usize,
    x0: f64,
    z0: f64,
    x1: f64,
    z1: f64,
    cols: usize,
    rows: usize,
    vc: usize,
    vr: usize,
    plain: f64,
    border: f64,
    most: f64,
    lake: Option<Vec<[f64; 2]>>,
    paddock: Option<Vec<[f64; 2]>>,
    lake_level: f64,
    h: Vec<f32>,
}

impl<'a> Land<'a> {
    fn around(&self, x: f64, z: f64, r: f64, mut f: impl FnMut(usize)) {
        let nn = (r / BOX).ceil() as i64;
        let bi = (x / BOX).floor() as i64;
        let bj = (z / BOX).floor() as i64;
        for a in bi - nn..=bi + nn {
            for b in bj - nn..=bj + nn {
                if let Some(list) = self.boxes.get(&(a, b)) {
                    for &i in list {
                        f(i);
                    }
                }
            }
        }
    }

    /// how far the road at cross-section i reaches on the side of a place: the back of its barrier, or of the pit
    /// lane's outer wall
    fn reach_of(&self, i: usize, x: f64, z: f64) -> f64 {
        let c = &self.i.section[i];
        let s = if (x - self.i.line[i][0]) * c.n[0] + (z - self.i.line[i][1]) * c.n[2] > 0.0 { 1.0 } else { -1.0 };
        match (self.i.pit, self.i.pit_at[i]) {
            (Some(pit), Some(p)) if s == pit.side => pit_lane::edges(pit, c.w(pit.side), p)[1] + WALL,
            _ => c.w(s),
        }
    }

    /// hills: smooth noise, flattened out towards the edge of the grid
    fn hills(&self, x: f64, z: f64) -> f64 {
        let inside = js::min(js::min(x - self.x0, self.x1 - x), js::min(z - self.z0, self.z1 - z));
        let h = self.i.hills * (fbm(x * 0.0042 + 1.7, z * 0.0042 + 4.2) - 0.40) + 12.0 * (noise(x * 0.012 + 3.3, z * 0.012 + 9.1) - 0.5);
        let mut peak = 0.0;
        for m in self.i.mountains {
            let [mx, mz] = self.i.frame.to_game(m.at[0], m.at[1]);
            let d = hypot2(x - mx, z - mz);
            let q = d / m.radius;
            peak = js::max(
                peak,
                (m.height - self.i.first_height - self.border) * js::exp(-1.6 * (q * q)) * (0.85 + 0.3 * noise(x * 0.02 + 5.0, z * 0.02 + 2.0)),
            );
        }
        self.border + h * smooth(0.0, 300.0, inside) + peak
    }

    /// the land without the lake: the hills, brought down (or up) to the road beside it, flat round the paddock
    fn land(&self, x: f64, z: f64) -> f64 {
        let mut h = self.hills(x, z);
        let mut best: i64 = -1;
        let mut d = f64::INFINITY;
        self.around(x, z, 150.0, |i| {
            if self.i.on_bridge[i] || self.i.on_tunnel[i] {
                return;
            }
            let a = self.i.line[i][0] - x;
            let b = self.i.line[i][1] - z;
            let q = a * a + b * b;
            if q < d {
                d = q;
                best = i as i64;
            }
        });
        if best >= 0 {
            let road = self.i.height[best as usize] - 0.3;
            let r = self.reach_of(best as usize, x, z);
            h = road + (h - road) * smooth(r + 2.0, r + 42.0, d.sqrt());
        }
        for l in self.i.spin_areas {
            // the pit under a spin, but not under the road before and after it
            let dx = x - l.c[0];
            let dz = z - l.c[1];
            let a = dx * l.t[0] + dz * l.t[1];
            let b = dx * l.n[0] + dz * l.n[1];
            let out = hypot2(js::max(0.0, a.abs() - l.along), js::max(0.0, b.abs() - l.wide));
            let lane = if best >= 0 { d.sqrt() - self.reach_of(best as usize, x, z) } else { f64::INFINITY };
            let k = js::max(smooth(0.0, 6.0, out), 1.0 - smooth(1.0, 10.0, lane));
            let y = l.y - PIT_DEPTH;
            h = js::min(h, y + (h - y) * k);
        }
        if let Some(p) = &self.paddock {
            let k = if in_poly(x, z, p) { 0.0 } else { to_edge(x, z, p) };
            h = -0.3 + (h + 0.3) * smooth(0.0, 45.0, k);
        }
        h
    }

    fn height_at(&self, x: f64, z: f64) -> f64 {
        let mut h = self.land(x, z);
        if let Some(lake) = &self.lake {
            h = js::min(h, self.lake_level - 2.2 + if in_poly(x, z, lake) { 0.0 } else { to_edge(x, z, lake) * 0.3 });
        }
        js::max(h, self.plain + 1.5)
    }

    fn is_fine(&self, fine_cell: &[u8], c: i64, r: i64) -> bool {
        c >= 0 && r >= 0 && (c as usize) < self.cols && (r as usize) < self.rows && fine_cell[c as usize * self.rows + r as usize] == 1
    }

    fn vh(&mut self, a: usize, b: usize) -> f64 {
        let k = a * self.vr + b;
        if self.h[k].is_nan() {
            let v = self.height_at(self.x0 + a as f64 * self.fine, self.z0 + b as f64 * self.fine);
            self.h[k] = v as f32;
        }
        self.h[k] as f64
    }

    fn lattice(&mut self, a: usize, b: usize) -> V3 {
        [self.x0 + a as f64 * self.fine, self.vh(a, b), self.z0 + b as f64 * self.fine]
    }

    /// the land above the road, its run-off, the pit lane or under the deck: how high it may be
    fn bound(&self, x: f64, z: f64) -> f64 {
        let mut m = f64::INFINITY;
        self.around(x, z, self.most, |i| {
            if !self.i.on_tunnel[i] && hypot2(self.i.line[i][0] - x, self.i.line[i][1] - z) <= self.reach_of(i, x, z) + 0.6 {
                m = js::min(m, self.i.height[i] - if self.i.on_bridge[i] { DECK + 0.5 } else { 0.25 });
            }
        });
        m
    }

    /// the height of the road inside the tunnel's bore, at a place (None when it is not over one)
    fn in_bore(&self, x: f64, z: f64) -> Option<f64> {
        let mut y: Option<f64> = None;
        self.around(x, z, self.most, |i| {
            if self.i.on_tunnel[i]
                && hypot2(self.i.line[i][0] - x, self.i.line[i][1] - z) <= self.i.section[i].w(1.0) + 0.5
                && (y.is_none() || self.i.height[i] > y.unwrap())
            {
                y = Some(self.i.height[i]);
            }
        });
        y
    }

    fn clear_of(&self, x: f64, z: f64) -> bool {
        let mut m = f64::INFINITY;
        self.around(x, z, self.most, |i| {
            if !self.i.on_tunnel[i] && hypot2(self.i.line[i][0] - x, self.i.line[i][1] - z) <= self.reach_of(i, x, z) + 0.6 {
                m = js::min(m, self.i.height[i]);
            }
        });
        m == f64::INFINITY
    }

    fn near_road(&self, x: f64, z: f64) -> f64 {
        let mut d = f64::INFINITY;
        self.around(x, z, 60.0, |i| {
            d = js::min(d, hypot2(self.i.line[i][0] - x, self.i.line[i][1] - z) - self.reach_of(i, x, z));
        });
        d
    }
}

const PIT_DEPTH: f64 = 24.0;

/// what covers each triangle: rock where it is steep, the lake's bed, the paddock, grass near the road, the forest's
/// floor further away
fn ground(land: &Land, parts: &mut Parts, a: V3, b: V3, c: V3) {
    let (ux, uy, uz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
    let (vx, vy, vz) = (c[0] - a[0], c[1] - a[1], c[2] - a[2]);
    let (nx, ny, nz) = (uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx);
    let l = hypot(&[nx, ny, nz]);
    let l = if l == 0.0 { 1.0 } else { l };
    let x = (a[0] + b[0] + c[0]) / 3.0;
    let y = (a[1] + b[1] + c[1]) / 3.0;
    let z = (a[2] + b[2] + c[2]) / 3.0;
    let material = if ny.abs() / l < 0.8 {
        if hash2(js::math_round(x / 7.0), js::math_round(z / 7.0)) < 0.5 {
            "Rock"
        } else {
            "RockDark"
        }
    } else if land.lake.is_some() && y < land.lake_level - 0.2 {
        "LakeBed"
    } else if land.paddock.as_ref().is_some_and(|p| in_poly(x, z, p)) {
        "Paddock"
    } else if land.near_road(x, z) < 28.0 {
        if noise(x * 0.05, z * 0.05) < 0.5 {
            "Grass"
        } else {
            "GrassLight"
        }
    } else if noise(x * 0.03 + 7.0, z * 0.03 + 1.0) < 0.45 {
        "ForestFloor"
    } else {
        "Grass"
    };
    if ny >= 0.0 {
        parts.tri(land.i.mesh, material, a, b, c);
    } else {
        parts.tri(land.i.mesh, material, a, c, b);
    }
}

pub fn build(input: &LandIn, parts: &mut Parts) -> LandOut {
    let big = 40.0;
    let fine = 10.0;
    let sub = 4usize;
    let margin = 440.0;
    let near_reach = 120.0;
    let line = input.line;
    let mut boxes: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for (i, q) in line.iter().enumerate() {
        if input.hidden[i] {
            continue;
        }
        boxes.entry(((q[0] / BOX).floor() as i64, (q[1] / BOX).floor() as i64)).or_default().push(i);
    }
    let polygon = |list: &[[f64; 2]]| -> Vec<[f64; 2]> { list.iter().map(|p| input.frame.to_game(p[0], p[1])).collect() };
    let paddock = input.paddock.map(|p| polygon(&[[p[0], p[1]], [p[2], p[1]], [p[2], p[3]], [p[0], p[3]]]));
    let lake_poly = input.lake.as_ref().map(|l| polygon(l));
    // the grid: the road's bounds and a wide margin, on 160 m steps
    let (mut bx0, mut bz0, mut bx1, mut bz1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for q in line {
        bx0 = js::min(bx0, q[0]);
        bz0 = js::min(bz0, q[1]);
        bx1 = js::max(bx1, q[0]);
        bz1 = js::max(bz1, q[1]);
    }
    let x0 = ((bx0 - margin) / 160.0).floor() * 160.0;
    let z0 = ((bz0 - margin) / 160.0).floor() * 160.0;
    let x1 = ((bx1 + margin) / 160.0).ceil() * 160.0;
    let z1 = ((bz1 + margin) / 160.0).ceil() * 160.0;
    let cols = ((x1 - x0) / big) as usize;
    let rows = ((z1 - z0) / big) as usize;
    let vc = cols * sub + 1;
    let vr = rows * sub + 1;
    let plain = -input.start_level * GRID;
    let mut lowest = f64::INFINITY;
    for &h in input.height {
        lowest = js::min(lowest, h);
    }
    let border = lowest + 2.0;
    let most = input.road_half + WIDEN + OUTSIDE + js::max(input.most_runoff, input.pit_reach) + 2.0;
    let mut land = Land {
        i: input,
        boxes,
        fine,
        sub,
        x0,
        z0,
        x1,
        z1,
        cols,
        rows,
        vc,
        vr,
        plain,
        border,
        most,
        lake: None,
        paddock,
        lake_level: 0.0,
        h: vec![f32::NAN; vc * vr],
    };
    // the lake's level comes from the land, its bed from the lake: the level first
    let mut lake_level = None;
    if let Some(lake) = &lake_poly {
        let mut m = f64::INFINITY;
        for p in lake {
            m = js::min(m, land.land(p[0], p[1]));
        }
        let level = js::max(plain + 3.0, m - 0.6);
        lake_level = Some(level);
        land.lake_level = level;
    }
    land.lake = lake_poly;

    // which 40 m cells are cut finer: those near the road, the pit lane or the paddock
    let mut fine_cell = vec![0u8; cols * rows];
    for c in 0..cols {
        for r in 0..rows {
            let x = x0 + (c as f64 + 0.5) * big;
            let z = z0 + (r as f64 + 0.5) * big;
            let mut near = land.paddock.as_ref().is_some_and(|p| in_poly(x, z, p) || to_edge(x, z, p) < big);
            land.around(x, z, near_reach + big, |i| {
                if !near && hypot2(line[i][0] - x, line[i][1] - z) < near_reach + 30.0 {
                    near = true;
                }
            });
            fine_cell[c * rows + r] = near as u8;
        }
    }
    // the triangles of the 10 m lattice, as lattice points
    let mut fine_tris: Vec<[[usize; 2]; 3]> = Vec::new();
    for c in 0..cols {
        for r in 0..rows {
            if land.is_fine(&fine_cell, c as i64, r as i64) {
                for i in 0..sub {
                    for j in 0..sub {
                        let a = c * sub + i;
                        let b = r * sub + j;
                        fine_tris.push([[a, b], [a + 1, b], [a + 1, b + 1]]);
                        fine_tris.push([[a, b], [a + 1, b + 1], [a, b + 1]]);
                    }
                }
            }
        }
    }
    // dig the land down wherever it comes up through the road, its run-off, the pit lane or under the deck
    let mut bound_cache: HashMap<(u64, u64), f64> = HashMap::new();
    let mut dug = 0usize;
    for _pass in 0..25 {
        let mut moved = 0usize;
        for t in &fine_tris {
            let p: Vec<V3> = t.iter().map(|&[a, b]| [x0 + a as f64 * fine, land.vh(a, b), z0 + b as f64 * fine]).collect();
            // a point of the triangle above what it may reach: the corners that make it are brought down to that
            for w in WEIGHTS.iter() {
                let x = p[0][0] * w[0] + p[1][0] * w[1] + p[2][0] * w[2];
                let z = p[0][2] * w[0] + p[1][2] * w[1] + p[2][2] * w[2];
                let y = p[0][1] * w[0] + p[1][1] * w[1] + p[2][1] * w[2];
                let (kx, kz) = (fix(x, 2), fix(z, 2));
                let top = *bound_cache.entry((kx.to_bits(), kz.to_bits())).or_insert_with(|| land.bound(kx, kz));
                if y <= top {
                    continue;
                }
                for (k, &[a, b]) in t.iter().enumerate() {
                    if w[k] > 0.0 && (land.h[a * vr + b] as f64) > top - 0.05 {
                        land.h[a * vr + b] = (top - 0.05) as f32;
                    }
                }
                moved += 1;
            }
        }
        dug += moved;
        if moved == 0 {
            break;
        }
    }
    // over the tunnel the land stays above its shell, and what of it would still reach into the tunnel (by its
    // portals, where the land comes down to the road) is left out: the portals' walls stand there
    if input.tunnel {
        for a in 0..vc {
            for b in 0..vr {
                let k = a * vr + b;
                if land.h[k].is_nan() {
                    continue;
                }
                let x = x0 + a as f64 * fine;
                let z = z0 + b as f64 * fine;
                let mut y: Option<f64> = None;
                land.around(x, z, most + 10.0, |i| {
                    if input.on_tunnel[i]
                        && hypot2(line[i][0] - x, line[i][1] - z) <= input.section[i].w(1.0) + 9.0
                        && (y.is_none() || input.height[i] > y.unwrap())
                    {
                        y = Some(input.height[i]);
                    }
                });
                if let Some(y) = y {
                    if land.clear_of(x, z) {
                        land.h[k] = js::max(land.h[k] as f64, y + ROOF + 2.5) as f32;
                    }
                }
            }
        }
    }
    let mut holes: HashSet<usize> = HashSet::new();
    if input.tunnel {
        for (nth, t) in fine_tris.iter().enumerate() {
            let p: Vec<V3> = t.iter().map(|&[a, b]| [x0 + a as f64 * fine, land.vh(a, b), z0 + b as f64 * fine]).collect();
            for w in WEIGHTS.iter() {
                let x = p[0][0] * w[0] + p[1][0] * w[1] + p[2][0] * w[2];
                let z = p[0][2] * w[0] + p[1][2] * w[1] + p[2][2] * w[2];
                let y = p[0][1] * w[0] + p[1][1] * w[1] + p[2][1] * w[2];
                if let Some(road) = land.in_bore(x, z) {
                    if y > road - 0.5 && y < road + ROOF + 2.0 {
                        holes.insert(nth);
                        break;
                    }
                }
            }
        }
    }
    // the fine triangles, then the coarse cells fanned from their middle
    for (nth, t) in fine_tris.iter().enumerate() {
        if holes.contains(&nth) {
            continue;
        }
        let p: Vec<V3> = t.iter().map(|&[a, b]| land.lattice(a, b)).collect();
        ground(&land, parts, p[0], p[1], p[2]);
    }
    let mut centres: HashMap<usize, (V3, Vec<[usize; 2]>)> = HashMap::new();
    for c in 0..cols {
        for r in 0..rows {
            if land.is_fine(&fine_cell, c as i64, r as i64) {
                continue;
            }
            // the coarse cell's outline, anticlockwise seen from above, with every lattice point its fine neighbours use
            let a0 = (c * sub) as i64;
            let b0 = (r * sub) as i64;
            let mut ring: Vec<[i64; 2]> = Vec::new();
            let mut edge = |neighbour: bool, from: [i64; 2], step: [i64; 2]| {
                for k in 0..sub as i64 {
                    if k == 0 || neighbour {
                        ring.push([from[0] + step[0] * k, from[1] + step[1] * k]);
                    }
                }
            };
            let (ci, ri) = (c as i64, r as i64);
            edge(land.is_fine(&fine_cell, ci, ri - 1), [a0, b0], [1, 0]);
            edge(land.is_fine(&fine_cell, ci + 1, ri), [a0 + sub as i64, b0], [0, 1]);
            edge(land.is_fine(&fine_cell, ci, ri + 1), [a0 + sub as i64, b0 + sub as i64], [-1, 0]);
            edge(land.is_fine(&fine_cell, ci - 1, ri), [a0, b0 + sub as i64], [0, -1]);
            let ring: Vec<[usize; 2]> = ring.iter().map(|p| [p[0] as usize, p[1] as usize]).collect();
            let mx = x0 + (c as f64 + 0.5) * big;
            let mz = z0 + (r as f64 + 0.5) * big;
            let m = [mx, land.height_at(mx, mz), mz];
            for k in 0..ring.len() {
                let p = land.lattice(ring[k][0], ring[k][1]);
                let q = land.lattice(ring[(k + 1) % ring.len()][0], ring[(k + 1) % ring.len()][1]);
                ground(&land, parts, m, p, q);
            }
            centres.insert(c * rows + r, (m, ring));
        }
    }
    // the heights of the lattice as drawn, for apex-town.js: the coarse cells' points from their fans
    let mut out = vec![0.0f64; vc * vr];
    for a in 0..vc {
        for b in 0..vr {
            let c = (cols - 1).min(a / sub);
            let r = (rows - 1).min(b / sub);
            let k = a * vr + b;
            let hk = land.h[k];
            let h;
            if !hk.is_nan() && (land.is_fine(&fine_cell, c as i64, r as i64) || a % sub == 0 || b % sub == 0) {
                h = hk as f64;
            } else {
                let x = x0 + a as f64 * fine;
                let z = z0 + b as f64 * fine;
                let centre = centres.get(&(c * rows + r));
                let mut hh = match centre {
                    Some((m, _)) => m[1],
                    None => land.height_at(x, z),
                };
                if let Some((m, ring)) = centre {
                    // the fan triangle the point is in
                    for i in 0..ring.len() {
                        let p = land.lattice(ring[i][0], ring[i][1]);
                        let q = land.lattice(ring[(i + 1) % ring.len()][0], ring[(i + 1) % ring.len()][1]);
                        let cross = |u: V3, v: V3, w: V3| (v[0] - u[0]) * (w[2] - u[2]) - (v[2] - u[2]) * (w[0] - u[0]);
                        let xx = [x, 0.0, z];
                        let all = cross(*m, p, q);
                        let wm = cross(xx, p, q) / all;
                        let wp = cross(*m, xx, q) / all;
                        let wq = 1.0 - wm - wp;
                        if wm >= -1e-6 && wp >= -1e-6 && wq >= -1e-6 {
                            hh = wm * m[1] + wp * p[1] + wq * q[1];
                        }
                    }
                }
                h = hh;
            }
            out[k] = fix(h, 2);
        }
    }
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for &v in &out {
        lo = js::min(lo, v);
        hi = js::max(hi, v);
    }
    let terrain = obj(vec![
        ("x0", n(x0)),
        ("z0", n(z0)),
        ("step", n(fine)),
        ("cols", n(vc as f64)),
        ("rows", n(vr as f64)),
        ("border", n(fix(border, 2))),
        ("h", nums(&out)),
    ]);
    println!(
        "Land: {} x {} cells of 40 m, {} fine triangles ({} dug under the road), heights {} to {} m{}",
        cols,
        rows,
        fine_tris.len(),
        dug,
        js::to_fixed(lo, 0),
        js::to_fixed(hi, 0),
        match lake_level {
            Some(l) => format!(", lake at {} m", js::to_fixed(l, 1)),
            None => String::new(),
        }
    );
    LandOut { terrain, lake_level }
}
