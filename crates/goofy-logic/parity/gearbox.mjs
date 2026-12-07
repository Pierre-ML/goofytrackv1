// Parity test of the gearbox: the original JavaScript (copied below) and the Rust module (through game/mod/apex-gearbox.js)
// are fed the same simulated frames; the sound, the gear box's state, the gear label and the revs lights must be identical
// (Object.is). Build first: cargo build -p goofy-logic --release --target wasm32-unknown-unknown
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../..');
const wasmPath = path.join(root, 'target/wasm32-unknown-unknown/release/goofy_logic.wasm');
const imports = { math: { hypot: Math.hypot, atan2: Math.atan2, sin: Math.sin, cos: Math.cos, exp: Math.exp, pow: Math.pow, hypot3: Math.hypot, hypot4: Math.hypot } };
const { instance } = await WebAssembly.instantiate(fs.readFileSync(wasmPath), imports);
const ex = instance.exports;
const ApexLogic = {
  exports: ex,
  memory: ex.memory,
  f64: (ptr, len) => new Float64Array(ex.memory.buffer, ptr, len),
  i32: (ptr, len) => new Int32Array(ex.memory.buffer, ptr, len),
};

// ---------------------------------------------------------------- the original (apex-gearbox.js before the port)
const originalGearbox = (window, document, performance) => {

  // km/h at the shift point, gear by gear (7 gears, as the F1s since 2004; 1st about the hairpins' speed)
  const GEARS = [100, 140, 178, 214, 248, 282, 315];
  // a body's own gearbox (build_car.js), by the body: the Laguna GT's six speeds, long, its diesel V6 changing up
  // low in its revs, so each change drops them further
  // and the Calibra's five, shorter, its 16-valve four winding up high before each change
  const BODY_GEARS = { 3: [62, 108, 158, 210, 262, 318], 4: [78, 135, 192, 252, 318] };
  const REVERSE = 60;           // km/h at the shift point in reverse
  const IDLE = 0.3;             // the revs at idle, against the shift point's
  const LAUNCH = 0.55;          // the revs held by the clutch, pulling away
  const UPSHIFT = 0.97;         // revs at which it shifts up, on the throttle
  const DOWN_BRAKING = 0.9;     // revs it would have in the gear below, under which it shifts down: braking,
  const DOWN_LIFTED = 0.68;     //   lifted,
  const DOWN_THROTTLE = 0.5;    //   on the throttle (a corner taken slowly in too high a gear)
  const SHIFT_GAP = 0.14;       // s between two shifts at least
  const CUT = 0.055;            // s of ignition cut at an upshift
  const PITCH_IDLE = 0.7;       // playbackRate at idle and at the shift point: the game's own range
  const PITCH_TOP = 2.0;
  const OVERREV = 0.25;         // past the shift point in top gear (a downhill, a booster), the revs still rise this much at most

  // A car's gearbox: { gear (0 neutral, -1 reverse), rpm (smoothed, 1 = shift point), shiftAt, cutUntil, blipUntil,
  // at (last step), soundAt (last step from the engine's sound), all in s }
  function box(car) {
    if (car.apxGearbox == null) car.apxGearbox = { gear: 0, rpm: IDLE, shiftAt: -1, cutUntil: -1, blipUntil: -1, at: -1, soundAt: -1, gears: GEARS };
    return car.apxGearbox;
  }

  // the revs a gear gives at a speed (1 = its shift point)
  function revs(g, gear, kmh) {
    return kmh / (gear < 0 ? REVERSE : g.gears[gear - 1]);
  }

  // Moves a car's gearbox on to now. kmh: the car's speed; throttle: the engine pulling (the game's own "accelerating",
  // which counts reversing); braking; reversing; ground: a wheel on the ground; running: started and not finished.
  function step(g, { kmh, throttle, braking, reversing, ground, running }) {
    const now = performance.now() / 1000;
    const dt = g.at < 0 ? 0 : Math.min(0.1, now - g.at);
    g.at = now;
    kmh = Math.abs(kmh);

    // the gear
    if (!running) {
      if (kmh < 5) g.gear = 0;
      else if (g.gear <= 0) g.gear = 1;
    } else if (reversing) {
      g.gear = -1;
    } else if (g.gear <= 0) {
      if (g.gear < 0 && kmh > 3 && !throttle) {
        // still rolling backwards: stays in reverse
      } else {
        g.gear = 1;
        g.shiftAt = now;
      }
    }
    if (g.gear > 0 && ground && now - g.shiftAt > SHIFT_GAP) {
      const r = revs(g, g.gear, kmh);
      if (g.gear < g.gears.length && (throttle ? r >= UPSHIFT : r >= 1.02)) {
        g.gear++;
        g.shiftAt = now;
        if (throttle) g.cutUntil = now + CUT;
      } else if (g.gear > 1 && revs(g, g.gear - 1, kmh) < (braking ? DOWN_BRAKING : throttle ? DOWN_THROTTLE : DOWN_LIFTED)) {
        g.gear--;
        g.shiftAt = now;
        g.blipUntil = now + 0.09;
      }
    }

    // the revs the engine is driven to
    let target;
    if (g.gear === 0) target = throttle ? 0.8 : IDLE;
    else {
      target = revs(g, g.gear, kmh);
      if (target > 1) target = g.gear === g.gears.length || g.gear < 0 ? 1 + OVERREV * (1 - Math.exp(-(target - 1) / OVERREV)) : 1;
      if (throttle && g.gear === 1 && running) target = Math.max(target, LAUNCH);
      if (!ground) target = throttle ? Math.min(1, Math.max(target, LAUNCH) * 1.15) : target * 0.6;
      target = Math.max(IDLE, target);
    }
    // the limiter bouncing at the shift point, when it cannot shift up
    if (throttle && ground && target >= 0.995 && (g.gear === g.gears.length || g.gear < 0) && revs(g, g.gear, kmh) < 1.02) {
      target = 0.985 + 0.015 * Math.sign(Math.sin(now * 2 * Math.PI * 14));
    }
    if (now < g.cutUntil) target *= 0.97;
    // quick to rise, a little slower to fall, very quick at a shift (the clutch matching the revs to the wheels)
    const tau = now - g.shiftAt < 0.1 ? 0.03 : target > g.rpm ? 0.06 : 0.1;
    g.rpm = dt === 0 ? target : g.rpm + (target - g.rpm) * (1 - Math.exp(-dt / tau));

    const pitch = PITCH_IDLE + (PITCH_TOP - PITCH_IDLE) * (g.rpm - IDLE) / (1 - IDLE);
    // the game's loudness for its pitch, softer lifted, nearly silent through the cut, a little louder in a blip
    let gain = Math.min(0.285, pitch / 14) * (throttle ? 1 : 0.6);
    if (now < g.cutUntil) gain *= 0.25;
    else if (now < g.blipUntil) gain *= 1.15;
    return { pitch, gain, cutting: now < g.cutUntil };
  }

  function label(g) {
    return g.gear < 0 ? 'R' : g.gear === 0 ? 'N' : String(g.gear);
  }

  // ---------------------------------------------------------------- the gear by the speedometer
  let gearEl = null;
  function showGear(text) {
    const box = document.querySelector('#ui .speedometer-ui > .box');
    if (box == null) return;
    if (gearEl == null || gearEl.parentNode !== box) {
      gearEl = document.createElement('div');
      gearEl.className = 'apex-gear';
      box.insertBefore(gearEl, box.firstChild);
    }
    if (gearEl.textContent !== text) gearEl.textContent = text;
  }
  // the revs under the speed (2.30): 12 lights, green, then yellow, then red near the shift point
  let revsEl = null, revsLit = -1;
  const REV_LIGHTS = 12;
  function showRevs(rpm) {
    const sp = document.querySelector('#ui .speedometer-ui');
    if (sp == null) return;
    if (revsEl == null || revsEl.parentNode !== sp) {
      revsEl = document.createElement('div');
      revsEl.className = 'apex-revs';
      for (let i = 0; i < REV_LIGHTS; i++) revsEl.appendChild(document.createElement('span')).className = i < 7 ? 'g' : i < 10 ? 'y' : 'r';
      sp.appendChild(revsEl);
      revsLit = -1;
    }
    const lit = Math.max(0, Math.min(REV_LIGHTS, Math.round((Math.min(rpm, 1) - IDLE) / (1 - IDLE) * REV_LIGHTS)));
    if (lit === revsLit) return;
    revsLit = lit;
    [...revsEl.children].forEach((c, i) => c.classList.toggle('on', i < lit));
  }
  const style = document.createElement('style');
  style.textContent = `
#ui .speedometer-ui > .box { display: flex; align-items: stretch; justify-content: flex-end; }
/* a small red tag apart from the speed (2.26): gear 7 at 200 km/h no longer reads "7 200" */
#ui .speedometer-ui > .box > .apex-gear {
  margin: 0 14px 0 2px; padding: 4px 7px 3px 7px; min-width: 0.8em; align-self: center;
  line-height: 1; font-size: 18px; font-weight: 800; text-align: center;
  border-radius: 6px; color: #ff6a70; background-color: rgba(242, 13, 22, 0.16);
  box-shadow: inset 0 0 0 1px rgba(255, 106, 112, 0.6);
}
`;
  document.head.appendChild(style);

  window.ApexGearbox = {
    GEARS,
    // From the engine's sound (this = the car): the sound to play, or null for the game's own
    // accelerating: the game's own; down: the brake key; ground; brakeLight; body: the car's (BODY_GEARS)
    engine(car, accelerating, down, ground, brakeLight, body) {
      try {
        const g = box(car);
        const gears = BODY_GEARS[body] ?? GEARS;
        if (g.gears !== gears) { g.gears = gears; g.gear = Math.min(g.gear, gears.length); }
        g.soundAt = performance.now() / 1000;
        return step(g, {
          kmh: car.getSpeedKmh(),
          throttle: accelerating,
          braking: down && brakeLight,
          reversing: down && !brakeLight && accelerating,
          ground,
          running: car.hasStarted() && !car.hasFinished(),
        });
      } catch (e) {
        return null;
      }
    },
    // From the speedometer, with the player's car
    hud(car) {
      try {
        if (car == null) return;
        const g = box(car);
        // no sound playing (sound off, or not yet loaded): the box moves on here
        if (!(performance.now() / 1000 - g.soundAt < 0.2)) {
          const { up, down } = car.getControls();
          const running = car.hasStarted() && !car.hasFinished();
          step(g, { kmh: car.getSpeedKmh(), throttle: running && up && !down, braking: down, reversing: false, ground: true, running });
        }
        showGear(label(g));
        showRevs(g.gear === 0 ? 0 : g.rpm);
      } catch (e) { /* the gear is an extra: never in the game's way */ }
    },
  };
};

