// Parity test of the endurance port: the original JavaScript logic (copied from game/mod/apex-endurance.js before the
// port) against goofy_logic.wasm, on random inputs, compared with Object.is. Exit code 1 at the first difference.
//   cargo build -p goofy-logic --release --target wasm32-unknown-unknown && node crates/goofy-logic/parity/endurance.mjs
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const wasmPath = path.resolve(here, '../../../target/wasm32-unknown-unknown/release/goofy_logic.wasm');
const imports = { math: { hypot: Math.hypot, atan2: Math.atan2, sin: Math.sin, cos: Math.cos, exp: Math.exp, pow: Math.pow, hypot3: Math.hypot, hypot4: Math.hypot } };
const { instance } = await WebAssembly.instantiate(fs.readFileSync(wasmPath), imports);
const X = instance.exports;

// ---------------------------------------------------------------- the original logic
const CYCLE = 20, BURN = 0.32, IDLE_BURN = 0.02, REFUEL = 6, PIT_LIMIT_KMH = 100, HOLD_KMH = 0.5, TYRE_LIFE = 18000;
const DRY_THROTTLE = 0.3, DRY_KMH = 60;
const setupParams = u => ({
  tank: 45 + 7 * u.tank,
  throttle: 0.86 + 0.014 * u.engine,
  burn: 0.8 + 0.05 * u.engine,
  wear: 1.2 - 0.09 * u.tyres,
  brakeFade: 0.45 - 0.035 * u.tyres,
});
function controls(car, speed, params, c) {
  const phase = car.frames % CYCLE;
  let up = c.up && phase < params.throttle * CYCLE;
  if (params.vmax > 0 && speed > params.vmax) up = false;
  const turn = (car.frames + 7) % CYCLE < params.steer * CYCLE;
  const down = c.down && (speed < 5 || (car.frames + 13) % CYCLE < params.brake * CYCLE);
  return { up, right: c.right && turn, down, left: c.left && turn, reset: c.reset };
}
const workerSpeed = moved => (Number.isFinite(moved) && moved < 1 ? moved * 1000 : 0);
const fuelBurn = (fuel, c, s, dt) => Math.max(0, fuel - (c.up ? BURN * s.burn : IDLE_BURN) * dt / 1000);
function tyreWear(wear, metres, kmh, c, s, dt) {
  if (metres < Math.max(20, kmh / 3.6 * dt / 1000 * 2)) {
    const effort = 1 + (c.down && kmh > 60 ? 1.5 : 0) + ((c.left || c.right) && kmh > 120 ? 0.6 : 0);
    return Math.min(1, wear + metres * effort * s.wear / TYRE_LIFE);
  }
  return wear;
}
const refuel = (fuel, s, dt) => Math.min(s.tank, fuel + REFUEL * dt / 1000);
const overLimit = kmh => kmh > PIT_LIMIT_KMH + 0.5;
const limits = (dry, hold, car, s) => ({
  throttle: dry ? DRY_THROTTLE : s.throttle,
  steer: 1 - 0.35 * car.wear,
  brake: 1 - s.brakeFade * car.wear,
  vmax: (hold ? HOLD_KMH : dry ? DRY_KMH : 0) / 3.6,
});

// ---------------------------------------------------------------- random inputs
let seed = 0x9e3779b9;
const rnd = () => { seed ^= seed << 13; seed >>>= 0; seed ^= seed >>> 17; seed ^= seed << 5; seed >>>= 0; return seed / 4294967296; };
const uni = (a, b) => a + (b - a) * rnd();
const pick = list => list[Math.floor(rnd() * list.length)];
const bool = () => rnd() < 0.5;
const special = [0, -0, 1, -1, NaN, Infinity, -Infinity, 0.5, 5, 20, 60, 100, 100.5, 120, 0.15];
const num = (a, b) => (rnd() < 0.08 ? pick(special) : uni(a, b));

let checks = 0;
function same(what, input, a, b) {
  checks++;
  if (!Object.is(a, b)) {
    console.error(`DIFFERENCE in ${what}: input ${JSON.stringify(input, (k, v) => (typeof v === 'number' && !Number.isFinite(v) ? String(v) : v))}\n  js   ${a}\n  wasm ${b}`);
    process.exit(1);
  }
}
const out5 = X.alloc_f64(5), out4 = X.alloc_f64(4);
const view = (ptr, n) => new Float64Array(X.memory.buffer, ptr, n);

