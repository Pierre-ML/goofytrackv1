//! Port of game/mod/apex-gearbox.js: the engine's sound goes through the gears, and the engaged gear is shown.
//!
//! A car's gearbox is a block of `STATE_LEN` f64 owned by JavaScript (allocated with `alloc_f64`, started by
//! `gearbox_init`) and passed to each call. Booleans are f64 (0 = false, anything else = true), and the clock (`now`, in s,
//! `performance.now() / 1000`) is passed in, so the result depends on nothing else. The sound to play comes back in the
//! block itself (`OUT_*`).

use crate::js;

/// km/h at the shift point, gear by gear (7 gears, as the F1s since 2004)
const GEARS: [f64; 7] = [100.0, 140.0, 178.0, 214.0, 248.0, 282.0, 315.0];
/// the Laguna GT's six speeds (body 3) and the Calibra's five (body 4)
const GEARS_3: [f64; 6] = [62.0, 108.0, 158.0, 210.0, 262.0, 318.0];
const GEARS_4: [f64; 5] = [78.0, 135.0, 192.0, 252.0, 318.0];
const REVERSE: f64 = 60.0;
const IDLE: f64 = 0.3;
const LAUNCH: f64 = 0.55;
const UPSHIFT: f64 = 0.97;
const DOWN_BRAKING: f64 = 0.9;
const DOWN_LIFTED: f64 = 0.68;
const DOWN_THROTTLE: f64 = 0.5;
const SHIFT_GAP: f64 = 0.14;
const CUT: f64 = 0.055;
const PITCH_IDLE: f64 = 0.7;
const PITCH_TOP: f64 = 2.0;
const OVERREV: f64 = 0.25;
const REV_LIGHTS: f64 = 12.0;

// layout of a gearbox's block
/// gear (0 neutral, -1 reverse)
pub const GEAR: usize = 0;
/// smoothed revs (1 = shift point)
pub const RPM: usize = 1;
pub const SHIFT_AT: usize = 2;
pub const CUT_UNTIL: usize = 3;
pub const BLIP_UNTIL: usize = 4;
/// last step, in s
pub const AT: usize = 5;
/// last step from the engine's sound, in s
pub const SOUND_AT: usize = 6;
/// the gears table in use: 0 the F1's, 3 and 4 a body's own
pub const GEARS_ID: usize = 7;
/// results of the last step
pub const OUT_PITCH: usize = 8;
pub const OUT_GAIN: usize = 9;
/// 1 when the ignition is cut
pub const OUT_CUTTING: usize = 10;
pub const STATE_LEN: usize = 11;

fn gears(id: f64) -> &'static [f64] {
    if id == 3.0 {
        &GEARS_3
    } else if id == 4.0 {
        &GEARS_4
    } else {
        &GEARS
    }
}

fn truthy(x: f64) -> bool {
    x != 0.0 && !x.is_nan()
}

/// the revs a gear gives at a speed (1 = its shift point); NaN for a gear the box does not have, as `undefined` gives in JS
fn revs(table: &[f64], gear: f64, kmh: f64) -> f64 {
    if gear < 0.0 {
        return kmh / REVERSE;
    }
    let i = gear - 1.0;
    if i >= 0.0 && i < table.len() as f64 && i == i.floor() {
        kmh / table[i as usize]
    } else {
        f64::NAN
    }
}

fn init(s: &mut [f64]) {
    s[GEAR] = 0.0;
    s[RPM] = IDLE;
    s[SHIFT_AT] = -1.0;
    s[CUT_UNTIL] = -1.0;
    s[BLIP_UNTIL] = -1.0;
    s[AT] = -1.0;
    s[SOUND_AT] = -1.0;
    s[GEARS_ID] = 0.0;
    s[OUT_PITCH] = 0.0;
    s[OUT_GAIN] = 0.0;
    s[OUT_CUTTING] = 0.0;
}