// ---------------------------------------------------------------- a minimal page
let clockMs = 1000;
const performance = { now: () => clockMs };

function makePage() {
  const mk = () => ({
    children: [], className: '', textContent: '', parentNode: null, on: false,
    classList: { toggle(c, f) { this.owner.on = f; } },
    appendChild(c) { c.parentNode = this; this.children.push(c); return c; },
    insertBefore(c) { c.parentNode = this; this.children.unshift(c); return c; },
  });
  const make = () => { const e = mk(); e.classList.owner = e; return e; };
  const sp = make(), bx = make();
  sp.className = 'speedometer-ui';
  const document = {
    head: make(),
    createElement: () => make(),
    querySelector: (q) => (q.endsWith('> .box') ? bx : sp),
  };
  document.head.appendChild = (c) => c;
  const page = { window: {}, document, sp, bx };
  page.gear = () => (bx.children[0] ? bx.children[0].textContent : null);
  page.lit = () => {
    const revs = sp.children[0];
    return revs ? revs.children.filter((c) => c.on).length : null;
  };
  return page;
}

const pageOld = makePage();
originalGearbox(pageOld.window, pageOld.document, performance);
const pageNew = makePage();
vm.runInNewContext(fs.readFileSync(path.join(root, 'game/mod/apex-gearbox.js'), 'utf8'), {
  window: pageNew.window, document: pageNew.document, performance, ApexLogic,
});
const OLD = pageOld.window.ApexGearbox, NEW = pageNew.window.ApexGearbox;

