//! Port of game/mod/apex-collide.js: the calculation part of the car-to-car collisions.
//!
//! Two sides use it. In the physics worker, every other car is an *obstacle* record (a plain array of f64 kept in this
//! module's memory, see the `OB_*` indices): `collide_ob_*` moves it ahead between two messages of the page, tests the
//! player's car against it and works out the push that car receives. On the game page, `collide_velocity`,
//! `collide_place` and friends turn the last network updates of a remote car into the pose it is drawn at.
//!
//! The reads and writes of the Bullet memory (HEAPF32), the messages and the bookkeeping stay in JavaScript: they
//! hand the numbers over and apply the results. All the maths are those of the JavaScript code, in the same order
//! (the results must stay identical bit for bit), so no fused operation, no regrouping.

use crate::js;
use std::cell::Cell;

// ------------------------------------------------------------------ shared: car footprint
// The cars are tested as rectangles seen from above (collision mesh plus wheels), when they are at about the same height.
// Forward is +z in the car's own frame.
const HALF_WIDTH: f64 = 0.86;
const HALF_LENGTH: f64 = 1.97;
const HEIGHT: f64 = 0.9; // metres; cars further apart vertically pass over each other

/// A car seen from above: its centre and its unit forward direction.
#[derive(Clone, Copy)]
struct Rect {
    x: f64,
    z: f64,
    fx: f64,
    fz: f64,
}

/// The result of the last `overlap`: the way out for `a` (unit vector), how deep, how far apart, and which of the four
/// sides it was found on. Like in the JavaScript code it persists between calls (what a failed test does not write keeps
/// its old value).
#[derive(Clone, Copy)]
struct Hit {
    nx: f64,
    nz: f64,
    depth: f64,
    gap: f64,
    side: f64,
}

thread_local! {
    static HIT: Cell<Hit> = const { Cell::new(Hit { nx: 0.0, nz: 0.0, depth: 0.0, gap: 0.0, side: -1.0 }) };
}

/// Rectangle `a` against rectangle `b`: false when apart (`gap` says by how much), else `HIT` holds the way out for `a`.
/// The way out is the shallowest of the four sides, unless one is given (`side`, as stored in `HIT.side`): a contact keeps
/// the side it started on, or two cars deep into each other would suddenly be thrown out sideways.
fn overlap(a: &Rect, b: &Rect, side: f64) -> bool {
    let axes = [a.fx, a.fz, a.fz, -a.fx, b.fx, b.fz, b.fz, -b.fx];
    let dx = a.x - b.x;
    let dz = a.z - b.z;
    let mut hit = HIT.get();
    let mut best = f64::INFINITY;
    let mut k = 0usize;
    while k < 8 {
        let lx = axes[k];
        let lz = axes[k + 1];
        let d = dx * lx + dz * lz;
        let reach = HALF_LENGTH * ((a.fx * lx + a.fz * lz).abs() + (b.fx * lx + b.fz * lz).abs())
            + HALF_WIDTH * ((a.fz * lx - a.fx * lz).abs() + (b.fz * lx - b.fx * lz).abs());
        let depth = reach - d.abs();
        if depth <= 0.0 {
            hit.gap = -depth;
            HIT.set(hit);
            return false;
        }
        if side == k as f64 || (side < 0.0 && depth < best) {
            best = depth;
            let s = if d < 0.0 { -1.0 } else { 1.0 };
            hit.nx = lx * s;
            hit.nz = lz * s;
            hit.side = k as f64;
        }
        k += 2;
    }
    hit.depth = best;
    HIT.set(hit);
    true
}

/// How far a rectangle reaches from its centre along the direction (lx, lz).
fn reach(r: &Rect, lx: f64, lz: f64) -> f64 {
    HALF_LENGTH * (r.fx * lx + r.fz * lz).abs() + HALF_WIDTH * (r.fz * lx - r.fx * lz).abs()
}

