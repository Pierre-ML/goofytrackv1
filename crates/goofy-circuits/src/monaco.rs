//! Builds the Monaco GP circuit from the real track's centreline (maps/monaco_gps.json; tools/make_monaco.js):
//!
//!   tracks/monaco/monaco.glb         the drivable circuit as custom track parts (road ribbon with kerbs
//!                                    and barriers, start line, checkpoint and finish gates), and the same
//!                                    road with its pit lane open, for the endurance races
//!   tracks/monaco/monaco.json        where everything goes (tiles, gates, the centreline with its heights,
//!                                    named corners, sea and harbour outlines); apex-monaco.js builds the
//!                                    principality around the circuit from it
//!
//! The lap is the real one, at full scale (3.3 km). The GPS line is rounded, then relaxed just enough for a 15 m
//! road with a barrier on each side (the two legs of the hairpin are closer than that in reality).

use crate::circuit::{min_max, pts2, round1, strip, Gate};
use crate::glb;
use crate::js::{self, fix, hypot2, n, nums, obj, s, to_fixed};
use crate::land::Frame;
use crate::paths::{self, Dirs};
use crate::pit_lane::{self, Pit};
use crate::road::{
    along_road, chaikin, circle_at, ease, half_widths, length_of, near, radius_at, resample, smooth, tangent_at, wrap, Parts, Pt, Section, GAP,
    GRID, KERB, LEVEL, OUTSIDE, SPACING, V3, WALL, WALL_H,
};
use anyhow::{bail, Result};
use serde_json::{Map, Value};
use std::collections::HashSet;
use std::f64::consts::PI;

const ROAD_HALF: f64 = 7.5; // half width of the asphalt
const MIN_RADIUS: f64 = 13.0; // tightest corner, at the centreline: the inner barrier must not fold over itself
const MAX_GRADE: f64 = 0.09; // steepest slope of the road
const HEIGHT_SCALE: f64 = 0.835; // the real climb, a little flattened: the Casino square is 35 m above the harbour
const START_GPS: usize = 121; // the start line, as an index of the GPS line (on Boulevard Albert Ier)
const IDS: [u32; 4] = [240, 241, 242, 243];
const OPEN_ROAD: u32 = 226; // the same road with its pit lane open, for the endurance races

