//! Builds "Goofy Coaster", a stunt circuit drawn in space rather than on a map (tools/make_stunt.js):
//!
//!   tracks/coaster/coaster.glb    the track as custom track parts (a ribbon with walls that climbs, rolls and
//!                                 loops, start line, checkpoint and finish gates)
//!   tracks/coaster/coaster.json   where the gates go, and the line the track follows
//!
//! The lap is described below as a list of moves (LAYOUT), followed by a pen that keeps a position and a frame:
//! straight on, turn, pitch up or down, bank, loop, jump (a gap in the road). The lap closes itself: the last move
//! joins the start line. Unlike the circuits of `circuit` the road here is a slab with nothing under it, so it can
//! pass over itself, bank to the vertical and go upside down.
//!
//!   goofy-circuits stunt            builds the files
//!   goofy-circuits stunt --check    only says where the lap goes and what it comes close to

use crate::circuits;
use crate::glb;
use crate::js::{self, fix, hypot, n, nums, obj, to_fixed};
use crate::paths::{self, Dirs};
use crate::road::{v3, Parts, GRID, V3};
use anyhow::Result;
use serde_json::{Map, Value};
use std::collections::HashSet;
use std::f64::consts::PI;

const STEP: f64 = 2.0; // metres between two cross-sections
const HALF: f64 = 6.5; // half width of the road
const WALL: f64 = 0.5;
const WALL_H: f64 = 1.1;
const SLAB: f64 = 0.5;
const START_HEIGHT: f64 = 60.0; // height of the start line in the design below (only differences matter)
const D: f64 = PI / 180.0;

/// straight(length, pitch)   pitch: the slope reached at the end of the move, in degrees (it eases in)
/// turn(angle, radius, bank, pitch, lead, out)   angle > 0 turns right; bank: lean into the turn, in degrees;
///                               lead, out: length over which the road leans in and levels out again
/// loop(radius, shift)           a full vertical loop, sliding `shift` metres sideways so it clears itself
/// jump(gap, drop)               the road stops for `gap` metres and resumes `drop` metres lower
/// gate()                        a level stretch on the game's grid with a checkpoint on it
/// widen(half)                   road half width from here on
enum Move {
    Straight(f64, Option<f64>),
    Turn { angle: f64, radius: f64, bank: f64, pitch: Option<f64>, lead: f64, out: f64 },
    Loop(f64, f64),
    Jump(f64, f64),
    Gate,
    Widen(f64),
    Close,
}

use Move::*;

const fn turn(angle: f64, radius: f64, bank: f64, lead: f64, out: f64) -> Move {
    Turn { angle, radius, bank, pitch: None, lead, out }
}

