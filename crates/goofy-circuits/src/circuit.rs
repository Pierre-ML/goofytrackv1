//! Builds a circuit of `circuits.rs` from its real line (tools/make_circuit.js):
//!
//!   tracks/<circuit>/<circuit>.glb    the drivable circuit as custom track parts (road ribbon with kerbs and
//!                                     barriers, start line, checkpoint and finish gates)
//!   tracks/<circuit>/<circuit>.json   where everything goes (tiles, gates, the centreline with its heights)
//!                                     and the surroundings in the circuit's frame (building footprints,
//!                                     streets, water, railway, parks, woods, landmarks, the relief),
//!                                     from which apex-town.js draws them
//!
//! The line is either a lap on real streets (maps/<circuit>_osm.json, made from OpenStreetMap by `osm`) or a
//! surveyed racing line (cfg.line, longitudes and latitudes, or metres for a circuit drawn by hand). It is rounded,
//! then relaxed just enough for a 15 m road with a barrier on each side. Heights come from
//! maps/<circuit>_heights.json when the circuit has one (`heights`), else the road is level.

use crate::circuits::{self, Cfg};
use crate::glb;
use crate::js::{self, f, fix, hypot, hypot2, n, nums, obj, s, to_fixed};
use crate::land::{self, Frame, LandIn, Mountain, SpinArea, DECK, ROOF};
use crate::paths::{self, Dirs};
use crate::pit_lane::{self, Pit};
use crate::road::{
    self, along_road, chaikin, circle_at, ease, half_widths, length_of, near, radius_at, resample, sign_or_1, smooth, tangent_at, v3, wrap,
    Parts, Pt, Section, GAP, GRID, KERB, LEVEL, OUTSIDE, SPACING, V3, WALL, WALL_H, WIDEN,
};
use anyhow::{anyhow, bail, Result};
use serde_json::{Map, Value};
use std::collections::HashSet;
use std::f64::consts::PI;

// ------------------------------------------------------------------ the line's file

struct Bridge {
    high: [f64; 2],
    zone_high: [f64; 2],
    zone_low: [f64; 2],
}

struct PitCfg {
    from: f64,
    to: f64,
    taper: f64,
    side: f64,
    offset: f64,
    half: f64,
}

/// What a hand-drawn line comes with (tools/forest_design.js): everything but the points.
#[derive(Default)]
struct LineFile {
    metres: Option<Vec<[f64; 2]>>,
    lon_lat: Option<Vec<[f64; 2]>>,
    runoffs: Vec<[f64; 4]>,
    verge: Option<f64>,
    verges: Vec<[f64; 4]>,
    heights: Option<Vec<f64>>,
    bridge: Option<Bridge>,
    spins: Vec<[f64; 2]>,
    tunnel: Option<[f64; 2]>,
    pit: Option<PitCfg>,
    paddock: Option<[f64; 4]>,
    mountains: Vec<Mountain>,
    grid: Option<Value>,
}

pub(crate) fn pts2(v: &Value) -> Vec<[f64; 2]> {
    v.as_array().map(|a| a.iter().map(|p| [f(&p[0]), f(&p[1])]).collect()).unwrap_or_default()
}

fn arr<const N: usize>(v: &Value) -> [f64; N] {
    let mut out = [0.0; N];
    for (k, o) in out.iter_mut().enumerate() {
        *o = f(&v[k]);
    }
    out
}

impl LineFile {
    fn parse(v: &Value) -> LineFile {
        let list = |key: &str| -> Vec<[f64; 4]> { v[key].as_array().map(|a| a.iter().map(arr::<4>).collect()).unwrap_or_default() };
        LineFile {
            metres: v.get("metres").filter(|x| !x.is_null()).map(pts2),
            lon_lat: v.get("lonLat").filter(|x| !x.is_null()).map(pts2),
            runoffs: list("runoffs"),
            verge: v.get("verge").filter(|x| !x.is_null()).map(f),
            verges: list("verges"),
            heights: v.get("heights").filter(|x| !x.is_null()).map(|a| a.as_array().unwrap().iter().map(f).collect()),
            bridge: v.get("bridge").filter(|x| !x.is_null()).map(|b| Bridge {
                high: arr(&b["high"]),
                zone_high: arr(&b["zone"]["high"]),
                zone_low: arr(&b["zone"]["low"]),
            }),
            spins: v["spins"].as_array().map(|a| a.iter().map(arr::<2>).collect()).unwrap_or_default(),
            tunnel: v.get("tunnel").filter(|x| !x.is_null()).map(arr::<2>),
            pit: v.get("pit").filter(|x| !x.is_null()).map(|p| PitCfg {
                from: f(&p["from"]),
                to: f(&p["to"]),
                taper: f(&p["taper"]),
                side: f(&p["side"]),
                offset: f(&p["offset"]),
                half: f(&p["half"]),
            }),
            paddock: v.get("paddock").filter(|x| !x.is_null()).map(arr::<4>),
            mountains: v["mountains"]
                .as_array()
                .map(|a| a.iter().map(|m| Mountain { at: arr(&m["at"]), height: f(&m["height"]), radius: f(&m["radius"]) }).collect())
                .unwrap_or_default(),
            grid: v.get("grid").filter(|x| !x.is_null()).cloned(),
        }
    }
}

/// What `osm` made of the map: the lap on the streets and what surrounds it.
struct Town {
    buildings: Vec<Value>,
    streets: Vec<Value>,
    water: Vec<Value>,
    rails: Vec<Vec<[f64; 2]>>,
    parks: Vec<Vec<[f64; 2]>>,
    woods: Vec<Vec<[f64; 2]>>,
    landmarks: Vec<(String, Value)>,
    lap: Vec<[f64; 2]>,
    source: Option<Value>,
}

impl Town {
    fn parse(v: &Value) -> Town {
        let list = |key: &str| -> Vec<Value> { v[key].as_array().cloned().unwrap_or_default() };
        let rings = |key: &str| -> Vec<Vec<[f64; 2]>> { v[key].as_array().map(|a| a.iter().map(pts2).collect()).unwrap_or_default() };
        Town {
            buildings: list("buildings"),
            streets: list("streets"),
            water: list("water"),
            rails: rings("rails"),
            parks: rings("parks"),
            woods: rings("woods"),
            landmarks: v["landmarks"].as_object().map(|m| m.iter().map(|(k, x)| (k.clone(), x.clone())).collect()).unwrap_or_default(),
            lap: pts2(&v["lap"]),
            source: v.get("source").cloned(),
        }
    }
    fn empty() -> Town {
        Town::parse(&Value::Null)
    }
}

// ------------------------------------------------------------------ the builder's settings

struct Ctx {
    n_gps: f64,
    design: bool,
    verge: f64,
    road_half: f64,
    min_radius: f64,
    reach: f64,
    lf: LineFile,
}

fn in_u(u: f64, from: f64, to: f64) -> bool {
    if from <= to {
        u >= from && u <= to
    } else {
        u >= from || u <= to
    }
}

impl Ctx {
    fn gps_index(&self, u: f64) -> f64 {
        u % self.n_gps // START_GPS is 0
    }
    fn since_u(&self, u: f64, from: f64) -> f64 {
        wrap(u - from, self.n_gps)
    }
    fn fade_u(&self, u: f64, from: f64, to: f64) -> f64 {
        ease(js::min(1.0, self.since_u(u, from) / 6.0)) * ease(js::min(1.0, self.since_u(to, u) / 6.0)) // in and out over 6 points
    }
    /// width of the gravel trap beyond the kerb at a point of the line, [left, right]
    fn sand_at(&self, u: f64) -> [f64; 2] {
        let mut out = [0.0, 0.0];
        for &[from, to, side, width] in &self.lf.runoffs {
            if in_u(u, from, to) {
                let k = if side < 0.0 { 0 } else { 1 };
                out[k] = js::max(out[k], width * self.fade_u(u, from, to));
            }
        }
        out
    }
    /// The two roads at the crossing of a figure of eight pass over each other: they never need room from each other
    fn crossing(&self, u: f64, v: f64) -> bool {
        match &self.lf.bridge {
            None => false,
            Some(b) => {
                (in_u(u, b.zone_high[0], b.zone_high[1]) && in_u(v, b.zone_low[0], b.zone_low[1]))
                    || (in_u(v, b.zone_high[0], b.zone_high[1]) && in_u(u, b.zone_low[0], b.zone_low[1]))
            }
        }
    }
    /// the line through a spin is not road: it needs no room
    fn in_spin(&self, u: f64) -> bool {
        self.lf.spins.iter().any(|&[from, to]| in_u(self.gps_index(u), from - 1.0, to + 1.0))
    }