/// Where the two rectangles touch, given the way out (nx, nz) for `a`: the middle of the stretch they share along the
/// contact, halfway between the two faces. Returns (x, z).
fn contact_point(a: &Rect, b: &Rect, nx: f64, nz: f64) -> (f64, f64) {
    let tx = -nz;
    let tz = nx;
    let at = a.x * tx + a.z * tz;
    let bt = b.x * tx + b.z * tz;
    let ar = reach(a, tx, tz);
    let br = reach(b, tx, tz);
    let along = (js::max(at - ar, bt - br) + js::min(at + ar, bt + br)) / 2.0;
    let across = (a.x * nx + a.z * nz - reach(a, nx, nz) + b.x * nx + b.z * nz + reach(b, nx, nz)) / 2.0;
    (tx * along + nx * across, tz * along + nz * across)
}

/// `Math.hypot` of up to four numbers. In wasm the host's own `Math.hypot` is called (bit for bit the JavaScript's,
/// whatever the engine's version); elsewhere (native tests) it is worked out the way V8 does it (scaled by the largest,
/// summed with Kahan's compensation).
fn hypot_n(values: &[f64]) -> f64 {
    let host = match *values {
        [a, b] => Some(js::hypot(a, b)),
        [a, b, c] => js::hypot3(a, b, c),
        [a, b, c, d] => js::hypot4(a, b, c, d),
        _ => None,
    };
    if let Some(h) = host {
        return h;
    }
    hypot_v8(values)
}

fn hypot_v8(values: &[f64]) -> f64 {
    let mut abs = [0.0f64; 4];
    let mut max = 0.0f64;
    let mut any_nan = false;
    for (i, &v) in values.iter().enumerate() {
        if v.is_nan() {
            any_nan = true;
        } else {
            let a = v.abs();
            abs[i] = a;
            if a > max {
                max = a;
            }
        }
    }
    if max == f64::INFINITY {
        return f64::INFINITY;
    } else if any_nan {
        return f64::NAN;
    } else if max == 0.0 {
        return 0.0;
    }
    let mut sum = 0.0f64;
    let mut compensation = 0.0f64;
    for &a in &abs[..values.len()] {
        let n = a / max;
        let summand = n * n - compensation;
        let preliminary = sum + summand;
        compensation = (preliminary - sum) - summand;
        sum = preliminary;
    }
    sum.sqrt() * max
}

/// Distance between the points (ax, ay, az) and (bx, by, bz): `Math.hypot(ax - bx, ay - by, az - bz)`.
#[no_mangle]
pub extern "C" fn collide_distance3(ax: f64, ay: f64, az: f64, bx: f64, by: f64, bz: f64) -> f64 {
    hypot_n(&[ax - bx, ay - by, az - bz])
}

/// Direction a car points to, seen from above, from its quaternion. Writes (fx, fz) to `out[0..2]`; leaves them as they
/// were (the last known direction) when the car stands on its nose.
#[no_mangle]
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "C" fn collide_heading(qx: f64, qy: f64, qz: f64, qw: f64, out: *mut f64) {
    let out = unsafe { core::slice::from_raw_parts_mut(out, 2) };
    let fx = 2.0 * (qx * qz + qw * qy);
    let fz = 1.0 - 2.0 * (qx * qx + qy * qy);
    let l = js::hypot(fx, fz);
    if l > 0.2 {
        out[0] = fx / l;
        out[1] = fz / l;
    }
}

// ================================================================== physics worker
// Contact response. A contact is a stiff damped spring along the way out, at 1000 steps a second.
const STIFFNESS: f64 = 900.0; // 1/s²: 10 m/s of closing speed is stopped in about 0.3 m
const DAMPING: f64 = 28.0; // 1/s: takes the bounce out
const MAX_PUSH: f64 = 1500.0; // m/s² cap on what one contact can do
const FRICTION: f64 = 0.3; // rubbing along the other car
const SPIN: f64 = 0.5; // share of the physical spin a hit gives (1 would be a free body)
const ARM_GAP: f64 = 0.25; // metres apart before a car that appeared inside yours turns solid
const STALE_MS: f64 = 120.0; // without news for this long, a car stops being moved ahead
const SIDEWAYS: f64 = 0.15; // share of a sideways push a car on its tyres gives way to
const EXPECTED_MS: f64 = 400.0; // an expected reaction of the other car that never shows up fades out
const SHIFT_MS: f64 = 250.0; // and so does the distance it was expected to cover

