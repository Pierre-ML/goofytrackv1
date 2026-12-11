// Colle de Strox, moteur physique de GoofyTrack. Copyright (c) 2026 Pierre Mouilleseaux Lhuillier (Shyn),
// développeur principal. Libre d'utilisation et de modification en citant le développeur principal : voir strox/LICENSE.
// Strox : le moteur physique en Rust (strox/), à la place du module physique d'origine.
//
// Chargé seulement dans le worker physique, et seulement quand son adresse contient « moteur=strox » (la page
// l'ajoute quand localStorage « goofytrack.moteurPhysique » vaut « strox » ; voir goofy-build, patch/worker.rs).
// StroxPhysics() charge strox_physics.wasm (crate strox/wasm) et rend, comme PolyTrackPhysics(), une promesse de
// l'objet que le worker attend du module Emscripten : ccall(nom, type, types, arguments), HEAPU8, HEAPF32,
// _malloc, _free. Les fonctions exportées ont les noms et les types de celles du module d'origine.
//
// En plus, strox.corps(idVoiture) donne l'adresse (en octets) du « miroir » du châssis dans la mémoire : 8 flottants,
// vitesse linéaire (x, y, z), vitesse angulaire (x, y, z), masse inverse, inertie inverse locale en y. Ce que le JS
// y écrit est repris au pas suivant (apex-collide.js s'en sert à la place de la mémoire de Bullet).
(() => {
  'use strict';

  const WASM = 'strox_physics.wasm';

  async function charger() {
    try {
      return (await WebAssembly.instantiateStreaming(fetch(WASM), {})).instance;
    } catch (erreur) {
      const reponse = await fetch(WASM);
      if (!reponse.ok && reponse.status !== 0) throw new Error('Strox : ' + WASM + ' introuvable (HTTP ' + reponse.status + ')');
      return (await WebAssembly.instantiate(await reponse.arrayBuffer(), {})).instance;
    }
  }

  self.StroxPhysics = async function StroxPhysics() {
    const x = (await charger()).exports;
    const memoire = x.memory;
    // vues refaites quand la mémoire grandit (l'ancien tampon est alors détaché)
    let u8 = null, f32 = null;
    const vues = () => {
      if (u8 === null || u8.buffer !== memoire.buffer) {
        u8 = new Uint8Array(memoire.buffer);
        f32 = new Float32Array(memoire.buffer);
      }
    };
    const module = {
      strox: { corps: (id) => x.stroxCorps(id) >>> 0 },
      _malloc: (n) => x.malloc(n) >>> 0,
      _free: (p) => x.free(p),
      ccall(nom, retour, types, args) {
        const f = x[nom];
        if (typeof f !== 'function') throw new Error('Strox : fonction inconnue ' + nom);
        const r = f(...(args || []));
        if (retour === 'boolean') return Boolean(r);
        if (retour === 'number') return nom === 'malloc' ? r >>> 0 : r;
        return undefined;
      },
    };
    Object.defineProperty(module, 'HEAPU8', { get() { vues(); return u8; } });
    Object.defineProperty(module, 'HEAPF32', { get() { vues(); return f32; } });
    return module;
  };
})();
