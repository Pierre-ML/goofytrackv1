// Outils communs de parity/reference.mjs : le wasm du jeu, un générateur pseudo-aléatoire reproductible (le même, ligne
// pour ligne, que celui de tests/parite_native.rs) et l'écriture des fichiers de référence.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export const racine = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../..');
export const dossierSortie = path.join(racine, 'target/goofy-logic-parite');

/** Le wasm du jeu, avec les mêmes imports que le jeu (les fonctions de `Math` du moteur JavaScript qui exécute ce script). */
export async function chargerWasm() {
  const chemin = path.join(racine, 'target/wasm32-unknown-unknown/release/goofy_logic.wasm');
  if (!fs.existsSync(chemin)) {
    throw new Error(`${chemin} manque : cargo build -p goofy-logic --release --target wasm32-unknown-unknown`);
  }
  const imports = { math: { hypot: Math.hypot, atan2: Math.atan2, sin: Math.sin, cos: Math.cos, exp: Math.exp, pow: Math.pow, hypot3: Math.hypot, hypot4: Math.hypot } };
  const { instance } = await WebAssembly.instantiate(fs.readFileSync(chemin), imports);
  const X = instance.exports;
  return {
    X,
    f64: (ptr, len) => new Float64Array(X.memory.buffer, ptr, len),
  };
}

const vue = new DataView(new ArrayBuffer(8));
/** Le f64 qui a ces 64 bits. */
export function depuisBits(haut, bas) {
  vue.setUint32(0, haut >>> 0);
  vue.setUint32(4, bas >>> 0);
  return vue.getFloat64(0);
}

/** Générateur splitmix32 : 32 bits par appel, la même suite en Rust. */
export class Alea {
  constructor(graine) {
    this.etat = graine >>> 0;
  }
  u32() {
    this.etat = (this.etat + 0x9e3779b9) >>> 0;
    let z = this.etat;
    z = Math.imul(z ^ (z >>> 16), 0x85ebca6b) >>> 0;
    z = Math.imul(z ^ (z >>> 13), 0xc2b2ae35) >>> 0;
    return (z ^ (z >>> 16)) >>> 0;
  }
  /** Dans [0, 1) sur 53 bits. */
  unite() {
    const a = this.u32() >>> 5;
    const b = this.u32() >>> 6;
    return (a * 67108864 + b) / 9007199254740992;
  }
  /** Un f64 de motif de bits quelconque (NaN, infinis, sous-normaux compris). */
  bits() {
    const haut = this.u32();
    return depuisBits(haut, this.u32());
  }
  entre(a, b) {
    return a + (b - a) * this.unite();
  }
  /** Entier dans [0, n). */
  entier(n) {
    return this.u32() % n;
  }
  choix(liste) {
    return liste[this.u32() % liste.length];
  }
}

/** Écrit des f64 en little-endian, tels quels (NaN compris : le motif de bits est gardé). */
export function ecrire(nom, valeurs) {
  fs.mkdirSync(dossierSortie, { recursive: true });
  const tampon = new Float64Array(valeurs);
  const octets = Buffer.from(tampon.buffer, tampon.byteOffset, tampon.byteLength);
  fs.writeFileSync(path.join(dossierSortie, nom), octets);
}

const f32 = Math.fround;

/** Un nombre de l'échelle `echelle`, avec les valeurs limites (0, -0, l'échelle, très petit, très grand). */
export function scalaire(r, echelle) {
  const genre = r.entier(12);
  if (genre === 0) return 0;
  if (genre === 1) return -0;
  if (genre === 2) return echelle;
  if (genre === 3) return r.unite() < 0.5 ? 1e-9 * r.unite() : 1e9 * r.unite();
  return r.entre(-echelle, echelle);
}

/** Un quaternion (x, y, z, w) de tous les genres : identité, nul, tour autour de y, quart de tour, brut, normé, arrondi en f32. */
export function quaternion(r) {
  const genre = r.entier(8);
  if (genre === 0) return [0, 0, 0, 1];
  if (genre === 1) return [0, 0, 0, 0];
  if (genre === 2) {
    const a = r.entre(0, 7), s = Math.sin(a / 2);
    return [0, s, 0, Math.cos(a / 2)];
  }
  if (genre === 3) {
    const s = Math.SQRT1_2;
    return r.choix([[s, 0, 0, s], [0, 0, s, s], [-s, 0, 0, s]]);
  }
  const q = [r.entre(-1, 1), r.entre(-1, 1), r.entre(-1, 1), r.entre(-1, 1)];
  if (genre === 4) return q;
  const l = Math.hypot(...q);
  const n = q.map(v => v / l);
  if (genre === 5) return n.map(f32);
  if (genre === 6) return [n[0] * 1e-8, n[1] * 1e-8, n[2] * 1e-8, 1];
  return n;
}

export { f32 };
