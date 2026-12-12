// Les fonctions de Math du moteur JavaScript sur des millions d'entrées reproductibles : sin, cos, exp, atan2, pow et
// hypot à 2, 3 et 4 arguments. Les entrées sont régénérées à l'identique par tests/parite_native.rs (même générateur,
// même fabrication des valeurs) : seuls les résultats sont écrits.
import { Alea, ecrire } from './outils.mjs';

const MOITIE_PI = Math.PI / 2;
// 2^-40 .. 2^39, exacts
const PUISSANCES = [];
{
  let p = 1;
  for (let e = 0; e < 40; e++) p /= 2;
  for (let e = 0; e < 80; e++) {
    PUISSANCES.push(p);
    p *= 2;
  }
}
const SPECIALES = [
  0, -0, 1, -1, 0.5, -0.5, 2, Math.PI, -Math.PI, MOITIE_PI, Math.PI / 4, 2 * Math.PI, 1e22, -1e22, 1e-300, 5e-324,
  1.7976931348623157e308, Infinity, -Infinity, NaN, 0.1, 1 / 3, 2.2, 709.78, -745.13, 710, 1e300, 1e-5, 8.5e-9, 3.2e-9,
];
const EXPOSANTS = [2.2, 0.8, 1.3, 0.5, 2, 3, -1, 1 / 3, -0.5, 10, 0.4545, 1, 0, -2.2, 7.5];

/** Une valeur du genre `mode` (0 à 9), de la même façon que `valeur` de tests/parite_native.rs. */
export function valeur(a, mode) {
  switch (mode) {
    case 0: return a.entre(-1, 1);
    case 1: return a.entre(-10, 10);
    case 2: return a.entre(-100, 100);
    case 3: return a.entre(-1e4, 1e4);
    case 4: return a.entre(-1e-3, 1e-3);
    case 5: {
      const signe = a.u32() & 1 ? -1 : 1;
      const e = a.entier(80);
      return signe * a.unite() * PUISSANCES[e];
    }
    case 6: return a.bits();
    case 7: return a.choix(SPECIALES);
    case 8: return (a.entier(4001) - 2000) * MOITIE_PI + a.entre(-1, 1) * 1e-9;
    default: return a.entre(-7, 7);
  }
}

/** n entrées de chaque fonction, et ses sorties : { nom: Float64Array de sorties } (une fonction par fichier). */
export function genererMaths(n) {
  const sorties = {};
  for (const [nom, f] of [['sin', Math.sin], ['cos', Math.cos]]) {
    const r = new Alea(nom === 'sin' ? 0x51ab0001 : 0x51ab0002);
    const s = new Float64Array(n);
    for (let i = 0; i < n; i++) s[i] = f(valeur(r, i % 10));
    sorties[nom] = s;
  }
  {
    const r = new Alea(0x51ab0003);
    const s = new Float64Array(n);
    for (let i = 0; i < n; i++) s[i] = Math.exp(i % 10 === 9 ? r.entre(-750, 710) : valeur(r, i % 10));
    sorties.exp = s;
  }
  {
    const r = new Alea(0x51ab0004);
    const s = new Float64Array(n);
    for (let i = 0; i < n; i++) {
      const y = valeur(r, i % 10);
      const x = valeur(r, Math.floor(i / 10) % 10);
      s[i] = Math.atan2(y, x);
    }
    sorties.atan2 = s;
  }
  {
    const r = new Alea(0x51ab0005);
    const s = new Float64Array(n);
    for (let i = 0; i < n; i++) {
      const base = i % 11 === 0 ? r.unite() : valeur(r, i % 10);
      const e = r.u32() & 1 ? r.choix(EXPOSANTS) : valeur(r, Math.floor(i / 10) % 10);
      s[i] = Math.pow(base, e);
    }
    sorties.pow = s;
  }
  for (const [nom, k] of [['hypot2', 2], ['hypot3', 3], ['hypot4', 4]]) {
    const r = new Alea(0x51ab0010 + k);
    const s = new Float64Array(n);
    const args = new Array(k);
    for (let i = 0; i < n; i++) {
      let reste = i;
      for (let j = 0; j < k; j++) {
        args[j] = valeur(r, reste % 10);
        reste = Math.floor(reste / 10);
      }
      s[i] = Math.hypot(...args);
    }
    sorties[nom] = s;
  }
  return sorties;
}

export function ecrireMaths(n) {
  const sorties = genererMaths(n);
  for (const [nom, s] of Object.entries(sorties)) ecrire(`maths_${nom}.f64`, s);
  return sorties;
}
