// Apex sand: the gravel traps of the circuits that have some (Forest Speedway) slow the cars down, and their grass verges a little.
//
// The physics (Bullet, compiled to WebAssembly) knows one road surface only. A car whose wheels are in a gravel
// trap has its controls filtered before each physics step (1000 per second): the throttle only works on some of
// the steps, and the brakes catch on some others, as gravel would drag the car down. On the grass between the kerb
// and the barrier the throttle works less often and the brakes catch now and then, less than in the gravel.
// Steering is left alone.
//
// Only the controls are changed, from the car's own state: a replay or a record checked again gives the very
// same run, since every simulation of the car (live, ghost, replay, verification) goes through the same filter.
//
// The calculation (where the car stands: gravel, grass or road; on which steps the throttle and the brakes work) is
// written in Rust, crates/goofy-logic/src/sand.rs, compiled to WebAssembly (apex-logic.js): the sand_* exports. This file
// is the glue only: the trap data handed over to the module, the cars' state, the reading of the physics' state.
// Without the module the controls are left alone, as on a circuit without traps.
//
// Loaded by the physics worker (importScripts, patch_bundle.js). build.js puts the traps of each circuit in
// front of this file: self.APEX_SAND = { <road part id>: { fine: [x, z, height, ...], half: [left, right, ...], sand: [[index, left, right], ...],
// edge: [left, right, ...] (the faces of the barriers, or null) } },
// in the circuit's frame (metres, the start line at the origin; tracks/<circuit>.json).
(() => {
  'use strict';
  if (typeof importScripts !== 'function') return;

  const PART_SIZE = 5;              // metres per track unit

  // the state the physics writes after each step: car id (4 bytes), frames (3), speed (4), flags (1), finish time
  // (3, only when finished), next checkpoint (2), then the position (3 floats)
  const FLAGS = 11;

  const ON = [null, 'sand', 'grass'];   // what sand_surface returns, as the names the state keeps

  const circuits = new Map();       // road part id -> handle of the part in the module, or -1 (no trap)
  // hands the traps of a road part over to the module (once), and gives back its handle
  function prepare(id) {
    if (circuits.has(id)) return circuits.get(id);
    let handle = -1;
    try {
      const data = (self.APEX_SAND || {})[id], L = self.ApexLogic, X = L && L.exports;
      if (data != null && X != null) {
        const n = data.fine.length / 3, nSand = data.sand.length, nEdge = data.edge ? 2 * n : 0;
        const fine = X.alloc_f64(data.fine.length), sand = X.alloc_f64(3 * nSand), half = X.alloc_f64(2 * n), edge = X.alloc_f64(nEdge);
        L.f64(fine, data.fine.length).set(data.fine);
        const s = L.f64(sand, 3 * nSand);
        for (let i = 0; i < nSand; i++) { s[3 * i] = data.sand[i][0]; s[3 * i + 1] = data.sand[i][1]; s[3 * i + 2] = data.sand[i][2]; }
        L.f64(half, 2 * n).set(data.half);
        if (data.edge) L.f64(edge, nEdge).set(data.edge);
        handle = X.sand_add_part(fine, n, sand, nSand, half, edge, data.edge ? 1 : 0);
        X.free_f64(fine, data.fine.length); X.free_f64(sand, 3 * nSand); X.free_f64(half, 2 * n); X.free_f64(edge, nEdge);
      }
    } catch (error) { handle = -1; }
    circuits.set(id, handle);
    return handle;
  }

  const cars = new Map();           // car id -> { circuit, origin, x, y, z, speed, on }
  self.ApexSand = {
    // a car is created on a track: does the track carry a circuit with gravel traps, and where is it?
    car(id, trackData) {
      let found = null;
      trackData.forEachPart((x, y, z, part) => { if (found == null && prepare(part) >= 0) found = { circuit: prepare(part), origin: [x * PART_SIZE, y * PART_SIZE, z * PART_SIZE] }; });
      if (found == null) { cars.delete(id); return; }
      cars.set(id, { ...found, x: NaN, y: NaN, z: NaN, speed: 0, on: null });
    },
    // the controls of the next step, filtered when the car stands in the gravel or on the grass
    controls(car, controls) {
      const c = cars.get(car.id);
      if (c == null || c.on == null) return controls;
      const X = self.ApexLogic && self.ApexLogic.exports;
      if (X == null) return controls;
      const filter = X.sand_controls(c.on === 'sand' ? 1 : 2, car.frames, c.speed);   // bit 0: the throttle works, bit 1: the brakes catch
      return { up: controls.up && (filter & 1) !== 0, right: controls.right, down: controls.down || (filter & 2) !== 0, left: controls.left, reset: controls.reset };
    },
    // after the step: where the car is now
    afterStep(M, car, ptr) {
      const c = cars.get(car.id);
      if (c == null) return;
      const u8 = M.HEAPU8, view = new DataView(u8.buffer, ptr, 64);
      const finished = (u8[ptr + FLAGS] & 2) !== 0, at = FLAGS + 1 + (finished ? 3 : 0) + 2;
      const x = view.getFloat32(at, true) - c.origin[0], y = view.getFloat32(at + 4, true) - c.origin[1], z = view.getFloat32(at + 8, true) - c.origin[2];
      const moved = Math.hypot(x - c.x, y - c.y, z - c.z);
      c.speed = Number.isFinite(moved) && moved < 1 ? moved * 1000 : 0;    // m/s (a respawn jumps: not a speed)
      c.x = x; c.y = y; c.z = z;
      const X = self.ApexLogic && self.ApexLogic.exports;
      c.on = finished || X == null ? null : ON[X.sand_surface(c.circuit, x, y, z)] || null;
    },
  };
})();