fn layout() -> Vec<(&'static str, Move)> {
    vec![
        ("straight", Straight(24.0, None)), // the start, up on its tower
        ("straight", Straight(60.0, Some(-28.0))), // over the edge
        ("straight", Straight(42.0, Some(-28.0))), // the big drop
        ("straight", Straight(56.0, Some(0.0))),
        ("gate", Gate), // 1: at the foot of the drop
        ("straight", Straight(16.0, None)),
        ("loop", Loop(24.0, 18.0)), // the loop
        ("straight", Straight(30.0, None)),
        ("straight", Straight(60.0, Some(9.0))), // up a hill...
        ("straight", Straight(50.0, Some(0.0))),
        ("widen", Widen(9.0)),
        ("jump", Jump(16.0, 3.0)), // ...and off its edge, onto a wide landing
        ("straight", Straight(110.0, Some(-1.5))),
        ("widen", Widen(6.5)),
        ("straight", Straight(30.0, Some(0.0))),
        ("turn", turn(180.0, 65.0, 72.0, 60.0, 170.0)), // the wall ride: half a circle on a wall of 70 degrees
        ("straight", Straight(30.0, None)),
        ("gate", Gate), // 2: out of the wall ride
        ("turn", Turn { angle: -450.0, radius: 68.0, bank: 68.0, pitch: Some(4.6), lead: 70.0, out: 170.0 }), // the corkscrew: a turn and a quarter, climbing
        ("straight", Straight(40.0, Some(0.0))),
        ("gate", Gate), // 3: at the top of the corkscrew
        ("straight", Straight(26.0, Some(-6.0))), // three waves
        ("straight", Straight(26.0, Some(6.0))),
        ("straight", Straight(26.0, Some(-6.0))),
        ("straight", Straight(26.0, Some(6.0))),
        ("straight", Straight(26.0, Some(-6.0))),
        ("straight", Straight(26.0, Some(0.0))),
        ("straight", Straight(30.0, None)),
        ("widen", Widen(11.0)),
        ("jump", Jump(26.0, 5.0)), // the canyon jump
        ("straight", Straight(120.0, Some(-2.0))),
        ("widen", Widen(6.5)),
        ("straight", Straight(24.0, Some(0.0))),
        ("turn", turn(90.0, 70.0, 45.0, 50.0, 110.0)),
        ("straight", Straight(30.0, None)),
        ("gate", Gate), // 4
        ("turn", turn(90.0, 75.0, 40.0, 50.0, 100.0)),
        ("straight", Straight(50.0, Some(-15.0))), // the camel's back: down 20 m...
        ("straight", Straight(40.0, Some(-15.0))),
        ("straight", Straight(70.0, Some(13.0))), // ...up again...
        ("straight", Straight(40.0, Some(13.0))),
        ("straight", Straight(60.0, Some(-10.0))), // ...over the hump (the wheels leave the road)
        ("straight", Straight(50.0, Some(0.0))),
        ("turn", turn(-55.0, 90.0, 30.0, 40.0, 60.0)), // a banked S
        ("turn", turn(55.0, 90.0, 30.0, 40.0, 60.0)),
        ("close", Close), // round to the start
    ]
}

