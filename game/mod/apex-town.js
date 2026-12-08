// Apex town: the real surroundings of the circuits built from maps (Montbéliard, Strasbourg, Dijon,
// Spa-Francorchamps) and of Forest Speedway, drawn by hand (tools/forest_design.js), in low poly. Looks only.
//
// All the calculation (ground, streets, buildings, forests, landmarks, grandstands, pit lane) is written in Rust,
// crates/goofy-logic/src/town.rs, and compiled to goofy_logic.wasm (see apex-logic.js). This script keeps the glue only:
// it copies the circuit's json into the module's memory, calls it and reads the meshes back.
//
// These places (but Forest Speedway) are not invented: tracks/<circuit>.json (written by tools/make_circuit.js) carries the real
// map around the lap, from OpenStreetMap, in the circuit's own frame, and for Spa the real relief (EU-DEM).
// From it:
//
//   ground      the land at its real heights where the map has them (flat towns otherwise), streets and
//               squares, parks and meadows, rivers and canals, railways, wooded hills on the horizon
//   town        every building on its real footprint, in the colours of the place, with windows on the
//               ones near the road; forests planted where the map has forests
//   landmarks   what makes each place: said by hand in the styles of the Rust module (the map gives footprints, not looks)
//   circuit     the lines painted across the road, grandstands where there is room
//
// OpenStreetMap seldom gives heights: storeys are taken from the map when it has them, else guessed from
// the size of each building. No 3D model or texture is shipped, and the same seed always gives the same town.
//
// A town whose style has `rich` (Dijon) is drawn in more detail, as Monaco is: dressed fronts (windows, sills,
// shutters, shops, balconies, cornices), mansards with dormers, chimneys, plane trees and lamps along the road.
// The detail fades with the distance to the road, and the fronts that are not seen from it stay plain.
//
// Forest Speedway has land of its own, part of its road part (tools/make_circuit.js) and so solid: it is not drawn
// here, its heights (`terrain`) are only used to plant on it; beyond it, a range of mountains, snow on their tops.
//
// Coordinates are the circuit's own: metres, the start line at the origin, heights counted from it.
// Nothing here is collided with: the road keeps its own barriers.
//
// window.ApexTown.build(circuit) returns { terrain, objects, stats }, each part { positions, normals, colors, triangles }
// (Float32Array, linear RGB, one colour per vertex, flat triangles), like apex-monaco.js; apex-scenery.js turns them into meshes.
// In the page it returns a Promise (the wasm is loaded asynchronously there: it waits for ApexLogic.ready), which gives null
// where the module could not be loaded (a message in the console, no exception); as a worker (apex-scenery.js does it),
// the module is loaded synchronously and the result is posted back.
(() => {
  'use strict';

  const isWorker = typeof window === 'undefined' && typeof importScripts === 'function';
  if (isWorker) importScripts('apex-logic.js');

  // ------------------------------------------------------------------ the circuit's data, as the Rust module reads it
  // One flat array of numbers (the layout is in crates/goofy-logic/src/town/data.rs): counts first, flags 0 or 1,
  // a string is its length then its char codes, a polygon its number of points then x and z of each.
  function encode(data) {
    const a = [];
    const str = s => { a.push(s.length); for (let i = 0; i < s.length; i++) a.push(s.charCodeAt(i)); };
    const poly = P => { a.push(P.length); for (const q of P) a.push(q[0], q[1]); };
    const polys = L => { a.push(L.length); for (const P of L) poly(P); };
    const numbers = L => { a.push(L.length); for (let i = 0; i < L.length; i++) a.push(L[i]); };
    const optional = P => { if (P) { a.push(1); poly(P); } else a.push(0); };
    str(String(data.town || ''));
    a.push(data.fine.length); for (const row of data.fine) { a.push(row.length); for (let i = 0; i < row.length; i++) a.push(row[i]); }
    if (data.north) a.push(1, data.north[0], data.north[1]); else a.push(0);
    const KINDS = { stand: 1, worship: 2, station: 3 };
    a.push(data.buildings.length);
    for (const b of data.buildings) { a.push(b.kind ? KINDS[b.kind] || 4 : 0, b.levels || 0, b.height || 0); poly(b.p); }
    a.push(data.streets.length); for (const s of data.streets) { optional(s.line); optional(s.area); a.push(s.width || 0); }
    a.push(data.water.length);
    for (const w of data.water) { optional(w.line); optional(w.area); a.push(w.width || 0); if (w.y != null) a.push(1, w.y); else a.push(0); }
    polys(data.rails); polys(data.parks); polys(data.woods || []);
    const marks = Object.entries(data.landmarks || {}).filter(([, v]) => Array.isArray(v) || (v && v.at));
    a.push(marks.length);
    for (const [name, v] of marks) { str(name); if (Array.isArray(v)) { a.push(0); poly(v); } else a.push(1, v.at[0], v.at[1]); }
    const R = data.relief;
    if (R) { a.push(1, R.x0, R.z0, R.step, R.cols, R.rows, R.scale || 0, R.startHeight || 0, R.frame.origin[0], R.frame.origin[1], R.frame.cos, R.frame.sin); numbers(R.h); } else a.push(0);
    const T = data.terrain;
    if (T) { a.push(1, T.x0, T.z0, T.step, T.cols, T.rows, T.border); numbers(T.h); } else a.push(0);
    polys((data.spins || []).map(s => s.area));
    const sand = data.sand || []; a.push(sand.length); for (const t of sand) a.push(t[0], t[1], t[2]);
    a.push(data.checkpoints.length); for (const g of data.checkpoints) a.push(g.gx, g.gz);
    a.push(data.finish.gx, data.finish.gz);
    const G = data.grid; if (G) a.push(1, G.first, G.gap, G.side, G.slots); else a.push(0);
    const P = data.pit;
    if (P) {
      a.push(1, P.side, P.inner, P.outer, P.front); numbers(P.full);
      if (P.garages) { a.push(1, P.garages.length); for (const g of P.garages) a.push(g[0], g[1], g[2]); } else a.push(0);
      if (P.teams) { a.push(1, P.teams.length); for (const t of P.teams) a.push(t.rgb[0], t.rgb[1], t.rgb[2]); } else a.push(0);
    } else a.push(0);
    return a;
  }

  // The town of a circuit, built by the module (ApexLogic.exports must be loaded); null where the data is not usable.
  function buildNow(data) {
    const L = self.ApexLogic.exports, input = encode(data), n = input.length;
    const at = L.alloc_f64(n);
    new Float64Array(L.memory.buffer, at, n).set(input);
    let built;
    try { built = L.town_build(at, n); } finally { L.free_f64(at, n); }
    try {
      if (!built) return null;
      const part = which => {
        const length = L.town_len(which), copy = kind => new Float32Array(L.memory.buffer, L.town_data(which, kind), length).slice();
        return { positions: copy(0), normals: copy(1), colors: copy(2), triangles: length / 9 };
      };
      const town = { terrain: part(0), objects: part(1), stats: {} };
      const out = L.alloc_f64(8);
      L.town_stats(out);
      const s = new Float64Array(L.memory.buffer, out, 8).slice();
      L.free_f64(out, 8);
      ['buildings', 'detailed', 'trees', 'firs', 'stands', 'rocks', 'lamps', 'garages'].forEach((key, i) => { if (i < 5 || s[i] > 0) town.stats[key] = s[i]; });
      return town;
    } finally { L.town_free(); }
  }

  const loaded = () => !!(self.ApexLogic && self.ApexLogic.exports && self.ApexLogic.exports.town_build);

  // In the page: waits for the module; without it there is no town (null)
  async function build(data) {
    if (self.ApexLogic && self.ApexLogic.ready) await self.ApexLogic.ready;
    if (!loaded()) { console.error('ApexTown: goofy_logic.wasm is not loaded, no town built'); return null; }
    return buildNow(data);
  }

  const api = { build, buildNow, encode };
  if (typeof window !== 'undefined') window.ApexTown = api;
  if (typeof module !== 'undefined') module.exports = api;
  // Loaded as a worker (apex-scenery.js does it): build off the page's thread and hand the arrays over
  else if (isWorker) {
    self.onmessage = e => {
      try {
        if (!loaded()) throw new Error('goofy_logic.wasm is not loaded');
        const town = buildNow(e.data), buffers = [];
        if (town == null) throw new Error('no town built');
        for (const part of [town.terrain, town.objects]) for (const key of ['positions', 'normals', 'colors']) buffers.push(part[key].buffer);
        self.postMessage({ town }, buffers);
      } catch (err) { self.postMessage({ error: String(err && err.stack || err) }); }
    };
  }
})();