/// Layout of an obstacle record (an array of `OB_LEN` f64): where the other car is now (y is its height), its forward
/// direction, its velocity and spin as of the last message, the reaction expected from it (p), the distance it was
/// expected to cover (c), the steps since the last message, whether it is solid yet and the side the contact started on.
pub const OB_LEN: usize = 16;
const OB_X: usize = 0;
const OB_Y: usize = 1;
const OB_Z: usize = 2;
const OB_FX: usize = 3;
const OB_FZ: usize = 4;
const OB_VX: usize = 5;
const OB_VZ: usize = 6;
const OB_SPIN: usize = 7;
const OB_PX: usize = 8;
const OB_PZ: usize = 9;
const OB_CX: usize = 10;
const OB_CZ: usize = 11;
const OB_AGE: usize = 12;
const OB_ARMED: usize = 13;
const OB_SIDE: usize = 14;

/// Layout of the player's car (5 f64): x, y, z (as the physics wrote them) then the unit forward direction.
const OWN_X: usize = 0;
const OWN_Y: usize = 1;
const OWN_Z: usize = 2;
const OWN_FX: usize = 3;
const OWN_FZ: usize = 4;

/// What `collide_ob_probe` found out.
pub const PROBE_FAR: i32 = 0; // too far or at another height
pub const PROBE_APART: i32 = 1; // close but not touching
pub const PROBE_UNARMED: i32 = 2; // touching, but it appeared inside the car and is not solid yet
pub const PROBE_CONTACT: i32 = 3; // touching and solid

#[allow(clippy::mut_from_ref)]
fn record<'a>(ob: *mut f64) -> &'a mut [f64] {
    unsafe { core::slice::from_raw_parts_mut(ob, OB_LEN) }
}

fn own_rect(own: *const f64) -> (Rect, f64) {
    let o = unsafe { core::slice::from_raw_parts(own, 5) };
    (Rect { x: o[OWN_X], z: o[OWN_Z], fx: o[OWN_FX], fz: o[OWN_FZ] }, o[OWN_Y])
}

fn ob_rect(o: &[f64]) -> Rect {
    Rect { x: o[OB_X], z: o[OB_Z], fx: o[OB_FX], fz: o[OB_FZ] }
}

/// A fresh obstacle record: nothing known but its velocity.
#[no_mangle]
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "C" fn collide_ob_new(ob: *mut f64, vx: f64, vz: f64) {
    let o = record(ob);
    for v in o.iter_mut() {
        *v = 0.0;
    }
    o[OB_SIDE] = -1.0;
    o[OB_VX] = vx;
    o[OB_VZ] = vz;
}

/// A message of the page about the car: where it is, where it points, how fast it goes and spins.
#[no_mangle]
#[allow(clippy::not_unsafe_ptr_arg_deref, clippy::too_many_arguments)]
pub extern "C" fn collide_ob_update(ob: *mut f64, x: f64, y: f64, z: f64, fx: f64, fz: f64, vx: f64, vz: f64, spin: f64) {
    let o = record(ob);
    // The reaction we expected from this car (px, pz) now shows in its real speed: what has arrived is no longer expected.
    let expected = js::hypot(o[OB_PX], o[OB_PZ]);
    if expected > 1e-6 {
        let arrived = ((vx - o[OB_VX]) * o[OB_PX] + (vz - o[OB_VZ]) * o[OB_PZ]) / expected;
        let left = js::max(0.0, expected - js::max(0.0, arrived)) / expected;
        o[OB_PX] *= left;
        o[OB_PZ] *= left;
    }
    o[OB_X] = x + o[OB_CX];
    o[OB_Y] = y;
    o[OB_Z] = z + o[OB_CZ];
    o[OB_FX] = fx;
    o[OB_FZ] = fz;
    o[OB_VX] = vx;
    o[OB_VZ] = vz;
    o[OB_SPIN] = spin;
    o[OB_AGE] = 0.0;
}