    /// Room between the kerb and the barrier, [left, right]: the grass verge, wider where there is a gravel trap,
    /// narrower on the inside of the tight corners, where the barrier would fold over itself
    fn runoffs(&self, pts: &[Pt], widths: &[[f64; 2]]) -> Vec<[f64; 2]> {
        if !self.design {
            return pts.iter().map(|q| self.sand_at(self.gps_index(q[2]))).collect();
        }
        let nn = pts.len();
        let r: Vec<f64> = (0..nn).map(|i| radius_at(pts, i, 4)).collect();
        let tangent = |i: usize| -> [f64; 2] {
            let a = pts[(i + nn - 2) % nn];
            let b = pts[(i + 2) % nn];
            let l = hypot2(b[0] - a[0], b[1] - a[1]);
            let l = if l == 0.0 { 1.0 } else { l };
            [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
        };
        let mut out: Vec<[f64; 2]> = pts
            .iter()
            .enumerate()
            .map(|(i, q)| {
                let u = self.gps_index(q[2]);
                let mut v = [self.verge, self.verge];
                let sand = self.sand_at(u);
                for &[from, to, side, width] in &self.lf.verges {
                    if in_u(u, from, to) {
                        let fd = self.fade_u(u, from, to);
                        let sides: Vec<usize> = if side != 0.0 { vec![if side < 0.0 { 0 } else { 1 }] } else { vec![0, 1] };
                        for sd in sides {
                            v[sd] += (width - v[sd]) * fd;
                        }
                    }
                }
                for sd in 0..2 {
                    if sand[sd] > 0.0 {
                        v[sd] = js::max(v[sd], sand[sd] + 3.0 * js::min(1.0, sand[sd] / 3.0));
                    }
                }
                let mut m = f64::INFINITY;
                for o in -6i64..=6 {
                    m = js::min(m, r[((i as i64 + o + nn as i64) % nn as i64) as usize]);
                }
                let a = tangent((i + nn - 5) % nn);
                let b = tangent((i + 5) % nn);
                let inside = if a[0] * b[1] - a[1] * b[0] > 0.0 { 1 } else { 0 }; // turning right: the inside is on the right
                v[inside] = js::min(v[inside], js::max(0.5, 0.7 * m - widths[i][inside] - OUTSIDE));
                v
            })
            .collect();
        for _ in 0..3 {
            let prev = out.clone();
            for i in 0..nn {
                for k in 0..2 {
                    out[i][k] = js::min(
                        prev[i][k],
                        (prev[(i + nn - 2) % nn][k] + prev[(i + nn - 1) % nn][k] + prev[i][k] + prev[(i + 1) % nn][k] + prev[(i + 2) % nn][k]) / 5.0,
                    );
                }
            }
        }
        out
    }

    /// A corner tighter than min_radius is inflated around its centre: every point of it closer to the centre than
    /// the wanted radius is pushed out to it, with a smooth blend into the road on either side.
    fn widen(&self, pts: &mut [Pt], pinned: &dyn Fn(usize) -> f64) -> usize {
        let nn = pts.len();
        let radius: Vec<f64> = (0..nn).map(|i| radius_at(pts, i, 3)).collect();
        let mut worst: i64 = -1;
        for i in 0..nn {
            if radius[i] < self.min_radius + 0.3 && !self.in_spin(pts[i][2]) && (worst < 0 || radius[i] < radius[worst as usize]) {
                worst = i as i64;
            }
        }
        if worst < 0 {
            return 0;
        }
        let ni = nn as i64;
        let (mut from, mut to) = (worst, worst); // the whole corner
        while to - from < 40 && radius[((from - 1 + ni) % ni) as usize] < self.min_radius + 4.0 {
            from -= 1;
        }
        while to - from < 80 && radius[((to + 1) % ni) as usize] < self.min_radius + 4.0 {
            to += 1;
        }
        let mid = js::math_round((from + to) as f64 / 2.0) as i64;
        let reach = js::max(3.0, js::math_round((to - from) as f64 / 2.0)) as usize;
        let Some(centre) = circle_at(pts, ((mid + ni) % ni) as usize, reach) else { return 0 };
        let r = self.min_radius + 1.5;
        let blend = 10i64;
        for j in from - blend..=to + blend {
            let k = ((j + ni) % ni) as usize;
            let p = pts[k];
            let dx = p[0] - centre[0];
            let dz = p[1] - centre[1];
            let d = hypot2(dx, dz);
            let d = if d == 0.0 { 1.0 } else { d };
            if d >= r {
                continue;
            }
            let shape = if j < from {
                0.5 - 0.5 * js::cos((j - from + blend) as f64 / blend as f64 * PI)
            } else if j > to {
                0.5 - 0.5 * js::cos((to + blend - j) as f64 / blend as f64 * PI)
            } else {
                1.0
            };
            let w = shape * pinned(k);
            pts[k] = [p[0] + dx / d * (r - d) * w * 0.5, p[1] + dz / d * (r - d) * w * 0.5, p[2]];
        }
        for _pass in 0..2 {
            for j in from - blend..=to + blend {
                // iron out the seams
                let k = ((j + ni) % ni) as usize;
                let a = pts[(k + nn - 1) % nn];
                let b = pts[(k + 1) % nn];
                let w = 0.25 * pinned(k);
                pts[k] = [pts[k][0] * (1.0 - w) + (a[0] + b[0]) * w / 2.0, pts[k][1] * (1.0 - w) + (a[1] + b[1]) * w / 2.0, pts[k][2]];
            }
        }
        1
    }

    /// The line is relaxed until the barriers of any two stretches are GAP apart and every corner is at least
    /// min_radius wide; both rules are applied together.
    fn relax(&self, mut pts: Vec<Pt>, pinned: &dyn Fn(usize) -> f64) -> Result<(Vec<Pt>, usize)> {
        for pass in 0..3000 {
            let nn = pts.len();
            let widths = half_widths(&pts, self.road_half);
            let room = if self.design { self.runoffs(&pts, &widths) } else { Vec::new() };
            let wall = |i: usize, j: usize| -> f64 {
                // back of the barrier of i, on the side that faces j
                let a = pts[(i + nn - 1) % nn];
                let b = pts[(i + 1) % nn];
                let c = pts[j];
                let side = (b[0] - a[0]) * (c[1] - pts[i][1]) - (b[1] - a[1]) * (c[0] - pts[i][0]); // > 0: j is on the right
                let k = if side > 0.0 { 1 } else { 0 };
                widths[i][k] + OUTSIDE + if self.design { room[i][k] } else { 0.0 }
            };
            let mut mv = vec![[0.0f64; 2]; nn];
            let mut busy = 0usize;
            for i in 0..nn {
                for j in i + 1..nn {
                    if along_road(i, j, nn) < 80.0 {
                        continue;
                    }
                    let dx = pts[j][0] - pts[i][0];
                    let dz = pts[j][1] - pts[i][1];
                    if dx.abs() > self.reach
                        || dz.abs() > self.reach
                        || self.crossing(pts[i][2], pts[j][2])
                        || self.in_spin(pts[i][2])
                        || self.in_spin(pts[j][2])
                    {
                        continue;
                    }
                    let need = wall(i, j) + wall(j, i) + GAP;
                    let dist = hypot2(dx, dz);
                    if dist >= need + 0.5 || dist == 0.0 {
                        continue;
                    }
                    let push = (need + 0.5 - dist) * 0.2;
                    mv[i][0] -= dx / dist * push;
                    mv[i][1] -= dz / dist * push;
                    mv[j][0] += dx / dist * push;
                    mv[j][1] += dz / dist * push;
                    busy += 1;
                }
            }
            if busy > 0 {
                // spread the displacement to the neighbours so the line stays smooth
                let mut spread = mv;
                for _ in 0..6 {
                    let old = spread.clone();
                    for i in 0..nn {
                        let p = old[(i + nn - 1) % nn];
                        let q = old[(i + 1) % nn];
                        let m = old[i];
                        spread[i] = [(p[0] + 2.0 * m[0] + q[0]) / 4.0, (p[1] + 2.0 * m[1] + q[1]) / 4.0];
                    }
                }
                for m in spread.iter_mut() {
                    *m = [m[0] * 3.0, m[1] * 3.0];
                }
                pts = pts
                    .iter()
                    .enumerate()
                    .map(|(i, q)| {
                        let l = hypot2(spread[i][0], spread[i][1]);
                        let k = (if l > 1.0 { 1.0 / l } else { 1.0 }) * pinned(i);
                        [q[0] + spread[i][0] * k, q[1] + spread[i][1] * k, q[2]]
                    })
                    .collect(); // at most 1 m per pass
            }
            busy += self.widen(&mut pts, pinned);
            if busy == 0 {
                return Ok((pts, pass));
            }
            if pass % 25 == 24 {
                pts = resample(&pts, SPACING);
            }
        }
        bail!("The road could not be given enough room")
    }
}

/// A gate: where it goes on the 5 m grid, and what the road is like there.
#[derive(Clone, Debug, Default)]
pub(crate) struct Gate {
    pub index: usize,
    pub gx: f64,
    pub gz: f64,
    pub rotation: f64,
    pub straightness: Option<f64>,
    pub clear: f64,
    pub slope: f64,
    pub score: f64,
    pub y: f64,
}

/// how far the fourth corner of a quad stands off the plane of the other three, in metres
fn fold(a: V3, b: V3, c: V3, d: V3) -> f64 {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let nn = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    let l = hypot(&nn);
    ((d[0] - a[0]) * nn[0] + (d[1] - a[1]) * nn[1] + (d[2] - a[2]) * nn[2]).abs() / if l == 0.0 { 1.0 } else { l }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn strip(parts: &mut Parts, mesh: &str, material: &str, a: &Section, b: &Section, u0: &dyn Fn(&Section) -> f64, y0: f64, u1: &dyn Fn(&Section) -> f64, y1: f64, towards: V3) {
    parts.quad(mesh, material, a.at(u0(a), y0), a.at(u1(a), y1), b.at(u1(b), y1), b.at(u0(b), y0), towards);
}

/// A box standing on the road's frame: centre (x, z), along t and across n, half sizes, from y0 to y1
#[allow(clippy::too_many_arguments)]
fn pillar(parts: &mut Parts, mesh: &str, material: &str, x: f64, z: f64, t: [f64; 2], nn: V3, along: f64, across: f64, y0: f64, y1: f64) {
    let p = |u: f64, v: f64, y: f64| -> V3 { [x + t[0] * u + nn[0] * v, y, z + t[1] * u + nn[2] * v] };
    let sides: [(f64, f64, f64, f64, V3); 4] = [
        (-along, -across, along, -across, [-nn[0], 0.0, -nn[2]]),
        (-along, across, along, across, [nn[0], 0.0, nn[2]]),
        (-along, -across, -along, across, [-t[0], 0.0, -t[1]]),
        (along, -across, along, across, [t[0], 0.0, t[1]]),
    ];
    for (u0, v0, u1, v1, o) in sides {
        parts.quad(mesh, material, p(u0, v0, y0), p(u1, v1, y0), p(u1, v1, y1), p(u0, v0, y1), o);
    }
}

fn game_list(frame: &Frame, list: &[[f64; 2]]) -> Value {
    Value::Array(list.iter().map(|p| nums(&frame.to_game(p[0], p[1]).map(round1))).collect())
}

pub(crate) fn round1(v: f64) -> f64 {
    fix(v, 1)
}

const SPIN_HALF: f64 = 12.0;
const SLAB: f64 = 0.5;

/// What a circuit's build said and made, for the callers that want more than the files.
pub struct Built {
    pub glb: Vec<u8>,
    pub json: String,
}

/// `circuit <name>`: builds the circuit and writes its files. With `points_only` (`--points`) only the lap's points
/// are written, for `heights`.
pub fn run(key: &str, dirs: &Dirs, points_only: bool) -> Result<()> {
    let cfg = circuits::get(key).ok_or_else(|| anyhow!("Usage: goofy-circuits circuit <circuit> [--points]   ({})", circuits::keys().join(", ")))?;
    if cfg.stunt {
        bail!("{key} is a stunt track: use `goofy-circuits stunt`");
    }
    match build(cfg, dirs, points_only)? {
        None => Ok(()),
        Some(built) => {
            let out = dirs.track_dir(key);
            paths::write(&out.join(format!("{key}.glb")), &built.glb)?;
            paths::write(&out.join(format!("{key}.json")), built.json.as_bytes())?;
            println!("Written to {}", out.display());
            Ok(())
        }
    }
}

/// Builds a circuit without writing it (None for `--points`, which writes its file itself).
pub fn build(cfg: &'static Cfg, dirs: &Dirs, points_only: bool) -> Result<Option<Built>> {
    let key = cfg.key;
    let name = cfg.mesh; // prefix of the model's meshes: <name>Road, <name>Start...
    let road_half = cfg.road_half.unwrap_or(7.5); // half width of the asphalt
    let min_radius = cfg.min_radius.unwrap_or(18.0); // tightest corner allowed at the centreline
    let max_grade = cfg.max_grade.unwrap_or(0.09); // steepest slope of the road
    let height_scale = cfg.height_scale.unwrap_or(1.0);
    let [lanes_cfg, steps_cfg] = cfg.facets.unwrap_or([8, 3]);
    let k_tot = road_half + KERB;
    let w_back = k_tot + WALL;

    let osm_file = dirs.map_in(&format!("{key}_osm.json"));
    let town_json = if osm_file.exists() { Some(paths::read_json(&osm_file)?) } else { None };
    let town = town_json.as_ref().map(Town::parse).unwrap_or_else(Town::empty);
    let origin_cfg = cfg.origin;
    let line_json = match cfg.line {
        Some(file) => Some(paths::read_json(&dirs.map_in(file))?),
        None => None,
    };
    let lf = line_json.as_ref().map(LineFile::parse).unwrap_or_default();
    // the lap as longitudes and latitudes, starting at the start line: a surveyed line (turned so that it starts
    // nearest to cfg.startLonLat) or the lap found on the streets
    let raw_lap: Vec<[f64; 2]> = if cfg.line.is_none() {
        town.lap.clone()
    } else {
        let m_deg = PI / 180.0 * 6371000.0;
        let mut pts: Vec<[f64; 2]> = match &lf.metres {
            Some(m) => m
                .iter()
                .map(|&[x, z]| [origin_cfg[0] + x / (m_deg * js::cos(origin_cfg[1] * PI / 180.0)), origin_cfg[1] - z / m_deg])
                .collect(),
            None => lf.lon_lat.clone().ok_or_else(|| anyhow!("{}: no line", cfg.line.unwrap()))?,
        };
        let start = cfg.start_lon_lat.unwrap_or([0.0, 0.0]);
        let d = |a: [f64; 2], b: [f64; 2]| hypot2((a[0] - b[0]) * js::cos(b[1] * PI / 180.0), a[1] - b[1]);
        if d(pts[0], pts[pts.len() - 1]) < 1e-6 {
            pts.pop();
        }
        let mut first = 0;
        for (i, p) in pts.iter().enumerate() {
            if d(*p, start) < d(pts[first], start) {
                first = i;
            }
        }
        let mut turned = pts[first..].to_vec();
        turned.extend_from_slice(&pts[..first]);
        turned
    };
    // The streets' line has a point at every crossing and bend, at any distance: one every 15 m first, so that
    // positions along the lap (below, as indices of that line) mean distances
    let lon_lat: Vec<[f64; 2]> = {
        let mut out = Vec::new();
        for (i, a) in raw_lap.iter().enumerate() {
            let b = raw_lap[(i + 1) % raw_lap.len()];
            let d = hypot2(
                (b[0] - a[0]) * cfg.lon_metres.unwrap_or(111200.0 * js::cos(origin_cfg[1] * PI / 180.0)),
                (b[1] - a[1]) * 111200.0,
            );
            let nn = js::max(1.0, js::math_round(d / 15.0)) as usize;
            for k in 0..nn {
                out.push([a[0] + (b[0] - a[0]) * k as f64 / nn as f64, a[1] + (b[1] - a[1]) * k as f64 / nn as f64]);
            }
        }
        out
    };
    // Height of the road at each of these points, above the lowest one (`heights`); level without the file
    let heights_file = dirs.map_in(&format!("{key}_heights.json"));
    let surveyed = if heights_file.exists() { Some(paths::read_json(&heights_file)?) } else { None };
    let surveyed_lap: Option<Vec<f64>> = surveyed.as_ref().map(|s| s["lap"].as_array().map(|a| a.iter().map(f).collect()).unwrap_or_default());
    if let Some(l) = &surveyed_lap {
        if l.len() != lon_lat.len() {
            bail!("{key}_heights.json was made for another line: run `goofy-circuits heights` again");
        }
    }
    let design = lf.verge.is_some();
    if let Some(h) = &lf.heights {
        if h.len() != lon_lat.len() {
            bail!("{}: one height per point of the line is needed", cfg.line.unwrap());
        }
    }
    let n_gps = lon_lat.len() as f64;
    let profile: Vec<[f64; 2]> = if let Some(h) = &lf.heights {
        let mut p: Vec<[f64; 2]> = h.iter().enumerate().map(|(i, &h)| [i as f64, h]).collect();
        p.push([n_gps, h[0]]);
        p
    } else if let Some(l) = &surveyed_lap {
        let mut p: Vec<[f64; 2]> = l.iter().enumerate().map(|(i, &h)| [i as f64, h]).collect();
        p.push([n_gps, l[0]]);
        p
    } else {
        vec![[0.0, 0.0], [n_gps, 0.0]]
    };
    if points_only {
        let v = obj(vec![("origin", nums(&origin_cfg)), ("lap", Value::Array(lon_lat.iter().map(|p| nums(p)).collect()))]);
        paths::write(&dirs.map_out(&format!("{key}_points.json")), js::stringify(&v))?;
        println!("{} points written for `goofy-circuits heights`", lon_lat.len());
        return Ok(None);
    }
    // Where the checkpoints may go (ranges of that line), in lap order: one on each side of the ring
    let gate_ranges: Vec<[f64; 2]> = match cfg.gates {
        Some(g) => g.iter().map(|r| [r[0] * n_gps, r[1] * n_gps]).collect(),
        None => [[0.14, 0.30], [0.36, 0.52], [0.56, 0.72], [0.78, 0.92]].iter().map(|r| [r[0] * n_gps, r[1] * n_gps]).collect(),
    };

    let verge = lf.verge.unwrap_or(0.0);
    let mut most_runoff = verge;
    for r in &lf.runoffs {
        most_runoff = js::max(most_runoff, r[3] + 3.0);
    }
    for v in &lf.verges {
        most_runoff = js::max(most_runoff, v[3]);
    }
    let reach = if design { 2.0 * (road_half + WIDEN + OUTSIDE + most_runoff) + GAP } else { 40.0 }; // stretches further apart than this are not looked at
    let ctx = Ctx { n_gps, design, verge, road_half, min_radius, reach, lf };
    let lf = &ctx.lf;

    // ------------------------------------------------------------------ the GPS line, in metres
    let to_metres = |p: &[f64; 2]| -> [f64; 2] {
        [
            (p[0] - origin_cfg[0]) * PI / 180.0 * 6371000.0 * js::cos(origin_cfg[1] * PI / 180.0),
            -(p[1] - origin_cfg[1]) * PI / 180.0 * 6371000.0,
        ]
    };
    // [x, z, u]: u is the position along the GPS line, counted from the start line (so it only wraps there)
    let mut line: Vec<Pt> = lon_lat
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let m = to_metres(p);
            [m[0], m[1], wrap(i as f64, n_gps)]
        })
        .collect();
    // The points are 15 m apart: their corners are rounded first, then the line is resampled finely
    for _ in 0..3 {
        line = chaikin(&line, n_gps);
    }
    // street corners are right angles: opened up into bends that can be raced
    line = smooth(resample(&line, SPACING), cfg.smoothing.map(|v| v as usize).unwrap_or(80), n_gps);

