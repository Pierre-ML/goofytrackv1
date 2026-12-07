// Parity test of crates/goofy-logic/src/collide.rs against the original JavaScript of game/mod/apex-collide.js.
//
// Compiles nothing: it reads target/wasm32-unknown-unknown/release/goofy_logic.wasm (built by
//   cargo build -p goofy-logic --release --target wasm32-unknown-unknown),
// runs the original functions (copied below from the JavaScript before it was ported) and the wasm ones on the same random
// inputs (fixed seed, edge cases included) and compares every number with Object.is. Exits with code 1 on the first
// difference. Usage: node crates/goofy-logic/parity/collide.mjs
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../..');
const wasmPath = path.join(root, 'target/wasm32-unknown-unknown/release/goofy_logic.wasm');
const imports = { math: { hypot: Math.hypot, atan2: Math.atan2, sin: Math.sin, cos: Math.cos, exp: Math.exp, pow: Math.pow, hypot3: Math.hypot, hypot4: Math.hypot } };
const X = (await WebAssembly.instantiate(fs.readFileSync(wasmPath), imports)).instance.exports;
const f64 = (ptr, len) => new Float64Array(X.memory.buffer, ptr, len);

// ---------------------------------------------------------------- the original code, as it was
const HALF_WIDTH = 0.86, HALF_LENGTH = 1.97;
const HEIGHT = 0.9;
const AXES = [0, 0, 0, 0, 0, 0, 0, 0];
const hit = { nx: 0, nz: 0, depth: 0, gap: 0, side: -1 };
function overlap(a, b, side = -1) {
  AXES[0] = a.fx; AXES[1] = a.fz; AXES[2] = a.fz; AXES[3] = -a.fx;
  AXES[4] = b.fx; AXES[5] = b.fz; AXES[6] = b.fz; AXES[7] = -b.fx;
  const dx = a.x - b.x, dz = a.z - b.z;
  let best = Infinity;
  for (let k = 0; k < 8; k += 2) {
    const lx = AXES[k], lz = AXES[k + 1];
    const d = dx * lx + dz * lz;
    const reach = HALF_LENGTH * (Math.abs(a.fx * lx + a.fz * lz) + Math.abs(b.fx * lx + b.fz * lz))
      + HALF_WIDTH * (Math.abs(a.fz * lx - a.fx * lz) + Math.abs(b.fz * lx - b.fx * lz));
    const depth = reach - Math.abs(d);
    if (depth <= 0) { hit.gap = -depth; return false; }
    if (side === k || (side < 0 && depth < best)) { best = depth; const s = d < 0 ? -1 : 1; hit.nx = lx * s; hit.nz = lz * s; hit.side = k; }
  }
  hit.depth = best;
  return true;
}
const point = { x: 0, z: 0 };
const reach = (r, lx, lz) => HALF_LENGTH * Math.abs(r.fx * lx + r.fz * lz) + HALF_WIDTH * Math.abs(r.fz * lx - r.fx * lz);
function contactPoint(a, b, nx, nz) {
  const tx = -nz, tz = nx;
  const at = a.x * tx + a.z * tz, bt = b.x * tx + b.z * tz, ar = reach(a, tx, tz), br = reach(b, tx, tz);
  const along = (Math.max(at - ar, bt - br) + Math.min(at + ar, bt + br)) / 2;
  const across = (a.x * nx + a.z * nz - reach(a, nx, nz) + b.x * nx + b.z * nz + reach(b, nx, nz)) / 2;
  point.x = tx * along + nx * across; point.z = tz * along + nz * across;
}
function heading(q, out) {
  const fx = 2 * (q.x * q.z + q.w * q.y), fz = 1 - 2 * (q.x * q.x + q.y * q.y);
  const l = Math.hypot(fx, fz);
  if (l > 0.2) { out.fx = fx / l; out.fz = fz / l; }
}
const STIFFNESS = 900, DAMPING = 28, MAX_PUSH = 1500, FRICTION = 0.3, SPIN = 0.5, ARM_GAP = 0.25, STALE_MS = 120, SIDEWAYS = 0.15;
const EXPECTED_MS = 400, SHIFT_MS = 250;