fn ease(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

struct Frame {
    f: V3,
    u: V3,
    r: V3,
}

/// forward, up and right of the road from heading (0 = towards -z, growing to the right), pitch and bank
fn frame(yaw: f64, pitch: f64, bank: f64) -> Frame {
    let f = [js::sin(yaw) * js::cos(pitch), js::sin(pitch), -js::cos(yaw) * js::cos(pitch)];
    let nn = [-js::sin(yaw) * js::sin(pitch), js::cos(pitch), js::cos(yaw) * js::sin(pitch)]; // up, before banking
    let r0 = v3::cross(f, nn);
    let u = v3::unit(v3::add([nn[0] * js::cos(bank), nn[1] * js::cos(bank), nn[2] * js::cos(bank)], r0, js::sin(bank)));
    Frame { f, u, r: v3::cross(f, u) }
}

#[derive(Clone)]
struct Sample {
    p: V3,
    f: V3,
    u: V3,
    r: V3,
    half: f64,
    mv: usize,
    gap: bool,
    looped: bool,
    gate: bool,
}

#[derive(Default, Clone, Copy)]
struct Extra {
    gap: bool,
    looped: bool,
}

struct Pen {
    p: V3,
    yaw: f64,
    pitch: f64,
    bank: f64,
    half: f64,
    samples: Vec<Sample>,
    gates: Vec<usize>,
    move_index: usize,
}

#[derive(Default)]
struct Run {
    yaw: f64,
    ramp: Option<&'static str>,
    pitch: Option<f64>,
    bank: Option<f64>,
    shift: f64,
    pitch_turn: Option<f64>,
    extra: Extra,
}

impl Pen {
    fn put(&mut self, extra: Extra) {
        let fr = frame(self.yaw, self.pitch, self.bank);
        self.samples.push(Sample { p: self.p, f: fr.f, u: fr.u, r: fr.r, half: self.half, mv: self.move_index, gap: extra.gap, looped: extra.looped, gate: false });
    }

    /// advance along the frame, the angles changing smoothly from their values at the start of the move
    fn run(&mut self, length: f64, o: Run) {
        // ramp: the turn tightens ('in') or opens ('out') along the move, so that the road leans as much as it turns
        let turned = |t: f64| o.yaw * (if o.ramp == Some("in") { t * t } else if o.ramp == Some("out") { 2.0 * t - t * t } else { t });
        let nn = js::max(1.0, js::math_round(length / STEP)) as usize;
        let nf = nn as f64;
        let ds = length / nf;
        let (y0, p0, b0) = (self.yaw, self.pitch, self.bank);
        for i in 1..=nn {
            let t = i as f64 / nf;
            let mid = (i as f64 - 0.5) / nf;
            let pitch_at = |t: f64| match (o.pitch_turn, o.pitch) {
                (Some(pt), _) => p0 + pt * t,
                (None, None) => p0,
                (None, Some(pi)) => p0 + (pi - p0) * ease(t),
            };
            let bank_at = |t: f64| match o.bank {
                None => b0,
                Some(b) => b0 + (b - b0) * ease(t),
            };
            let at = frame(y0 + turned(mid), pitch_at(mid), bank_at(mid));
            self.p = v3::add(self.p, at.f, ds);
            if o.shift != 0.0 {
                let pt = o.pitch_turn.unwrap_or(0.0);
                let sp = js::sin(p0 + pt * mid);
                let side = [-js::sin(self.yaw) * sp, js::cos(p0 + pt * mid), js::cos(self.yaw) * sp];
                self.p = v3::add(self.p, v3::cross(at.f, side), o.shift / nf);
            }
            self.yaw = y0 + turned(t);
            self.pitch = pitch_at(t);
            self.bank = bank_at(t);
            self.put(o.extra);
        }
    }

    /// a smooth join from the pen to a given place and heading, level at both ends (cubic Hermite)
    fn join(&mut self, target: V3, yaw: f64, extra: Extra, tension: f64) {
        let from = self.p;
        let a = frame(self.yaw, self.pitch, 0.0).f;
        let b = frame(yaw, 0.0, 0.0).f;
        let l = hypot(&[target[0] - from[0], target[1] - from[1], target[2] - from[2]]) * tension;
        let at = |t: f64| -> V3 {
            let t3 = js::pow(t, 3.0);
            let h1 = 2.0 * t3 - 3.0 * t * t + 1.0;
            let h2 = t3 - 2.0 * t * t + t;
            let h3 = -2.0 * t3 + 3.0 * t * t;
            let h4 = t3 - t * t;
            let mut out = [0.0; 3];
            for k in 0..3 {
                out[k] = h1 * from[k] + h2 * a[k] * l + h3 * target[k] + h4 * b[k] * l;
            }
            out
        };
        let mut length = 0.0;
        let mut prev = from;
        for i in 1..=200 {
            let q = at(i as f64 / 200.0);
            length += hypot(&[q[0] - prev[0], q[1] - prev[1], q[2] - prev[2]]);
            prev = q;
        }
        let nn = js::max(2.0, js::math_round(length / STEP)) as usize;
        let nf = nn as f64;
        for i in 1..=nn {
            let q = at(i as f64 / nf);
            let hi = at(js::min(1.0, i as f64 / nf + 1e-3));
            let lo = at(js::max(0.0, i as f64 / nf - 1e-3));
            let d = v3::unit([hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]]);
            self.p = q;
            self.yaw = js::atan2(d[0], -d[2]);
            self.pitch = js::asin(js::max(-1.0, js::min(1.0, d[1])));
            self.bank = 0.0;
            self.put(extra);
        }
        self.p = target;
        self.yaw = yaw;
        self.pitch = 0.0;
    }
}

fn snap(v: f64) -> f64 {
    js::math_round(v / GRID) * GRID
}

