//! Port of game/mod/apex-sand.js: where a car stands (gravel trap, grass verge or road) and how its controls are filtered.
//!
//! The trap data of each road part (JavaScript's `self.APEX_SAND`) is handed over once by `sand_add_part` and kept in a
//! static state. All the maths are those of the JavaScript code, in the same order.

use crate::js;
use std::cell::RefCell;
use std::collections::HashMap;

const THROTTLE: f64 = 0.2; // share of the steps on which the throttle works in the gravel
const BRAKE: f64 = 0.3; // share of the steps on which the brakes catch (above BRAKE_SPEED only)
const BRAKE_SPEED: f64 = 12.0; // m/s
const HEIGHT: f64 = 1.5; // metres: higher above the road, the car is flying over the gravel
const CYCLE: f64 = 20.0; // steps
const GRASS: f64 = 0.4; // share of the steps on which the throttle works on the grass
const GRASS_BRAKE: f64 = 0.1; // and on which the brakes catch there
const LEVEL: f64 = 4.0; // metres: a point further above or below the car is another stretch (a bridge)
const BOX: f64 = 30.0;

/// What a car stands on.
pub(crate) const ON_NONE: i32 = 0;
pub(crate) const ON_SAND: i32 = 1;
pub(crate) const ON_GRASS: i32 = 2;

pub(crate) struct Part {
    fine: Vec<f64>,
    n: usize,
    sand_l: Vec<f32>,
    sand_r: Vec<f32>,
    half: Vec<f64>,
    edge: Option<Vec<f64>>,
    boxes: HashMap<(i64, i64), Vec<usize>>,
    reach: f64,
}

thread_local! {
    static PARTS: RefCell<Vec<Part>> = const { RefCell::new(Vec::new()) };
}

fn cell(v: f64) -> i64 {
    // the box of a coordinate (`as` saturates, and the data are small)
    (v / BOX).floor() as i64
}

/// Builds a part from its data (`sand` is the flattened [index, left, right] triples) and returns its handle.
pub(crate) fn make_part(fine: Vec<f64>, sand: &[f64], half: Vec<f64>, edge: Option<Vec<f64>>) -> Part {
    let n = fine.len() / 3;
    let mut sand_l = vec![0f32; n];
    let mut sand_r = vec![0f32; n];
    for t in sand.as_chunks::<3>().0 {
        // a Float32Array stores the value rounded to f32 and ignores an index out of range
        let i = t[0];
        if i >= 0.0 && i < n as f64 && i == i.floor() {
            sand_l[i as usize] = t[1] as f32;
            sand_r[i as usize] = t[2] as f32;
        }
    }
    // only the points with a trap are looked at (all of them where there are grass verges): they are kept in 30 m boxes
    let mut boxes: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for i in 0..n {
        if edge.is_some() || sand_l[i] > 0.0 || sand_r[i] > 0.0 {
            boxes.entry((cell(fine[3 * i]), cell(fine[3 * i + 1]))).or_default().push(i);
        }
    }
    let widest = match &edge {
        Some(e) => e.iter().fold(f64::NEG_INFINITY, |m, &v| js::max(m, v)),
        None => {
            let m = sand_l.iter().chain(sand_r.iter()).fold(f64::NEG_INFINITY, |m, &v| js::max(m, v as f64));
            m + 15.0
        }
    };
    let reach = (widest / BOX).ceil();
    Part { fine, n, sand_l, sand_r, half, edge, boxes, reach }
}