/// The car is not solid until clear of the player's car (after a respawn).
#[no_mangle]
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "C" fn collide_ob_disarm(ob: *mut f64) {
    record(ob)[OB_ARMED] = 0.0;
}

/// One physics step for an obstacle: it keeps moving between two messages, then it is tested against the player's car
/// (`own`, see `OWN_*`). Returns one of the `PROBE_*` codes; on `PROBE_UNARMED` and `PROBE_CONTACT` the way out is kept for
/// `collide_ob_response`.
#[no_mangle]
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "C" fn collide_ob_probe(ob: *mut f64, own: *const f64) -> i32 {
    let o = record(ob);
    let (own, y) = own_rect(own);
    let x = own.x;
    let z = own.z;
    // the other car keeps moving between two messages from the page
    if o[OB_AGE] < STALE_MS {
        o[OB_AGE] += 1.0;
        o[OB_X] += (o[OB_VX] + o[OB_PX]) * 0.001;
        o[OB_Z] += (o[OB_VZ] + o[OB_PZ]) * 0.001;
        let c = js::cos(o[OB_SPIN] * 0.001);
        let s = js::sin(o[OB_SPIN] * 0.001);
        let fx = o[OB_FX];
        o[OB_FX] = fx * c + o[OB_FZ] * s;
        o[OB_FZ] = o[OB_FZ] * c - fx * s;
    }
    o[OB_CX] = (o[OB_CX] + o[OB_PX] * 0.001) * (1.0 - 1.0 / SHIFT_MS);
    o[OB_CZ] = (o[OB_CZ] + o[OB_PZ] * 0.001) * (1.0 - 1.0 / SHIFT_MS);
    o[OB_PX] *= 1.0 - 1.0 / EXPECTED_MS;
    o[OB_PZ] *= 1.0 - 1.0 / EXPECTED_MS;

    let dx = x - o[OB_X];
    let dz = z - o[OB_Z];
    if dx * dx + dz * dz > 25.0 || (y - o[OB_Y]).abs() > HEIGHT {
        o[OB_ARMED] = 1.0;
        o[OB_SIDE] = -1.0;
        return PROBE_FAR;
    }
    if !overlap(&own, &ob_rect(o), o[OB_SIDE]) {
        if HIT.get().gap > ARM_GAP {
            o[OB_ARMED] = 1.0;
        }
        o[OB_SIDE] = -1.0;
        return PROBE_APART;
    }
    if o[OB_ARMED] == 0.0 {
        return PROBE_UNARMED;
    }
    PROBE_CONTACT
}

