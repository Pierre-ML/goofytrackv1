//! Forest Speedway: a Grand Prix circuit drawn by hand in a wooded valley under the mountains, in the spirit of
//! Trial Mountain (Gran Turismo): a figure of eight whose second half crosses the first on a bridge, the road
//! climbing and dropping through the hills, cuttings in the rock. From Monza and Paul Ricard: the main straight
//! with its painted grid and the pit lane beside it, gravel traps on the outside of the big stops. Not a real
//! place: this writes what the map tools would have made for one (tools/forest_design.js), and `circuit forest`
//! builds it.
//!
//!   goofy-circuits forest              writes maps/forest_line.json (the centreline, its heights, run-off areas,
//!                                      the bridge, the pit lane, the grid) and maps/forest_osm.json (the forest,
//!                                      the pits, the paddock, a lake)
//!   goofy-circuits forest --svg plan.svg   the same, and the plan seen from above (heights every 100 m)
//!   goofy-circuits forest --pieces     the same, and the list of pieces of the lap
//!
//! Everything is in metres, x to the east and z to the south; the lap starts at the origin, heading north.
//! The lap is a turtle walk: straights and arcs. Two of its straights (heading west and north) are left open and
//! solved so that the lap closes on itself; the turns of a figure of eight add up to nothing.

use crate::js::{self, fix, hypot2, n, nums, obj, s, to_fixed};
use crate::paths::{self, Dirs};
use crate::road::ease;
use anyhow::{bail, Result};
use serde_json::Value;
use std::f64::consts::PI;

/// A building's footprint, its height and its mesh name (`None` for the motorhomes).
type Building<'a> = (Vec<[f64; 2]>, f64, Option<&'a str>);

const STEP: f64 = 5.0; // metres between two points of the line

#[derive(Clone, Copy, Default)]
struct Opt {
    sand: Option<f64>,
    before: f64,
    after: f64,
    h: Option<f64>,
    verge: Option<f64>,
    tunnel: bool,
    spin: bool,
}

/// `S` straight (length), `R` / `L` arc to the right / left (degrees, radius), `B` and `F` the two straights solved
/// to close the lap. Options: `sand` a gravel trap on the outside of that piece (width in metres; it starts `before`
/// metres earlier, in the braking zone, and fades out `after` metres later); `h` the height of the road at the end of
/// the piece (between two of them it climbs or drops evenly); `verge` a narrower verge on that piece (the mountain
/// road, between rock and barrier); `tunnel` the piece runs through the mountain.
#[derive(Clone, Copy)]
struct Seg {
    kind: char,
    a: f64,
    r: f64,
    o: Opt,
}

const MOUNTAIN_VERGE: f64 = 3.0;

fn seg(kind: char, a: f64, r: f64, o: Opt) -> Seg {
    Seg { kind, a, r, o }
}

fn sand(w: f64, before: f64, after: f64, h: Option<f64>) -> Opt {
    Opt { sand: Some(w), before, after, h, ..Opt::default() }
}

fn height(h: f64) -> Opt {
    Opt { h: Some(h), ..Opt::default() }
}

fn mountain(h: f64) -> Opt {
    Opt { verge: Some(MOUNTAIN_VERGE), h: Some(h), ..Opt::default() }
}

/// A spin: the road rolls the car right round, up a wall, upside down and back, along a helix that comes out 50 m to
/// one side. On the map it is a step to the left made of two tight bends, which only says where the road before it
/// stops and the road after it starts: `spin` pieces are not built as road.
fn spin_piece(step: f64, h: f64) -> Vec<Seg> {
    let sp = Opt { spin: true, ..Opt::default() };
    vec![seg('L', 90.0, 18.5, sp), seg('S', step, 0.0, sp), seg('R', 90.0, 18.5, Opt { spin: true, h: Some(h), ..Opt::default() })]
}

