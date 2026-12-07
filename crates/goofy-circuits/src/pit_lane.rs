//! The pit lane of a circuit, the same for every circuit builder (`circuit`, `monaco`; tools/pit_lane.js): its
//! shape along the road, its asphalt and walls, and what the game needs to know about it.
//!
//! A pit lane runs beside the road, on one side (side: -1 left, 1 right). Every cross-section of the road has a
//! profile p: None where there is no pit lane, from 0 at the far end of a taper up to 1 along the pits. Over the
//! first half of a taper (the mouth) the lane opens from the back of the road's barrier, which is not built there;
//! over the second half its inner edge moves away from the road, to `inner` metres from the centreline, or stays
//! against the road's barrier when `inner` is None (that barrier is then the pit wall). Its outer edge is `outer`
//! metres from the centreline, with a wall behind it.

use crate::js::{self, hypot2, n, nums, obj, s};
use crate::road::{ease, Pt, Section, V3};
use serde_json::Value;

pub struct Pit {
    pub side: f64,
    pub inner: Option<f64>,
    pub outer: f64,
}

/// p at each of `count` cross-sections, the pits running at full width from cross-section `from` to `to` (in lap
/// order, either may be negative: counted back from the start line), with tapers of taper_in and taper_out
/// cross-sections before and after
pub fn profile(count: usize, from: i64, to: i64, taper_in: f64, taper_out: f64) -> Vec<Option<f64>> {
    let mut out = vec![None; count];
    let count_i = count as i64;
    let mut k = from - taper_in as i64;
    while k <= to + taper_out as i64 {
        let kf = k as f64;
        let v = js::min(js::min(1.0, (kf - from as f64 + taper_in) / taper_in), (to as f64 + taper_out - kf) / taper_out);
        out[(((k % count_i) + count_i) % count_i) as usize] = Some(v);
        k += 1;
    }
    out
}

/// [inner edge, outer edge] of the lane at a cross-section whose barrier's back is `w` (c.w(side)) with profile p
pub fn edges(pit: &Pit, w: f64, p: f64) -> [f64; 2] {
    let inner = pit.inner.unwrap_or(w);
    [if p < 0.5 { w } else { w + (inner - w) * ease((p - 0.5) * 2.0) }, w + (pit.outer - w) * ease(js::min(1.0, p * 2.0))]
}

/// is the road from a cross-section of profile pa to the next one (pb) the mouth of the lane? The road's barrier
/// on that side is left out of the open road there
pub fn mouth(pa: Option<f64>, pb: Option<f64>) -> bool {
    matches!((pa, pb), (Some(a), Some(b)) if a < 0.5 && b < 0.5)
}

/// the lane from cross-section a (profile pa) to the next one b (pb): its asphalt, a white line along its outer
/// wall, that wall and, once the lane leaves the road, a wall on its inner side. `quad(material, a0, a1, b1, b0,
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
/// towards)` as the builders have it; wall: thickness and height
pub fn lane(pit: &Pit, quad: &mut dyn FnMut(&str, V3, V3, V3, V3, V3), a: &Section, b: &Section, pa: f64, pb: f64, thick: f64, high: f64) {
    let sd = pit.side;
    let out = [a.n[0] * sd, 0.0, a.n[2] * sd];
    let inward = [-out[0], 0.0, -out[2]];
    let [ia, oa] = edges(pit, a.w(sd), pa);
    let [ib, ob] = edges(pit, b.w(sd), pb);
    let mut strip = |material: &str, u0a: f64, u1a: f64, y0: f64, u0b: f64, u1b: f64, y1: f64, towards: V3| {
        quad(material, a.at(sd * u0a, y0), a.at(sd * u1a, y1), b.at(sd * u1b, y1), b.at(sd * u0b, y0), towards)
    };
    strip("Road", ia, oa, 0.0, ib, ob, 0.0, [0.0, 1.0, 0.0]);
    if oa - ia > 1.0 && ob - ib > 1.0 {
        strip("RoadEdgeWhite", oa - 0.4, oa, 0.01, ob - 0.4, ob, 0.01, [0.0, 1.0, 0.0]);
    }
    strip("RoadBarrier", oa, oa, 0.0, ob, ob, high, inward);
    strip("RoadBarrier", oa, oa + thick, high, ob, ob + thick, high, [0.0, 1.0, 0.0]);
    strip("RoadBarrier", oa + thick, oa + thick, high, ob + thick, ob + thick, -8.0, out);
    if pit.inner.is_some() && (pa > 0.5 || pb > 0.5) {
        strip("RoadEdgeWhite", ia, ia + 0.4, 0.01, ib, ib + 0.4, 0.01, [0.0, 1.0, 0.0]);
        strip("RoadBarrier", ia, ia, 0.0, ib, ib, high, out);
        strip("RoadBarrier", ia - thick, ia, high, ib - thick, ib, high, [0.0, 1.0, 0.0]);
        strip("RoadBarrier", ia - thick, ia - thick, high, ib - thick, ib - thick, -8.0, inward);
    }
}