// message(): the car's data arrives
function origUpdate(ob, o) {
  const expected = Math.hypot(ob.px, ob.pz);
  if (expected > 1e-6) {
    const arrived = ((o.vx - ob.vx) * ob.px + (o.vz - ob.vz) * ob.pz) / expected;
    const left = Math.max(0, expected - Math.max(0, arrived)) / expected;
    ob.px *= left; ob.pz *= left;
  }
  ob.x = o.x + ob.cx; ob.y = o.y; ob.z = o.z + ob.cz; ob.fx = o.fx; ob.fz = o.fz;
  ob.vx = o.vx; ob.vz = o.vz; ob.spin = o.spin; ob.age = 0;
}
// afterStep(): the part of the loop before the contact response; returns 0 far, 1 apart, 2 unarmed, 3 contact
function origProbe(ob, own, x, y, z) {
  if (ob.age < STALE_MS) {
    ob.age++;
    ob.x += (ob.vx + ob.px) * 0.001; ob.z += (ob.vz + ob.pz) * 0.001;
    const c = Math.cos(ob.spin * 0.001), s = Math.sin(ob.spin * 0.001), fx = ob.fx;
    ob.fx = fx * c + ob.fz * s; ob.fz = ob.fz * c - fx * s;
  }
  ob.cx = (ob.cx + ob.px * 0.001) * (1 - 1 / SHIFT_MS); ob.cz = (ob.cz + ob.pz * 0.001) * (1 - 1 / SHIFT_MS);
  ob.px *= 1 - 1 / EXPECTED_MS; ob.pz *= 1 - 1 / EXPECTED_MS;
  const dx = x - ob.x, dz = z - ob.z;
  if (dx * dx + dz * dz > 25 || Math.abs(y - ob.y) > HEIGHT) { ob.armed = true; ob.side = -1; return 0; }
  if (!overlap(own, ob, ob.side)) { if (hit.gap > ARM_GAP) ob.armed = true; ob.side = -1; return 1; }
  if (!ob.armed) return 2;
  return 3;
}
// afterStep(): the response; F stands for the physics memory (Float32Array: [linear x, linear z, angular y, inverse mass, inverse inertia])
function origResponse(ob, own, x, z, F) {
  const lv = 0, av = 2;
  const nx = hit.nx, nz = hit.nz, depth = hit.depth;
  contactPoint(own, ob, nx, nz);
  const rx = point.x - x, rz = point.z - z, ox = point.x - ob.x, oz = point.z - ob.z;
  const sx = F[lv] + F[av] * rz, sz = F[lv + 1] - F[av] * rx;
  const tx = ob.vx + ob.px + ob.spin * oz, tz = ob.vz + ob.pz - ob.spin * ox;
  const closing = (sx - tx) * nx + (sz - tz) * nz;
  let push = Math.min(MAX_PUSH, STIFFNESS * depth - DAMPING * closing);
  let sound = null;
  if (ob.side < 0) {
    ob.side = hit.side;
    if (closing < -1.5) sound = Math.min(4000, -closing * 400);
  }
  if (push <= 0) return { pushed: 0, sound };
  push *= 0.001;
  const sliding = -(sx - tx) * nz + (sz - tz) * nx;
  const rub = Math.max(-FRICTION * push, Math.min(FRICTION * push, -sliding));
  const dvx = nx * push - nz * rub, dvz = nz * push + nx * rub;
  F[lv] += dvx; F[lv + 1] += dvz;
  const mass = 1 / F[3];
  F[av] += SPIN * F[4] * mass * (rz * dvx - rx * dvz);
  const along = dvx * ob.fx + dvz * ob.fz, across = (dvx * ob.fz - dvz * ob.fx) * SIDEWAYS;
  ob.px -= ob.fx * along + ob.fz * across; ob.pz -= ob.fz * along - ob.fx * across;
  return { pushed: 1, sound };
}