fn segments() -> Vec<Seg> {
    let none = Opt::default();
    let mut v = vec![
        seg('S', 280.0, 0.0, none), // main straight: the grid, the pits
        seg('R', 90.0, 32.0, sand(30.0, 70.0, 8.0, Some(5.0))), // T1
        seg('S', 60.0, 0.0, none),
        seg('R', 90.0, 40.0, sand(24.0, 40.0, 10.0, Some(8.0))), // T2, at the top of a rise
        seg('S', 40.0, 0.0, none),
        seg('L', 50.0, 40.0, none),
        seg('R', 95.0, 34.0, sand(18.0, 20.0, 10.0, None)),
        seg('L', 95.0, 34.0, sand(18.0, 20.0, 10.0, None)),
        seg('R', 50.0, 40.0, height(4.0)), // the esses, downhill
        seg('S', 150.0, 0.0, none),
    ];
    v.extend(spin_piece(30.0, 2.0)); // the first spin, off to the left
    v.extend([
        seg('S', 330.0, 0.0, none), // into the valley, under the bridge
        seg('L', 90.0, 35.0, sand(26.0, 80.0, 8.0, Some(0.0))), // the hairpin at the bottom
        seg('S', 60.0, 0.0, height(1.0)),
        // up the mountain: three legs joined by two hairpins, then through it in a tunnel
        seg('S', 160.0, 0.0, mountain(12.0)),
        seg('R', 180.0, 24.0, mountain(12.0)),
        seg('S', 130.0, 0.0, mountain(22.0)),
        seg('L', 180.0, 24.0, mountain(22.0)),
        seg('S', 200.0, 0.0, mountain(32.0)),
        seg('L', 90.0, 30.0, Opt { sand: Some(16.0), before: 50.0, after: 6.0, ..mountain(33.0) }),
        seg('S', 150.0, 0.0, Opt { tunnel: true, ..mountain(32.0) }), // the tunnel under the summit
        seg('R', 45.0, 32.0, sand(18.0, 40.0, 8.0, None)),
        seg('L', 45.0, 32.0, sand(18.0, 20.0, 8.0, Some(27.0))), // out of it, a flick right and left
        seg('S', 30.0, 0.0, none),
        seg('L', 90.0, 40.0, sand(24.0, 60.0, 10.0, Some(24.0))),
        seg('S', 70.0, 0.0, none),
        seg('R', 30.0, 45.0, sand(16.0, 5.0, 6.0, None)),
        seg('L', 30.0, 45.0, sand(16.0, 20.0, 6.0, Some(18.0))), // a last flick before the descent
        seg('S', 60.0, 0.0, none),
    ]);
    v.extend(spin_piece(30.0, 14.0)); // the second spin, at the top of the descent
    v.extend([
        seg('B', 0.0, 0.0, none), // down to the bridge, over the valley road
        seg('R', 90.0, 45.0, sand(22.0, 60.0, 10.0, Some(5.0))), // the last corner
        seg('F', 0.0, 0.0, none),
    ]);
    v
}

const GRID_FIRST: f64 = 8.0;
const GRID_GAP: f64 = 8.0;
const GRID_SIDE: f64 = 4.5;
const GRID_SLOTS: f64 = 16.0; // painted grid boxes behind the start line
const START_H: f64 = 5.0; // height of the main straight
const VERGE: f64 = 7.0; // grass between the kerb and the barrier, metres
const BRIDGE_LOW: f64 = 0.0; // the two roads at the crossing: level for 75 m either side
const BRIDGE_HIGH: f64 = 9.5;
const BRIDGE_FLAT: f64 = 75.0;
// the pit lane, on the left of the main straight
const PIT_FROM: f64 = -130.0;
const PIT_TO: f64 = 120.0;
const PIT_TAPER: f64 = 50.0;
const PIT_OFFSET: f64 = 28.0;
const PIT_HALF: f64 = 6.0;

fn dir(t: f64) -> [f64; 2] {
    [js::sin(t * PI / 180.0), -js::cos(t * PI / 180.0)]
}

