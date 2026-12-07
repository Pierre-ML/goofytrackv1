// Parity test: the Rust port of apex-sand.js (goofy_logic.wasm) against the original JavaScript logic, bit for bit.
// Run: cargo build -p goofy-logic --release --target wasm32-unknown-unknown && node crates/goofy-logic/parity/sand.mjs
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../..');
const wasm = fs.readFileSync(path.join(root, 'target/wasm32-unknown-unknown/release/goofy_logic.wasm'));
const { exports: X } = await WebAssembly.instantiate(wasm, { math: { hypot: Math.hypot, atan2: Math.atan2, sin: Math.sin, cos: Math.cos, exp: Math.exp, pow: Math.pow, hypot3: Math.hypot, hypot4: Math.hypot } }).then(r => r.instance ? { exports: r.instance.exports } : { exports: r.exports });
const f64 = (ptr, len) => new Float64Array(X.memory.buffer, ptr, len);

// the real trap data: the first line of public/game/apex-sand.js is `self.APEX_SAND = {...};`
const first = fs.readFileSync(path.join(root, 'public/game/apex-sand.js'), 'utf8').split('\n')[0];
if (!first.startsWith('self.APEX_SAND = ')) throw new Error('no APEX_SAND data in public/game/apex-sand.js');
const APEX_SAND = JSON.parse(first.slice('self.APEX_SAND = '.length).replace(/;\s*$/, ''));

// ---- the original logic, copied from the original apex-sand.js ----
const THROTTLE = 0.2, BRAKE = 0.3, BRAKE_SPEED = 12, HEIGHT = 1.5, CYCLE = 20, GRASS = 0.4, GRASS_BRAKE = 0.1, LEVEL = 4, BOX = 30;
function prepare(data) {
  const n = data.fine.length / 3, sandL = new Float32Array(n), sandR = new Float32Array(n), boxes = new Map();
  for (const [i, l, r] of data.sand) { sandL[i] = l; sandR[i] = r; }
  for (let i = 0; i < n; i++) if (data.edge || sandL[i] > 0 || sandR[i] > 0) {
    const k = Math.floor(data.fine[3 * i] / BOX) + ',' + Math.floor(data.fine[3 * i + 1] / BOX);
    if (!boxes.has(k)) boxes.set(k, []);
    boxes.get(k).push(i);
  }
  const widest = data.edge ? Math.max(...data.edge) : Math.max(...sandL, ...sandR) + 15;
  return { fine: data.fine, n, sandL, sandR, half: data.half, edge: data.edge, boxes, reach: Math.ceil(widest / BOX) };
}
function surface(c, x, y, z) {
  const bi = Math.floor(x / BOX), bj = Math.floor(z / BOX), F = c.fine;
  let best = -1, d = Infinity;
  for (let i = bi - c.reach; i <= bi + c.reach; i++) for (let j = bj - c.reach; j <= bj + c.reach; j++) for (const k of c.boxes.get(i + ',' + j) || []) {
    const q = (F[3 * k] - x) * (F[3 * k] - x) + (F[3 * k + 1] - z) * (F[3 * k + 1] - z);
    if (q < d && Math.abs(y - F[3 * k + 2]) < LEVEL) { d = q; best = k; }
  }
  if (best < 0) return null;
  const a = (best - 1 + c.n) % c.n, b = (best + 1) % c.n;
  const tx = F[3 * b] - F[3 * a], tz = F[3 * b + 1] - F[3 * a + 1], l = Math.hypot(tx, tz) || 1;
  const u = ((x - F[3 * best]) * -tz + (z - F[3 * best + 1]) * tx) / l;
  const half = c.half[best * 2 + (u > 0 ? 1 : 0)], sand = u > 0 ? c.sandR[best] : c.sandL[best], off = Math.abs(u);
  if (y - F[3 * best + 2] >= HEIGHT || off <= half + 0.8) return null;
  if (sand > 0 && off < half + 0.8 + sand) return 'sand';
  return c.edge && off < c.edge[best * 2 + (u > 0 ? 1 : 0)] ? 'grass' : null;
}
function controls(car, on, speed, controls) {
  if (on == null) return controls;
  const phase = car.frames % CYCLE, sand = on === 'sand';
  const up = controls.up && phase < (sand ? THROTTLE : GRASS) * CYCLE;
  const brake = speed > BRAKE_SPEED && phase >= CYCLE - (sand ? BRAKE : GRASS_BRAKE) * CYCLE;
  return { up: up, right: controls.right, down: controls.down || brake, left: controls.left, reset: controls.reset };
}

// ---- load the parts into the module ----
const parts = [];
for (const id of Object.keys(APEX_SAND)) {
  const data = APEX_SAND[id], n = data.fine.length / 3, nSand = data.sand.length, nEdge = data.edge ? 2 * n : 0;
  const fine = X.alloc_f64(data.fine.length), sand = X.alloc_f64(3 * nSand), half = X.alloc_f64(2 * n), edge = X.alloc_f64(nEdge);
  f64(fine, data.fine.length).set(data.fine);
  const s = f64(sand, 3 * nSand);
  data.sand.forEach(([i, l, r], k) => { s[3 * k] = i; s[3 * k + 1] = l; s[3 * k + 2] = r; });
  f64(half, 2 * n).set(data.half);
  if (data.edge) f64(edge, nEdge).set(data.edge);
  const handle = X.sand_add_part(fine, n, sand, nSand, half, edge, data.edge ? 1 : 0);
  X.free_f64(fine, data.fine.length); X.free_f64(sand, 3 * nSand); X.free_f64(half, 2 * n); X.free_f64(edge, nEdge);
  parts.push({ id, data, handle, c: prepare(data) });
}
// a variant of each part without verges (edge = null) and a pass without data are covered too
for (const p of [...parts]) {
  const data = { ...p.data, edge: null };
  const n = data.fine.length / 3, nSand = data.sand.length;
  const fine = X.alloc_f64(data.fine.length), sand = X.alloc_f64(3 * nSand), half = X.alloc_f64(2 * n), edge = X.alloc_f64(0);
  f64(fine, data.fine.length).set(data.fine);
  const s = f64(sand, 3 * nSand);
  data.sand.forEach(([i, l, r], k) => { s[3 * k] = i; s[3 * k + 1] = l; s[3 * k + 2] = r; });
  f64(half, 2 * n).set(data.half);
  parts.push({ id: p.id + '/noedge', data, handle: X.sand_add_part(fine, n, sand, nSand, half, edge, 0), c: prepare(data) });
}