/// The push a contact (just reported by `collide_ob_probe`) gives the player's car. `lvx`, `lvz` are its linear velocity
/// (x and z), `avy` its spin round the vertical, `inv_mass` and `inv_inertia_y` as the physics keeps them.
/// Returns 0 when there is no push; else 1, and `out` holds the speed gained (dvx, dvz), the spin gained and the loudness of
/// the crash sound (-1 when the contact did not start a new one). The other car's expected reaction is updated.
#[no_mangle]
#[allow(clippy::not_unsafe_ptr_arg_deref, clippy::too_many_arguments)]
pub extern "C" fn collide_ob_response(
    ob: *mut f64,
    own: *const f64,
    lvx: f64,
    lvz: f64,
    avy: f64,
    inv_mass: f64,
    inv_inertia_y: f64,
    out: *mut f64,
) -> i32 {
    let o = record(ob);
    let out = unsafe { core::slice::from_raw_parts_mut(out, 4) };
    let (own, _) = own_rect(own);
    let hit = HIT.get();
    let nx = hit.nx;
    let nz = hit.nz;
    let depth = hit.depth;
    let other = ob_rect(o);
    let (px, pz) = contact_point(&own, &other, nx, nz);
    let rx = px - own.x;
    let rz = pz - own.z;
    let ox = px - o[OB_X];
    let oz = pz - o[OB_Z];
    // speed of each car at the contact point (v + spin x r, seen from above)
    let sx = lvx + avy * rz;
    let sz = lvz - avy * rx;
    let tx = o[OB_VX] + o[OB_PX] + o[OB_SPIN] * oz;
    let tz = o[OB_VZ] + o[OB_PZ] - o[OB_SPIN] * ox;
    let closing = (sx - tx) * nx + (sz - tz) * nz; // negative while the cars close in
    let mut push = js::min(MAX_PUSH, STIFFNESS * depth - DAMPING * closing);
    out[3] = -1.0;
    if o[OB_SIDE] < 0.0 {
        o[OB_SIDE] = hit.side;
        if closing < -1.5 {
            out[3] = js::min(4000.0, -closing * 400.0);
        }
    }
    if push <= 0.0 {
        return 0;
    }
    push *= 0.001; // m/s gained in this step
    let sliding = -(sx - tx) * nz + (sz - tz) * nx; // along the other car
    let rub = js::max(-FRICTION * push, js::min(FRICTION * push, -sliding));
    let dvx = nx * push - nz * rub;
    let dvz = nz * push + nx * rub;
    out[0] = dvx;
    out[1] = dvz;
    // the same impulse, applied at the contact point, turns the car
    let mass = 1.0 / inv_mass;
    out[2] = SPIN * inv_inertia_y * mass * (rz * dvx - rx * dvz);
    // The other car is pushed just as hard the other way. Its own machine does that, and we only see it a little later:
    // until then, count on it. Without this each car would take the whole hit on its own screen and they would swap
    // speeds like billiard balls. Pushed along its length it rolls away; pushed sideways its tyres hold most of it.
    let along = dvx * o[OB_FX] + dvz * o[OB_FZ];
    let across = (dvx * o[OB_FZ] - dvz * o[OB_FX]) * SIDEWAYS;
    o[OB_PX] -= o[OB_FX] * along + o[OB_FZ] * across;
    o[OB_PZ] -= o[OB_FZ] * along - o[OB_FX] * across;
    1
}

// ================================================================== game page
const LATENCY_MS: f64 = 50.0; // guess for the trip of an update through the host
const MAX_AHEAD_MS: f64 = 250.0; // never draw a car further ahead of its last update than this
const CATCH_UP: f64 = 10.0; // 1/s: how fast the drawn car moves to the predicted one
const MAX_SPIN: f64 = 6.0; // rad/s

type Quat = [f64; 4]; // x, y, z, w

fn mul(a: &Quat, b: &Quat) -> Quat {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}

fn normalize(q: &Quat) -> Quat {
    let mut l = hypot_n(q);
    if l == 0.0 || l.is_nan() {
        l = 1.0; // JavaScript's `|| 1`
    }
    [q[0] / l, q[1] / l, q[2] / l, q[3] / l]
}

/// `q` turned by the spin `w` (rad/s, world frame) for `t` seconds.
fn turned(q: &Quat, w: &[f64], t: f64) -> Quat {
    let rate = hypot_n(&[w[0], w[1], w[2]]);
    let angle = rate * t;
    if angle < 1e-6 {
        return *q;
    }
    let s = js::sin(angle / 2.0) / rate;
    normalize(&mul(&[w[0] * s, w[1] * s, w[2] * s, js::cos(angle / 2.0)], q))
}

fn blend(a: &Quat, b: &Quat, k: f64) -> Quat {
    let s = if a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3] < 0.0 { -1.0 } else { 1.0 };
    normalize(&[
        a[0] + (b[0] * s - a[0]) * k,
        a[1] + (b[1] * s - a[1]) * k,
        a[2] + (b[2] * s - a[2]) * k,
        a[3] + (b[3] * s - a[3]) * k,
    ])
}