    // ------------------------------------------------------------------ room for the road
    let (relaxed_pts, passes) = ctx.relax(line, &|_| 1.0)?;
    line = resample(&relaxed_pts, SPACING);
    println!("Relaxed in {} passes", passes);

    // ------------------------------------------------------------------ into the game's frame: the start line at the origin, the road leaving it towards -z
    let mut start_index = 0;
    for (i, q) in line.iter().enumerate() {
        if near(q[2], 0.0, n_gps).abs() < near(line[start_index][2], 0.0, n_gps).abs() {
            start_index = i;
        }
    }
    line.rotate_left(start_index);
    let t0 = tangent_at(&line, 0, 8);
    let angle = js::atan2(-1.0, 0.0) - js::atan2(t0[1], t0[0]); // turns t0 into (0, -1)
    let cos_a = js::cos(angle);
    let sin_a = js::sin(angle);
    let origin = [line[0][0], line[0][1]];
    let frame = Frame { origin, cos_a, sin_a };
    line = line
        .iter()
        .map(|q| {
            let g = frame.to_game(q[0], q[1]);
            [g[0], g[1], q[2]]
        })
        .collect();
    println!("Real north is {} degrees from the game's -z", to_fixed(angle * 180.0 / PI, 1));

    // ------------------------------------------------------------------ gates
    // Gates are separate parts, placed on the 5 m grid and turned by quarter turns only: they go where the road
    // runs close to a grid axis, away from any other stretch of road. The road is then moved by a few metres so
    // that it runs exactly through them.
    let profile_at = |g: f64| -> f64 {
        // PROFILE covers one lap from its first key
        let gg = if g < profile[0][0] { g + n_gps } else { g };
        for k in 0..profile.len() - 1 {
            let [a, ha] = profile[k];
            let [b, hb] = profile[k + 1];
            if gg >= a && gg <= b {
                return ha + (hb - ha) * (gg - a) / (b - a);
            }
        }
        0.0
    };
    let in_range = |u: f64, r: [f64; 2]| -> bool {
        let g = ctx.gps_index(u);
        if r[0] <= r[1] {
            g >= r[0] && g <= r[1]
        } else {
            g >= r[0] || g <= r[1]
        }
    };
    let gate_spot = |line: &[Pt], index: usize| -> Gate {
        let nn = line.len();
        let q = line[index];
        let t = tangent_at(line, index, 4);
        let mut clear = f64::INFINITY;
        for (j, lj) in line.iter().enumerate().take(nn) {
            if along_road(j, index, nn) > 60.0 && !ctx.crossing(lj[2], q[2]) {
                clear = js::min(clear, hypot2(lj[0] - q[0], lj[1] - q[1]));
            }
        }
        // straight for 15 m either side?
        let t1 = tangent_at(line, (index + 5) % nn, 2);
        let t2 = tangent_at(line, (index + nn - 5) % nn, 2);
        let axis = if t[1].abs() > t[0].abs() { 0 } else { 1 };
        let mut straightness = f64::INFINITY;
        for v in [t, t1, t2] {
            straightness = js::min(straightness, v[if axis == 0 { 1 } else { 0 }].abs());
        }
        Gate {
            index,
            gx: js::math_round(q[0] / GRID),
            gz: js::math_round(q[1] / GRID),
            rotation: axis as f64,
            straightness: Some(straightness),
            clear,
            ..Gate::default()
        }
    };
    let nl = line.len();
    let mut checkpoints: Vec<Gate> = Vec::new();
    for r in &gate_ranges {
        let range = [r[0] % n_gps, r[1] % n_gps];
        let mut best: Option<Gate> = None;
        for i in 0..nl {
            if !in_range(line[i][2], range) {
                continue;
            }
            let mut spot = gate_spot(&line, i);
            if spot.clear < if design { 42.0 } else { 36.0 } {
                continue;
            }
            if design {
                let mut sand = false;
                let mut o = -8i64;
                while o <= 8 && !sand {
                    let v = ctx.sand_at(ctx.gps_index(line[((i as i64 + o + nl as i64) % nl as i64) as usize][2]));
                    sand = v[0] > 0.0 || v[1] > 0.0;
                    o += 1;
                }
                if sand {
                    continue; // the gate's posts stand behind the barriers
                }
            }
            spot.slope = (profile_at(ctx.gps_index(line[(i + 3) % nl][2])) - profile_at(ctx.gps_index(line[(i + nl - 3) % nl][2]))).abs() * height_scale
                / (6.0 * SPACING);
            spot.score = js::min(spot.straightness.unwrap(), 0.95) - spot.slope * 2.0; // square enough to the grid, then as level as possible
            if best.as_ref().is_none_or(|b| spot.score > b.score) {
                best = Some(spot);
            }
        }
        match best {
            Some(b) => checkpoints.push(b),
            None => bail!("No room for a checkpoint between GPS points {},{}", js::num(range[0]), js::num(range[1])),
        }
    }
    // 20 m behind the start line (its own cell on the mini-map); on a circuit drawn by hand, 20 m past it, its grid
    // being painted behind the start line (the first time the cars cross it, they have not been round yet)
    let finish_index = if design { js::math_round(20.0 / SPACING) as usize } else { nl - js::math_round(20.0 / SPACING) as usize };
    let mut finish = Gate { index: finish_index, gx: 0.0, gz: if design { -4.0 } else { 4.0 }, rotation: 0.0, straightness: None, ..Gate::default() };
    // move the road onto the gates: a smooth bump of the line around each one
    let all_gates = |checkpoints: &[Gate], finish: &Gate| -> Vec<Gate> {
        let mut v = checkpoints.to_vec();
        v.push(finish.clone());
        v
    };
    for g in all_gates(&checkpoints, &finish) {
        let q = line[g.index];
        let dx = g.gx * GRID - q[0];
        let dz = g.gz * GRID - q[1];
        line = line
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let sd = along_road(i, g.index, nl);
                let w = if sd > 60.0 { 0.0 } else { 0.5 + 0.5 * js::cos(sd / 60.0 * PI) };
                [p[0] + dx * w, p[1] + dz * w, p[2]]
            })
            .collect();
    }
    // and keep the room it needs, without moving the road at the gates and the start
    let mut gate_indices = vec![0usize];
    gate_indices.extend(checkpoints.iter().map(|c| c.index));
    gate_indices.push(finish.index);
    let pinned = |i: usize| -> f64 {
        let mut sd = f64::INFINITY;
        for &g in &gate_indices {
            sd = js::min(sd, along_road(i, g, nl));
        }
        if sd < 25.0 {
            0.0
        } else {
            js::min(1.0, (sd - 25.0) / 30.0)
        }
    };
    let (relaxed_pts, _) = ctx.relax(line, &pinned)?;
    line = relaxed_pts;
    let nl = line.len();
    // indices may have moved with a resample
    for g in checkpoints.iter_mut().chain(std::iter::once(&mut finish)) {
        let mut best = 0;
        for (i, q) in line.iter().enumerate() {
            if hypot2(q[0] - g.gx * GRID, q[1] - g.gz * GRID) < hypot2(line[best][0] - g.gx * GRID, line[best][1] - g.gz * GRID) {
                best = i;
            }
        }
        g.index = best;
    }
    let lap_length = length_of(&line);
    println!("Lap length {} m, {} cross-sections", to_fixed(lap_length, 0), nl);

    // ------------------------------------------------------------------ heights
    let mut height: Vec<f64> = line.iter().map(|q| profile_at(ctx.gps_index(q[2])) * height_scale).collect();
    for _ in 0..cfg.height_passes.unwrap_or(5) {
        // long vertical curves: a moving average over 54 m
        let r = 9i64;
        let old = height.clone();
        for i in 0..nl {
            let mut sum = 0.0;
            for o in -r..=r {
                sum += old[((i as i64 + o + nl as i64) % nl as i64) as usize];
            }
            height[i] = sum / (2 * r + 1) as f64;
        }
    }
    // every gate stands at a height of the 5 m grid, on a level stretch: the road is raised or lowered by a few
    // metres around it, then levelled out over 20 m (gates go where the road hardly climbs)
    {
        let mut targets: Vec<(usize, Option<usize>)> = Vec::new(); // (index, which gate to give its y)
        for (k, cp) in checkpoints.iter().enumerate() {
            targets.push((cp.index, Some(k)));
        }
        targets.push((finish.index, Some(checkpoints.len())));
        targets.push((0, None));
        for (index, who) in targets {
            let target = js::math_round(height[index] / GRID) * GRID;
            let shift = target - height[index];
            if let Some(k) = who {
                let y = LEVEL + target / GRID;
                if k < checkpoints.len() {
                    checkpoints[k].y = y;
                } else {
                    finish.y = y;
                }
            }
            height = height
                .iter()
                .enumerate()
                .map(|(i, &h)| {
                    let sd = along_road(i, index, nl);
                    if sd >= 120.0 {
                        h
                    } else {
                        h + shift * (0.5 + 0.5 * js::cos(sd / 120.0 * PI))
                    }
                })
                .collect();
            let before = height.clone();
            height = height
                .iter()
                .enumerate()
                .map(|(i, &h)| {
                    let sd = along_road(i, index, nl);
                    if sd <= 10.0 {
                        target
                    } else if sd >= 60.0 {
                        h
                    } else {
                        target + (before[i] - target) * ease((sd - 10.0) / 50.0)
                    }
                })
                .collect();
        }
    }
    // The tight corners run almost level and the climb or the descent is taken on the stretches around them:
    // on a slope, the inside of a hairpin is several times steeper than its outside, and the twisted road
    // surface shakes the car and robs it of grip. This comes after the gates: their level stretches stay as they are.
    {
        let nn = nl;
        let r: Vec<f64> = (0..nn).map(|i| radius_at(&line, i, 4)).collect();
        let level: Vec<f64> = (0..nn)
            .map(|i| {
                let mut m = f64::INFINITY;
                for o in -6i64..=6 {
                    m = js::min(m, r[((i as i64 + o + nn as i64) % nn as i64) as usize]);
                }
                0.04 + 0.96 * ease(js::min(1.0, js::max(0.0, (m - 16.0) / 55.0)))
            })
            .collect();
        let smooth_array = |mut a: Vec<f64>, rr: i64, passes: usize| -> Vec<f64> {
            for _ in 0..passes {
                let old = a.clone();
                for i in 0..nn {
                    let mut t = 0.0;
                    for o in -rr..=rr {
                        t += old[((i as i64 + o + nn as i64) % nn as i64) as usize];
                    }
                    a[i] = t / (2 * rr + 1) as f64;
                }
            }
            a
        };
        let weight = smooth_array(level, 3, 2);
        // every run of climb (or of descent) keeps its exact height difference: only how it is spread changes
        let grade: Vec<f64> = (0..nn).map(|i| height[(i + 1) % nn] - height[i]).collect();
        let sign = |g: f64| -> f64 {
            if g.abs() < 1e-4 {
                0.0
            } else {
                js::sign(g)
            }
        };
        let mut moved = grade.clone();
        let first = grade.iter().position(|&g| sign(g) == 0.0).unwrap_or(0);
        let mut k = 0;
        while k < nn {
            let i0 = (first + k) % nn;
            let sg = sign(grade[i0]);
            let mut len = 1;
            while k + len < nn && sign(grade[(i0 + len) % nn]) == sg {
                len += 1;
            }
            if sg != 0.0 {
                let (mut all, mut weighted) = (0.0, 0.0);
                for j in 0..len {
                    let i = (i0 + j) % nn;
                    all += grade[i];
                    weighted += grade[i] * weight[i];
                }
                for j in 0..len {
                    let i = (i0 + j) % nn;
                    moved[i] = grade[i] * weight[i] * all / weighted;
                }
                // no stretch steeper than MAX_GRADE: what is over goes to the gentler parts of the same run, but
                // hardly to its ends, the gentlest of all (they ease into a level stretch or the other way): there
                // it would make a kink
                let cap = max_grade * SPACING;
                let end = |j: usize| -> f64 { ease(js::min(1.0, js::min(j as f64, (len - 1 - j) as f64) / 15.0)) };
                for _pass in 0..30 {
                    let (mut excess, mut room) = (0.0, 0.0);
                    for j in 0..len {
                        let i = (i0 + j) % nn;
                        let g = moved[i].abs();
                        if g > cap {
                            excess += g - cap;
                            moved[i] = sg * cap;
                        } else {
                            room += (cap - g) * weight[i] * end(j);
                        }
                    }
                    if excess < 1e-6 || room < 1e-9 {
                        break;
                    }
                    for j in 0..len {
                        let i = (i0 + j) % nn;
                        let g = moved[i].abs();
                        if g < cap {
                            moved[i] += sg * excess * (cap - g) * weight[i] * end(j) / room;
                        }
                    }
                }
                // then the grade itself is rounded off along the run (nothing past its ends), keeping its height difference
                let mut run: Vec<f64> = (0..len).map(|j| moved[(i0 + j) % nn]).collect();
                for _pass in 0..3 {
                    let old = run.clone();
                    for (j, r) in run.iter_mut().enumerate() {
                        let mut t = 0.0;
                        for o in -3i64..=3 {
                            let idx = j as i64 + o;
                            t += if idx >= 0 && (idx as usize) < len { old[idx as usize] } else { 0.0 };
                        }
                        *r = t / 7.0;
                    }
                }
                let mut was = 0.0;
                for &g in &run {
                    was += g;
                }
                if was.abs() > 1e-9 {
                    for (j, &g) in run.iter().enumerate() {
                        moved[(i0 + j) % nn] = g * all / was;
                    }
                }
            }
            k += len;
        }
        let start = height[0];
        height = vec![start];
        for i in 0..nn - 1 {
            let next = height[i] + moved[i];
            height.push(next);
        }
    }
    let mut steepest = 0.0f64;
    for i in 0..nl {
        steepest = js::max(steepest, (height[(i + 1) % nl] - height[i]).abs() / SPACING);
    }
    let (hmin, hmax) = min_max(&height);
    println!("Heights {} to {} m, steepest {} %", to_fixed(hmin, 1), to_fixed(hmax, 1), to_fixed(steepest * 100.0, 1));

    // The parts are placed at the start line's own height: the road's heights are counted from there, and the
    // start line stands that many grid steps above the game's plain (a circuit's lowest point is 5 m above it).
    let start_height = height[0];
    let start_level = LEVEL + js::math_round(start_height / GRID);
    for h in height.iter_mut() {
        *h -= start_height;
    }

    // ------------------------------------------------------------------ the road ribbon
    let mut parts = Parts::default();
    let e = road_half;
    let mut half = half_widths(&line, road_half);
    // room beyond the kerb, [left, right], at each cross-section: the gravel trap (it fades in and out over 30 m)
    // and, on a circuit drawn by hand, the grass after it
    let mut room = ctx.runoffs(&line, &half);
    // Spins (`spins` of a line drawn by hand, `forest`): the road rolls the car right round along a helix round a
    // level axis, up a wall, upside down over the top and down the other wall, coming out on the road after it,
    // heading the same way, to one side. The line only goes through there to say where the road before it stops
    // (E) and the road after it starts (X): its points between them are hidden, not built as road.
    let mut hidden = vec![false; nl];
    let mut spins: Vec<(usize, usize)> = Vec::new();
    for &[from, to] in &lf.spins {
        let (mut ee, mut xx): (i64, i64) = (-1, -1);
        for (i, q) in line.iter().enumerate() {
            let u = ctx.gps_index(q[2]);
            if u > from - 1.0 && u < to + 1.0 {
                hidden[i] = true;
            } else if u <= from - 1.0 && u > from - 100.0 {
                ee = i as i64;
            }
        }
        let mut i = ee + 1;
        while i < nl as i64 && xx < 0 {
            if !hidden[i as usize] {
                xx = i;
            }
            i += 1;
        }
        if ee < 0 || xx < 0 || xx - ee < 4 || (ee + 1..xx).any(|k| !hidden[k as usize]) {
            bail!("A spin runs over the start line");
        }
        spins.push((ee as usize, xx as usize));
    }
    {
        for i in 0..nl {
            if hidden[i] {
                half[i] = [SPIN_HALF, SPIN_HALF];
                room[i] = [0.0, 0.0];
            }
        }
        // the road before and after a spin: no verge over its last 20 m, its barriers stand where the band's edges are
        for &(ee, xx) in &spins {
            for k in 0..=20usize {
                for i in [ee as i64 - k as i64, (xx + k) as i64] {
                    let w = if k as f64 * SPACING <= 20.0 { 1.0 } else { 1.0 - ease((k as f64 * SPACING - 20.0) / 40.0) };
                    let iu = i as usize;
                    for sd in 0..2 {
                        let v = room[iu][sd];
                        room[iu][sd] = v + (js::max(0.0, SPIN_HALF - half[iu][sd] - KERB) - v) * w;
                    }
                }
            }
        }
    }
    let tangent_of = |i: usize| -> [f64; 2] {
        let towards = |a: Pt, b: Pt| {
            let l = hypot2(b[0] - a[0], b[1] - a[1]);
            [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
        };
        if hidden[(i + 1) % nl] && !hidden[i] {
            return towards(line[(i + nl - 4) % nl], line[i]);
        }
        if hidden[(i + nl - 1) % nl] && !hidden[i] {
            return towards(line[i], line[(i + 4) % nl]);
        }
        tangent_at(&line, i, 1)
    };
    let drawn = |i: usize| !hidden[i] && !hidden[(i + 1) % nl]; // the ribbon from cross-section i to the next
    let sand: Vec<[f64; 2]> = line
        .iter()
        .enumerate()
        .map(|(i, q)| {
            let sd = ctx.sand_at(ctx.gps_index(q[2]));
            [js::min(sd[0], room[i][0]), js::min(sd[1], room[i][1])]
        })
        .collect();
    // the stretch of the upper road that is a bridge (its barriers stop at the deck), and the pit lane: where it runs
    // beside the road, from 0 at the ends of its tapers to 1 along the pits (None: no pit lane there)
    let on_bridge: Vec<bool> = line.iter().map(|q| lf.bridge.as_ref().is_some_and(|b| in_u(ctx.gps_index(q[2]), b.high[0], b.high[1]))).collect();
    // the stretch that runs through the mountain: walls up to a roof ROOF metres over the road, a portal at each end
    let on_tunnel: Vec<bool> = line.iter().map(|q| lf.tunnel.is_some_and(|t| in_u(ctx.gps_index(q[2]), t[0], t[1]))).collect();
    // the line file's pit lane (offset, half: where its middle runs from the centreline, and its half width)
    let pit_cfg = lf.pit.as_ref();
    let pit: Option<Pit> = pit_cfg.map(|p| Pit { side: p.side, inner: Some(p.offset - p.half), outer: p.offset + p.half });
    let pit_at: Vec<Option<f64>> = line
        .iter()
        .map(|q| {
            let p = pit_cfg?;
            let u = ctx.gps_index(q[2]);
            let from = (p.from - p.taper + n_gps) % n_gps;
            let to = (p.to + p.taper) % n_gps;
            if in_u(u, from, to) {
                Some(js::min(js::min(1.0, ctx.since_u(u, from) / p.taper), ctx.since_u(to, u) / p.taper))
            } else {
                None
            }
        })
        .collect();
    let section: Vec<Section> = line
        .iter()
        .enumerate()
        .map(|(i, q)| {
            let t = tangent_of(i);
            let (nx, nz) = (-t[1], t[0]); // unit vector across the road
            Section { t, n: [nx, 0.0, nz], q: [q[0], q[1]], h: height[i], half: half[i], gravel: sand[i], runoff: room[i] }
        })
        .collect();
    if let Some(p) = &pit {
        if (0..nl).any(|i| pit_at[i].is_some() && sand[i][if p.side < 0.0 { 0 } else { 1 }] > 0.0) {
            bail!("A gravel trap runs into the pit lane");
        }
    }
    // both edges must always move forward along the road, or a barrier would cut across it
    let (mut folds, mut closest, mut tightest) = (0usize, f64::INFINITY, f64::INFINITY);
    for i in 0..nl {
        let a = &section[i];
        let b = &section[(i + 1) % nl];
        if drawn(i) {
            for sd in [-1.0, 1.0] {
                let p0 = a.at(sd * a.w(sd), 0.0);
                let p1 = b.at(sd * b.w(sd), 0.0);
                if (p1[0] - p0[0]) * a.t[0] + (p1[2] - p0[2]) * a.t[1] <= 0.0 {
                    folds += 1;
                }
            }
        }
        for j in i + 1..nl {
            if along_road(i, j, nl) > 80.0 && !ctx.crossing(line[i][2], line[j][2]) && !hidden[i] && !hidden[j] {
                let dx = line[j][0] - line[i][0];
                let dz = line[j][1] - line[i][1];
                let d = hypot2(dx, dz);
                if d > js::max(60.0, ctx.reach) {
                    continue;
                }
                let si = sign_or_1(dx * a.n[0] + dz * a.n[2]);
                let sj = {
                    let t = -js::sign(dx * section[j].n[0] + dz * section[j].n[2]);
                    if t == 0.0 || t.is_nan() {
                        1.0
                    } else {
                        t
                    }
                };
                closest = js::min(closest, d - a.w(si) - section[j].w(sj));
            }
        }
        tightest = js::min(tightest, radius_at(&line, i, 3));
    }
    let widest = half.iter().map(|h| h[0] + h[1]).fold(f64::NEG_INFINITY, js::max);
    let narrowest = half.iter().map(|h| h[0] + h[1]).fold(f64::INFINITY, js::min);
    println!(
        "Ribbon check: {} folded edge segments, {} m between the barriers of the two closest stretches, tightest corner {} m, road {} to {} m wide",
        folds,
        to_fixed(closest, 1),
        to_fixed(tightest, 1),
        to_fixed(narrowest, 1),
        to_fixed(widest, 1)
    );
    if folds > 0 || closest < 1.0 {
        bail!("The road ribbon overlaps itself; raise MIN_RADIUS or GAP");
    }
    if lf.bridge.is_some() {
        // room under the bridge
        let mut low = f64::INFINITY;
        for i in 0..nl {
            if !on_bridge[i] {
                continue;
            }
            for j in 0..nl {
                if !on_bridge[j] && along_road(i, j, nl) > 80.0 && hypot2(line[j][0] - line[i][0], line[j][1] - line[i][1]) < 12.0 {
                    low = js::min(low, height[i] - height[j]);
                }
            }
        }
        println!("Bridge: {} m of headroom over the road below", to_fixed(low - DECK, 1));
        if (low - DECK).is_nan() || low - DECK <= 5.0 {
            bail!("The bridge is too low over the road below");
        }
    }
    // kerbs are painted red and white in the corners only; elsewhere the edge is a white line on grey
    let corner: Vec<bool> = (0..nl)
        .map(|i| {
            let mut r = f64::INFINITY;
            for o in -4i64..=4 {
                r = js::min(r, radius_at(&line, ((i as i64 + o + nl as i64) % nl as i64) as usize, 4));
            }
            r < 110.0
        })
        .collect();
    let mesh_road = format!("{name}Road"); // the road part
    let mesh_hidden = format!("{name}RoadInvisible"); // what it has that is solid but not drawn
    for i in 0..nl {
        if !drawn(i) {
            continue; // a spin goes there
        }
        let j = (i + 1) % nl;
        let a = &section[i];
        let b = &section[j];
        let kerb = if corner[i] {
            if (i / 2) % 2 == 0 {
                "RoadEdgeRed"
            } else {
                "RoadEdgeWhite"
            }
        } else {
            "RoadEdgeWhite"
        };
        // the asphalt in LANES lanes and STEPS steps along: where the road turns and climbs at once its surface
        // twists, and small facets spread the twist instead of folding it on a few long creases. A road cut in fewer
        // facets gets 8 x 3 of them wherever its single facet would fold by more than 4 mm
        let pp = |c: &Section, fr: f64| c.at(-c.e(-1.0) + fr * (c.e(-1.0) + c.e(1.0)), 0.0);
        let along = |fr: f64, t: f64| -> V3 {
            let p = pp(a, fr);
            let q = pp(b, fr);
            [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t, p[2] + (q[2] - p[2]) * t]
        };
        let (lanes, steps) = if lanes_cfg * steps_cfg < 24 && fold(along(0.0, 0.0), along(1.0, 0.0), along(1.0, 1.0), along(0.0, 1.0)) > 0.004 {
            (8usize, 3usize)
        } else {
            (lanes_cfg, steps_cfg)
        };
        for k in 0..steps {
            for m in 0..lanes {
                let (lf_, sf) = (lanes as f64, steps as f64);
                parts.quad(
                    &mesh_road,
                    "Road",
                    along(m as f64 / lf_, k as f64 / sf),
                    along((m + 1) as f64 / lf_, k as f64 / sf),
                    along((m + 1) as f64 / lf_, (k + 1) as f64 / sf),
                    along(m as f64 / lf_, (k + 1) as f64 / sf),
                    [0.0, 1.0, 0.0],
                );
            }
        }
        let bridge = on_bridge[i] && on_bridge[j];
        for sd in [-1.0f64, 1.0] {
            let out = [a.n[0] * sd, 0.0, a.n[2] * sd];
            let inward = [-out[0], 0.0, -out[2]];
            let k = if sd < 0.0 { 0 } else { 1 };
            let kerb_y = if corner[i] { 0.05 } else { 0.01 };
            let gravel = sand[i][k] > 0.0 || sand[j][k] > 0.0;
            let grass = design && (a.g(sd) - a.sd(sd) > 0.05 || b.g(sd) - b.sd(sd) > 0.05);
            let m = &mesh_road;
            strip(&mut parts, m, kerb, a, b, &|c| sd * c.e(sd), 0.0, &|c| sd * c.k(sd), kerb_y, [0.0, 1.0, 0.0]);
            if gravel {
                strip(&mut parts, m, "Sand", a, b, &|c| sd * c.k(sd), kerb_y, &|c| sd * c.sd(sd), 0.0, [0.0, 1.0, 0.0]); // the gravel trap, level with the road
            }
            if grass {
                strip(&mut parts, m, "Grass", a, b, &|c| sd * c.sd(sd), if gravel { 0.0 } else { kerb_y }, &|c| sd * c.g(sd), 0.0, [0.0, 1.0, 0.0]); // then grass up to the barrier
            }
            if let Some(p) = &pit {
                if sd == p.side && pit_lane::mouth(pit_at[i], pit_at[j]) {
                    // the mouth of the pit lane: open to the eye, closed by a wall nobody sees (the races and time trials do not use the pits)
                    strip(&mut parts, m, "Road", a, b, &|c| sd * c.g(sd), 0.0, &|c| sd * c.w(sd), 0.0, [0.0, 1.0, 0.0]);
                    strip(&mut parts, &mesh_hidden, "Invisible", a, b, &|c| sd * c.g(sd), -0.5, &|c| sd * c.g(sd), WALL_H + 3.0, inward);
                    continue;
                }
            }
            if on_tunnel[i] && on_tunnel[j] {
                // the tunnel's wall, its shell outside
                strip(&mut parts, m, "TunnelWall", a, b, &|c| sd * c.g(sd), if gravel || grass { 0.0 } else { kerb_y }, &|c| sd * c.g(sd), ROOF, inward);
                strip(&mut parts, m, "TunnelWall", a, b, &|c| sd * c.w(sd), ROOF + 1.0, &|c| sd * c.w(sd), -8.0, out);
                continue;
            }
            let barrier = if design && corner[i] { "BarrierYellow" } else { "RoadBarrier" };
            strip(&mut parts, m, barrier, a, b, &|c| sd * c.g(sd), if gravel || grass { 0.0 } else { kerb_y }, &|c| sd * c.g(sd), WALL_H, inward); // the face the cars hit
            strip(&mut parts, m, barrier, a, b, &|c| sd * c.g(sd), WALL_H, &|c| sd * c.w(sd), WALL_H, [0.0, 1.0, 0.0]);
            strip(&mut parts, m, "RoadBarrier", a, b, &|c| sd * c.w(sd), WALL_H, &|c| sd * c.w(sd), if bridge { -DECK } else { -8.0 }, out); // down to the ground, wherever the town is lower
        }
        if bridge {
            strip(&mut parts, &mesh_road, "Concrete", a, b, &|c| -c.w(-1.0), -DECK, &|c| c.w(1.0), -DECK, [0.0, -1.0, 0.0]); // under the deck
        }
        if on_tunnel[i] && on_tunnel[j] {
            // its roof, a row of lights along it, the shell over it
            strip(&mut parts, &mesh_road, "TunnelRoof", a, b, &|c| -c.g(-1.0), ROOF, &|c| c.g(1.0), ROOF, [0.0, -1.0, 0.0]);
            if i % 4 < 2 {
                strip(&mut parts, &mesh_road, "TunnelLight", a, b, &|_| -0.5, ROOF - 0.05, &|_| 0.5, ROOF - 0.05, [0.0, -1.0, 0.0]);
            }
            strip(&mut parts, &mesh_road, "TunnelWall", a, b, &|c| -c.w(-1.0), ROOF + 1.0, &|c| c.w(1.0), ROOF + 1.0, [0.0, 1.0, 0.0]);
        }
    }
    // the portals: a wall of stone across the hillside at each end of the tunnel, with the road's opening in it
    for i in 0..nl {
        let j = (i + 1) % nl;
        if on_tunnel[i] == on_tunnel[j] {
            continue;
        }
        let k = if on_tunnel[i] { i } else { j };
        let c = &section[k];
        let fd = if on_tunnel[i] { 1.0 } else { -1.0 };
        let towards = [c.t[0] * fd, 0.0, c.t[1] * fd];
        let (wide, high) = (16.0, ROOF + 9.0);
        let mut face = |u0: f64, y0: f64, u1: f64, y1: f64| {
            parts.quad(&mesh_road, "Portal", c.at(u0, y0), c.at(u1, y0), c.at(u1, y1), c.at(u0, y1), towards);
        };
        face(-c.g(-1.0) - wide, -3.0, -c.g(-1.0), high);
        face(c.g(1.0), -3.0, c.g(1.0) + wide, high);
        face(-c.g(-1.0), ROOF, c.g(1.0), high);
        face(-c.g(-1.0) - 0.6, ROOF - 0.6, c.g(1.0) + 0.6, ROOF); // the lintel
    }
    // the spins: the band, painted red and white along its edges, on a thin slab; a cross-section every 0.4 degrees of
    // roll (coarser facets shake the car off the road, as on Goofy Coaster), the slab's underside on every third one
    let mut spin_areas: Vec<SpinArea> = Vec::new();
    let mut spin_corners: Vec<Value> = Vec::new();
    let mut spin_reports: Vec<String> = Vec::new();
    for &(ee, xx) in &spins {
        let ev = section[ee].at(0.0, 0.0);
        let xv = section[xx].at(0.0, 0.0);
        let t = section[ee].t;
        let d = v3::add(xv, ev, -1.0);
        let forwards = d[0] * t[0] + d[2] * t[1];
        let sideways = -d[0] * t[1] + d[2] * t[0];
        let p = hypot2(d[0], d[2]);
        let psi = js::atan2(sideways.abs(), forwards);
        let r = p * js::tan(psi) / (2.0 * PI);
        if forwards.is_nan() || forwards <= 0.0 || psi < 0.5 {
            bail!("A spin needs the road after it well to one side");
        }
        let axis = [d[0] / p, 0.0, d[2] / p];
        let w = v3::unit(v3::add([t[0], 0.0, t[1]], axis, -js::cos(psi)));
        let up = [0.0, 1.0, 0.0];
        let pos = |th: f64| -> V3 { v3::add(v3::add(v3::add(ev, d, th / (2.0 * PI)), w, r * js::sin(th)), up, r * (1.0 - js::cos(th))) };
        let count = 900usize;
        struct Frame3 {
            c: V3,
            across: V3,
            normal: V3,
        }
        let mut frames: Vec<Frame3> = Vec::with_capacity(count + 1);
        for k in 0..=count {
            let th = 2.0 * PI * k as f64 / count as f64;
            let c = pos(th);
            let tt = v3::unit(v3::add(pos(th + 1e-4), pos(th - 1e-4), -1.0));
            let across = v3::unit(v3::cross(tt, v3::add(v3::add([0.0, 0.0, 0.0], up, js::cos(th)), w, -js::sin(th))));
            let normal = v3::cross(across, tt);
            frames.push(Frame3 { c, across, normal });
        }
        let at = |fr: &Frame3, u: f64, y: f64| -> V3 { v3::add(v3::add(fr.c, fr.across, u), fr.normal, y) };
        let paint_w = SPIN_HALF - KERB;
        let lanes_n = 6.0;
        for k in 0..count {
            let a = &frames[k];
            let b = &frames[k + 1];
            let nn = a.normal;
            let mut st = |material: &str, u0: f64, y0: f64, u1: f64, y1: f64, towards: V3| {
                parts.quad(&mesh_road, material, at(a, u0, y0), at(a, u1, y1), at(b, u1, y1), at(b, u0, y0), towards);
            };
            for m in 0..6 {
                let mf = m as f64;
                st("Road", -paint_w + mf * 2.0 * paint_w / lanes_n, 0.0, -paint_w + (mf + 1.0) * 2.0 * paint_w / lanes_n, 0.0, nn);
            }
            let paint = if (k / 25) % 2 == 1 { "RoadEdgeRed" } else { "RoadEdgeWhite" };
            st(paint, -SPIN_HALF, 0.0, -paint_w, 0.0, nn);
            st(paint, paint_w, 0.0, SPIN_HALF, 0.0, nn);
        }
        for k in (0..count).step_by(3) {
            let a = &frames[k];
            let b = &frames[k + 3];
            let mut st = |material: &str, u0: f64, y0: f64, u1: f64, y1: f64, towards: V3| {
                parts.quad(&mesh_road, material, at(a, u0, y0), at(a, u1, y1), at(b, u1, y1), at(b, u0, y0), towards);
            };
            st("Concrete", -SPIN_HALF, -SLAB, SPIN_HALF, -SLAB, v3::neg(a.normal));
            for sd in [-1.0f64, 1.0] {
                st("Concrete", sd * SPIN_HALF, 0.0, sd * SPIN_HALF, -SLAB, [a.across[0] * sd, a.across[1] * sd, a.across[2] * sd]);
            }
        }
        // what it stands over, seen from above: the pit (the land is dug there, apex-town.js plants nothing in it)
        let c = [ev[0] + d[0] / 2.0, ev[2] + d[2] / 2.0];
        let h2 = [axis[0], axis[2]];
        let r2 = [w[0], w[2]];
        let along = p / 2.0 + SPIN_HALF + 2.0;
        let wide = r + SPIN_HALF + 2.0;
        let corners: Vec<Value> = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
            .iter()
            .map(|&[a, b]| nums(&[c[0] + h2[0] * a * along + r2[0] * b * wide, c[1] + h2[1] * a * along + r2[1] * b * wide].map(round1)))
            .collect();
        spin_corners.push(Value::Array(corners));
        spin_areas.push(SpinArea { c, t: h2, n: r2, along, wide, y: js::min(height[ee], height[xx]) });
        spin_reports.push(format!(
            "radius {} m, {} degrees to its axis, {} m round, coming out {} m to the {}",
            to_fixed(r, 1),
            to_fixed(psi * 180.0 / PI, 0),
            to_fixed(2.0 * PI * r / js::sin(psi), 0),
            to_fixed(sideways.abs(), 0),
            if sideways > 0.0 { "right" } else { "left" }
        ));
    }
    if !spins.is_empty() {
        println!("Spins: {}", spin_reports.join("; "));
    }
    // the bridge's piers: a pair on either side of the road below, just behind its barriers
    if let Some(br) = &lf.bridge {
        let low: Vec<usize> = (0..nl).filter(|&i| in_u(ctx.gps_index(line[i][2]), br.zone_low[0], br.zone_low[1]) && !on_bridge[i]).collect();
        let low_reach = low.iter().map(|&i| js::max(section[i].w(-1.0), section[i].w(1.0))).fold(f64::NEG_INFINITY, js::max);
        let bottom = low.iter().map(|&i| height[i]).fold(f64::INFINITY, js::min) - 3.0;
        let from_low = |i: usize| low.iter().map(|&k| hypot2(line[k][0] - line[i][0], line[k][1] - line[i][1])).fold(f64::INFINITY, js::min);
        let mut before: Option<f64> = None;
        for i in 0..nl {
            if !on_bridge[i] {
                before = None;
                continue;
            }
            let d = from_low(i) - low_reach - 3.0;
            if let Some(b) = before {
                if b * d <= 0.0 {
                    for sd in [-1.0f64, 1.0] {
                        let c = &section[i];
                        let p = c.at(sd * (c.e(sd) - 2.5), 0.0);
                        pillar(&mut parts, &mesh_road, "Concrete", p[0], p[2], c.t, c.n, 1.1, 1.1, bottom, height[i] - DECK);
                    }
                }
            }
            before = Some(d);
        }
    }
    // the pit lane, beside the main straight: its asphalt, white lines along it, a wall on its outer side and,
    // once it leaves the road, on its inner side
    if let Some(p) = &pit {
        for i in 0..nl {
            let j = (i + 1) % nl;
            let (Some(pa), Some(pb)) = (pit_at[i], pit_at[j]) else { continue };
            let mut q = |material: &str, a: V3, b: V3, c: V3, d: V3, towards: V3| parts.quad(&mesh_road, material, a, b, c, d, towards);
            pit_lane::lane(p, &mut q, &section[i], &section[j], pa, pb, WALL, WALL_H);
        }
    }

    // ------------------------------------------------------------------ start line, checkpoint and finish gates (road along z)
    // The lines painted across the road are drawn by apex-town.js, which follows the road exactly. The parts keep
    // their own copy under the asphalt, out of reach of the wheels: a line standing even 3 cm proud of a sloping
    // road made the cars bounce on it.
    let line_y = -0.4;
    let line_across = |parts: &mut Parts, mesh: &str, material: &str, depth: f64| {
        parts.quad(mesh, material, [-e, line_y, -depth / 2.0], [e, line_y, -depth / 2.0], [e, line_y, depth / 2.0], [-e, line_y, depth / 2.0], [0.0, 1.0, 0.0]);
    };
    let gate_part = |parts: &mut Parts, mesh: &str, banner: &str| {
        let post = w_back + verge + 1.2; // behind the barriers
        for sd in [-1.0f64, 1.0] {
            parts.box_(mesh, "RoadBarrier", sd * post - 0.3, 0.0, -0.3, sd * post + 0.3, 6.4, 0.3);
        }
        parts.box_(mesh, banner, -post, 5.4, -0.2, post, 6.4, 0.2);
    };
    line_across(&mut parts, &format!("{name}Start"), "StartLine", 0.6);
    line_across(&mut parts, &format!("{name}Checkpoint"), "Checkpoint", 1.0);
    gate_part(&mut parts, &format!("{name}Checkpoint"), "Checkpoint");
    for k in 0..10 {
        for r in 0..2 {
            let (kf, rf) = (k as f64, r as f64);
            parts.quad(
                &format!("{name}Finish"),
                if (k + r) % 2 == 1 { "FinishWhite" } else { "FinishBlack" },
                [-e + kf * 1.5, line_y, rf * 0.9 - 0.9],
                [-e + (kf + 1.0) * 1.5, line_y, rf * 0.9 - 0.9],
                [-e + (kf + 1.0) * 1.5, line_y, rf * 0.9],
                [-e + kf * 1.5, line_y, rf * 0.9],
                [0.0, 1.0, 0.0],
            );
        }
    }
    gate_part(&mut parts, &format!("{name}Finish"), "Finish");

    // ------------------------------------------------------------------ the land of a circuit drawn by hand
    let mut terrain: Option<Value> = None;
    let mut lake_level: Option<f64> = None;
    if design {
        let pit_reach = match pit_cfg {
            Some(p) => p.offset + p.half,
            None => 0.0,
        };
        let lake = town.water.first().and_then(|w| w.get("area")).filter(|a| !a.is_null()).map(pts2);
        let out = land::build(
            &LandIn {
                line: &line,
                height: &height,
                section: &section,
                hidden: &hidden,
                on_bridge: &on_bridge,
                on_tunnel: &on_tunnel,
                pit: pit.as_ref(),
                pit_reach,
                pit_at: &pit_at,
                spin_areas: &spin_areas,
                start_level,
                hills: cfg.terrain_hills.unwrap_or(52.0),
                mountains: &lf.mountains,
                first_height: lf.heights.as_ref().map(|h| h[0]).unwrap_or(f64::NAN),
                paddock: lf.paddock,
                lake,
                tunnel: lf.tunnel.is_some(),
                road_half,
                most_runoff,
                frame,
                mesh: &mesh_road,
            },
            &mut parts,
        );
        terrain = Some(out.terrain);
        lake_level = out.lake_level;
    }

    // ------------------------------------------------------------------ tiles (20 m cells the road covers): mini-map, thumbnail, bounds
    let mut cells: Vec<(i64, i64)> = Vec::new();
    let mut seen: HashSet<(i64, i64)> = HashSet::new();
    for sc in &section {
        for u in [-sc.e(-1.0), 0.0, sc.e(1.0)] {
            let p = sc.at(u, 0.0);
            let c = (js::math_round(p[0] / 20.0) as i64, js::math_round(p[2] / 20.0) as i64);
            if seen.insert(c) {
                cells.push(c);
            }
        }
    }
    let gate_cell = |gx: f64, gz: f64| (js::math_round(gx * GRID / 20.0) as i64, js::math_round(gz * GRID / 20.0) as i64);
    let mut gate_cells: HashSet<(i64, i64)> = HashSet::new();
    gate_cells.insert(gate_cell(0.0, 0.0));
    gate_cells.insert(gate_cell(finish.gx, finish.gz));
    for c in &checkpoints {
        gate_cells.insert(gate_cell(c.gx, c.gz));
    }

    // ------------------------------------------------------------------ <circuit>.glb
    // a circuit drawn by hand: its grass, its land, its yellow barriers in the corners, its bridge (display sRGB, made linear)
    let mut materials = glb::base_materials(true);
    if design {
        let extra: [(&str, [f64; 3]); 14] = [
            ("Grass", [0.38, 0.55, 0.26]),
            ("GrassLight", [0.45, 0.60, 0.30]),
            ("ForestFloor", [0.27, 0.40, 0.22]),
            ("Rock", [0.56, 0.54, 0.50]),
            ("RockDark", [0.45, 0.43, 0.40]),
            ("LakeBed", [0.26, 0.34, 0.30]),
            ("Paddock", [0.56, 0.56, 0.55]),
            ("TunnelWall", [0.66, 0.64, 0.60]),
            ("TunnelRoof", [0.30, 0.29, 0.28]),
            ("TunnelLight", [1.0, 0.92, 0.70]),
            ("Portal", [0.50, 0.46, 0.40]),
            ("Concrete", [0.70, 0.69, 0.66]),
            ("BarrierYellow", [0.93, 0.74, 0.12]),
            ("Invisible", [1.0, 0.0, 1.0]),
        ];
        for (nm, rgb) in extra {
            materials.push((nm.to_string(), rgb.map(|v| fix(js::pow(v, 2.2), 4))));
        }
    }
    let glb_bytes = glb::write(&parts, &materials, "GoofyTrack make_circuit.js", name);
    let road_triangles = parts.triangles(&mesh_road);

    // ------------------------------------------------------------------ <circuit>.json
    let step = 4usize; // one waypoint every 12 m
    let keep_clear = road_half + OUTSIDE + 2.5; // what stands in the road's way is left out: the lap is wider than the streets it follows
    let distance_to_road = |x: f64, z: f64| -> f64 {
        let mut d = f64::INFINITY;
        let mut i = 0;
        while i < nl {
            d = js::min(d, hypot2(line[i][0] - x, line[i][1] - z));
            i += 2;
        }
        d
    };
    let edge_points = |p: &[[f64; 2]]| -> Vec<[f64; 2]> {
        let mut out = Vec::new();
        for (i, a) in p.iter().enumerate() {
            let b = p[(i + 1) % p.len()];
            let nn = js::max(1.0, (hypot2(b[0] - a[0], b[1] - a[1]) / 4.0).ceil()) as usize;
            for k in 0..nn {
                out.push([a[0] + (b[0] - a[0]) * k as f64 / nn as f64, a[1] + (b[1] - a[1]) * k as f64 / nn as f64]);
            }
        }
        out
    };
    let mut removed = 0usize;
    let mut buildings: Vec<Value> = Vec::new();
    for b in &town.buildings {
        let p: Vec<[f64; 2]> = pts2(&b["p"]).iter().map(|q| frame.to_game(q[0], q[1]).map(round1)).collect();
        if edge_points(&p).iter().any(|q| distance_to_road(q[0], q[1]) < keep_clear) {
            removed += 1;
            continue;
        }
        let mut m: Map<String, Value> = b.as_object().cloned().unwrap_or_default();
        m.insert("p".to_string(), Value::Array(p.iter().map(|q| nums(q)).collect()));
        buildings.push(Value::Object(m));
    }
    let mut landmarks = Map::new();
    for (nm, v) in &town.landmarks {
        let val = if v.is_array() {
            game_list(&frame, &pts2(v))
        } else {
            let at = &v["at"];
            obj(vec![("at", nums(&frame.to_game(f(&at[0]), f(&at[1])).map(round1)))])
        };
        landmarks.insert(nm.clone(), val);
    }
    let relief: Value = match &surveyed {
        Some(sv) if sv.get("grid").is_some_and(|g| !g.is_null()) => {
            let mut m: Map<String, Value> = sv["grid"].as_object().cloned().unwrap_or_default();
            m.insert("frame".into(), obj(vec![("origin", nums(&origin.map(round1))), ("cos", n(fix(cos_a, 6))), ("sin", n(fix(sin_a, 6)))]));
            m.insert("scale".into(), n(height_scale));
            m.insert("startHeight".into(), n(fix(start_height, 2)));
            Value::Object(m)
        }
        _ => Value::Null,
    };
    let gate_json = |g: &Gate| obj(vec![("gx", n(g.gx)), ("gy", n(g.y)), ("gz", n(g.gz)), ("rotation", n(g.rotation))]);
    let road_cells: Vec<Value> = cells.iter().filter(|c| !gate_cells.contains(c)).map(|c| nums(&[c.0 as f64, c.1 as f64])).collect();
    let waypoints: Vec<Value> = (0..nl)
        .filter(|i| i % step == 0)
        .enumerate()
        .map(|(k, i)| {
            let q = line[i];
            nums(&[round1(q[0]), round1(q[1]), fix(height[k * step], 2), round1(half[k * step][0]), round1(half[k * step][1])])
        })
        .collect();
    let fine: Vec<Value> = (0..nl)
        .map(|i| {
            let q = line[i];
            let mut v = vec![fix(q[0], 2), fix(q[1], 2), fix(height[i], 2), fix(half[i][0], 2), fix(half[i][1], 2)];
            if design {
                v.push(fix(section[i].g(-1.0), 2));
                v.push(fix(section[i].g(1.0), 2));
            }
            nums(&v)
        })
        .collect();
    let north = {
        let a = frame.to_game(origin[0], origin[1]);
        let b = frame.to_game(origin[0], origin[1] - 1000.0);
        nums(&[(b[0] - a[0]) / 1000.0, (b[1] - a[1]) / 1000.0].map(|v| fix(v, 4)))
    };
    let mut doc = Map::new();
    doc.insert("town".into(), s(key));
    doc.insert("ids".into(), obj(vec![("road", n(cfg.ids[0] as f64)), ("start", n(cfg.ids[1] as f64)), ("checkpoint", n(cfg.ids[2] as f64)), ("finish", n(cfg.ids[3] as f64))]));
    doc.insert("lapLength".into(), n(js::math_round(lap_length)));
    doc.insert("roadHalfWidth".into(), n(road_half));
    doc.insert("gateWidth".into(), n(2.0 * (w_back + verge) + 6.0));
    doc.insert("level".into(), n(start_level)); // grid height of the start line (the lowest point of the lap is 5 m above the plain)
    doc.insert("finish".into(), gate_json(&finish));
    doc.insert("checkpoints".into(), Value::Array(checkpoints.iter().map(gate_json).collect()));
    doc.insert("roadCells".into(), Value::Array(road_cells));
    // centreline [x, z, height of the road, width of the asphalt on the left, on the right]
    doc.insert("waypoints".into(), Value::Array(waypoints));
    // the same centreline at full resolution (one point every 3 m, as the road is built)
    doc.insert("fine".into(), Value::Array(fine));
    doc.insert("fineStep".into(), n(step as f64));
    if parts.has(&mesh_hidden) {
        doc.insert("hidden".into(), Value::Bool(true));
    }
    doc.insert("terrain".into(), terrain.unwrap_or(Value::Null));
    if !spin_areas.is_empty() {
        let list: Vec<Value> = spins
            .iter()
            .enumerate()
            .map(|(k, &(ee, xx))| obj(vec![("area", spin_corners[k].clone()), ("from", n(ee as f64)), ("to", n(xx as f64))]))
            .collect();
        doc.insert("spins".into(), Value::Array(list));
    }
    if let Some(p) = &pit {
        doc.insert("pit".into(), pit_lane::record(p, &pit_at, &line, 2.0));
    }
    let sand_rows: Vec<Value> = sand
        .iter()
        .enumerate()
        .map(|(i, w)| [i as f64, fix(w[0], 2), fix(w[1], 2)])
        .filter(|r| r[1] > 0.0 || r[2] > 0.0)
        .map(|r| nums(&r))
        .collect();
    doc.insert("sand".into(), Value::Array(sand_rows));
    if let Some(g) = &lf.grid {
        doc.insert("grid".into(), g.clone());
    }
    doc.insert("north".into(), north);
    if let Some(src) = &town.source {
        doc.insert("source".into(), src.clone());
    }
    // the town, in the circuit's frame (metres, the start line at the origin, the road leaving it towards -z)
    doc.insert("buildings".into(), Value::Array(buildings.clone()));
    doc.insert(
        "streets".into(),
        Value::Array(
            town.streets
                .iter()
                .map(|st| {
                    if st.get("area").is_some_and(|a| !a.is_null()) {
                        obj(vec![("area", game_list(&frame, &pts2(&st["area"])))])
                    } else {
                        obj(vec![("line", game_list(&frame, &pts2(&st["line"]))), ("width", st["width"].clone())])
                    }
                })
                .collect(),
        ),
    );
    doc.insert(
        "water".into(),
        Value::Array(
            town.water
                .iter()
                .map(|w| {
                    if w.get("area").is_some_and(|a| !a.is_null()) {
                        let mut pairs = vec![("area", game_list(&frame, &pts2(&w["area"])))];
                        if let Some(l) = lake_level {
                            pairs.push(("y", n(fix(l, 2))));
                        }
                        obj(pairs)
                    } else {
                        obj(vec![("line", game_list(&frame, &pts2(&w["line"]))), ("width", w["width"].clone())])
                    }
                })
                .collect(),
        ),
    );
    doc.insert("rails".into(), Value::Array(town.rails.iter().map(|r| game_list(&frame, r)).collect()));
    doc.insert("parks".into(), Value::Array(town.parks.iter().map(|r| game_list(&frame, r)).collect()));
    doc.insert("woods".into(), Value::Array(town.woods.iter().map(|r| game_list(&frame, r)).collect()));
    doc.insert("landmarks".into(), Value::Object(landmarks));
    doc.insert("relief".into(), relief);
    let json = js::stringify(&Value::Object(doc));
    println!("Town: {} buildings ({} in the road's way left out), {} streets.", buildings.len(), removed, town.streets.len());
    println!("Road: {} triangles.", road_triangles);
    let gate_log: Vec<String> = checkpoints
        .iter()
        .chain(std::iter::once(&finish))
        .map(|c| {
            format!("({}, {}) y {} {}", js::num(c.gx * GRID), js::num(c.gz * GRID), js::num(c.y), if c.rotation != 0.0 { "x" } else { "z" })
                + &match c.straightness {
                    Some(st) => format!(" straight {} clear {} m", to_fixed(st, 3), to_fixed(c.clear, 0)),
                    None => String::new(),
                }
        })
        .collect();
    println!("Gates: {}", gate_log.join("  "));
    let _ = road::GAP;
    Ok(Some(Built { glb: glb_bytes, json }))
}

pub(crate) fn min_max(v: &[f64]) -> (f64, f64) {
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for &x in v {
        lo = js::min(lo, x);
        hi = js::max(hi, x);
    }
    (lo, hi)
}