const N = 30000;
for (let i = 0; i < N; i++) {
  // every setup of the budget, in whole points, now and then any number
  const u = i < 1000 ? { tank: i % 11, engine: Math.floor(i / 11) % 11, tyres: Math.floor(i / 121) % 11 } : { tank: num(-2, 12), engine: num(-2, 12), tyres: num(-2, 12) };
  const s = setupParams(u);
  X.endurance_setup_params(u.tank, u.engine, u.tyres, out5);
  const o5 = view(out5, 5);
  same('setup tank', u, s.tank, o5[0]); same('setup throttle', u, s.throttle, o5[1]); same('setup burn', u, s.burn, o5[2]);
  same('setup wear', u, s.wear, o5[3]); same('setup brakeFade', u, s.brakeFade, o5[4]);

  // the race pace of a shorter race: the multipliers the page applies to the setup
  const pace = pick([1, 1.5, 15 / 10]);
  const sp = { ...s, burn: s.burn * pace, wear: s.wear * pace };

  // the filter of the controls: every step of the cycle, speeds around the limits
  const params = { throttle: pick([0, 1, 0.3, uni(0, 1), sp.throttle, NaN]), steer: pick([1, uni(0.6, 1), uni(0, 1), 0]), brake: pick([1, uni(0.1, 1), 0.55]), vmax: pick([0, 0, DRY_KMH / 3.6, HOLD_KMH / 3.6, uni(0, 30)]) };
  const car = { frames: pick([i % 40, Math.floor(uni(0, 1e7)), Math.floor(uni(0, 1e7)) * 1000, -Math.floor(uni(0, 100)), NaN, uni(0, 1e5)]) };
  const speed = pick([0, 4.999, 5, 5.001, params.vmax, params.vmax + 1e-9, uni(0, 80), uni(0, 8), 1000 * uni(0, 0.2)]);
  const c = { up: bool(), right: bool(), down: bool(), left: bool(), reset: false };
  const r = controls(car, speed, params, c);
  const m = X.endurance_controls(c.up ? 1 : 0, c.right ? 1 : 0, c.down ? 1 : 0, c.left ? 1 : 0, car.frames, speed, params.throttle, params.steer, params.brake, params.vmax);
  const input = { car, speed, params, c };
  same('controls up', input, !!r.up, (m & 1) !== 0); same('controls right', input, !!r.right, (m & 2) !== 0);
  same('controls down', input, !!r.down, (m & 4) !== 0); same('controls left', input, !!r.left, (m & 8) !== 0);

  const moved = pick([0, uni(0, 0.5), uni(0, 1.2), 1, 1 - 1e-12, NaN, Infinity, -0.3, 30 * rnd()]);
  same('speed', { moved }, workerSpeed(moved), X.endurance_speed(moved));

  // fuel, wear, refuelling: empty or full tank, new or worn tyres, speeds around the limits
  const fuel = pick([0, s.tank, uni(0, s.tank), uni(0, 1e-3), s.tank * 0.15, s.tank - 0.05, NaN]);
  const wear = pick([0, 1, uni(0, 1), 0.75, 0.999999, uni(0, 0.01)]);
  const dt = pick([0, 1, 16, 17, uni(1, 40), uni(0, 2000), 1999, 2000, NaN]);
  const kmh = pick([0, 0.5, 3, 60, 60.0001, 100, 100.5, 100.5000001, 120, 120.1, uni(0, 300), uni(0, 130), NaN]);
  const metres = pick([0, uni(0, 0.1) * dt, kmh / 3.6 * dt / 1000, kmh / 3.6 * dt / 1000 * 2, uni(0, 50), 20, 19.999999, uni(0, 3000), NaN, Infinity]);
  const k = { up: bool(), down: bool(), left: bool(), right: bool() };
  const inp = { fuel, wear, dt, kmh, metres, k, sp };
  same('fuel', inp, fuelBurn(fuel, k, sp, dt), X.endurance_fuel_burn(fuel, k.up ? 1 : 0, sp.burn, dt));
  same('wear', inp, tyreWear(wear, metres, kmh, k, sp, dt), X.endurance_tyre_wear(wear, metres, kmh, k.down ? 1 : 0, k.left ? 1 : 0, k.right ? 1 : 0, dt, sp.wear));
  same('refuel', inp, refuel(fuel, sp, dt), X.endurance_refuel(fuel, sp.tank, dt));
  same('over', inp, overLimit(kmh) ? 1 : 0, X.endurance_over_limit(kmh));

  const dry = fuel <= 0, hold = bool();
  const l = limits(dry, hold, { wear }, sp);
  X.endurance_limits(dry ? 1 : 0, hold ? 1 : 0, wear, sp.throttle, sp.brakeFade, out4);
  const o4 = view(out4, 4);
  same('limits throttle', inp, l.throttle, o4[0]); same('limits steer', inp, l.steer, o4[1]);
  same('limits brake', inp, l.brake, o4[2]); same('limits vmax', inp, l.vmax, o4[3]);
}
// the whole cycle for a fixed car
for (let frames = 0; frames < 200; frames++) {
  for (const throttle of [0, 0.3, 0.86, 0.93, 1]) {
    const params = { throttle, steer: 0.65, brake: 0.55, vmax: 0 };
    const c = { up: true, right: true, down: true, left: true, reset: false };
    const r = controls({ frames }, 3, params, c);
    const m = X.endurance_controls(1, 1, 1, 1, frames, 3, throttle, 0.65, 0.55, 0);
    same('cycle', { frames, throttle }, [!!r.up, !!r.right, !!r.down, !!r.left].join(), [m & 1, m & 2, m & 4, m & 8].map(v => v !== 0).join());
  }
}
console.log(`endurance parity OK: ${checks} comparisons, 0 differences`);