/// Height of the road above the harbour quays, in metres, at indices of the GPS line (real profile, rounded).
const PROFILE: [[f64; 2]; 33] = [
    [56.0, 0.0], [126.0, 0.0], [128.0, 0.5], [131.0, 3.0], [134.0, 9.0], [137.0, 16.0], [140.0, 22.0], [143.0, 28.0], [146.0, 33.0],
    [149.0, 37.0], [152.0, 40.0], [155.0, 41.0], [158.0, 42.0], [161.0, 42.0], [163.0, 41.0], [165.0, 39.0], [167.0, 36.0], [170.0, 33.0],
    [173.0, 31.0], [177.0, 29.0], [180.0, 27.0], [183.0, 26.0], [186.0, 25.0], [189.0, 22.0], [192.0, 18.0], [195.0, 13.0], [198.0, 10.0],
    [201.0, 9.0], [205.0, 7.0], [209.0, 4.0], [212.0, 2.0], [214.0, 0.5], [216.0, 0.0],
];
/// Named places, at indices of the GPS line; apex-monaco.js dresses them
const PLACES: [(&str, f64); 16] = [
    ("sainteDevote", 129.0),
    ("beauRivage", 138.0),
    ("massenet", 153.0),
    ("casino", 1.0),
    ("mirabeau", 8.0),
    ("hairpin", 22.0),
    ("mirabeauBas", 28.0),
    ("portier", 37.0),
    ("tunnelIn", 40.0),
    ("tunnelOut", 50.0),
    ("chicane", 56.0),
    ("tabac", 66.0),
    ("piscine", 72.0),
    ("piscineOut", 85.0),
    ("rascasse", 101.0),
    ("noghes", 109.0),
];
/// The pit lane, along the start straight on the harbour side, in cross-sections of the road (3 m) from the start
/// line: 255 m in all, 135 m of them along the boxes
const PIT: Pit = Pit { side: 1.0, inner: None, outer: 19.5 };
const PIT_FROM: i64 = -70;
const PIT_TO: i64 = -25;
const PIT_TAPER: f64 = 20.0;
/// The grid painted behind the start line, a box per car, staggered, the pole on the right
const GRID_FIRST: f64 = 8.0;
const GRID_GAP: f64 = 8.0;
const GRID_SIDE: f64 = 4.0;
const GRID_SLOTS: usize = 16;
/// Where the checkpoints may go (GPS index ranges), in lap order
const GATE_RANGES: [[f64; 2]; 4] = [[156.0, 161.0], [37.5, 39.3], [60.0, 67.0], [86.0, 96.0]];
/// Coasts, in metres east (x) and south (z) of the GPS origin below.
const ORIGIN: [f64; 2] = [7.4258, 43.7367];
const WATER: [[f64; 2]; 41] = [
    [12000.0, -12000.0], [12000.0, -5200.0], [6000.0, -3600.0], [2600.0, -2300.0], [900.0, -1300.0], [560.0, -760.0], [425.0, -545.0],
    [402.0, -470.0], [400.0, -380.0], [388.0, -300.0], [345.0, -215.0], [275.0, -142.0], [185.0, -88.0], [95.0, -48.0], [60.0, -8.0],
    [-80.0, 6.0], [-255.0, 30.0], [-268.0, 60.0], [-282.0, 92.0], [-282.0, 135.0], [-252.0, 172.0], [-236.0, 270.0], [-238.0, 305.0],
    [-244.0, 332.0], [-222.0, 366.0], [-192.0, 398.0], [-160.0, 428.0], [120.0, 424.0], [215.0, 392.0], [330.0, 422.0], [366.0, 520.0],
    [290.0, 700.0], [60.0, 806.0], [-250.0, 800.0], [-420.0, 712.0], [-700.0, 772.0], [-1300.0, 900.0], [-2500.0, 1300.0], [-6000.0, 2600.0],
    [-12000.0, 3600.0], [-12000.0, 12000.0],
];
const WATER_LAST: [f64; 2] = [12000.0, 12000.0];
/// the quays of Port Hercule, from the root of the north jetty round to the root of the dike: WATER[13..28]
const QUAYS: [usize; 2] = [13, 28];
const JETTIES: [([f64; 2], [f64; 2], f64); 2] = [([95.0, -48.0], [238.0, 98.0], 9.0), ([210.0, 392.0], [328.0, 236.0], 7.0)];
/// The Rock (Monaco-Ville): a plateau 55 m above the sea, south of the harbour
const ROCK_HEIGHT: f64 = 55.0;
const ROCK: [[f64; 2]; 9] = [
    [-340.0, 565.0], [-150.0, 545.0], [100.0, 525.0], [300.0, 505.0], [340.0, 560.0], [262.0, 690.0], [60.0, 778.0], [-240.0, 768.0],
    [-385.0, 680.0],
];

fn water() -> Vec<[f64; 2]> {
    let mut w = WATER.to_vec();
    w.push(WATER_LAST);
    w
}