/// Moves a gearbox on to `now`; the sound is left in `OUT_*`.
#[allow(clippy::too_many_arguments)]
fn step(s: &mut [f64], kmh: f64, throttle: bool, braking: bool, reversing: bool, ground: bool, running: bool, now: f64) {
    let table = gears(s[GEARS_ID]);
    let len = table.len() as f64;
    let dt = if s[AT] < 0.0 { 0.0 } else { js::min(0.1, now - s[AT]) };
    s[AT] = now;
    let kmh = kmh.abs();

    // the gear
    if !running {
        if kmh < 5.0 {
            s[GEAR] = 0.0;
        } else if s[GEAR] <= 0.0 {
            s[GEAR] = 1.0;
        }
    } else if reversing {
        s[GEAR] = -1.0;
    } else if s[GEAR] <= 0.0 {
        if s[GEAR] < 0.0 && kmh > 3.0 && !throttle {
            // still rolling backwards: stays in reverse
        } else {
            s[GEAR] = 1.0;
            s[SHIFT_AT] = now;
        }
    }
    if s[GEAR] > 0.0 && ground && now - s[SHIFT_AT] > SHIFT_GAP {
        let r = revs(table, s[GEAR], kmh);
        let down = if braking {
            DOWN_BRAKING
        } else if throttle {
            DOWN_THROTTLE
        } else {
            DOWN_LIFTED
        };
        if s[GEAR] < len && (if throttle { r >= UPSHIFT } else { r >= 1.02 }) {
            s[GEAR] += 1.0;
            s[SHIFT_AT] = now;
            if throttle {
                s[CUT_UNTIL] = now + CUT;
            }
        } else if s[GEAR] > 1.0 && revs(table, s[GEAR] - 1.0, kmh) < down {
            s[GEAR] -= 1.0;
            s[SHIFT_AT] = now;
            s[BLIP_UNTIL] = now + 0.09;
        }
    }

    // the revs the engine is driven to
    let mut target;
    if s[GEAR] == 0.0 {
        target = if throttle { 0.8 } else { IDLE };
    } else {
        target = revs(table, s[GEAR], kmh);
        if target > 1.0 {
            target = if s[GEAR] == len || s[GEAR] < 0.0 { 1.0 + OVERREV * (1.0 - js::exp(-(target - 1.0) / OVERREV)) } else { 1.0 };
        }
        if throttle && s[GEAR] == 1.0 && running {
            target = js::max(target, LAUNCH);
        }
        if !ground {
            target = if throttle { js::min(1.0, js::max(target, LAUNCH) * 1.15) } else { target * 0.6 };
        }
        target = js::max(IDLE, target);
    }
    // the limiter bouncing at the shift point, when it cannot shift up
    if throttle && ground && target >= 0.995 && (s[GEAR] == len || s[GEAR] < 0.0) && revs(table, s[GEAR], kmh) < 1.02 {
        target = 0.985 + 0.015 * js::sign(js::sin(now * 2.0 * std::f64::consts::PI * 14.0));
    }
    if now < s[CUT_UNTIL] {
        target *= 0.97;
    }
    // quick to rise, a little slower to fall, very quick at a shift (the clutch matching the revs to the wheels)
    let tau = if now - s[SHIFT_AT] < 0.1 {
        0.03
    } else if target > s[RPM] {
        0.06
    } else {
        0.1
    };
    s[RPM] = if dt == 0.0 { target } else { s[RPM] + (target - s[RPM]) * (1.0 - js::exp(-dt / tau)) };

    let pitch = PITCH_IDLE + (PITCH_TOP - PITCH_IDLE) * (s[RPM] - IDLE) / (1.0 - IDLE);
    // the game's loudness for its pitch, softer lifted, nearly silent through the cut, a little louder in a blip
    let mut gain = js::min(0.285, pitch / 14.0) * (if throttle { 1.0 } else { 0.6 });
    if now < s[CUT_UNTIL] {
        gain *= 0.25;
    } else if now < s[BLIP_UNTIL] {
        gain *= 1.15;
    }
    s[OUT_PITCH] = pitch;
    s[OUT_GAIN] = gain;
    s[OUT_CUTTING] = if now < s[CUT_UNTIL] { 1.0 } else { 0.0 };
}

fn block<'a>(state: *mut f64) -> &'a mut [f64] {
    unsafe { std::slice::from_raw_parts_mut(state, STATE_LEN) }
}

/// Starts a gearbox block (`STATE_LEN` f64): neutral, idling.
#[no_mangle]
pub extern "C" fn gearbox_init(state: *mut f64) {
    init(block(state));
}

/// From the engine's sound: takes the body's gears (`gears_id` 0, 3 or 4), notes the sound, steps. Sound in `OUT_PITCH`,
/// `OUT_GAIN`, `OUT_CUTTING`.
#[no_mangle]
pub extern "C" fn gearbox_engine(
    state: *mut f64,
    gears_id: f64,
    kmh: f64,
    throttle: f64,
    braking: f64,
    reversing: f64,
    ground: f64,
    running: f64,
    now: f64,
) {
    engine(block(state), gears_id, kmh, truthy(throttle), truthy(braking), truthy(reversing), truthy(ground), truthy(running), now);
}

