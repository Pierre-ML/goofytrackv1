//! Port of the calculation logic of game/mod/apex-endurance.js: the setup curves, the fuel and the tyres, the filter
//! of the controls in the physics worker, the limits of the car for the physics.
//!
//! Every formula keeps the order of operations of the JavaScript (the results must be bit for bit the same).
//! Booleans cross the boundary as i32 (0 or 1); arrays go through buffers from `alloc_f64`.

use crate::js;

const CYCLE: f64 = 20.0; // steps: the pattern of what is let through repeats every 20 ms
const BURN: f64 = 0.32; // litres per second at full throttle
const IDLE_BURN: f64 = 0.02; // litres per second off the throttle
const REFUEL: f64 = 6.0; // litres per second, stopped in the pits
const PIT_LIMIT_KMH: f64 = 100.0;
const HOLD_KMH: f64 = 0.5; // the throttle cut above this: the car held in its box
const TYRE_LIFE: f64 = 18000.0; // metres on a set of tyres, before the wear multiplier
const DRY_THROTTLE: f64 = 0.3;
const DRY_KMH: f64 = 60.0; // an empty tank: the car crawls back to the pits

/// Bits of the result of `endurance_controls`.
const UP: i32 = 1;
const RIGHT: i32 = 2;
const DOWN: i32 = 4;
const LEFT: i32 = 8;

/// What the gauges do to the car, written to `out[0..5]`: tank (litres), throttle share, burn, wear, brake fade.
/// # Safety
/// `out` must point to 5 writable f64.
#[no_mangle]
pub unsafe extern "C" fn endurance_setup_params(tank: f64, engine: f64, tyres: f64, out: *mut f64) {
    let out = std::slice::from_raw_parts_mut(out, 5);
    out[0] = 45.0 + 7.0 * tank;
    out[1] = 0.86 + 0.014 * engine;
    out[2] = 0.8 + 0.05 * engine;
    out[3] = 1.2 - 0.09 * tyres;
    out[4] = 0.45 - 0.035 * tyres;
}

/// The controls of the car filtered before a physics step: the bits UP, RIGHT, DOWN, LEFT of what is let through.
/// `vmax` in m/s (0: none), `speed` in m/s.
#[no_mangle]
pub extern "C" fn endurance_controls(
    up: i32,
    right: i32,
    down: i32,
    left: i32,
    frames: f64,
    speed: f64,
    throttle: f64,
    steer: f64,
    brake: f64,
    vmax: f64,
) -> i32 {
    let phase = frames % CYCLE;
    let mut go = up != 0 && phase < throttle * CYCLE;
    if vmax > 0.0 && speed > vmax {
        go = false;
    }
    let turn = (frames + 7.0) % CYCLE < steer * CYCLE;
    // under 5 m/s the brake key reverses the car: left alone
    let slow = down != 0 && (speed < 5.0 || (frames + 13.0) % CYCLE < brake * CYCLE);
    (if go { UP } else { 0 }) | (if right != 0 && turn { RIGHT } else { 0 }) | (if slow { DOWN } else { 0 }) | (if left != 0 && turn { LEFT } else { 0 })
}

/// The speed (m/s) the worker keeps from the distance covered in a step (m); a respawn jumps: not a speed.
#[no_mangle]
pub extern "C" fn endurance_speed(moved: f64) -> f64 {
    if moved.is_finite() && moved < 1.0 {
        moved * 1000.0
    } else {
        0.0
    }
}

/// The fuel left after `dt` ms, `up` the throttle, `burn` the burn multiplier of the setup.
#[no_mangle]
pub extern "C" fn endurance_fuel_burn(fuel: f64, up: i32, burn: f64, dt: f64) -> f64 {
    js::max(0.0, fuel - (if up != 0 { BURN * burn } else { IDLE_BURN }) * dt / 1000.0)
}

/// The tyre wear after `metres` driven in `dt` ms at `kmh`; cornering and braking at speed wear faster than rolling along.
/// A distance too long for the time (a respawn) leaves the wear alone.
#[no_mangle]
pub extern "C" fn endurance_tyre_wear(wear: f64, metres: f64, kmh: f64, down: i32, left: i32, right: i32, dt: f64, wear_mult: f64) -> f64 {
    if metres < js::max(20.0, kmh / 3.6 * dt / 1000.0 * 2.0) {
        let effort = 1.0 + (if down != 0 && kmh > 60.0 { 1.5 } else { 0.0 }) + (if (left != 0 || right != 0) && kmh > 120.0 { 0.6 } else { 0.0 });
        js::min(1.0, wear + metres * effort * wear_mult / TYRE_LIFE)
    } else {
        wear
    }
}