/// The teams of the garages: their colour (display RGB, 0 to 1) and its name. In an endurance race each driver
/// gets a garage and only stops in its box; the garages are dressed in these colours.
const TEAMS: [([f64; 3], &str, &str); 10] = [
    ([0.78, 0.08, 0.08], "rouge", "red"),
    ([0.10, 0.22, 0.62], "bleu", "blue"),
    ([0.96, 0.50, 0.06], "orange", "orange"),
    ([0.04, 0.42, 0.30], "vert", "green"),
    ([0.72, 0.74, 0.77], "argent", "silver"),
    ([0.95, 0.80, 0.08], "jaune", "yellow"),
    ([0.38, 0.14, 0.55], "violet", "purple"),
    ([0.10, 0.55, 0.76], "cyan", "cyan"),
    ([0.92, 0.92, 0.92], "blanc", "white"),
    ([0.16, 0.16, 0.18], "noir", "black"),
];
const GARAGE: f64 = 13.0; // metres of pits per garage, its box painted in front of it 1 m in from either end

/// The garages along the pits, in lap order: [from, to, team], metres along the pits from their first
/// cross-section at full width (points: [x, z] of the cross-sections), per_team garages in a row for each team
fn garages(points: &[Pt], full: &[usize], per_team: f64) -> Vec<[f64; 3]> {
    let mut total = 0.0;
    for k in 1..full.len() {
        total += hypot2(points[full[k]][0] - points[full[k - 1]][0], points[full[k]][1] - points[full[k - 1]][1]);
    }
    let n = ((total - 6.0) / GARAGE).floor().max(0.0) as usize;
    (0..n)
        .map(|k| {
            let kf = k as f64;
            [3.0 + kf * GARAGE, 3.0 + kf * GARAGE + GARAGE - 1.2, (kf / per_team).floor() % TEAMS.len() as f64]
        })
        .collect()
}

/// The pit lane in the circuit's json: its side, the offsets of its edges along the pits (inner: the back of the
/// road's barrier when the lane runs against it), the fronts of the garages, the cross-sections along which it
/// runs at full width and those it covers with its tapers, in lap order, its garages and the teams' colours
pub fn record(pit: &Pit, pit_at: &[Option<f64>], points: &[Pt], per_team: f64) -> Value {
    let count = pit_at.len();
    let run = |full: &dyn Fn(Option<f64>) -> bool| -> Vec<usize> {
        let i0 = (0..count).find(|&i| full(pit_at[i]) && !full(pit_at[(i + count - 1) % count])).unwrap_or(0);
        let mut out = Vec::new();
        let mut k = 0;
        while k < count && full(pit_at[(i0 + k) % count]) {
            out.push((i0 + k) % count);
            k += 1;
        }
        out
    };
    let lane = run(&|p| p.is_some());
    let full = run(&|p| p == Some(1.0));
    let garages: Vec<Value> = garages(points, &full, per_team).iter().map(|g| nums(&g.iter().map(|&v| js::fix(v, 2)).collect::<Vec<f64>>())).collect();
    let teams: Vec<Value> =
        TEAMS.iter().map(|(rgb, fr, en)| obj(vec![("rgb", nums(rgb)), ("fr", s(fr)), ("en", s(en))])).collect();
    obj(vec![
        ("side", n(pit.side)),
        ("inner", pit.inner.map(n).unwrap_or(Value::Null)),
        ("outer", n(pit.outer)),
        ("front", n(pit.outer + 1.5)),
        ("full", nums(&full.iter().map(|&i| i as f64).collect::<Vec<f64>>())),
        ("lane", nums(&[lane[0] as f64, lane[lane.len() - 1] as f64])),
        ("garages", Value::Array(garages)),
        ("teams", Value::Array(teams)),
    ])
}