/// The body of `gearbox_engine` on a plain slice (safe Rust callers, such as the Godot extension, go through it).
#[allow(clippy::too_many_arguments)]
pub fn engine(s: &mut [f64], gears_id: f64, kmh: f64, throttle: bool, braking: bool, reversing: bool, ground: bool, running: bool, now: f64) {
    if s[GEARS_ID] != gears_id {
        s[GEARS_ID] = gears_id;
        s[GEAR] = js::min(s[GEAR], gears(gears_id).len() as f64);
    }
    s[SOUND_AT] = now;
    step(s, kmh, throttle, braking, reversing, ground, running, now);
}

/// From the speedometer: when no sound has been playing for 0.2 s, the box moves on here and 1 is returned, else 0.
#[no_mangle]
pub extern "C" fn gearbox_hud(state: *mut f64, kmh: f64, throttle: f64, braking: f64, running: f64, now: f64) -> f64 {
    let s = block(state);
    if now - s[SOUND_AT] >= 0.2 || (now - s[SOUND_AT]).is_nan() {
        step(s, kmh, truthy(throttle), truthy(braking), false, true, truthy(running), now);
        1.0
    } else {
        0.0
    }
}

/// The revs lights lit under the speed (0 to 12).
#[no_mangle]
pub extern "C" fn gearbox_revs_lit(state: *mut f64) -> f64 {
    revs_lit(block(state))
}

/// The body of `gearbox_revs_lit` on a plain slice.
pub fn revs_lit(s: &[f64]) -> f64 {
    let rpm = if s[GEAR] == 0.0 { 0.0 } else { s[RPM] };
    js::max(0.0, js::min(REV_LIGHTS, js::round((js::min(rpm, 1.0) - IDLE) / (1.0 - IDLE) * REV_LIGHTS)))
}

/// A new gearbox block (neutral, idling) for safe Rust callers: what `gearbox_init` does to a block they own.
pub fn new_block() -> [f64; STATE_LEN] {
    let mut s = [0.0; STATE_LEN];
    init(&mut s);
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh() -> Vec<f64> {
        let mut s = vec![0.0; STATE_LEN];
        init(&mut s);
        s
    }

    #[test]
    fn pulls_away_in_first() {
        let mut s = fresh();
        step(&mut s, 0.0, true, false, false, true, true, 1.0);
        assert_eq!(s[GEAR], 1.0);
        assert_eq!(s[RPM], LAUNCH);
    }

    #[test]
    fn upshifts_with_a_cut() {
        let mut s = fresh();
        step(&mut s, 0.0, true, false, false, true, true, 1.0);
        step(&mut s, 99.0, true, false, false, true, true, 1.5);
        assert_eq!(s[GEAR], 2.0);
        assert_eq!(s[OUT_CUTTING], 1.0);
        assert!(s[OUT_GAIN] < 0.1);
    }

    #[test]
    fn downshifts_with_a_blip_and_rests_in_neutral() {
        let mut s = fresh();
        s[GEAR] = 3.0;
        s[SHIFT_AT] = 0.0;
        step(&mut s, 60.0, false, true, false, true, true, 5.0);
        assert_eq!(s[GEAR], 2.0);
        assert_eq!(s[BLIP_UNTIL], 5.09);
        step(&mut s, 0.0, false, false, false, true, false, 6.0);
        assert_eq!(s[GEAR], 0.0);
        assert_eq!(gearbox_revs_lit(s.as_mut_ptr()), 0.0);
    }

    #[test]
    fn reverse_and_body_gears() {
        let mut s = fresh();
        gearbox_engine(s.as_mut_ptr(), 4.0, 10.0, 1.0, 0.0, 1.0, 1.0, 1.0, 2.0);
        assert_eq!(s[GEAR], -1.0);
        s[GEAR] = 7.0;
        gearbox_engine(s.as_mut_ptr(), 3.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 3.0);
        assert!(s[GEAR] <= 6.0);
    }

    #[test]
    fn hud_steps_only_without_sound() {
        let mut s = fresh();
        gearbox_engine(s.as_mut_ptr(), 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0);
        assert_eq!(gearbox_hud(s.as_mut_ptr(), 0.0, 0.0, 0.0, 1.0, 1.1), 0.0);
        assert_eq!(gearbox_hud(s.as_mut_ptr(), 0.0, 0.0, 0.0, 1.0, 1.3), 1.0);
    }
}