pub fn run(dirs: &Dirs, check: bool) -> Result<()> {
    let cfg = circuits::get("coaster").unwrap();
    let key = cfg.key;
    let name = cfg.mesh;
    let moves = layout();
    let mut pen = Pen { p: [0.0, START_HEIGHT, 0.0], yaw: 0.0, pitch: 0.0, bank: 0.0, half: HALF, samples: Vec::new(), gates: Vec::new(), move_index: 0 };
    pen.put(Extra::default());
    let quarter = |pen: &Pen| js::math_round(pen.yaw / (PI / 2.0)) * (PI / 2.0);
    for (_, mv) in &moves {
        pen.move_index += 1;
        match mv {
            Straight(len, pitch) => pen.run(*len, Run { pitch: pitch.map(|p| p * D), bank: Some(0.0), ..Run::default() }),
            Turn { angle, radius, bank, pitch, lead, out } => {
                let (a, b) = (*angle, *radius);
                let arc = a.abs() * D * b;
                let (lead, out) = (*lead, *out);
                let bank = bank * D * js::sign(a);
                let pitch = pitch.map(|p| p * D);
                // lean in while the turn tightens over the first stretch, out while it opens over the last one
                // (the way out is long: a road that levels out faster than the car can roll with it drops away from
                // under its wheels)
                let kappa = js::sign(a) / b;
                let mid = js::max(STEP, arc - (lead + out) / 2.0);
                pen.run(lead, Run { yaw: kappa * lead / 2.0, ramp: Some("in"), bank: Some(bank), pitch, ..Run::default() });
                pen.run(mid, Run { yaw: a * D - kappa * (lead + out) / 2.0, ..Run::default() });
                pen.run(out, Run { yaw: kappa * out / 2.0, ramp: Some("out"), bank: Some(0.0), ..Run::default() });
            }
            Loop(a, b) => {
                let (a, b) = (*a, *b);
                // The loop slides sideways as it goes round: a car that comes in pointing that much to the side
                // follows it without steering. So the road bends by that angle just before the loop, and back just after it.
                let skew = js::atan(b / (2.0 * PI * a));
                let bend = 150.0 * skew;
                pen.run(bend, Run { yaw: skew, ..Run::default() });
                pen.yaw -= skew;
                pen.run(2.0 * PI * a, Run { pitch_turn: Some(2.0 * PI), shift: b, extra: Extra { looped: true, gap: false }, ..Run::default() });
                pen.pitch = 0.0;
                pen.yaw += skew;
                pen.run(bend, Run { yaw: -skew, ..Run::default() });
            }
            Jump(a, b) => {
                pen.run(*a, Run { extra: Extra { gap: true, looped: false }, ..Run::default() });
                pen.p = v3::add(pen.p, [0.0, -*b, 0.0], 1.0);
                pen.pitch = 0.0;
                pen.samples.last_mut().unwrap().gap = true;
                pen.put(Extra::default());
            }
            Widen(a) => pen.half = *a,
            Gate => {
                // onto the grid: 44 m to drift to the nearest grid line and height, heading along an axis, then level through the gate
                let yaw = quarter(&pen);
                let f = frame(yaw, 0.0, 0.0).f;
                let target = v3::add(pen.p, f, 44.0).map(snap);
                pen.join(target, yaw, Extra::default(), 1.0);
                pen.run(12.0, Run { pitch: Some(0.0), ..Run::default() });
                let at = pen.samples.len() - 1 - js::math_round(12.0 / STEP) as usize;
                pen.gates.push(at);
                pen.run(12.0, Run { pitch: Some(0.0), ..Run::default() });
                pen.samples[at].gate = true;
            }
            Close => {
                // through a point beside the lap, then onto the start straight from behind
                let start = [0.0, START_HEIGHT, 70.0];
                pen.join(start, 0.0, Extra::default(), 1.0);
                pen.run(70.0 - STEP, Run { pitch: Some(0.0), ..Run::default() });
            }
        }
    }
    let mut samples = pen.samples;
    let gates = pen.gates;
    let nn = samples.len();
    // the road widens and narrows over 30 m, never in a step (a step is a wall across the road)
    {
        let half: Vec<f64> = samples.iter().map(|s| s.half).collect();
        for (i, s) in samples.iter_mut().enumerate() {
            let mut t = 0.0;
            for o in -7i64..=7 {
                t += half[((i as i64 + o + nn as i64) % nn as i64) as usize];
            }
            s.half = t / 15.0;
        }
    }
    let mut lap_length = 0.0;
    for (i, q) in samples.iter().enumerate() {
        let b = &samples[(i + 1) % nn];
        lap_length += hypot(&[b.p[0] - q.p[0], b.p[1] - q.p[1], b.p[2] - q.p[2]]);
    }

    // ------------------------------------------------------------------ what the lap looks like
    let lowest = samples.iter().map(|s| s.p[1]).fold(f64::INFINITY, js::min);
    let highest = samples.iter().map(|s| s.p[1]).fold(f64::NEG_INFINITY, js::max);
    let (mut closest, mut closest_at) = (f64::INFINITY, [0usize, 0usize]);
    let mut i = 0;
    while i < nn {
        let mut j = i + 2;
        while j < nn {
            if (js::min((j - i) as f64, (nn - (j - i)) as f64)) * STEP >= 70.0 {
                let (a, b) = (&samples[i], &samples[j]);
                let d = hypot(&[a.p[0] - b.p[0], a.p[1] - b.p[1], a.p[2] - b.p[2]]);
                if d < closest {
                    closest = d;
                    closest_at = [i, j];
                }
            }
            j += 2;
        }
        i += 2;
    }
    let (first, last) = (&samples[0], &samples[nn - 1]);
    let gap_to_start = hypot(&[last.p[0] - first.p[0], last.p[1] - first.p[1], last.p[2] - first.p[2]]);
    println!(
        "Lap {} m, {} cross-sections, from {} m to {} m; last section {} m from the first",
        js::num(js::math_round(lap_length)),
        nn,
        to_fixed(lowest, 1),
        to_fixed(highest, 1),
        to_fixed(gap_to_start, 2)
    );
    let p0 = |i: usize| samples[i].p.iter().map(|&v| to_fixed(v, 0)).collect::<Vec<_>>().join(",");
    println!(
        "Closest two stretches: {} m apart (moves {} and {}, at {} and {})",
        to_fixed(closest, 1),
        samples[closest_at[0]].mv,
        samples[closest_at[1]].mv,
        p0(closest_at[0]),
        p0(closest_at[1])
    );
    println!(
        "Gates at {}",
        gates
            .iter()
            .map(|&i| format!(
                "{} heading {}",
                samples[i].p.iter().map(|&v| js::num(fix(v, 2))).collect::<Vec<_>>().join(" "),
                js::num(js::math_round(js::atan2(samples[i].f[0], -samples[i].f[2]) / D))
            ))
            .collect::<Vec<_>>()
            .join(" | ")
    );
    let mut move_ends: Vec<(usize, usize)> = Vec::new(); // move -> last sample of it
    for (i, s) in samples.iter().enumerate() {
        match move_ends.iter_mut().find(|(m, _)| *m == s.mv) {
            Some(e) => e.1 = i,
            None => move_ends.push((s.mv, i)),
        }
    }
    move_ends.sort();
    println!(
        "Moves end at {}",
        move_ends
            .iter()
            .map(|&(m, i)| format!("{}:{}({})", m, if m >= 1 && m <= moves.len() { moves[m - 1].0 } else { "start" }, p0(i).replace("-0", "-0")))
            .collect::<Vec<_>>()
            .join(" ")
    );
    if check {
        return Ok(());
    }

    // ------------------------------------------------------------------ mesh
    let mut parts = Parts::default();
    let road = format!("{name}Road");
    // The parts are placed at the start line: heights are counted from there
    let s_local: Vec<Sample> = samples
        .iter()
        .map(|s| {
            let mut c = s.clone();
            c.p = [s.p[0], s.p[1] - START_HEIGHT, s.p[2]];
            c
        })
        .collect();
    let ss = &s_local;
    let at = |s: &Sample, across: f64, up: f64| v3::add(v3::add(s.p, s.r, across), s.u, up);
    let wall_of = |s: &Sample| WALL_H + 3.0 * js::min(1.0, s.r[1].abs() * 1.3);
    // Where the road rolls or curves in height, a cross-section every STEP metres is too coarse: a twisted
    // rectangle cut in two triangles has a ridge along its diagonal, and the car bounces from ridge to ridge. There
    // the road gets up to four times as many cross-sections, on a curve through the sections rather than straight
    // from one to the next, and narrower strips.
    let lerp = |a: V3, b: V3, t: f64| -> V3 { [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t] };
    let fine_angle = 0.4 * D;
    let fine_max = 8.0;
    let strips = 8usize;
    let lanes: Vec<[f64; 2]> = vec![[-1.0, -0.94], [-0.94, 0.0], [0.0, 0.94], [0.94, 1.0]];
    let mut fine_lanes: Vec<[f64; 2]> = vec![[-1.0, -0.94]];
    for k in 0..strips {
        let kf = k as f64;
        fine_lanes.push([-0.94 + kf * 1.88 / strips as f64, -0.94 + (kf + 1.0) * 1.88 / strips as f64]);
    }
    fine_lanes.push([0.94, 1.0]);
    let between = |i: usize, t: f64| -> Sample {
        let a = &ss[i];
        let b = &ss[(i + 1) % nn];
        let before = &ss[(i + nn - 1) % nn];
        let after = &ss[(i + 2) % nn];
        let mut p = lerp(a.p, b.p, t);
        if !before.gap && !b.gap {
            for k in 0..3 {
                p[k] = 0.5
                    * (2.0 * a.p[k]
                        + (b.p[k] - before.p[k]) * t
                        + (2.0 * before.p[k] - 5.0 * a.p[k] + 4.0 * b.p[k] - after.p[k]) * t * t
                        + (3.0 * a.p[k] - before.p[k] - 3.0 * b.p[k] + after.p[k]) * js::pow(t, 3.0));
            }
        }
        let mut s = a.clone();
        s.p = p;
        s.u = v3::unit(lerp(a.u, b.u, t));
        s.r = v3::unit(lerp(a.r, b.r, t));
        s.f = v3::unit(lerp(a.f, b.f, t));
        s.half = a.half + (b.half - a.half) * t;
        s
    };
    let mut fine_sections = 0usize;
    for i in 0..nn {
        let (sa, sb) = (&ss[i], &ss[(i + 1) % nn]);
        if sa.gap {
            continue;
        }
        let bend = js::acos(js::max(-1.0, js::min(1.0, v3::dot(sa.u, sb.u))));
        let m = js::max(1.0, js::min(fine_max, (bend / fine_angle).ceil())) as usize;
        if m > 1 {
            fine_sections += m;
        }
        // the asphalt in lanes, an edge line, then the walls; stunts are painted red and white
        let paint = if sa.looped || sa.u[1].abs() < 0.9 {
            if (i / 3) % 2 == 1 {
                "RoadEdgeRed"
            } else {
                "RoadEdgeWhite"
            }
        } else {
            "RoadEdgeWhite"
        };
        for k in 0..m {
            let a = if k == 0 { sa.clone() } else { between(i, k as f64 / m as f64) };
            let b = if k == m - 1 { sb.clone() } else { between(i, (k + 1) as f64 / m as f64) };
            let down = v3::neg(a.u);
            for &[u0, u1] in if m > 1 { &fine_lanes } else { &lanes } {
                let material = if ((u0 + u1).abs() / 2.0) > 0.94 { paint } else { "Road" };
                parts.quad(&road, material, at(&a, u0 * a.half, 0.0), at(&a, u1 * a.half, 0.0), at(&b, u1 * b.half, 0.0), at(&b, u0 * b.half, 0.0), a.u);
            }
            for sd in [-1.0f64, 1.0] {
                let out = [a.r[0] * sd, a.r[1] * sd, a.r[2] * sd];
                let inward = [-out[0], -out[1], -out[2]];
                let e = |q: &Sample| sd * q.half;
                let w = |q: &Sample| sd * (q.half + WALL);
                let (ha, hb) = (wall_of(&a), wall_of(&b)); // the walls grow with the banking
                parts.quad(&road, "RoadBarrier", at(&a, e(&a), 0.0), at(&a, e(&a), ha), at(&b, e(&b), hb), at(&b, e(&b), 0.0), inward);
                parts.quad(&road, "RoadBarrier", at(&a, e(&a), ha), at(&a, w(&a), ha), at(&b, w(&b), hb), at(&b, e(&b), hb), a.u);
                parts.quad(&road, "RoadBarrier", at(&a, w(&a), ha), at(&a, w(&a), -SLAB), at(&b, w(&b), -SLAB), at(&b, w(&b), hb), out);
            }
            parts.quad(
                &road,
                "RoadBarrier",
                at(&a, -a.half - WALL, -SLAB),
                at(&a, a.half + WALL, -SLAB),
                at(&b, b.half + WALL, -SLAB),
                at(&b, -b.half - WALL, -SLAB),
                down,
            );
        }
        // the open ends of a jump are closed
        let (a, b) = (sa, sb);
        let before = &ss[(i + nn - 1) % nn];
        if before.gap {
            parts.quad(
                &road,
                "RoadEdgeRed",
                at(a, -a.half - WALL, -SLAB),
                at(a, a.half + WALL, -SLAB),
                at(a, a.half + WALL, 0.0),
                at(a, -a.half - WALL, 0.0),
                v3::neg(a.f),
            );
        }
        if b.gap {
            parts.quad(&road, "RoadEdgeRed", at(b, -b.half - WALL, -SLAB), at(b, b.half + WALL, -SLAB), at(b, b.half + WALL, 0.0), at(b, -b.half - WALL, 0.0), b.f);
        }
    }
    // pillars under the level stretches, where nothing passes below
    let plain = -START_HEIGHT - 12.0;
    let mut i = 0;
    while i < nn {
        let s = &ss[i];
        if s.gap || s.looped || s.u[1] < 0.93 {
            i += 14;
            continue;
        }
        let mut clear = true;
        let mut j = 0;
        while j < nn && clear {
            let dj = if j > i { j - i } else { i - j };
            if js::min(dj as f64, (nn - dj) as f64) > 12.0
                && ss[j].p[1] < s.p[1] - 1.0
                && js::hypot2(ss[j].p[0] - s.p[0], ss[j].p[2] - s.p[2]) < ss[j].half + 4.0
            {
                clear = false;
            }
            j += 2;
        }
        if clear {
            parts.box_(&road, "RoadBarrier", s.p[0] - 0.7, plain, s.p[2] - 0.7, s.p[0] + 0.7, s.p[1] - SLAB, s.p[2] + 0.7);
        }
        i += 14;
    }
    // lines painted across the road at the start, the gates and the finish, a hair above the asphalt (level stretches)
    let paint_across = |parts: &mut Parts, i: usize, depth: f64, along: f64, material: &dyn Fn(usize) -> &'static str, lanes: usize| {
        let s = &ss[i];
        for k in 0..lanes {
            let u0 = -s.half + k as f64 * 2.0 * s.half / lanes as f64;
            let u1 = u0 + 2.0 * s.half / lanes as f64;
            let m = material(k);
            parts.quad(
                &road,
                m,
                v3::add(at(s, u0, 0.012), s.f, along),
                v3::add(at(s, u1, 0.012), s.f, along),
                v3::add(at(s, u1, 0.012), s.f, along + depth),
                v3::add(at(s, u0, 0.012), s.f, along + depth),
                s.u,
            );
        }
    };
    let finish_index = nn - js::math_round(20.0 / STEP) as usize;
    paint_across(&mut parts, 0, 0.6, -0.3, &|_| "StartLine", 1);
    for &g in &gates {
        paint_across(&mut parts, g, 1.0, -0.5, &|_| "Checkpoint", 1);
    }
    for r in 0..2usize {
        paint_across(&mut parts, finish_index, 0.9, r as f64 * 0.9 - 0.9, &|k| if (k + r) % 2 == 1 { "FinishWhite" } else { "FinishBlack" }, 10);
    }
    // start line, checkpoint and finish parts (road along z): the gantries; their own lines stay under the road
    let w = HALF + WALL;
    let line_y = -0.4;
    let line_across = |parts: &mut Parts, mesh: &str, material: &str, depth: f64| {
        parts.quad(mesh, material, [-HALF, line_y, -depth / 2.0], [HALF, line_y, -depth / 2.0], [HALF, line_y, depth / 2.0], [-HALF, line_y, depth / 2.0], [0.0, 1.0, 0.0]);
    };
    let gantry = |parts: &mut Parts, mesh: &str, banner: &str| {
        let post = w + 1.2;
        for sd in [-1.0f64, 1.0] {
            parts.box_(mesh, "RoadBarrier", sd * post - 0.3, -SLAB, -0.3, sd * post + 0.3, 6.4, 0.3);
        }
        parts.box_(mesh, banner, -post, 5.4, -0.2, post, 6.4, 0.2);
    };
    line_across(&mut parts, &format!("{name}Start"), "StartLine", 0.6);
    line_across(&mut parts, &format!("{name}Checkpoint"), "Checkpoint", 1.0);
    gantry(&mut parts, &format!("{name}Checkpoint"), "Checkpoint");
    line_across(&mut parts, &format!("{name}Finish"), "FinishWhite", 0.9);
    gantry(&mut parts, &format!("{name}Finish"), "Finish");

    // ------------------------------------------------------------------ the glb
    let glb_bytes = glb::write(&parts, &glb::base_materials(false), "GoofyTrack make_stunt.js", name);

    // ------------------------------------------------------------------ the json (same shape as the circuits')
    let level = js::math_round((START_HEIGHT - lowest) / GRID) + 3.0; // the lowest point of the lap is 15 m above the plain
    let mut cells: Vec<(i64, i64)> = Vec::new();
    let mut seen: HashSet<(i64, i64)> = HashSet::new();
    for s in ss {
        for u in [-s.half, 0.0, s.half] {
            let q = at(s, u, 0.0);
            let c = (js::math_round(q[0] / 20.0) as i64, js::math_round(q[2] / 20.0) as i64);
            if seen.insert(c) {
                cells.push(c);
            }
        }
    }
    let gate_of = |i: usize| -> [f64; 4] {
        let s = &ss[i];
        [js::math_round(s.p[0] / GRID), level + js::math_round(s.p[1] / GRID), js::math_round(s.p[2] / GRID), if s.f[0].abs() > 0.5 { 1.0 } else { 0.0 }]
    };
    let gate_json = |g: [f64; 4]| obj(vec![("gx", n(g[0])), ("gy", n(g[1])), ("gz", n(g[2])), ("rotation", n(g[3]))]);
    let checkpoints: Vec<[f64; 4]> = gates.iter().map(|&g| gate_of(g)).collect();
    let finish = gate_of(finish_index);
    let gate_cell = |gx: f64, gz: f64| (js::math_round(gx * GRID / 20.0) as i64, js::math_round(gz * GRID / 20.0) as i64);
    let mut gate_cells: HashSet<(i64, i64)> = HashSet::new();
    gate_cells.insert(gate_cell(0.0, 0.0));
    for c in checkpoints.iter().chain(std::iter::once(&finish)) {
        gate_cells.insert(gate_cell(c[0], c[2]));
    }
    let mut doc = Map::new();
    doc.insert("ids".into(), obj(vec![("road", n(cfg.ids[0] as f64)), ("start", n(cfg.ids[1] as f64)), ("checkpoint", n(cfg.ids[2] as f64)), ("finish", n(cfg.ids[3] as f64))]));
    doc.insert("lapLength".into(), n(js::math_round(lap_length)));
    doc.insert("roadHalfWidth".into(), n(HALF));
    doc.insert("gateWidth".into(), n(2.0 * w + 6.0));
    doc.insert("level".into(), n(level));
    doc.insert("finish".into(), gate_json(finish));
    doc.insert("checkpoints".into(), Value::Array(checkpoints.iter().map(|&g| gate_json(g)).collect()));
    doc.insert("roadCells".into(), Value::Array(cells.iter().filter(|c| !gate_cells.contains(c)).map(|c| nums(&[c.0 as f64, c.1 as f64])).collect()));
    // the line of the road, one point every STEP: [x, y, z] from the start line, and the road's up vector
    doc.insert(
        "fine".into(),
        Value::Array(
            ss.iter()
                .map(|s| {
                    let mut v: Vec<f64> = s.p.iter().map(|&x| fix(x, 2)).collect();
                    v.extend(s.u.iter().map(|&x| fix(x, 3)));
                    nums(&v)
                })
                .collect(),
        ),
    );
    let json = js::stringify(&Value::Object(doc));
    paths::write(&dirs.track_dir(key).join(format!("{key}.glb")), &glb_bytes)?;
    paths::write(&dirs.track_dir(key).join(format!("{key}.json")), json.as_bytes())?;
    let triangles = parts.triangles(&road);
    println!(
        "Road: {} triangles ({} fine cross-sections); start line at level {}; gates {}; finish {}",
        triangles,
        fine_sections,
        js::num(level),
        js::stringify(&Value::Array(checkpoints.iter().map(|&g| gate_json(g)).collect())),
        js::stringify(&gate_json(finish))
    );
    println!("Written to {}", dirs.track_dir(key).display());
    Ok(())
}