/// What is (x, y, z) of the circuit's frame on? Same as `surface` of apex-sand.js.
pub(crate) fn surface(c: &Part, x: f64, y: f64, z: f64) -> i32 {
    let f = &c.fine;
    let bi = (x / BOX).floor();
    let bj = (z / BOX).floor();
    // JavaScript would loop forever on an infinite box, and not at all on NaN
    if !bi.is_finite() || !bj.is_finite() || !c.reach.is_finite() || bi.abs() > 1e12 || bj.abs() > 1e12 {
        return ON_NONE;
    }
    let (bi, bj, reach) = (bi as i64, bj as i64, c.reach as i64);
    let mut best: i64 = -1;
    let mut d = f64::INFINITY;
    let mut i = bi - reach;
    while i <= bi + reach {
        let mut j = bj - reach;
        while j <= bj + reach {
            if let Some(list) = c.boxes.get(&(i, j)) {
                for &k in list {
                    let q = (f[3 * k] - x) * (f[3 * k] - x) + (f[3 * k + 1] - z) * (f[3 * k + 1] - z);
                    if q < d && (y - f[3 * k + 2]).abs() < LEVEL {
                        d = q;
                        best = k as i64;
                    }
                }
            }
            j += 1;
        }
        i += 1;
    }
    if best < 0 {
        return ON_NONE;
    }
    let best = best as usize;
    // across the road at that point: the side, and how far from the centreline
    let a = (best + c.n - 1) % c.n;
    let b = (best + 1) % c.n;
    let tx = f[3 * b] - f[3 * a];
    let tz = f[3 * b + 1] - f[3 * a + 1];
    let mut l = js::hypot(tx, tz);
    if l == 0.0 || l.is_nan() {
        l = 1.0;
    }
    let u = ((x - f[3 * best]) * -tz + (z - f[3 * best + 1]) * tx) / l; // > 0: on the right
    let side = if u > 0.0 { 1 } else { 0 };
    let half = c.half[best * 2 + side];
    let sand = if u > 0.0 { c.sand_r[best] } else { c.sand_l[best] } as f64;
    let off = u.abs();
    if y - f[3 * best + 2] >= HEIGHT || off <= half + 0.8 {
        return ON_NONE;
    }
    if sand > 0.0 && off < half + 0.8 + sand {
        return ON_SAND;
    }
    match &c.edge {
        Some(e) if off < e[best * 2 + side] => ON_GRASS,
        _ => ON_NONE,
    }
}

/// Registers a road part from flattened buffers (made with `alloc_f64`, copied here, to be freed by the caller):
/// `fine` (3 * n: x, z, height), `sand` (3 * sand_len: index, left, right), `half` (2 * n), `edge` (2 * n, read only when
/// `has_edge` is not 0). Returns the part's handle.
///
/// # Safety
/// The pointers must come from `alloc_f64` with the lengths above.
#[no_mangle]
pub unsafe extern "C" fn sand_add_part(fine: *const f64, n: usize, sand: *const f64, sand_len: usize, half: *const f64, edge: *const f64, has_edge: i32) -> i32 {
    let (fine, sand, half, edge) = (
        std::slice::from_raw_parts(fine, 3 * n).to_vec(),
        std::slice::from_raw_parts(sand, 3 * sand_len),
        std::slice::from_raw_parts(half, 2 * n).to_vec(),
        if has_edge != 0 { Some(std::slice::from_raw_parts(edge, 2 * n).to_vec()) } else { None },
    );
    let part = make_part(fine, sand, half, edge);
    PARTS.with(|p| {
        let mut p = p.borrow_mut();
        p.push(part);
        (p.len() - 1) as i32
    })
}

/// What the point (x, y, z) of the circuit's frame is on, for a part: 0 nothing, 1 gravel trap, 2 grass verge.
#[no_mangle]
pub extern "C" fn sand_surface(part: i32, x: f64, y: f64, z: f64) -> i32 {
    PARTS.with(|p| match p.borrow().get(part as usize) {
        Some(c) if part >= 0 => surface(c, x, y, z),
        _ => ON_NONE,
    })
}