/// A corner tighter than MIN_RADIUS is inflated around its centre (see circuit.rs: the same, without spins).
fn widen(pts: &mut [Pt], pinned: &dyn Fn(usize) -> f64) -> usize {
    let nn = pts.len();
    let ni = nn as i64;
    let radius: Vec<f64> = (0..nn).map(|i| radius_at(pts, i, 3)).collect();
    let mut worst: i64 = -1;
    for i in 0..nn {
        if radius[i] < MIN_RADIUS + 0.3 && (worst < 0 || radius[i] < radius[worst as usize]) {
            worst = i as i64;
        }
    }
    if worst < 0 {
        return 0;
    }
    let (mut from, mut to) = (worst, worst);
    while to - from < 40 && radius[((from - 1 + ni) % ni) as usize] < MIN_RADIUS + 4.0 {
        from -= 1;
    }
    while to - from < 80 && radius[((to + 1) % ni) as usize] < MIN_RADIUS + 4.0 {
        to += 1;
    }
    let mid = js::math_round((from + to) as f64 / 2.0) as i64;
    let reach = js::max(3.0, js::math_round((to - from) as f64 / 2.0)) as usize;
    let Some(centre) = circle_at(pts, ((mid + ni) % ni) as usize, reach) else { return 0 };
    let r = MIN_RADIUS + 1.5;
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
            let k = ((j + ni) % ni) as usize;
            let a = pts[(k + nn - 1) % nn];
            let b = pts[(k + 1) % nn];
            let w = 0.25 * pinned(k);
            pts[k] = [pts[k][0] * (1.0 - w) + (a[0] + b[0]) * w / 2.0, pts[k][1] * (1.0 - w) + (a[1] + b[1]) * w / 2.0, pts[k][2]];
        }
    }
    1
}