/// The fuel after `dt` ms of refuelling in the pits.
#[no_mangle]
pub extern "C" fn endurance_refuel(fuel: f64, tank: f64, dt: f64) -> f64 {
    js::min(tank, fuel + REFUEL * dt / 1000.0)
}

/// 1 when `kmh` is over the speed limit of the pit lane (with the tolerance).
#[no_mangle]
pub extern "C" fn endurance_over_limit(kmh: f64) -> i32 {
    (kmh > PIT_LIMIT_KMH + 0.5) as i32
}

/// What the page tells the worker, written to `out[0..4]`: throttle share, steer share, brake share, vmax (m/s, 0: none).
/// `dry`: the tank is empty; `hold`: the car is held in its box.
/// # Safety
/// `out` must point to 4 writable f64.
#[no_mangle]
pub unsafe extern "C" fn endurance_limits(dry: i32, hold: i32, wear: f64, throttle: f64, brake_fade: f64, out: *mut f64) {
    let out = std::slice::from_raw_parts_mut(out, 4);
    out[0] = if dry != 0 { DRY_THROTTLE } else { throttle };
    out[1] = 1.0 - 0.35 * wear;
    out[2] = 1.0 - brake_fade * wear;
    out[3] = (if hold != 0 {
        HOLD_KMH
    } else if dry != 0 {
        DRY_KMH
    } else {
        0.0
    }) / 3.6;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setup_params_balanced() {
        let mut o = [0.0f64; 5];
        unsafe { endurance_setup_params(5.0, 5.0, 5.0, o.as_mut_ptr()) };
        assert_eq!(o[0], 80.0);
        assert_eq!(o[1], 0.86 + 0.014 * 5.0);
        assert_eq!(o[3], 1.2 - 0.09 * 5.0);
    }

    #[test]
    fn controls_filter() {
        // throttle 0.5: let through on the first 10 steps of the cycle
        assert_eq!(endurance_controls(1, 0, 0, 0, 3.0, 0.0, 0.5, 1.0, 1.0, 0.0), UP);
        assert_eq!(endurance_controls(1, 0, 0, 0, 13.0, 0.0, 0.5, 1.0, 1.0, 0.0), 0);
        // over vmax the throttle is cut
        assert_eq!(endurance_controls(1, 0, 0, 0, 3.0, 20.0, 1.0, 1.0, 1.0, 10.0), 0);
        // slow: the brake is left alone
        assert_eq!(endurance_controls(0, 0, 1, 0, 0.0, 1.0, 1.0, 1.0, 0.0, 0.0), DOWN);
        assert_eq!(endurance_controls(0, 0, 1, 0, 0.0, 10.0, 1.0, 1.0, 0.0, 0.0), 0);
        assert_eq!(endurance_controls(0, 1, 0, 1, 0.0, 10.0, 1.0, 1.0, 1.0, 0.0), RIGHT | LEFT);
    }

    #[test]
    fn fuel_and_tyres() {
        assert_eq!(endurance_fuel_burn(1.0, 0, 1.0, 1000.0), 1.0 - 0.02);
        assert_eq!(endurance_fuel_burn(0.1, 1, 1.0, 1000.0), 0.0);
        assert_eq!(endurance_refuel(10.0, 11.0, 1000.0), 11.0);
        // a respawn leaves the tyres alone
        assert_eq!(endurance_tyre_wear(0.2, 500.0, 100.0, 0, 0, 0, 100.0, 1.0), 0.2);
        assert_eq!(endurance_tyre_wear(0.2, 10.0, 100.0, 0, 0, 0, 100.0, 1.0), 0.2 + 10.0 * 1.0 * 1.0 / 18000.0);
        assert!(endurance_tyre_wear(0.2, f64::NAN, 100.0, 0, 0, 0, 100.0, 1.0) == 0.2);
        assert_eq!(endurance_over_limit(100.5), 0);
        assert_eq!(endurance_over_limit(100.6), 1);
    }

    #[test]
    fn limits() {
        let mut o = [0.0f64; 4];
        unsafe { endurance_limits(1, 0, 0.5, 0.9, 0.3, o.as_mut_ptr()) };
        assert_eq!(o, [0.3, 1.0 - 0.35 * 0.5, 1.0 - 0.3 * 0.5, 60.0 / 3.6]);
        unsafe { endurance_limits(1, 1, 0.5, 0.9, 0.3, o.as_mut_ptr()) };
        assert_eq!(o[3], 0.5 / 3.6);
        unsafe { endurance_limits(0, 0, 0.0, 0.9, 0.3, o.as_mut_ptr()) };
        assert_eq!(o, [0.9, 1.0, 1.0, 0.0]);
    }
}