/// The control filter for a car on `on` (1 gravel, 2 grass) at step `frames`, moving at `speed` m/s: bit 0 is set when the
/// throttle works on this step, bit 1 when the brakes catch. Cars on nothing (0) are not filtered: all bits are set
/// for the throttle and none for the brake.
#[no_mangle]
pub extern "C" fn sand_controls(on: i32, frames: f64, speed: f64) -> i32 {
    if on != ON_SAND && on != ON_GRASS {
        return 1;
    }
    let phase = frames % CYCLE;
    let sand = on == ON_SAND;
    let up = phase < (if sand { THROTTLE } else { GRASS }) * CYCLE;
    let brake = speed > BRAKE_SPEED && phase >= CYCLE - (if sand { BRAKE } else { GRASS_BRAKE }) * CYCLE;
    (up as i32) | ((brake as i32) << 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    // a straight road along z (x = 0), points every 3 m, half width 5, a trap 10 m wide on the right, verges to 30 m
    fn part(with_edge: bool) -> Part {
        let n = 40;
        let mut fine = Vec::new();
        let mut half = Vec::new();
        let mut sand = Vec::new();
        let mut edge = Vec::new();
        for i in 0..n {
            fine.extend_from_slice(&[0.0, -3.0 * i as f64, 0.0]);
            half.extend_from_slice(&[5.0, 5.0]);
            sand.extend_from_slice(&[i as f64, 0.0, 10.0]);
            edge.extend_from_slice(&[30.0, 30.0]);
        }
        make_part(fine, &sand, half, if with_edge { Some(edge) } else { None })
    }

    #[test]
    fn locates_the_car() {
        let c = part(true);
        // travelling towards -z: the right of the track is -x?  u > 0 on the right, as computed by the formula
        let right = surface(&c, 8.0, 0.0, -60.0);
        let left = surface(&c, -8.0, 0.0, -60.0);
        assert!(right != left);
        let (sand_x, grass_x) = if right == ON_SAND { (8.0, -8.0) } else { (-8.0, 8.0) };
        assert_eq!(surface(&c, sand_x, 0.0, -60.0), ON_SAND);
        assert_eq!(surface(&c, grass_x, 0.0, -60.0), ON_GRASS);
        assert_eq!(surface(&c, 2.0, 0.0, -60.0), ON_NONE); // on the road
        assert_eq!(surface(&c, 5.7 * sand_x.signum(), 0.0, -60.0), ON_NONE); // within 0.8 m of the asphalt
        assert_eq!(surface(&c, sand_x, 1.5, -60.0), ON_NONE); // flying
        assert_eq!(surface(&c, sand_x, 4.5, -60.0), ON_NONE); // another level
        assert_eq!(surface(&c, 40.0 * sand_x.signum(), 0.0, -60.0), ON_NONE); // beyond the barrier
        assert_eq!(surface(&c, f64::NAN, 0.0, -60.0), ON_NONE);
        assert_eq!(surface(&c, f64::INFINITY, 0.0, -60.0), ON_NONE);
    }

    #[test]
    fn no_verges_without_edge() {
        let c = part(false);
        let r = surface(&c, 8.0, 0.0, -60.0);
        let l = surface(&c, -8.0, 0.0, -60.0);
        assert!((r == ON_SAND) != (l == ON_SAND));
        assert!(r != ON_GRASS && l != ON_GRASS);
    }

    #[test]
    fn filters_the_controls() {
        assert_eq!(sand_controls(0, 3.0, 50.0), 1);
        assert_eq!(sand_controls(ON_SAND, 3.0, 50.0), 1); // throttle on the first 4 steps, no brake yet
        assert_eq!(sand_controls(ON_SAND, 4.0, 50.0), 0);
        assert_eq!(sand_controls(ON_SAND, 14.0, 50.0), 2); // brakes from step 14
        assert_eq!(sand_controls(ON_SAND, 14.0, 12.0), 0); // too slow to brake
        assert_eq!(sand_controls(ON_GRASS, 7.0, 50.0), 1);
        assert_eq!(sand_controls(ON_GRASS, 8.0, 50.0), 0);
        assert_eq!(sand_controls(ON_GRASS, 18.0, 50.0), 2);
        assert_eq!(sand_controls(ON_GRASS, 38.0, 50.0), 2); // the cycle repeats
        assert_eq!(sand_controls(ON_GRASS, f64::NAN, 50.0), 0);
    }

    #[test]
    fn add_part_and_query() {
        let p = part(true);
        let id = PARTS.with(|v| {
            v.borrow_mut().push(p);
            v.borrow().len() as i32 - 1
        });
        assert!(sand_surface(id, 8.0, 0.0, -60.0) != sand_surface(id, 2.0, 0.0, -60.0));
        assert_eq!(sand_surface(-1, 0.0, 0.0, 0.0), ON_NONE);
        assert_eq!(sand_surface(999, 0.0, 0.0, 0.0), ON_NONE);
    }
}