// ---------------------------------------------------------------- the simulation
let seed = 0x9e3779b9;
const rnd = () => { seed ^= seed << 13; seed >>>= 0; seed ^= seed >>> 17; seed ^= seed << 5; seed >>>= 0; return seed / 4294967296; };

function makeCar() {
  const c = { kmh: 0, up: false, down: false, started: true, finished: false };
  c.getSpeedKmh = () => c.kmh;
  c.hasStarted = () => c.started;
  c.hasFinished = () => c.finished;
  c.getControls = () => ({ up: c.up, down: c.down });
  return c;
}

let frames = 0, calls = 0;
function fail(what, a, b) {
  console.error(`DIFFERENCE at frame ${frames}: ${what}: original ${String(a)} (${Object.is(a, -0) ? '-0' : typeof a}), wasm ${String(b)}`);
  process.exit(1);
}
function same(what, a, b) { if (!Object.is(a, b)) fail(what, a, b); }

const bodies = [undefined, 0, 1, 2, 3, 4, '3', 5];
const PHASES = ['accelerate', 'lift', 'brake', 'reverse', 'idle', 'cruise', 'air'];

function compareState(co, cn) {
  const go = co.apxGearbox, gn = ApexLogic.f64(cn.apxGearbox.ptr, 11);
  same('gear', go.gear, gn[0]);
  same('rpm', go.rpm, gn[1]);
  same('shiftAt', go.shiftAt, gn[2]);
  same('cutUntil', go.cutUntil, gn[3]);
  same('blipUntil', go.blipUntil, gn[4]);
  same('at', go.at, gn[5]);
  same('soundAt', go.soundAt, gn[6]);
  same('gears', go.gears.length, ({ 0: 7, 3: 6, 4: 5 })[gn[7]]);
}

