// Sable et herbe : des pièces de route (celles du jeu si public/game/apex-sand.js existe, et des pièces fabriquées) et des
// milliers de requêtes de surface et de filtre de commandes, jouées sur le wasm du jeu.
//
// sable_pieces.f64   : [nombre de pièces, puis pour chaque pièce : n, nSable, avecBord, fine (3n), sable (3 nSable), demi (2n),
//                       bord (2n, seulement si avecBord)]
// sable_surface.f64  : des enregistrements [pièce, x, y, z, code] (code : 0 route, 1 sable, 2 herbe)
// sable_controles.f64: des enregistrements [code, frames, vitesse, bits]
import fs from 'node:fs';
import path from 'node:path';
import { Alea, ecrire, racine, f32 } from './outils.mjs';

function piecesDuJeu() {
  const chemin = path.join(racine, 'public/game/apex-sand.js');
  if (!fs.existsSync(chemin)) return [];
  const premiere = fs.readFileSync(chemin, 'utf8').split('\n')[0];
  if (!premiere.startsWith('self.APEX_SAND = ')) return [];
  const donnees = JSON.parse(premiere.slice('self.APEX_SAND = '.length).replace(/;\s*$/, ''));
  const pieces = [];
  for (const id of Object.keys(donnees)) {
    const d = donnees[id];
    pieces.push({ nom: id, fine: d.fine, sable: d.sand.flat(), demi: d.half, bord: d.edge ?? null });
    pieces.push({ nom: id + '/sans-bord', fine: d.fine, sable: d.sand.flat(), demi: d.half, bord: null });
  }
  return pieces;
}

/** Des pièces fabriquées : un anneau, un huit avec un pont, une ligne droite, des cas minuscules ou tordus. */
function piecesFabriquees(r) {
  const pieces = [];
  const sableAuHasard = (n, part) => {
    const s = [];
    for (let i = 0; i < n; i++) if (r.unite() < part) s.push(i, r.unite() < 0.2 ? 0 : r.entre(0, 14), r.unite() < 0.2 ? 0 : r.entre(0, 14));
    return s;
  };
  // anneau de 400 points, rayon 120 m, fermé (le point précédent du premier est le dernier)
  {
    const n = 400, fine = [], demi = [], bord = [];
    for (let i = 0; i < n; i++) {
      const a = (i / n) * 2 * Math.PI;
      fine.push(120 * Math.cos(a), 120 * Math.sin(a), 0.3 * Math.sin(3 * a));
      demi.push(r.entre(4, 6), r.entre(4, 6));
      bord.push(r.entre(12, 20), r.entre(12, 20));
    }
    pieces.push({ nom: 'anneau', fine, sable: sableAuHasard(n, 0.4), demi, bord });
    pieces.push({ nom: 'anneau/sans-bord', fine, sable: sableAuHasard(n, 0.4), demi, bord: null });
  }
  // huit avec un pont : les deux brins se croisent à plus de 4 m de hauteur d'écart
  {
    const n = 500, fine = [], demi = [], bord = [];
    for (let i = 0; i < n; i++) {
      const t = (i / n) * 2 * Math.PI;
      fine.push(80 * Math.sin(t), 50 * Math.sin(2 * t), 6 + 3 * Math.cos(t) + (t > Math.PI ? 0 : 0));
      demi.push(5, 5);
      bord.push(15, 16);
    }
    pieces.push({ nom: 'huit-pont', fine, sable: sableAuHasard(n, 0.5), demi, bord });
  }
  // ligne droite le long de z, des bords très larges
  {
    const n = 300, fine = [], demi = [], bord = [];
    for (let i = 0; i < n; i++) {
      fine.push(0, -3 * i, 0.001 * i);
      demi.push(5, 6.5);
      bord.push(40, 80);
    }
    pieces.push({ nom: 'droite', fine, sable: sableAuHasard(n, 0.6), demi, bord });
  }
  // cas minuscules ou tordus
  pieces.push({ nom: 'deux-points', fine: [0, 0, 0, 0, -3, 0], sable: [0, 5, 5, 1, 7, 0], demi: [4, 4, 4, 4], bord: null });
  pieces.push({ nom: 'un-point', fine: [10, 10, 1], sable: [0, 5, 5], demi: [3, 3], bord: [9, 9] });
  pieces.push({ nom: 'points-confondus', fine: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], sable: [0, 5, 5, 1, 6, 6, 2, 7, 7, 3, 8, 8], demi: [4, 4, 4, 4, 4, 4, 4, 4], bord: [10, 10, 10, 10, 10, 10, 10, 10] });
  // des indices hors limites, fractionnaires, négatifs, NaN, des largeurs qui demandent un arrondi en f32
  {
    const n = 60, fine = [], demi = [], bord = [];
    for (let i = 0; i < n; i++) {
      fine.push(0.1 * i * 7, -4.3 * i, 0);
      demi.push(5.1, 5.3);
      bord.push(20.7, 21.9);
    }
    const sable = [];
    for (let i = 0; i < n; i += 2) sable.push(i, 3.3 + 0.1 * i, 2.2);
    sable.push(-1, 5, 5, n, 5, 5, 1.5, 5, 5, NaN, 5, 5, 3, NaN, 5, 4, 5, Infinity, 5, 4294967296, 5);
    pieces.push({ nom: 'tordue', fine, sable, demi, bord });
  }
  return pieces;
}

