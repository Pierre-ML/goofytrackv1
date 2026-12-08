// Apex Monaco: the principality around the Monaco GP circuit, in low poly. Looks only.
//
// Everything is generated from tracks/monaco.json (written by tools/make_monaco.js): the circuit's centreline with its
// heights and named corners, the coast, Port Hercule and the Rock. No 3D model or texture is shipped. The same seed
// always gives the same town.
//
//   terrain     the town on the slopes, at the road's own heights; terraced hills with cliffs behind it,
//               mountains on the horizon; the Rock of Monaco-Ville; quays; the sea and the harbour
//   town        white, pink and yellow blocks with blue windows, towers with dark crowns, roof pools,
//               old houses with tiled roofs on the Rock
//   circuit     pits and garages along the start straight, blue grandstands, the footbridge, catch fences,
//               the Casino square with its gardens, the Fairmont hotel over the tunnel and its gallery
//               along the sea, the swimming pool
//   harbour     yachts moored along every quay and pontoon, the jetties and their lights, boulders,
//               palm trees, round trees on the hills
//
// Coordinates are the circuit's own: metres, the start line at the origin, the road at its own height
// (the harbour's level is 0), the plain of the game 5 m below. Nothing here is collided with: the road
// keeps its own barriers.
//
// All the calculation is written in Rust (crates/goofy-logic/src/monaco.rs and monaco/, compiled to goofy_logic.wasm and
// loaded by apex-logic.js): the random generator, the heights, the geometry of every block, tree and yacht. This file
// keeps the glue: it flattens the circuit's json into the wasm memory, calls monaco_build, and copies the arrays out.
//
// window.ApexMonaco.build(circuit) returns { terrain, objects, stats }, each part { positions, normals, colors } (linear
// RGB, one colour per vertex, flat triangles); apex-scenery.js turns them into meshes. Where the wasm is loaded
// synchronously (the town worker, which apex-scenery.js starts from this very file) the result comes back at once; in the
// page it is loaded asynchronously, so build() returns a Promise that waits for ApexLogic.ready and rejects when the
// wasm could not be loaded (the town is then simply not built).
(() => {
  'use strict';

  const isWorker = typeof window === 'undefined' && typeof importScripts === 'function';
  // in the town worker: the wasm is compiled synchronously here (ApexLogic.exports is set as soon as importScripts returns)
  if (isWorker) {
    try { importScripts('apex-logic.js'); } catch (error) { console.error('ApexMonaco: cannot load apex-logic.js', error); }
  }

  const PLACES = ['sainteDevote', 'casino', 'tabac', 'piscine', 'piscineOut', 'rascasse', 'chicane', 'tunnelIn', 'tunnelOut'];

  // The circuit's json as one array of numbers, in the layout of crates/goofy-logic/src/monaco/input.rs (a missing
  // number is NaN: the Rust side treats it like the `||` of the old JavaScript did).
  function pack(data) {
    const v = [];
    const num = x => (typeof x === 'number' ? x : NaN);
    const rows = (list, size, get) => {
      list = list || [];
      v.push(list.length);
      for (const row of list) { const r = get ? get(row) : row; for (let k = 0; k < size; k++) v.push(num(r[k])); }
    };
    const P = data.places || {}, rock = data.rock || {};
    v.push(num(data.roadHalfWidth), num(data.fineStep), num(data.level), num(rock.height));
    for (const name of PLACES) v.push(num(P[name]));
    rows(data.waypoints, 5);
    rows(data.fine, 5);
    rows(data.water, 2);
    rows(rock.outline, 2);
    rows(data.jetties, 5, j => [j.from[0], j.from[1], j.to[0], j.to[1], j.half]);
    rows(data.quays, 2);
    rows(data.checkpoints, 3, c => [c.gx, c.gz, c.gy]);
    if (data.finish) v.push(1, num(data.finish.gx), num(data.finish.gz), num(data.finish.gy)); else v.push(0);
    if (data.grid) { v.push(1); rows(data.grid.slots, 5); } else v.push(0);
    const pit = data.pit;
    if (pit) {
      v.push(1, num(pit.side), num(pit.outer), num(pit.lane[0]), num(pit.lane[1]), num(pit.full[0]), num(pit.full[pit.full.length - 1]));
      rows(pit.teams, 3, t => t.rgb);
      rows(pit.garages, 3);
    } else v.push(0);
    return Float64Array.from(v);
  }

  // The town, built by the wasm: the arrays are copied out of its memory, which is then freed.
  function run(data) {
    const L = self.ApexLogic && self.ApexLogic.exports;
    if (L == null) throw new Error('ApexMonaco: goofy_logic.wasm is not loaded');
    const values = pack(data);
    const input = L.alloc_f64(values.length), stats = L.alloc_f64(4);
    try {
      new Float64Array(L.memory.buffer, input, values.length).set(values);
      if (L.monaco_build(input, values.length, stats) !== 1) throw new Error('ApexMonaco: invalid circuit');
      const part = index => {
        const [positions, normals, colors] = [0, 1, 2].map(kind => new Float32Array(L.memory.buffer, L.monaco_part_ptr(index, kind), L.monaco_part_len(index, kind)).slice());
        return { positions, normals, colors, triangles: positions.length / 9 };
      };
      const s = new Float64Array(L.memory.buffer, stats, 4);
      return { terrain: part(0), objects: part(1), stats: { buildings: s[0], trees: s[1], yachts: s[2], garages: s[3] } };
    } finally {
      L.monaco_release();
      L.free_f64(input, values.length);
      L.free_f64(stats, 4);
    }
  }

  function build(data) {
    const logic = self.ApexLogic;
    if (logic == null) throw new Error('ApexMonaco: apex-logic.js is not loaded');
    if (logic.exports != null) return run(data);
    // in the page the wasm is loading: wait for it (ready is resolved even when the loading failed)
    return logic.ready.then(() => run(data));
  }

  const api = { build };
  if (typeof window !== 'undefined') window.ApexMonaco = api;
  if (typeof module !== 'undefined') module.exports = api;
  // Loaded as a worker (apex-scenery.js does it): build off the page's thread and hand the arrays over
  else if (isWorker) {
    self.onmessage = e => {
      try {
        const town = build(e.data), buffers = [];
        for (const part of [town.terrain, town.objects]) for (const key of ['positions', 'normals', 'colors']) buffers.push(part[key].buffer);
        self.postMessage({ town }, buffers);
      } catch (err) { self.postMessage({ error: String(err && err.stack || err) }); }
    };
  }
})();