const CARS = 8;
const carsOld = [], carsNew = [], phase = [], left = [], bodyOf = [], silent = [];
for (let i = 0; i < CARS; i++) {
  carsOld.push(makeCar()); carsNew.push(makeCar());
  phase.push('idle'); left.push(0); bodyOf.push(bodies[i % bodies.length]); silent.push(0);
}
const dts = [0, 0.001, 0.008, 0.0166667, 0.016, 0.0333333, 0.05, 0.1, 0.25, 1];
const TOTAL = 40000;
for (let f = 0; f < TOTAL; f++) {
  frames = f;
  const dt = rnd() < 0.7 ? 0.0166667 + (rnd() - 0.5) * 0.004 : dts[Math.floor(rnd() * dts.length)];
  clockMs += dt * 1000;
  for (let i = 0; i < CARS; i++) {
    if (left[i] <= 0) { phase[i] = PHASES[Math.floor(rnd() * PHASES.length)]; left[i] = 20 + Math.floor(rnd() * 400); }
    left[i]--;
    const co = carsOld[i], cn = carsNew[i];
    let up = false, down = false, air = false, brakeLight = false, accel = false;
    let k = co.kmh;
    const p = phase[i];
    if (p === 'accelerate') { up = true; accel = true; k += (60 + rnd() * 40) * dt * (1 - Math.min(0.95, Math.abs(k) / 380)); }
    else if (p === 'lift') { k -= (4 + rnd() * 10) * dt; }
    else if (p === 'brake') { down = true; brakeLight = k > 1; k -= (80 + rnd() * 120) * dt; if (k < 0) k = 0; }
    else if (p === 'reverse') { down = true; accel = true; brakeLight = k > 1; k = k > 1 ? k - 120 * dt : k - 30 * dt; if (k < -90) k = -90; }
    else if (p === 'air') { up = rnd() < 0.5; accel = up; air = true; k += (up ? 20 : -5) * dt; }
    else if (p === 'cruise') { up = rnd() < 0.5; accel = up; k += (rnd() - 0.5) * 8 * dt; }
    else { k *= 0.9; if (Math.abs(k) < 0.2) k = 0; }
    if (k > 400) k = 400;
    if (rnd() < 0.002) k = -k;
    if (rnd() < 0.0005) k = NaN * 0 + 1e6;
    if (rnd() < 0.001) { co.started = cn.started = rnd() < 0.5; co.finished = cn.finished = rnd() < 0.3; }
    co.kmh = cn.kmh = k;
    co.up = cn.up = up; co.down = cn.down = down;
    const body = bodyOf[i];
    if (silent[i] <= 0 && rnd() < 0.01) silent[i] = 5 + Math.floor(rnd() * 60);
    if (silent[i] > 0) silent[i]--;
    const ground = !air && rnd() > 0.01;
    if (silent[i] === 0 || silent[i] > 100) {
      calls++;
      const ro = OLD.engine(co, accel, down, ground, brakeLight, body);
      const rn = NEW.engine(cn, accel, down, ground, brakeLight, body);
      same('engine result null', ro === null, rn === null);
      if (ro !== null) {
        same('pitch', ro.pitch, rn.pitch);
        same('gain', ro.gain, rn.gain);
        same('cutting', ro.cutting, rn.cutting);
      }
    }
    if (i === 0 || rnd() < 0.3) {
      OLD.hud(co); NEW.hud(cn);
      same('gear label', pageOld.gear(), pageNew.gear());
      same('revs lit', pageOld.lit(), pageNew.lit());
    }
    if (co.apxGearbox) compareState(co, cn);
    same('has box', co.apxGearbox != null, cn.apxGearbox != null);
  }
}
same('GEARS', JSON.stringify(OLD.GEARS), JSON.stringify(NEW.GEARS));
console.log(`gearbox parity OK: ${TOTAL} frames x ${CARS} cars (${calls} engine calls), 0 difference`);