/// Speed and spin of a remote car from two network updates. `io` (21 f64): in, the first position (0..3) and orientation
/// (3..7), the second position (7..10) and orientation (10..14) and the time between them in seconds (14); out, the
/// velocity (15..18) and the spin in the world frame (18..21).
#[no_mangle]
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "C" fn collide_velocity(io: *mut f64) {
    let io = unsafe { core::slice::from_raw_parts_mut(io, 21) };
    let dt = io[14];
    io[15] = (io[7] - io[0]) / dt;
    io[16] = (io[8] - io[1]) / dt;
    io[17] = (io[9] - io[2]) / dt;
    // spin from the change of orientation
    let p = [io[3], io[4], io[5], io[6]];
    let state = [io[10], io[11], io[12], io[13]];
    let mut d = mul(&state, &[-p[0], -p[1], -p[2], p[3]]);
    if d[3] < 0.0 {
        d = [-d[0], -d[1], -d[2], -d[3]];
    }
    let sin = hypot_n(&[d[0], d[1], d[2]]);
    let rate = if sin < 1e-6 { 0.0 } else { js::min(MAX_SPIN, 2.0 * js::atan2(sin, d[3]) / dt) / sin };
    io[18] = d[0] * rate;
    io[19] = d[1] * rate;
    io[20] = d[2] * rate;
}

/// The car's clock (frames) against ours: the smallest difference seen is the quickest trip. Returns the new offset.
#[no_mangle]
pub extern "C" fn collide_offset(offset: f64, now: f64, frames: f64) -> f64 {
    js::min(offset + 2.0, now - frames)
}

/// How far ahead of its last update a car is drawn, in seconds.
#[no_mangle]
pub extern "C" fn collide_ahead(now: f64, offset: f64, frames: f64) -> f64 {
    js::max(0.0, js::min(MAX_AHEAD_MS, now - offset - frames + LATENCY_MS)) / 1000.0
}

/// The pose a remote car is drawn at. `io` (20 f64): in, the last update's position (0..3) and orientation (3..7), the
/// velocity (7..10) and spin (10..13), and the pose shown so far, position (13..16) and orientation (16..20); out, the
/// pose to show now, in place of the one shown so far. `ahead` is how far in the future the car is predicted (seconds),
/// `dt` the frame time; with `snap` the pose jumps to the prediction, else it moves to it smoothly.
#[no_mangle]
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "C" fn collide_place(io: *mut f64, ahead: f64, dt: f64, snap: i32) {
    let io = unsafe { core::slice::from_raw_parts_mut(io, 20) };
    let sq = [io[3], io[4], io[5], io[6]];
    let v = [io[7], io[8], io[9]];
    let w = [io[10], io[11], io[12]];
    let target_p = [io[0] + v[0] * ahead, io[1] + v[1] * ahead, io[2] + v[2] * ahead];
    let target_q = turned(&sq, &w, ahead);
    if snap != 0 {
        io[13..16].copy_from_slice(&target_p);
        io[16..20].copy_from_slice(&target_q);
    } else {
        let k = 1.0 - js::exp(-dt * CATCH_UP);
        let mut p = [io[13], io[14], io[15]];
        let shown_q = [io[16], io[17], io[18], io[19]];
        p[0] += v[0] * dt;
        p[1] += v[1] * dt;
        p[2] += v[2] * dt;
        p[0] += (target_p[0] - p[0]) * k;
        p[1] += (target_p[1] - p[1]) * k;
        p[2] += (target_p[2] - p[2]) * k;
        let q = blend(&turned(&shown_q, &w, dt), &target_q, k);
        io[13..16].copy_from_slice(&p);
        io[16..20].copy_from_slice(&q);
    }
}

/// The way out of the last contact (nx, nz, depth, gap, side), for the safe API of `natif` that keeps it with each obstacle.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn read_contact() -> [f64; 5] {
    let h = HIT.get();
    [h.nx, h.nz, h.depth, h.gap, h.side]
}

