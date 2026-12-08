// Apex logic: the mod's calculation code (collisions, sand, endurance, gearbox, scenery geometry), written in Rust and compiled to WebAssembly.
//
// crates/goofy-logic is built to goofy_logic.wasm, which the build copies next to the game. This script loads it in the
// page and in the physics worker, and exposes it as self.ApexLogic = { exports, memory, ready, f64(ptr, len), i32(ptr, len) }.
// The module imports Math.hypot (with two, three and four numbers), atan2, sin, cos, exp and pow from this engine: the results are bit for bit the ones of the
// JavaScript code it replaces (replays and records depend on it).
//
// In the worker the module is loaded synchronously (exports are ready as soon as importScripts returns). In the page
// the browser refuses to compile a large module synchronously: it is loaded asynchronously, exports and memory are
// null until ApexLogic.ready is resolved (it is resolved even when the loading failed, with no exports).
(() => {
  'use strict';

  const WASM = 'goofy_logic.wasm';
  const imports = { math: { hypot: Math.hypot, atan2: Math.atan2, sin: Math.sin, cos: Math.cos, exp: Math.exp, pow: Math.pow, hypot3: Math.hypot, hypot4: Math.hypot } };

  const logic = {
    exports: null,
    memory: null,
    ready: null,
    // views on the module's memory, made again at each call: the memory can grow
    f64(ptr, len) { return new Float64Array(logic.exports.memory.buffer, ptr, len); },
    i32(ptr, len) { return new Int32Array(logic.exports.memory.buffer, ptr, len); },
  };

  function use(instance) {
    logic.exports = instance.exports;
    logic.memory = instance.exports.memory;
  }

  if (typeof importScripts === 'function') {
    try {
      const request = new XMLHttpRequest();
      request.open('GET', WASM, false);
      request.responseType = 'arraybuffer';
      request.send();
      if (request.status !== 200 && request.status !== 0) throw new Error('HTTP ' + request.status);
      use(new WebAssembly.Instance(new WebAssembly.Module(request.response), imports));
    } catch (error) {
      console.error('ApexLogic: cannot load ' + WASM, error);
    }
    logic.ready = Promise.resolve();
  } else {
    const load = async () => {
      let result;
      try {
        result = await WebAssembly.instantiateStreaming(fetch(WASM), imports);
      } catch (streamError) {
        const response = await fetch(WASM);
        result = await WebAssembly.instantiate(await response.arrayBuffer(), imports);
      }
      use(result.instance);
    };
    logic.ready = load().catch((error) => {
      console.error('ApexLogic: cannot load ' + WASM, error);
    });
  }

  self.ApexLogic = logic;
})();