struct Piece {
    seg: Seg,
    from: usize,
    to: usize,
}

struct Walk {
    pts: Vec<[f64; 2]>,
    pieces: Vec<Piece>,
    x: f64,
    z: f64,
    th: f64,
}

fn walk(segs: &[Seg], b: f64, f: f64) -> Walk {
    let (mut x, mut z, mut th) = (0.0, 0.0, 0.0);
    let mut pts = vec![[0.0, 0.0]];
    let mut pieces = Vec::new();
    for s in segs {
        let from = pts.len() - 1;
        if s.kind == 'S' || s.kind == 'B' || s.kind == 'F' {
            let l = if s.kind == 'B' {
                b
            } else if s.kind == 'F' {
                f
            } else {
                s.a
            };
            let nn = js::max(1.0, js::math_round(l / STEP));
            let d = dir(th);
            for k in 1..=nn as usize {
                pts.push([x + d[0] * l * k as f64 / nn, z + d[1] * l * k as f64 / nn]);
            }
            x += d[0] * l;
            z += d[1] * l;
        } else {
            let sg = if s.kind == 'R' { 1.0 } else { -1.0 };
            let (a, r) = (s.a, s.r);
            let nn = js::max(2.0, js::math_round(a * PI / 180.0 * r / STEP));
            let c = dir(th + sg * 90.0);
            let cx = x + c[0] * r;
            let cz = z + c[1] * r;
            for k in 1..=nn as usize {
                let d = dir(th + sg * a * k as f64 / nn - sg * 90.0);
                pts.push([cx + d[0] * r, cz + d[1] * r]);
            }
            let last = pts[pts.len() - 1];
            x = last[0];
            z = last[1];
            th += sg * a;
        }
        pieces.push(Piece { seg: *s, from, to: pts.len() - 1 });
    }
    Walk { pts, pieces, x, z, th }
}

fn is_arc(p: &Piece) -> bool {
    p.seg.kind == 'L' || p.seg.kind == 'R'
}

pub struct Options {
    pub svg: Option<String>,
    pub pieces: bool,
}