/// Puts back a contact read with `read_contact`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn write_contact(c: [f64; 5]) {
    HIT.set(Hit { nx: c[0], nz: c[1], depth: c[2], gap: c[3], side: c[4] });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: f64, z: f64, fx: f64, fz: f64) -> Rect {
        Rect { x, z, fx, fz }
    }

    #[test]
    fn apart_and_overlapping() {
        let a = rect(0.0, 0.0, 0.0, 1.0);
        assert!(!overlap(&a, &rect(0.0, 5.0, 0.0, 1.0), -1.0));
        assert!((HIT.get().gap - (5.0 - 2.0 * HALF_LENGTH)).abs() < 1e-12);
        // nose to tail, 1 m too close: pushed back along -z
        assert!(overlap(&a, &rect(0.0, 2.0 * HALF_LENGTH - 1.0, 0.0, 1.0), -1.0));
        let h = HIT.get();
        assert!((h.depth - 1.0).abs() < 1e-12 && h.nx == 0.0 && h.nz == -1.0);
        // exactly touching is not a contact
        assert!(!overlap(&a, &rect(0.0, 2.0 * HALF_LENGTH, 0.0, 1.0), -1.0));
        assert_eq!(HIT.get().gap, 0.0);
    }

    #[test]
    fn side_is_kept() {
        let a = rect(0.0, 0.0, 0.0, 1.0);
        let b = rect(0.1, 0.3, 0.0, 1.0);
        assert!(overlap(&a, &b, -1.0));
        let first = HIT.get();
        // asked for another side, the way out follows it
        assert!(overlap(&a, &b, 0.0));
        let h = HIT.get();
        assert_eq!(h.side, 0.0);
        assert!(first.side == 2.0 || first.side == 0.0 || first.side == 4.0 || first.side == 6.0);
    }

    #[test]
    fn contact_point_is_between_the_cars() {
        let a = rect(0.0, 0.0, 0.0, 1.0);
        let b = rect(0.0, 3.0, 0.0, 1.0);
        let (x, z) = contact_point(&a, &b, 0.0, -1.0);
        assert!(x.abs() < 1e-12);
        assert!((z - 1.5).abs() < 1e-12);
    }

    #[test]
    fn hypot_matches_the_plain_formula() {
        assert_eq!(hypot_n(&[3.0, 4.0]), 5.0);
        assert_eq!(hypot_n(&[0.0, 0.0, 0.0]), 0.0);
        assert!(hypot_n(&[f64::NAN, f64::INFINITY]) == f64::INFINITY);
        assert!(hypot_n(&[f64::NAN, 1.0]).is_nan());
        assert!((hypot_n(&[1.0, 2.0, 2.0]) - 3.0).abs() < 1e-15);
        assert!((hypot_n(&[1.0, 1.0, 1.0, 1.0]) - 2.0).abs() < 1e-15);
        assert!((collide_distance3(1.0, 2.0, 3.0, 1.0, 2.0, 3.0)).abs() == 0.0);
    }

    #[test]
    fn heading_keeps_the_last_one_on_the_nose() {
        let mut out = [0.0, 1.0];
        collide_heading(0.0, 0.0, 0.0, 1.0, out.as_mut_ptr());
        assert_eq!(out, [0.0, 1.0]);
        // quarter turn about y: forward goes to +x
        let s = core::f64::consts::FRAC_1_SQRT_2;
        collide_heading(0.0, s, 0.0, s, out.as_mut_ptr());
        assert!((out[0] - 1.0).abs() < 1e-12 && out[1].abs() < 1e-12);
        // on its nose (forward is vertical): unchanged
        collide_heading(s, 0.0, 0.0, s, out.as_mut_ptr());
        assert!((out[0] - 1.0).abs() < 1e-12 && out[1].abs() < 1e-12);
    }

    #[test]
    fn head_on_hit_pushes_back_and_notes_the_reaction() {
        let mut ob = [0.0f64; OB_LEN];
        collide_ob_new(ob.as_mut_ptr(), 0.0, 0.0);
        collide_ob_update(ob.as_mut_ptr(), 0.0, 0.0, 3.0, 0.0, 1.0, 0.0, 0.0, 0.0);
        let own = [0.0, 0.0, 0.0, 0.0, 1.0];
        // far enough at first (cars apart by 3 - 3.94 < 0: they overlap), appeared inside: not solid
        assert_eq!(collide_ob_probe(ob.as_mut_ptr(), own.as_ptr()), PROBE_UNARMED);
        // moved away: armed
        ob[OB_Z] = 20.0;
        assert_eq!(collide_ob_probe(ob.as_mut_ptr(), own.as_ptr()), PROBE_FAR);
        assert_eq!(ob[OB_ARMED], 1.0);
        ob[OB_Z] = 3.5;
        ob[OB_AGE] = STALE_MS;
        assert_eq!(collide_ob_probe(ob.as_mut_ptr(), own.as_ptr()), PROBE_CONTACT);
        let mut out = [0.0f64; 4];
        // the player's car goes forward at 10 m/s
        let pushed = collide_ob_response(ob.as_mut_ptr(), own.as_ptr(), 0.0, 10.0, 0.0, 1.0 / 1000.0, 1.0 / 500.0, out.as_mut_ptr());
        assert_eq!(pushed, 1);
        assert!(out[1] < 0.0, "pushed back");
        assert!(out[3] > 0.0, "a crash sound");
        assert!(ob[OB_PZ] > 0.0, "the other car is expected to roll away");
        assert_eq!(ob[OB_SIDE], HIT.get().side);
    }

    #[test]
    fn update_forgets_the_expected_reaction_that_arrived() {
        let mut ob = [0.0f64; OB_LEN];
        collide_ob_new(ob.as_mut_ptr(), 0.0, 0.0);
        ob[OB_PZ] = 2.0;
        // the car now really goes at 2 m/s along z: nothing left to expect
        collide_ob_update(ob.as_mut_ptr(), 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 2.0, 0.0);
        assert_eq!(ob[OB_PZ], 0.0);
        assert_eq!(ob[OB_AGE], 0.0);
    }

    #[test]
    fn velocity_and_spin() {
        let mut io = [0.0f64; 21];
        io[6] = 1.0; // first orientation: identity
        io[9] = 1.0; // moved by 1 m along z...
        let angle: f64 = 0.1;
        io[11] = (angle / 2.0).sin(); // ...and turned by 0.1 rad about y
        io[13] = (angle / 2.0).cos();
        io[14] = 0.5; // in half a second
        collide_velocity(io.as_mut_ptr());
        assert_eq!(&io[15..18], &[0.0, 0.0, 2.0]);
        assert!((io[19] - 0.2).abs() < 1e-12 && io[18] == 0.0 && io[20] == 0.0);
    }

    #[test]
    fn ahead_and_offset() {
        assert_eq!(collide_offset(f64::INFINITY, 1000.0, 400.0), 600.0);
        assert_eq!(collide_offset(10.0, 1000.0, 400.0), 12.0);
        assert_eq!(collide_ahead(1000.0, 600.0, 400.0), 0.05);
        assert_eq!(collide_ahead(1000.0, 0.0, 0.0), 0.25);
        assert_eq!(collide_ahead(0.0, 1000.0, 0.0), 0.0);
    }

    #[test]
    fn place_snaps_then_follows() {
        let mut io = [0.0f64; 20];
        io[6] = 1.0; // identity
        io[9] = 1.0; // velocity 1 m/s along... (x: io[7], y: io[8], z: io[9])
        io[2] = 5.0; // z = 5
        collide_place(io.as_mut_ptr(), 0.1, 0.016, 1);
        assert!((io[15] - 5.1).abs() < 1e-12 && io[19] == 1.0);
        // next frame: moves towards the prediction (still 5.1 + nothing)
        collide_place(io.as_mut_ptr(), 0.1, 0.016, 0);
        assert!(io[15] > 5.1 && io[15] < 5.2);
    }
}