// ---- random states (fixed seed) ----
let seed = 0x9e3779b9;
const rnd = () => { seed ^= seed << 13; seed >>>= 0; seed ^= seed >>> 17; seed ^= seed << 5; seed >>>= 0; return seed / 4294967296; };
const names = [null, 'sand', 'grass'];
const COUNT = 40000;
let checked = 0, diffs = 0, counts = { null: 0, sand: 0, grass: 0 };
function same(a, b) { return Object.is(a, b); }
function fail(what, input, expected, got) {
  console.error('DIFFERENCE', what, JSON.stringify(input), 'expected', expected, 'got', got);
  process.exit(1);
}
for (let t = 0; t < COUNT; t++) {
  const p = parts[Math.floor(rnd() * parts.length)], F = p.data.fine, n = p.c.n;
  // a point near a random point of the road, from on the centreline to well beyond the barriers, any side
  const k = Math.floor(rnd() * n), mode = rnd();
  let x, y, z;
  if (mode < 0.8) {
    const a = (k - 1 + n) % n, b = (k + 1) % n;
    const tx = F[3 * b] - F[3 * a], tz = F[3 * b + 1] - F[3 * a + 1], l = Math.hypot(tx, tz) || 1;
    const u = (rnd() * 2 - 1) * (rnd() < 0.5 ? 12 : 45), w = (rnd() - 0.5) * 6;
    x = F[3 * k] + (-tz / l) * u + (tx / l) * w;
    z = F[3 * k + 1] + (tx / l) * u + (tz / l) * w;
    const r = rnd();
    y = F[3 * k + 2] + (r < 0.5 ? rnd() * 1.6 : r < 0.6 ? 1.5 : r < 0.7 ? 1.4999999999999998 : r < 0.8 ? 3.999999999 : r < 0.9 ? 4 : (rnd() - 0.5) * 12);
  } else if (mode < 0.9) {
    x = (rnd() - 0.5) * 2000; y = (rnd() - 0.5) * 30; z = (rnd() - 0.5) * 2000;
  } else if (mode < 0.95) {
    x = F[3 * k]; z = F[3 * k + 1]; y = F[3 * k + 2]; // exactly on a point of the centreline
  } else {
    x = Math.fround(F[3 * k] + (rnd() - 0.5) * 40); z = Math.fround(F[3 * k + 1] + (rnd() - 0.5) * 40); y = Math.fround(F[3 * k + 2] + rnd() * 2); // as the physics gives them
  }
  const expected = surface(p.c, x, y, z), got = names[X.sand_surface(p.handle, x, y, z)];
  counts[expected]++;
  checked++;
  if (!same(expected, got)) fail('surface', { id: p.id, x, y, z }, expected, got);
  // the control filter, for every step of the cycle and speeds around BRAKE_SPEED
  const speeds = [0, 11.999999999999998, 12, 12.000000000000002, 30, rnd() * 60, NaN, -3];
  for (const on of [null, 'sand', 'grass']) {
    const frames = rnd() < 0.5 ? t % CYCLE : Math.floor(rnd() * 1e7), speed = speeds[t % speeds.length];
    for (const bits of [0, 1, 2, 3]) {
      const input = { up: !!(bits & 1), right: true, down: !!(bits & 2), left: false, reset: false };
      const e = controls({ frames }, on, speed, input);
      const m = X.sand_controls(on == null ? 0 : on === 'sand' ? 1 : 2, frames, speed);
      const g = on == null ? input : { up: input.up && (m & 1) !== 0, right: input.right, down: input.down || (m & 2) !== 0, left: input.left, reset: input.reset };
      for (const key of ['up', 'right', 'down', 'left', 'reset']) if (!same(e[key], g[key])) fail('controls', { on, frames, speed, input }, e, g);
      checked++;
    }
  }
}
// every step of the cycle, both surfaces, both sides of BRAKE_SPEED
for (let frames = 0; frames < 3 * CYCLE; frames++) for (const on of ['sand', 'grass']) for (const speed of [5, 12, 12.0000001, 40, NaN]) for (const up of [true, false]) {
  const e = controls({ frames }, on, speed, { up, down: false });
  const m = X.sand_controls(on === 'sand' ? 1 : 2, frames, speed);
  if (!same(e.up, up && (m & 1) !== 0) || !same(e.down, (m & 2) !== 0)) fail('cycle', { frames, on, speed, up }, e, m);
  checked++;
}
console.log(`sand parity OK: ${checked} comparisons, ${diffs} differences; surfaces: sand ${counts.sand}, grass ${counts.grass}, none ${counts.null}`);