// game page
const LATENCY_MS = 50, MAX_AHEAD_MS = 250, CATCH_UP = 10, MAX_SPIN = 6;
const mul = (a, b) => ({
  x: a.w * b.x + a.x * b.w + a.y * b.z - a.z * b.y, y: a.w * b.y - a.x * b.z + a.y * b.w + a.z * b.x,
  z: a.w * b.z + a.x * b.y - a.y * b.x + a.z * b.w, w: a.w * b.w - a.x * b.x - a.y * b.y - a.z * b.z,
});
const normalize = q => { const l = Math.hypot(q.x, q.y, q.z, q.w) || 1; return { x: q.x / l, y: q.y / l, z: q.z / l, w: q.w / l }; };
const turned = (q, w, t) => {
  const rate = Math.hypot(w.x, w.y, w.z), angle = rate * t;
  if (angle < 1e-6) return q;
  const s = Math.sin(angle / 2) / rate;
  return normalize(mul({ x: w.x * s, y: w.y * s, z: w.z * s, w: Math.cos(angle / 2) }, q));
};
const blend = (a, b, k) => {
  const s = a.x * b.x + a.y * b.y + a.z * b.z + a.w * b.w < 0 ? -1 : 1;
  return normalize({ x: a.x + (b.x * s - a.x) * k, y: a.y + (b.y * s - a.y) * k, z: a.z + (b.z * s - a.z) * k, w: a.w + (b.w * s - a.w) * k });
};
function origVelocity(prev, state, dt) {
  const v = { x: (state.position.x - prev.position.x) / dt, y: (state.position.y - prev.position.y) / dt, z: (state.position.z - prev.position.z) / dt };
  const p = prev.quaternion;
  let d = mul(state.quaternion, { x: -p.x, y: -p.y, z: -p.z, w: p.w });
  if (d.w < 0) d = { x: -d.x, y: -d.y, z: -d.z, w: -d.w };
  const sin = Math.hypot(d.x, d.y, d.z);
  const rate = sin < 1e-6 ? 0 : Math.min(MAX_SPIN, 2 * Math.atan2(sin, d.w) / dt) / sin;
  return { v, w: { x: d.x * rate, y: d.y * rate, z: d.z * rate } };
}
const origAhead = (now, offset, frames) => Math.max(0, Math.min(MAX_AHEAD_MS, now - offset - frames + LATENCY_MS)) / 1000;
function origPlace(s, t, dt, ahead, snap) {
  const target = {
    p: { x: s.position.x + t.v.x * ahead, y: s.position.y + t.v.y * ahead, z: s.position.z + t.v.z * ahead },
    q: turned(s.quaternion, t.w, ahead),
  };
  if (snap) t.shown = target;
  else {
    const k = 1 - Math.exp(-dt * CATCH_UP), p = t.shown.p;
    p.x += t.v.x * dt; p.y += t.v.y * dt; p.z += t.v.z * dt;
    p.x += (target.p.x - p.x) * k; p.y += (target.p.y - p.y) * k; p.z += (target.p.z - p.z) * k;
    t.shown.q = blend(turned(t.shown.q, t.w, dt), target.q, k);
  }
  return t.shown;
}