pub fn run(dirs: &Dirs, opts: &Options) -> Result<()> {
    let segs = segments();
    // the end of the lap moves linearly with the two open straights: solve for the end at the origin
    let w0 = walk(&segs, 0.0, 0.0);
    let wb = walk(&segs, 1.0, 0.0);
    let wf = walk(&segs, 0.0, 1.0);
    let db = [wb.x - w0.x, wb.z - w0.z];
    let df = [wf.x - w0.x, wf.z - w0.z];
    let det = db[0] * df[1] - db[1] * df[0];
    let bl = (-w0.x * df[1] + w0.z * df[0]) / det;
    let fl = (-db[0] * w0.z + db[1] * w0.x) / det;
    if w0.th.abs() > 1e-9 {
        bail!("The turns add up to {} degrees, not 0", js::num(w0.th));
    }
    if bl < 150.0 || fl < 60.0 {
        bail!("The lap does not close with straights long enough ({} m, {} m)", to_fixed(bl, 0), to_fixed(fl, 0));
    }
    let Walk { mut pts, pieces, .. } = walk(&segs, bl, fl);
    pts.pop(); // the last point is the first one again
    let nn = pts.len();
    let ni = nn as i64;
    let mut along = vec![0.0f64];
    for i in 1..=nn {
        let p = pts[i % nn];
        let q = pts[i - 1];
        along.push(along[i - 1] + hypot2(p[0] - q[0], p[1] - q[1]));
    }
    let length = along[nn];

    // ------------------------------------------------------------------ the crossing
    // where the two halves of the eight cross: the valley road (first) under the bridge (second)
    let mut cross: Option<(usize, usize, [f64; 2])> = None;
    for i in 0..nn {
        for j in i + 20..nn {
            let a = pts[i];
            let b = pts[(i + 1) % nn];
            let c = pts[j];
            let d = pts[(j + 1) % nn];
            let den = (b[0] - a[0]) * (d[1] - c[1]) - (b[1] - a[1]) * (d[0] - c[0]);
            if den.abs() < 1e-9 {
                continue;
            }
            let t = ((c[0] - a[0]) * (d[1] - c[1]) - (c[1] - a[1]) * (d[0] - c[0])) / den;
            let u = ((c[0] - a[0]) * (b[1] - a[1]) - (c[1] - a[1]) * (b[0] - a[0])) / den;
            if (0.0..1.0).contains(&t) && (0.0..1.0).contains(&u) {
                if cross.is_some() {
                    bail!("The lap crosses itself more than once");
                }
                cross = Some((i, j, [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]));
            }
        }
    }
    let Some((cross_low, cross_high, cross_at)) = cross else { bail!("The lap does not cross itself: no bridge") };
    let turn_near = |i: usize| -> bool {
        let mut o = -BRIDGE_FLAT / STEP;
        while o <= BRIDGE_FLAT / STEP {
            let k = (i as i64 + o as i64 + ni) % ni;
            if let Some(p) = pieces.iter().find(|q| (q.from as i64) <= k && k < q.to as i64) {
                if is_arc(p) {
                    return true;
                }
            }
            o += 1.0;
        }
        false
    };
    if turn_near(cross_low) || turn_near(cross_high) {
        if opts.svg.is_some() {
            eprintln!("The crossing is too close to a corner");
        } else {
            bail!("The crossing is too close to a corner");
        }
    }

    // ------------------------------------------------------------------ heights
    // the heights given at the ends of pieces and the two roads level at the crossing, joined evenly by distance,
    // then rounded off (the level stretches stay level)
    struct Level {
        from: f64,
        to: f64,
        h: f64,
    }
    let level: Vec<Level> = [(cross_low, BRIDGE_LOW), (cross_high, BRIDGE_HIGH)]
        .iter()
        .map(|&(i, h)| Level { from: along[i] - BRIDGE_FLAT, to: along[i] + BRIDGE_FLAT, h })
        .collect();
    let mut keys: Vec<[f64; 2]> = vec![[0.0, START_H]];
    for p in &pieces {
        if let Some(h) = p.seg.o.h {
            if !level.iter().any(|l| along[p.to] > l.from - 40.0 && along[p.to] < l.to + 40.0) {
                keys.push([along[p.to], h]);
            }
        }
    }
    for l in &level {
        keys.push([l.from, l.h]);
        keys.push([l.to, l.h]);
    }
    keys.push([length, START_H]);
    keys.sort_by(|a, b| a[0].partial_cmp(&b[0]).unwrap());
    let keyed = |sv: f64| -> f64 {
        for k in 0..keys.len() - 1 {
            if sv >= keys[k][0] && sv <= keys[k + 1][0] {
                let [a, ha] = keys[k];
                let [b, hb] = keys[k + 1];
                return if b > a { ha + (hb - ha) * (sv - a) / (b - a) } else { hb };
            }
        }
        START_H
    };
    let mut heights: Vec<f64> = (0..nn).map(|i| keyed(along[i])).collect();
    for _ in 0..4 {
        let old = heights.clone();
        for i in 0..nn {
            let mut t = 0.0;
            for o in -6i64..=6 {
                t += old[((i as i64 + o + ni) % ni) as usize];
            }
            heights[i] = t / 13.0;
        }
    }
    let mut levels: Vec<Level> = level;
    levels.push(Level { from: -250.0, to: 250.0, h: START_H });
    levels.push(Level { from: length - 250.0, to: length + 250.0, h: START_H });
    for l in &levels {
        heights = heights
            .iter()
            .enumerate()
            .map(|(i, &v)| {
                let d = js::max(l.from - along[i], along[i] - l.to); // < 0 inside the level stretch
                if d <= -30.0 {
                    l.h
                } else if d >= 0.0 {
                    v
                } else {
                    l.h + (v - l.h) * ease((d + 30.0) / 30.0)
                }
            })
            .collect();
    }
    let mut steepest = 0.0f64;
    for i in 0..nn {
        steepest = js::max(steepest, (heights[(i + 1) % nn] - heights[i]).abs() / (along[i + 1] - along[i]));
    }

    // ------------------------------------------------------------------ run-off areas
    // gravel traps, as ranges of point indices: [from, to, side (-1 left, 1 right), width]
    let rn = |v: f64| js::math_round(v) as i64;
    let wrap_i = |v: i64| ((v % ni) + ni) % ni;
    let mut runoffs: Vec<[i64; 4]> = Vec::new();
    let mut runoff_widths: Vec<f64> = Vec::new();
    for p in &pieces {
        if let Some(w) = p.seg.o.sand {
            let side = if p.seg.kind == 'R' { -1 } else { 1 }; // the outside of the corner
            runoffs.push([wrap_i(p.from as i64 - rn(p.seg.o.before / STEP)), wrap_i(p.to as i64 + rn(p.seg.o.after / STEP)), side, 0]);
            runoff_widths.push(w);
        }
    }
    // the spins, as ranges of points [from, to]: the last point of the road before one, the first of the road after it
    let mut spins: Vec<[usize; 2]> = Vec::new();
    for p in &pieces {
        if p.seg.o.spin {
            match spins.last_mut() {
                Some(last) if last[1] == p.from => last[1] = p.to,
                _ => spins.push([p.from, p.to]),
            }
        }
    }
    // ranges of points [from, to, side (0 both), width] where the grass verge differs from VERGE: none on the bridge,
    // a narrow one along the pit wall
    let span = |i: usize, metres: f64| -> [i64; 2] { [wrap_i(i as i64 - rn(metres / STEP)), (i as i64 + rn(metres / STEP)) % ni] };
    // (the narrow verge of the mountain road as one range, the tunnel's narrower one in it: each range fades in and out)
    let narrow: Vec<&Piece> = pieces.iter().filter(|p| p.seg.o.verge.is_some()).collect();
    let mut verges: Vec<[i64; 4]> = Vec::new();
    if !narrow.is_empty() {
        verges.push([narrow[0].from as i64, narrow[narrow.len() - 1].to as i64 + 3, 0, MOUNTAIN_VERGE as i64]);
    }
    for p in pieces.iter().filter(|p| p.seg.o.tunnel) {
        verges.push([p.from as i64 - 3, p.to as i64 + 3, 0, 1]);
    }
    let sp = span(cross_high, BRIDGE_FLAT - 15.0);
    verges.push([sp[0], sp[1], 0, 0]);
    verges.push([(ni + rn(PIT_FROM / STEP) - rn(PIT_TAPER / STEP)) % ni, rn((PIT_TO + PIT_TAPER) / STEP), -1, 2]);
    // the tunnel, as a range of points, and the mountain it goes through: a peak over its middle, its slopes down to
    // the switchbacks (heights as the road's, above the valley's floor)
    let bore = pieces.iter().find(|p| p.seg.o.tunnel);
    let tunnel = bore.map(|b| [b.from, b.to]);
    let mountains: Vec<Value> = match bore {
        Some(b) => {
            let summit = pts[rn((b.from + b.to) as f64 / 2.0) as usize];
            vec![obj(vec![("at", nums(&summit.map(|v| fix(v, 1)))), ("height", n(95.0)), ("radius", n(230.0))])]
        }
        None => Vec::new(),
    };
    let pit = obj(vec![
        ("from", n(((ni + rn(PIT_FROM / STEP)) % ni) as f64)),
        ("to", n(rn(PIT_TO / STEP) as f64)),
        ("taper", n(PIT_TAPER / STEP)),
        ("side", n(-1.0)),
        ("offset", n(PIT_OFFSET)),
        ("half", n(PIT_HALF)),
    ]);
    // the bridge: the stretch of the upper road that stands on it, and round the crossing, where the two roads need no room from each other
    let ints = |a: [i64; 2]| nums(&[a[0] as f64, a[1] as f64]);
    let bridge = obj(vec![
        ("high", ints(span(cross_high, BRIDGE_FLAT - 30.0))),
        ("low", ints(span(cross_low, BRIDGE_FLAT - 30.0))),
        ("zone", obj(vec![("high", ints(span(cross_high, 140.0))), ("low", ints(span(cross_low, 140.0)))])),
        ("at", nums(&cross_at.map(|v| fix(v, 2)))),
    ]);

    // ------------------------------------------------------------------ the surroundings
    let mut bounds = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    for p in &pts {
        bounds = [js::min(bounds[0], p[0]), js::min(bounds[1], p[1]), js::max(bounds[2], p[0]), js::max(bounds[3], p[1])];
    }
    let distance_to_lap = |x: f64, z: f64| -> f64 {
        let mut d = f64::INFINITY;
        for p in &pts {
            d = js::min(d, hypot2(p[0] - x, p[1] - z));
        }
        d
    };
    let rect = |x0: f64, z0: f64, x1: f64, z1: f64| -> Vec<[f64; 2]> { vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]] };
    // the paddock, west of the pit lane: the pit garages along it, the control tower, the teams' motorhomes behind
    let pit_out = -(PIT_OFFSET + PIT_HALF + 1.5);
    let mut buildings: Vec<Building> = vec![
        (rect(pit_out - 16.0, PIT_FROM + 10.0, pit_out, PIT_TO - 10.0).iter().map(|&[x, z]| [x, -z]).collect(), 2.0, Some("Pits")),
        (rect(pit_out - 16.0, -PIT_TO - 40.0, pit_out - 2.0, -PIT_TO - 22.0), 9.0, Some("Tower")),
    ];
    for k in 0..10 {
        let kf = k as f64;
        buildings.push((rect(pit_out - 46.0, -PIT_TO + 20.0 + kf * 30.0, pit_out - 28.0, -PIT_TO + 36.0 + kf * 30.0), 2.0, None)); // motorhomes
    }
    // the forest all round, with a clearing for the paddock
    let m = 700.0;
    let [bx0, bz0, bx1, bz1] = [bounds[0] - m, bounds[1] - m, bounds[2] + m, bounds[3] + m];
    let cl = [pit_out - 70.0, -PIT_TO - 100.0, 70.0, -PIT_FROM + 90.0]; // the paddock and, across the straight, the main grandstands
    let woods: Vec<[f64; 2]> =
        vec![[bx0, bz0], [bx1, bz0], [bx1, bz1], [bx0, bz1], [bx0, cl[3]], [cl[0], cl[3]], [cl[0], cl[1]], [cl[2], cl[1]], [cl[2], cl[3]], [bx0, cl[3]]];
    // a lake in the loop of the eight, wherever it fits best
    let mut lake: Option<(f64, f64, f64)> = None;
    let mut x = bounds[0];
    while x <= bounds[2] {
        let mut z = bounds[1];
        while z <= bounds[3] {
            let d = distance_to_lap(x, z);
            // inside the second loop: a ray to the east meets its road an odd number of times
            let mut c = 0;
            for i in cross_low..cross_high {
                let a = pts[i];
                let b = pts[i + 1];
                if (a[1] > z) != (b[1] > z) && x < (b[0] - a[0]) * (z - a[1]) / (b[1] - a[1]) + a[0] {
                    c += 1;
                }
            }
            if c % 2 == 1 && lake.is_none_or(|l| d > l.2) {
                lake = Some((x, z, d));
            }
            z += 10.0;
        }
        x += 10.0;
    }
    let Some((lake_x, lake_z, lake_d)) = lake else { bail!("No place for the lake") };
    let r = js::min(90.0, lake_d - 55.0);
    let mut lake_ring: Vec<[f64; 2]> = Vec::new();
    for k in 0..24 {
        let a = k as f64 / 24.0 * 2.0 * PI;
        let rr = r * (0.85 + 0.15 * js::sin(3.0 * a));
        lake_ring.push([fix(lake_x + js::cos(a) * rr * 1.3, 1), fix(lake_z + js::sin(a) * rr, 1)]);
    }
    let lake_fits = r > 25.0 && lake_ring.iter().all(|p| distance_to_lap(p[0], p[1]) > 40.0);

    let pairs = |v: &[[f64; 2]]| Value::Array(v.iter().map(|p| nums(p)).collect());
    let line_json = obj(vec![
        ("source", s("Forest Speedway: drawn by tools/forest_design.js")),
        ("metres", Value::Array(pts.iter().map(|p| nums(&[fix(p[0], 2), fix(p[1], 2)])).collect())),
        ("heights", nums(&heights.iter().map(|&h| fix(h, 2)).collect::<Vec<f64>>())),
        (
            "runoffs",
            Value::Array(
                runoffs.iter().zip(&runoff_widths).map(|(r, &w)| nums(&[r[0] as f64, r[1] as f64, r[2] as f64, w])).collect(),
            ),
        ),
        ("verge", n(VERGE)),
        ("verges", Value::Array(verges.iter().map(|v| nums(&v.map(|x| x as f64))).collect())),
        ("bridge", bridge),
        ("pit", pit),
        ("tunnel", tunnel.map(|t| nums(&[t[0] as f64, t[1] as f64])).unwrap_or(Value::Null)),
        ("mountains", Value::Array(mountains)),
        ("spins", Value::Array(spins.iter().map(|sp| nums(&[sp[0] as f64, sp[1] as f64])).collect())),
        (
            "grid",
            obj(vec![("first", n(GRID_FIRST)), ("gap", n(GRID_GAP)), ("side", n(GRID_SIDE)), ("slots", n(GRID_SLOTS))]),
        ),
        ("paddock", nums(&cl)),
        (
            "lake",
            if lake_fits { obj(vec![("at", nums(&[lake_x, lake_z])), ("radius", n(r))]) } else { Value::Null },
        ),
    ]);
    // `tunnel: undefined` and `mountains` are as the script leaves them: a circuit without a tunnel has neither
    let line_json = match (&line_json, tunnel) {
        (Value::Object(m), None) => {
            let mut m = m.clone();
            m.remove("tunnel");
            Value::Object(m)
        }
        _ => line_json,
    };
    let building_json: Vec<Value> = buildings
        .iter()
        .map(|(p, levels, name)| {
            let mut pairs = vec![("p", pairs(p)), ("levels", n(*levels))];
            if let Some(nm) = name {
                pairs.push(("name", s(nm)));
            }
            obj(pairs)
        })
        .collect();
    let osm_json = obj(vec![
        ("source", s("Forest Speedway: an imaginary place, drawn by tools/forest_design.js")),
        ("origin", nums(&[0.0, 0.0])),
        ("lap", Value::Array(Vec::new())),
        ("lapStreets", Value::Array(Vec::new())),
        ("buildings", Value::Array(building_json.clone())),
        ("streets", Value::Array(Vec::new())),
        ("water", if lake_fits { Value::Array(vec![obj(vec![("area", pairs(&lake_ring))])]) } else { Value::Array(Vec::new()) }),
        ("rails", Value::Array(Vec::new())),
        ("parks", Value::Array(Vec::new())),
        ("woods", Value::Array(vec![pairs(&woods)])),
        ("landmarks", obj(vec![("pits", building_json[0]["p"].clone()), ("tower", building_json[1]["p"].clone())])),
    ]);
    paths::write(&dirs.map_out("forest_line.json"), js::stringify(&line_json))?;
    paths::write(&dirs.map_out("forest_osm.json"), js::stringify(&osm_json))?;
    let (hmin, hmax) = crate::circuit::min_max(&heights);
    println!(
        "Lap {} m ({} points), open straights {} m and {} m, main straight {} m; {} gravel traps; crossing at {} ({} m and {} m into the lap); heights {} to {} m, steepest {} %; lake {}",
        to_fixed(length, 0),
        nn,
        to_fixed(bl, 0),
        to_fixed(fl, 0),
        to_fixed(fl + segs[0].a, 0),
        runoffs.len(),
        cross_at.iter().map(|&v| to_fixed(v, 0)).collect::<Vec<_>>().join(","),
        to_fixed(along[cross_low], 0),
        to_fixed(along[cross_high], 0),
        to_fixed(hmin, 1),
        to_fixed(hmax, 1),
        to_fixed(steepest * 100.0, 1),
        if lake_fits { format!("at {}, {}, {} m", to_fixed(lake_x, 0), to_fixed(lake_z, 0), to_fixed(r, 0)) } else { "left out".to_string() }
    );
    if let Some(file) = &opts.svg {
        let [x0, z0, x1, z1] = bounds;
        let pad = 60.0;
        let poly = |list: &[[f64; 2]]| list.iter().map(|p| format!("{},{}", js::num(p[0]), js::num(p[1]))).collect::<Vec<_>>().join(" ");
        let mut closed = pts.clone();
        closed.push(pts[0]);
        let mut svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{} {} {} {}\" height=\"440\" style=\"background:#cfe0c0\">",
            js::num(x0 - pad),
            js::num(z0 - pad),
            js::num(x1 - x0 + 2.0 * pad),
            js::num(z1 - z0 + 2.0 * pad)
        );
        svg += &format!("<polyline fill=\"none\" stroke=\"#444\" stroke-width=\"18\" points=\"{}\"/>", poly(&closed));
        for r in &runoffs {
            let mut list = Vec::new();
            let mut i = r[0];
            while i != r[1] {
                list.push(pts[i as usize]);
                i = (i + 1) % ni;
            }
            svg += &format!("<polyline fill=\"none\" stroke=\"#c9a060\" stroke-width=\"6\" points=\"{}\"/>", poly(&list));
        }
        for (k, p) in pts.iter().enumerate().filter(|(i, _)| i % 20 == 0).map(|(_, p)| p).enumerate() {
            svg += &format!("<text x=\"{}\" y=\"{}\" font-size=\"14\">{}</text>", js::num(p[0] + 12.0), js::num(p[1]), to_fixed(heights[k * 20], 0));
        }
        svg += &format!(
            "<circle cx=\"{}\" cy=\"{}\" r=\"14\" fill=\"red\"/><circle cx=\"0\" cy=\"0\" r=\"10\" fill=\"white\"/>",
            js::num(cross_at[0]),
            js::num(cross_at[1])
        );
        if lake_fits {
            svg += &format!("<polygon fill=\"#58a\" points=\"{}\"/>", poly(&lake_ring));
        }
        for (p, _, _) in &buildings {
            svg += &format!("<polygon fill=\"#888\" points=\"{}\"/>", poly(p));
        }
        svg += "</svg>";
        paths::write(std::path::Path::new(file), svg)?;
    }
    if opts.pieces {
        for p in &pieces {
            let a = if p.seg.kind == 'S' || p.seg.kind == 'L' || p.seg.kind == 'R' { js::num(p.seg.a) } else { String::new() };
            println!(
                "{} {} {} {} {} {} {}",
                p.seg.kind,
                a,
                to_fixed(along[p.from] / length, 3),
                to_fixed(along[p.to.min(nn)] / length, 3),
                if p.seg.o.sand.is_some() { "sand" } else { "" },
                if p.seg.o.tunnel { "tunnel" } else { "" },
                if p.seg.o.spin { "spin" } else { "" }
            );
        }
    }
    Ok(())
}