export function ecrireSable({ X, f64 }, n) {
  const r = new Alea(0x5ab1e001);
  const pieces = [...piecesDuJeu(), ...piecesFabriquees(r)];
  // fichier des pièces + chargement dans le wasm
  const entete = [pieces.length];
  const poignees = [];
  for (const p of pieces) {
    const nn = p.fine.length / 3, nSable = p.sable.length / 3;
    entete.push(nn, nSable, p.bord ? 1 : 0, ...p.fine, ...p.sable, ...p.demi, ...(p.bord ?? []));
    const fine = X.alloc_f64(p.fine.length), sable = X.alloc_f64(Math.max(1, p.sable.length)), demi = X.alloc_f64(2 * nn), bord = X.alloc_f64(Math.max(1, 2 * nn));
    f64(fine, p.fine.length).set(p.fine);
    f64(sable, p.sable.length).set(p.sable);
    f64(demi, 2 * nn).set(p.demi);
    if (p.bord) f64(bord, 2 * nn).set(p.bord);
    poignees.push(X.sand_add_part(fine, nn, sable, nSable, demi, bord, p.bord ? 1 : 0));
    X.free_f64(fine, p.fine.length); X.free_f64(sable, Math.max(1, p.sable.length)); X.free_f64(demi, 2 * nn); X.free_f64(bord, Math.max(1, 2 * nn));
  }
  ecrire('sable_pieces.f64', entete);

  // requêtes de surface : autour des points de la route, jusqu'au-delà des barrières, de tous les côtés
  const surfaces = [];
  const comptes = [0, 0, 0];
  const total = Math.max(n / 25, 4000);
  for (let t = 0; t < total; t++) {
    const k = r.entier(pieces.length), p = pieces[k], F = p.fine, np = F.length / 3;
    const i = r.entier(np), mode = r.unite();
    let x, y, z;
    if (mode < 0.8) {
      const a = (i - 1 + np) % np, b = (i + 1) % np;
      const tx = F[3 * b] - F[3 * a], tz = F[3 * b + 1] - F[3 * a + 1];
      const l = Math.hypot(tx, tz) || 1;
      const u = r.entre(-1, 1) * (r.unite() < 0.5 ? 12 : 45), w = r.entre(-3, 3);
      x = F[3 * i] + (-tz / l) * u + (tx / l) * w;
      z = F[3 * i + 1] + (tx / l) * u + (tz / l) * w;
      const c = r.unite();
      y = F[3 * i + 2] + (c < 0.5 ? r.unite() * 1.6 : c < 0.6 ? 1.5 : c < 0.7 ? 1.4999999999999998 : c < 0.8 ? 3.999999999 : c < 0.9 ? 4 : r.entre(-6, 6));
    } else if (mode < 0.88) {
      x = r.entre(-1000, 1000); y = r.entre(-15, 15); z = r.entre(-1000, 1000);
    } else if (mode < 0.94) {
      x = F[3 * i]; z = F[3 * i + 1]; y = F[3 * i + 2];
    } else if (mode < 0.97) {
      x = f32(F[3 * i] + r.entre(-20, 20)); z = f32(F[3 * i + 1] + r.entre(-20, 20)); y = f32(F[3 * i + 2] + r.unite() * 2);
    } else {
      [x, y, z] = [r.choix([NaN, Infinity, -Infinity, 1e300, -1e300, 0]), r.entre(-1, 1), r.choix([NaN, Infinity, 1e13, 0, -1e13])];
      if (r.unite() < 0.5) [x, z] = [z, x];
    }
    const code = X.sand_surface(poignees[k], x, y, z);
    comptes[code]++;
    surfaces.push(k, x, y, z, code);
  }
  // une pièce inconnue
  for (const k of [-1, 9999]) surfaces.push(k, 1, 2, 3, X.sand_surface(k, 1, 2, 3));
  ecrire('sable_surface.f64', surfaces);

  // le filtre des commandes
  const controles = [];
  const vitesses = [0, 11.999999999999998, 12, 12.000000000000002, 30, -3, NaN, Infinity, 1e300];
  for (const code of [0, 1, 2]) {
    for (let frames = 0; frames < 3 * 20; frames++) for (const v of vitesses) controles.push(code, frames, v, X.sand_controls(code, frames, v));
  }
  for (let t = 0; t < n / 20; t++) {
    const code = r.entier(3);
    const frames = r.choix([r.entier(20), r.entier(1e7), r.entre(0, 1e6), -r.entier(1000), NaN, 1e15, 7.5]);
    const v = r.choix([r.unite() * 60, 12, r.entre(-5, 80), NaN, Infinity]);
    controles.push(code, frames, v, X.sand_controls(code, frames, v));
  }
  ecrire('sable_controles.f64', controles);
  return { pieces: pieces.length, surfaces: surfaces.length / 5, route: comptes[0], sable: comptes[1], herbe: comptes[2], controles: controles.length / 4 };
}