fn relax(mut pts: Vec<Pt>, pinned: &dyn Fn(usize) -> f64) -> Result<(Vec<Pt>, usize)> {
    for pass in 0..3000 {
        let nn = pts.len();
        let widths = half_widths(&pts, ROAD_HALF);
        let wall = |i: usize, j: usize| -> f64 {
            let a = pts[(i + nn - 1) % nn];
            let b = pts[(i + 1) % nn];
            let c = pts[j];
            let side = (b[0] - a[0]) * (c[1] - pts[i][1]) - (b[1] - a[1]) * (c[0] - pts[i][0]);
            widths[i][if side > 0.0 { 1 } else { 0 }] + OUTSIDE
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
                if dx.abs() > 40.0 || dz.abs() > 40.0 {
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
                .collect();
        }
        busy += widen(&mut pts, pinned);
        if busy == 0 {
            return Ok((pts, pass));
        }
        if pass % 25 == 24 {
            pts = resample(&pts, SPACING);
        }
    }
    bail!("The road could not be given enough room")
}

pub fn run(dirs: &Dirs) -> Result<()> {
    let (glb_bytes, json) = build(dirs)?;
    let out = dirs.track_dir("monaco");
    paths::write(&out.join("monaco.glb"), &glb_bytes)?;
    paths::write(&out.join("monaco.json"), json.as_bytes())?;
    println!("Written to {}", out.display());
    Ok(())
}

pub fn build(dirs: &Dirs) -> Result<(Vec<u8>, String)> {
    let w_back = ROAD_HALF + KERB + WALL;
    let gps = pts2(&paths::read_json(&dirs.map_in("monaco_gps.json"))?["lonLat"]);
    let n_gps = gps.len() as f64;
    let ngi = gps.len();
    let to_metres = |p: &[f64; 2]| -> [f64; 2] {
        [(p[0] - ORIGIN[0]) * PI / 180.0 * 6371000.0 * js::cos(ORIGIN[1] * PI / 180.0), -(p[1] - ORIGIN[1]) * PI / 180.0 * 6371000.0]
    };
    let gps_index = |u: f64| (u + START_GPS as f64) % n_gps;
    // [x, z, u]: u is the position along the GPS line, counted from the start line (so it only wraps there)
    let mut line: Vec<Pt> = gps
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let m = to_metres(p);
            [m[0], m[1], wrap(i as f64 - START_GPS as f64, n_gps)]
        })
        .collect();
    line.rotate_left(START_GPS % ngi);
    // The GPS points are 20 m apart: their corners are rounded first, then the line is resampled finely
    for _ in 0..3 {
        line = chaikin(&line, n_gps);
    }
    line = smooth(resample(&line, SPACING), 6, n_gps);

    let (pts, passes) = relax(line, &|_| 1.0)?;
    line = resample(&pts, SPACING);
    println!("Relaxed in {} passes", passes);

    // into the game's frame: the start line at the origin, the road leaving it towards -z
    let mut start_index = 0;
    for (i, q) in line.iter().enumerate() {
        if near(q[2], 0.0, n_gps).abs() < near(line[start_index][2], 0.0, n_gps).abs() {
            start_index = i;
        }
    }
    line.rotate_left(start_index);
    let t0 = tangent_at(&line, 0, 8);
    let angle = js::atan2(-1.0, 0.0) - js::atan2(t0[1], t0[0]);
    let origin = [line[0][0], line[0][1]];
    let frame = Frame { origin, cos_a: js::cos(angle), sin_a: js::sin(angle) };
    line = line
        .iter()
        .map(|q| {
            let g = frame.to_game(q[0], q[1]);
            [g[0], g[1], q[2]]
        })
        .collect();
    println!("Real north is {} degrees from the game's -z", to_fixed(angle * 180.0 / PI, 1));

    // ------------------------------------------------------------------ gates
    let profile_at = |g: f64| -> f64 {
        let gg = if g < PROFILE[0][0] { g + n_gps } else { g };
        for k in 0..PROFILE.len() - 1 {
            let [a, ha] = PROFILE[k];
            let [b, hb] = PROFILE[k + 1];
            if gg >= a && gg <= b {
                return ha + (hb - ha) * (gg - a) / (b - a);
            }
        }
        0.0
    };
    let nl = line.len();
    let gps_distance = |u: f64, g: f64| (near(gps_index(u), g, n_gps) - g).abs();
    let in_range = |u: f64, r: [f64; 2]| {
        let g = gps_index(u);
        if r[0] <= r[1] {
            g >= r[0] && g <= r[1]
        } else {
            g >= r[0] || g <= r[1]
        }
    };
    let mut checkpoints: Vec<Gate> = Vec::new();
    for r in GATE_RANGES {
        let range = [r[0] % n_gps, r[1] % n_gps];
        let mut best: Option<Gate> = None;
        for i in 0..nl {
            if !in_range(line[i][2], range) {
                continue;
            }
            let q = line[i];
            let t = tangent_at(&line, i, 4);
            let mut clear = f64::INFINITY;
            for (j, lj) in line.iter().enumerate().take(nl) {
                if along_road(j, i, nl) > 60.0 {
                    clear = js::min(clear, hypot2(lj[0] - q[0], lj[1] - q[1]));
                }
            }
            let t1 = tangent_at(&line, (i + 5) % nl, 2);
            let t2 = tangent_at(&line, (i + nl - 5) % nl, 2);
            let axis = if t[1].abs() > t[0].abs() { 0 } else { 1 };
            let mut straightness = f64::INFINITY;
            for v in [t, t1, t2] {
                straightness = js::min(straightness, v[if axis == 0 { 1 } else { 0 }].abs());
            }
            if clear < 36.0 {
                continue;
            }
            let slope = (profile_at(gps_index(line[(i + 3) % nl][2])) - profile_at(gps_index(line[(i + nl - 3) % nl][2]))).abs() * HEIGHT_SCALE
                / (6.0 * SPACING);
            let score = js::min(straightness, 0.95) - slope * 2.0;
            if best.as_ref().is_none_or(|b| score > b.score) {
                best = Some(Gate {
                    index: i,
                    gx: js::math_round(q[0] / GRID),
                    gz: js::math_round(q[1] / GRID),
                    rotation: axis as f64,
                    straightness: Some(straightness),
                    clear,
                    slope,
                    score,
                    y: 0.0,
                });
            }
        }
        match best {
            Some(b) => checkpoints.push(b),
            None => bail!("No room for a checkpoint between GPS points {},{}", js::num(range[0]), js::num(range[1])),
        }
    }
    let finish_index = nl - js::math_round(20.0 / SPACING) as usize;
    let mut finish = Gate { index: finish_index, gx: 0.0, gz: 4.0, rotation: 0.0, ..Gate::default() }; // 20 m behind the start line: its own cell on the mini-map
    for g in checkpoints.iter().cloned().chain(std::iter::once(finish.clone())) {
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
    let (pts, _) = relax(line, &pinned)?;
    line = pts;
    let nl = line.len();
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
    let mut height: Vec<f64> = line.iter().map(|q| profile_at(gps_index(q[2])) * HEIGHT_SCALE).collect();
    for _ in 0..5 {
        // long vertical curves: a moving average over 54 m
        let old = height.clone();
        for i in 0..nl {
            let mut sum = 0.0;
            for o in -9i64..=9 {
                sum += old[((i as i64 + o + nl as i64) % nl as i64) as usize];
            }
            height[i] = sum / 19.0;
        }
    }
    {
        let mut targets: Vec<(usize, Option<usize>)> = (0..checkpoints.len()).map(|k| (checkpoints[k].index, Some(k))).collect();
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
        let mut weight = level;
        for _ in 0..2 {
            let old = weight.clone();
            for i in 0..nn {
                let mut t = 0.0;
                for o in -3i64..=3 {
                    t += old[((i as i64 + o + nn as i64) % nn as i64) as usize];
                }
                weight[i] = t / 7.0;
            }
        }
        let grade: Vec<f64> = (0..nn).map(|i| height[(i + 1) % nn] - height[i]).collect();
        let sign = |g: f64| if g.abs() < 1e-4 { 0.0 } else { js::sign(g) };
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
                // no stretch steeper than MAX_GRADE: what is over goes to the gentler parts of the same run
                let cap = MAX_GRADE * SPACING;
                for _pass in 0..30 {
                    let (mut excess, mut room) = (0.0, 0.0);
                    for j in 0..len {
                        let i = (i0 + j) % nn;
                        let g = moved[i].abs();
                        if g > cap {
                            excess += g - cap;
                            moved[i] = sg * cap;
                        } else {
                            room += (cap - g) * weight[i];
                        }
                    }
                    if excess < 1e-6 || room < 1e-9 {
                        break;
                    }
                    for j in 0..len {
                        let i = (i0 + j) % nn;
                        let g = moved[i].abs();
                        if g < cap {
                            moved[i] += sg * excess * (cap - g) * weight[i] / room;
                        }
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

    // ------------------------------------------------------------------ the road ribbon
    let mut parts = Parts::default();
    let half = half_widths(&line, ROAD_HALF);
    let section: Vec<Section> = line
        .iter()
        .enumerate()
        .map(|(i, q)| {
            let t = tangent_at(&line, i, 1);
            Section { t, n: [-t[1], 0.0, t[0]], q: [q[0], q[1]], h: height[i], half: half[i], gravel: [0.0, 0.0], runoff: [0.0, 0.0] }
        })
        .collect();
    let (mut folds, mut closest, mut tightest) = (0usize, f64::INFINITY, f64::INFINITY);
    for i in 0..nl {
        let a = &section[i];
        let b = &section[(i + 1) % nl];
        for sd in [-1.0, 1.0] {
            let p0 = a.at(sd * a.w(sd), 0.0);
            let p1 = b.at(sd * b.w(sd), 0.0);
            if (p1[0] - p0[0]) * a.t[0] + (p1[2] - p0[2]) * a.t[1] <= 0.0 {
                folds += 1;
            }
        }
        for j in i + 1..nl {
            if along_road(i, j, nl) > 80.0 {
                let dx = line[j][0] - line[i][0];
                let dz = line[j][1] - line[i][1];
                let d = hypot2(dx, dz);
                if d > 60.0 {
                    continue;
                }
                let si = crate::road::sign_or_1(dx * a.n[0] + dz * a.n[2]);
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
    let corner: Vec<bool> = (0..nl)
        .map(|i| {
            let mut r = f64::INFINITY;
            for o in -4i64..=4 {
                r = js::min(r, radius_at(&line, ((i as i64 + o + nl as i64) % nl as i64) as usize, 4));
            }
            r < 110.0
        })
        .collect();
    // Two roads: MonacoRoad, for every mode, and MonacoRoadOpen, the same with the pit lane, for the endurance
    // races. MonacoRoad must never change (the records made on it would be refused): the open road only adds to it.
    let pit_at = pit_lane::profile(nl, PIT_FROM, PIT_TO, PIT_TAPER, PIT_TAPER);
    let roads = ["MonacoRoad", "MonacoRoadOpen"];
    for i in 0..nl {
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
        // the asphalt in 8 lanes and 3 steps along
        for k in 0..3 {
            for m in 0..8 {
                let pp = |c: &Section, f: f64| c.at(-c.e(-1.0) + f * (c.e(-1.0) + c.e(1.0)), 0.0);
                let along = |f: f64, t: f64| -> V3 {
                    let p = pp(a, f);
                    let q = pp(b, f);
                    [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t, p[2] + (q[2] - p[2]) * t]
                };
                let (kf, mf) = (k as f64, m as f64);
                for mesh in roads {
                    parts.quad(mesh, "Road", along(mf / 8.0, kf / 3.0), along((mf + 1.0) / 8.0, kf / 3.0), along((mf + 1.0) / 8.0, (kf + 1.0) / 3.0), along(mf / 8.0, (kf + 1.0) / 3.0), [0.0, 1.0, 0.0]);
                }
            }
        }
        for sd in [-1.0f64, 1.0] {
            let out = [a.n[0] * sd, 0.0, a.n[2] * sd];
            let inward = [-out[0], 0.0, -out[2]];
            let ky = if corner[i] { 0.05 } else { 0.01 };
            for mesh in roads {
                strip(&mut parts, mesh, kerb, a, b, &|c| sd * c.e(sd), 0.0, &|c| sd * c.k(sd), ky, [0.0, 1.0, 0.0]);
            }
            // the mouth of the pit lane: the open road has asphalt where the barrier stands
            let open = sd == PIT.side && pit_lane::mouth(pit_at[i], pit_at[j]);
            let barrier: &[&str] = if open { &roads[..1] } else { &roads };
            if open {
                strip(&mut parts, roads[1], "Road", a, b, &|c| sd * c.k(sd), ky, &|c| sd * c.w(sd), 0.0, [0.0, 1.0, 0.0]);
            }
            for mesh in barrier {
                strip(&mut parts, mesh, "RoadBarrier", a, b, &|c| sd * c.k(sd), ky, &|c| sd * c.k(sd), WALL_H, inward); // the face the cars hit
            }
            for mesh in barrier {
                strip(&mut parts, mesh, "RoadBarrier", a, b, &|c| sd * c.k(sd), WALL_H, &|c| sd * c.w(sd), WALL_H, [0.0, 1.0, 0.0]);
            }
            for mesh in barrier {
                strip(&mut parts, mesh, "RoadBarrier", a, b, &|c| sd * c.w(sd), WALL_H, &|c| sd * c.w(sd), -8.0, out); // down to the ground, wherever the town is lower
            }
        }
    }
    // the pit lane itself, in the open road only
    for i in 0..nl {
        let j = (i + 1) % nl;
        if let (Some(pa), Some(pb)) = (pit_at[i], pit_at[j]) {
            let mut q = |material: &str, a: V3, b: V3, c: V3, d: V3, towards: V3| parts.quad("MonacoRoadOpen", material, a, b, c, d, towards);
            pit_lane::lane(&PIT, &mut q, &section[i], &section[j], pa, pb, WALL, WALL_H);
        }
    }
    // the grid's boxes along the centreline behind the start line (the straight bends a little): where the middle of
    // each box is [x, z, height of the road] and the road's direction there [x, z]
    let mut grid_slots: Vec<Value> = Vec::new();
    for k in 0..GRID_SLOTS {
        let f = nl as f64 - (GRID_FIRST + k as f64 * GRID_GAP) / SPACING;
        let i = f.floor() as usize;
        let j = (i + 1) % nl;
        let t = f - i as f64;
        let q = [line[i][0] + (line[j][0] - line[i][0]) * t, line[i][1] + (line[j][1] - line[i][1]) * t];
        let y = height[i] + (height[j] - height[i]) * t;
        let d = tangent_at(&line, i, 2);
        let u = if k % 2 == 0 { GRID_SIDE } else { -GRID_SIDE };
        grid_slots.push(nums(&[q[0] - d[1] * u, q[1] + d[0] * u, y, d[0], d[1]].map(|v| fix(v, 3))));
    }

    // ------------------------------------------------------------------ start line, checkpoint and finish gates (road along z)
    let line_y = -0.4;
    let e = ROAD_HALF;
    let line_across = |parts: &mut Parts, mesh: &str, material: &str, depth: f64| {
        parts.quad(mesh, material, [-e, line_y, -depth / 2.0], [e, line_y, -depth / 2.0], [e, line_y, depth / 2.0], [-e, line_y, depth / 2.0], [0.0, 1.0, 0.0]);
    };
    let gate_part = |parts: &mut Parts, mesh: &str, banner: &str| {
        let post = w_back + 1.2;
        for sd in [-1.0f64, 1.0] {
            parts.box_(mesh, "RoadBarrier", sd * post - 0.3, 0.0, -0.3, sd * post + 0.3, 6.4, 0.3);
        }
        parts.box_(mesh, banner, -post, 5.4, -0.2, post, 6.4, 0.2);
    };
    line_across(&mut parts, "MonacoStart", "StartLine", 0.6);
    line_across(&mut parts, "MonacoCheckpoint", "Checkpoint", 1.0);
    gate_part(&mut parts, "MonacoCheckpoint", "Checkpoint");
    for k in 0..10 {
        for r in 0..2 {
            let (kf, rf) = (k as f64, r as f64);
            parts.quad(
                "MonacoFinish",
                if (k + r) % 2 == 1 { "FinishWhite" } else { "FinishBlack" },
                [-e + kf * 1.5, line_y, rf * 0.9 - 0.9],
                [-e + (kf + 1.0) * 1.5, line_y, rf * 0.9 - 0.9],
                [-e + (kf + 1.0) * 1.5, line_y, rf * 0.9],
                [-e + kf * 1.5, line_y, rf * 0.9],
                [0.0, 1.0, 0.0],
            );
        }
    }
    gate_part(&mut parts, "MonacoFinish", "Finish");

    // ------------------------------------------------------------------ tiles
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

    // ------------------------------------------------------------------ monaco.glb
    let glb_bytes = glb::write(&parts, &glb::base_materials(false), "GoofyTrack make_monaco.js", "Monaco");
    let road_triangles = parts.triangles("MonacoRoad");

    // ------------------------------------------------------------------ monaco.json
    let step = 4usize; // one waypoint every 12 m
    let game_outline = |list: &[[f64; 2]]| Value::Array(list.iter().map(|p| nums(&frame.to_game(p[0], p[1]).map(round1))).collect());
    let index_of_gps = |g: f64| -> usize {
        let mut best = 0;
        for (i, q) in line.iter().enumerate() {
            if gps_distance(q[2], g) < gps_distance(line[best][2], g) {
                best = i;
            }
        }
        best
    };
    let mut places = Map::new();
    for (name, g) in PLACES {
        places.insert(name.to_string(), n(js::math_round(index_of_gps(g) as f64 / step as f64)));
    }
    let gate_json = |g: &Gate| obj(vec![("gx", n(g.gx)), ("gy", n(g.y)), ("gz", n(g.gz)), ("rotation", n(g.rotation))]);
    let waypoints: Vec<Value> = (0..nl)
        .filter(|i| i % step == 0)
        .enumerate()
        .map(|(k, i)| {
            let q = line[i];
            nums(&[round1(q[0]), round1(q[1]), fix(height[k * step], 2), round1(half[k * step][0]), round1(half[k * step][1])])
        })
        .collect();
    let fine: Vec<Value> = (0..nl)
        .map(|i| nums(&[fix(line[i][0], 2), fix(line[i][1], 2), fix(height[i], 2), fix(half[i][0], 2), fix(half[i][1], 2)]))
        .collect();
    let north = {
        let a = frame.to_game(origin[0], origin[1]);
        let b = frame.to_game(origin[0], origin[1] - 1000.0);
        nums(&[(b[0] - a[0]) / 1000.0, (b[1] - a[1]) / 1000.0].map(|v| fix(v, 4)))
    };
    let wat = water();
    let mut doc = Map::new();
    doc.insert("ids".into(), obj(vec![("road", n(IDS[0] as f64)), ("start", n(IDS[1] as f64)), ("checkpoint", n(IDS[2] as f64)), ("finish", n(IDS[3] as f64))]));
    doc.insert("openRoad".into(), n(OPEN_ROAD as f64));
    doc.insert("lapLength".into(), n(js::math_round(lap_length)));
    doc.insert("roadHalfWidth".into(), n(ROAD_HALF));
    doc.insert("gateWidth".into(), n(2.0 * w_back + 6.0));
    doc.insert("level".into(), n(LEVEL)); // grid height of the start line: 5 m above the plain
    doc.insert("finish".into(), gate_json(&finish));
    doc.insert("checkpoints".into(), Value::Array(checkpoints.iter().map(gate_json).collect()));
    doc.insert("roadCells".into(), Value::Array(cells.iter().filter(|c| !gate_cells.contains(c)).map(|c| nums(&[c.0 as f64, c.1 as f64])).collect()));
    // centreline [x, z, height of the road, width of the asphalt on the left, on the right] and the waypoint index of each named place
    doc.insert("waypoints".into(), Value::Array(waypoints));
    doc.insert("places".into(), Value::Object(places));
    doc.insert("pit".into(), pit_lane::record(&PIT, &pit_at, &line, 1.0));
    doc.insert(
        "grid".into(),
        obj(vec![("first", n(GRID_FIRST)), ("gap", n(GRID_GAP)), ("side", n(GRID_SIDE)), ("slots", Value::Array(grid_slots))]),
    );
    doc.insert("fine".into(), Value::Array(fine));
    doc.insert("fineStep".into(), n(step as f64));
    doc.insert("north".into(), north);
    doc.insert("water".into(), game_outline(&wat));
    doc.insert("quays".into(), game_outline(&wat[QUAYS[0]..=QUAYS[1]]));
    doc.insert(
        "jetties".into(),
        Value::Array(
            JETTIES
                .iter()
                .map(|(from, to, hw)| {
                    obj(vec![
                        ("from", nums(&frame.to_game(from[0], from[1]).map(round1))),
                        ("to", nums(&frame.to_game(to[0], to[1]).map(round1))),
                        ("half", n(*hw)),
                    ])
                })
                .collect(),
        ),
    );
    doc.insert("rock".into(), obj(vec![("height", n(ROCK_HEIGHT)), ("outline", game_outline(&ROCK))]));
    let json = js::stringify(&Value::Object(doc));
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
    let _ = s("");
    Ok((glb_bytes, json))
}