// ---------------------------------------------------------------- random inputs
let seed = 0x9e3779b9;
const rnd = () => { // mulberry32
  seed = (seed + 0x6d2b79f5) | 0;
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const uni = (a, b) => a + (b - a) * rnd();
const pick = list => list[Math.floor(rnd() * list.length)];
const f32 = Math.fround;
const unit = () => { const a = uni(0, 2 * Math.PI); return [Math.sin(a), Math.cos(a)]; };
function quat() {
  const kind = Math.floor(rnd() * 8);
  if (kind === 0) return { x: 0, y: 0, z: 0, w: 1 };
  if (kind === 1) return { x: 0, y: 0, z: 0, w: 0 };
  if (kind === 2) { const a = uni(0, 7), s = Math.sin(a / 2); return { x: 0, y: s, z: 0, w: Math.cos(a / 2) }; }
  if (kind === 3) { const s = Math.SQRT1_2; return pick([{ x: s, y: 0, z: 0, w: s }, { x: 0, y: 0, z: s, w: s }, { x: -s, y: 0, z: 0, w: s }]); }
  const q = { x: uni(-1, 1), y: uni(-1, 1), z: uni(-1, 1), w: uni(-1, 1) };
  if (kind === 4) return q;
  const l = Math.hypot(q.x, q.y, q.z, q.w);
  const n = { x: q.x / l, y: q.y / l, z: q.z / l, w: q.w / l };
  if (kind === 5) return { x: f32(n.x), y: f32(n.y), z: f32(n.z), w: f32(n.w) };
  if (kind === 6) return { x: n.x * 1e-8, y: n.y * 1e-8, z: n.z * 1e-8, w: 1 };
  return n;
}
function scalar(scale) {
  const kind = Math.floor(rnd() * 12);
  if (kind === 0) return 0;
  if (kind === 1) return -0;
  if (kind === 2) return scale;
  if (kind === 3) return rnd() < 0.5 ? 1e-9 * rnd() : 1e9 * rnd();
  return uni(-scale, scale);
}

let cases = 0;
const seen = { code0: 0, code1: 0, code2: 0, code3: 0, pushed: 0, sound: 0, nopush: 0 };
function same(a, b, what) {
  if (!Object.is(a, b)) {
    console.error(`DIFFERENCE in ${what} (case ${cases}): original ${a} (${Object.is(a, -0) ? '-0' : ''}) wasm ${b}`);
    process.exit(1);
  }
}

// ---------------------------------------------------------------- worker side
const OB = ['x', 'y', 'z', 'fx', 'fz', 'vx', 'vz', 'spin', 'px', 'pz', 'cx', 'cz', 'age', 'armed', 'side'];
const obPtr = X.alloc_f64(16), ownPtr = X.alloc_f64(5), outPtr = X.alloc_f64(4);
function compareOb(ob, what) {
  const r = f64(obPtr, 16);
  OB.forEach((k, i) => same(Number(ob[k]), r[i], `${what} ob.${k}`));
}
function newOb(vx, vz) {
  return { x: 0, y: 0, z: 0, fx: 0, fz: 0, vx, vz, spin: 0, px: 0, pz: 0, cx: 0, cz: 0, age: 0, armed: false, side: -1 };
}

const N = 24000;
for (let n = 0; n < N; n++) {
  cases++;
  // own car: position as the physics writes it (float32) and heading from its quaternion
  const own = { x: 0, z: 0, fx: 0, fz: 1 };
  const ox = f32(uni(-30, 30)), oy = f32(uni(-2, 2)), oz = f32(uni(-30, 30));
  const own0 = f64(ownPtr, 5);
  own0[0] = ox; own0[1] = oy; own0[2] = oz; own0[3] = 0; own0[4] = 1;
  const q = quat(); const qf = { x: f32(q.x), y: f32(q.y), z: f32(q.z), w: f32(q.w) };
  own.x = ox; own.z = oz;
  heading(qf, own);
  X.collide_heading(qf.x, qf.y, qf.z, qf.w, ownPtr + 24);
  same(own.fx, f64(ownPtr, 5)[3], 'heading fx'); same(own.fz, f64(ownPtr, 5)[4], 'heading fz');
  // the heading of the car is sometimes forced to an exact axis to touch at the very edge
  const kind = Math.floor(rnd() * 12);
  if (kind < 4) { const f = pick([[0, 1], [1, 0], [0, -1], [-1, 0], unit()]); own.fx = f[0]; own.fz = f[1]; f64(ownPtr, 5)[3] = f[0]; f64(ownPtr, 5)[4] = f[1]; }

  // the other car
  const ob = newOb(scalar(40), scalar(40));
  X.collide_ob_new(obPtr, ob.vx, ob.vz);
  compareOb(ob, 'new');
  const o = { x: 0, y: 0, z: 0, fx: 0, fz: 1, vx: ob.vx, vz: ob.vz, spin: scalar(6) };
  let fwd;
  if (kind < 4) fwd = [own.fx, own.fz];
  else if (kind < 6) fwd = [-own.fx, -own.fz];
  else if (kind < 8) fwd = [own.fz, -own.fx];
  else fwd = unit();
  o.fx = fwd[0]; o.fz = fwd[1];
  const edge = pick([0, 0, 0, 1, 2, -1, -2]); // 0: any distance; else ulps off the exact touching distance
  const aligned = kind < 4 || (kind >= 4 && kind < 6);
  if (kind < 2 && edge !== 0) {
    // nose to tail / side by side at exactly the touching distance, plus or minus a few ulps
    const gap = pick([2 * HALF_LENGTH, 2 * HALF_WIDTH]);
    const dir = gap === 2 * HALF_LENGTH ? [own.fx, own.fz] : [own.fz, -own.fx];
    let d = gap; for (let i = 0; i < Math.abs(edge); i++) d = edge > 0 ? Math.nextUp?.(d) ?? d * (1 + 2.2e-16) : d * (1 - 1.1e-16);
    o.x = own.x + dir[0] * d; o.z = own.z + dir[1] * d;
    o.vx = 0; o.vz = 0; o.spin = 0;
  } else if (kind === 2) { o.x = own.x; o.z = own.z; }                        // on top of each other
  else if (kind < 9) { o.x = own.x + uni(-4.5, 4.5); o.z = own.z + uni(-4.5, 4.5); }
  else { o.x = own.x + uni(-12, 12); o.z = own.z + uni(-12, 12); }
  void aligned;
  const dy = pick([0, 0, HEIGHT, HEIGHT * (1 + 2.2e-16), -HEIGHT, uni(-1.5, 1.5), 0.89999999]);
  o.y = oy + dy;
  if (rnd() < 0.003) o[pick(['x', 'z', 'fx', 'vx', 'spin'])] = pick([NaN, Infinity]);
  origUpdate(ob, o);
  X.collide_ob_update(obPtr, o.x, o.y, o.z, o.fx, o.fz, o.vx, o.vz, o.spin);
  compareOb(ob, 'update');
  // state of the contact and of the expected reaction
  ob.age = pick([0, 0, 1, STALE_MS - 1, STALE_MS, STALE_MS + 1, Math.floor(uni(0, 300))]);
  ob.armed = rnd() < 0.5; ob.side = pick([-1, -1, 0, 2, 4, 6]);
  ob.px = scalar(5); ob.pz = scalar(5); ob.cx = scalar(0.5); ob.cz = scalar(0.5);
  const r = f64(obPtr, 16);
  OB.forEach((k, i) => { r[i] = Number(ob[k]); });
  // the update of a car that was expected to react
  if (rnd() < 0.3) {
    const o2 = { x: o.x + uni(-1, 1), y: o.y, z: o.z + uni(-1, 1), fx: o.fx, fz: o.fz, vx: scalar(20), vz: scalar(20), spin: scalar(6) };
    origUpdate(ob, o2);
    X.collide_ob_update(obPtr, o2.x, o2.y, o2.z, o2.fx, o2.fz, o2.vx, o2.vz, o2.spin);
    compareOb(ob, 'update 2');
  }

  // some steps in a row
  for (let step = 0; step < 3; step++) {
    const a = origProbe(ob, own, ox, oy, oz), b = X.collide_ob_probe(obPtr, ownPtr);
    same(a, b, 'probe code'); compareOb(ob, 'probe'); seen['code' + a]++;
    if (a === 3) {
      const F = new Float32Array([uni(-30, 30), uni(-30, 30), uni(-8, 8), pick([1 / 1000, 1 / 1200, 0.01]), pick([1 / 800, 1 / 500, 0.002])]);
      if (rnd() < 0.2) { F[0] = 0; F[1] = 0; F[2] = 0; }
      const F2 = new Float32Array(F);
      const ra = origResponse(ob, own, ox, oz, F);
      const rb = X.collide_ob_response(obPtr, ownPtr, F2[0], F2[1], F2[2], F2[3], F2[4], outPtr);
      same(ra.pushed, rb, 'pushed'); seen[rb ? 'pushed' : 'nopush']++; if (ra.sound !== null) seen.sound++;
      const out = f64(outPtr, 4);
      same(ra.sound === null ? -1 : ra.sound, out[3], 'sound');
      if (rb !== 0) { F2[0] += out[0]; F2[1] += out[1]; F2[2] += out[2]; }
      for (let i = 0; i < 3; i++) same(F[i], F2[i], `F[${i}]`);
      compareOb(ob, 'response');
    }
    // the car is disarmed after a respawn
    if (rnd() < 0.05) { ob.armed = false; X.collide_ob_disarm(obPtr); compareOb(ob, 'disarm'); }
  }
}

// ---------------------------------------------------------------- page side
const ioV = X.alloc_f64(21), ioP = X.alloc_f64(20);
const M = 24000;
for (let n = 0; n < M; n++) {
  cases++;
  // distance (teleport, jump)
  {
    const a = [scalar(100), scalar(100), scalar(100)], b = rnd() < 0.3 ? a.slice() : [scalar(100), scalar(100), scalar(100)];
    if (rnd() < 0.02) a[Math.floor(rnd() * 3)] = pick([NaN, Infinity, -Infinity]);
    same(Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]), X.collide_distance3(a[0], a[1], a[2], b[0], b[1], b[2]), 'distance3');
  }
  // clock
  {
    const offset = pick([Infinity, scalar(1e5)]), now = uni(0, 1e6), frames = Math.floor(uni(0, 3e5));
    same(Math.min(offset + 2, now - frames), X.collide_offset(offset, now, frames), 'offset');
    same(origAhead(now, offset, frames), X.collide_ahead(now, offset, frames), 'ahead');
    const off2 = now - frames - uni(-400, 400);
    same(origAhead(now, off2, frames), X.collide_ahead(now, off2, frames), 'ahead 2');
  }
  // velocity and spin
  const p1 = { position: { x: scalar(300), y: scalar(20), z: scalar(300) }, quaternion: quat() };
  const jitter = rnd() < 0.3;
  const p2 = {
    position: jitter ? { x: p1.position.x + uni(-1, 1), y: p1.position.y, z: p1.position.z + uni(-1, 1) } : { x: scalar(300), y: scalar(20), z: scalar(300) },
    quaternion: rnd() < 0.2 ? { ...p1.quaternion } : quat(),
  };
  const dt = pick([0.001, 0.05, 0.1, uni(0.001, 2), 1e-9]);
  const ref = origVelocity(p1, p2, dt);
  {
    const io = f64(ioV, 21), a = p1.position, b = p2.position, p = p1.quaternion, q = p2.quaternion;
    io.set([a.x, a.y, a.z, p.x, p.y, p.z, p.w, b.x, b.y, b.z, q.x, q.y, q.z, q.w, dt, 0, 0, 0, 0, 0, 0]);
    X.collide_velocity(ioV);
    same(ref.v.x, io[15], 'v.x'); same(ref.v.y, io[16], 'v.y'); same(ref.v.z, io[17], 'v.z');
    same(ref.w.x, io[18], 'w.x'); same(ref.w.y, io[19], 'w.y'); same(ref.w.z, io[20], 'w.z');
  }
  // drawn pose
  {
    const s = { position: p2.position, quaternion: p2.quaternion };
    const t = { v: ref.v, w: rnd() < 0.2 ? { x: 0, y: 0, z: 0 } : ref.w, shown: { p: { x: scalar(300), y: scalar(20), z: scalar(300) }, q: quat() } };
    if (rnd() < 0.3) t.shown = { p: { x: s.position.x + uni(-1, 1), y: s.position.y, z: s.position.z + uni(-1, 1) }, q: { ...s.quaternion } };
    const snap = rnd() < 0.3;
    const ahead = pick([0, uni(0, 0.25), 0.25, 0.05]);
    const fdt = pick([1 / 60, 0.016, uni(0, 0.1), 0, 1e-7]);
    const io = f64(ioP, 20), sp = s.position, sq = s.quaternion, sh = t.shown;
    io.set([sp.x, sp.y, sp.z, sq.x, sq.y, sq.z, sq.w, t.v.x, t.v.y, t.v.z, t.w.x, t.w.y, t.w.z, sh.p.x, sh.p.y, sh.p.z, sh.q.x, sh.q.y, sh.q.z, sh.q.w]);
    X.collide_place(ioP, ahead, fdt, snap ? 1 : 0);
    const shown = origPlace(s, t, fdt, ahead, snap);
    same(shown.p.x, io[13], 'shown.p.x'); same(shown.p.y, io[14], 'shown.p.y'); same(shown.p.z, io[15], 'shown.p.z');
    same(shown.q.x, io[16], 'shown.q.x'); same(shown.q.y, io[17], 'shown.q.y'); same(shown.q.z, io[18], 'shown.q.z'); same(shown.q.w, io[19], 'shown.q.w');
  }
}

console.log(`collide parity: ${cases} cases (${N} worker scenarios of 3 steps, ${M} page scenarios), 0 differences`);
console.log(JSON.stringify(seen));
