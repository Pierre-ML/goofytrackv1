// Collisions entre voitures : les obstacles du worker de physique (suites d'événements : création, message, désarmement, sonde,
// réponse) et la pose des voitures distantes (direction, distance, vitesse et rotation, horloge, avance, pose). Jouées sur
// le wasm du jeu ; les entrées et les sorties sont écrites telles quelles.
//
//   collisions_obstacles.f64 : des enregistrements de 33 nombres
//     [scénario, événement, a0..a9, retour, s0..s3, bloc (16)]
//     événement 0 nouveau  (a0 vx, a1 vz)
//     événement 1 mise à jour (a0 x, a1 y, a2 z, a3 fx, a4 fz, a5 vx, a6 vz, a7 rotation)
//     événement 2 désarmer
//     événement 3 sonde (a0..a4 : la voiture du joueur x, y, z, fx, fz) -> retour 0 à 3
//     événement 4 réponse (a0..a4 : la voiture, a5 lvx, a6 lvz, a7 avy, a8 masse inverse, a9 inertie inverse) -> retour 0 ou 1, s0..s3
//     événement 5 réglage direct d'un champ du bloc (a0 indice, a1 valeur) : pour mettre l'obstacle dans un état voulu
//   collisions_direction.f64 : [qx, qy, qz, qw, derniere fx, derniere fz, fx, fz]       (8)
//   collisions_distance.f64  : [ax, ay, az, bx, by, bz, distance]                       (7)
//   collisions_vitesse.f64   : [21 nombres de collide_velocity : entrées 0..15, sorties 15..21]
//   collisions_horloge.f64   : [décalage, maintenant, frames, nouveau décalage, avance, décalage 2, avance 2]   (7)
//   collisions_pose.f64      : [20 nombres de collide_place, avance, dt, saut, sorties 13..20 après]   (30)
import { Alea, ecrire, scalaire, quaternion, f32 } from './outils.mjs';

const HALF_WIDTH = 0.86, HALF_LENGTH = 1.97, HEIGHT = 0.9, STALE_MS = 120;
const OB_PX = 8, OB_PZ = 9, OB_CX = 10, OB_CZ = 11, OB_AGE = 12, OB_ARMED = 13, OB_SIDE = 14;

export function ecrireCollisions({ X, f64 }, n) {
  const r = new Alea(0xc0111de1);
  const bloc = X.alloc_f64(16), propre = X.alloc_f64(5), sortie = X.alloc_f64(4);
  const enr = [];
  let scenario = 0, evenements = 0;
  const comptes = { loin: 0, proche: 0, nonArme: 0, contact: 0, pousse: 0, bruit: 0 };
  const note = (ev, a, retour, s) => {
    enr.push(scenario, ev, ...a, ...new Array(10 - a.length).fill(0), retour, ...s, ...f64(bloc, 16));
    evenements++;
  };
  const NUL = [0, 0, 0, 0];

  const scenarios = Math.max(2000, Math.floor(n / 50));
  const m = Math.max(2000, Math.floor(n / 10));
  for (let s = 0; s < scenarios; s++, scenario++) {
    // la voiture du joueur : position comme la physique la donne (f32), direction d'après un quaternion ou un axe exact
    const ox = f32(r.entre(-30, 30)), oy = f32(r.entre(-2, 2)), oz = f32(r.entre(-30, 30));
    const q = quaternion(r).map(f32);
    X.collide_heading(q[0], q[1], q[2], q[3], propre + 24);
    const p = f64(propre, 5);
    p[0] = ox; p[1] = oy; p[2] = oz;
    const genre = r.entier(12);
    if (genre < 4) {
      const f = r.choix([[0, 1], [1, 0], [0, -1], [-1, 0], (() => { const a = r.entre(0, 2 * Math.PI); return [Math.sin(a), Math.cos(a)]; })()]);
      p[3] = f[0]; p[4] = f[1];
    }
    const own = [...p];
    // l'autre voiture
    const vx = scalaire(r, 40), vz = scalaire(r, 40);
    X.collide_ob_new(bloc, vx, vz);
    note(0, [vx, vz], 0, NUL);
    let fwd;
    if (genre < 4) fwd = [own[3], own[4]];
    else if (genre < 6) fwd = [-own[3], -own[4]];
    else if (genre < 8) fwd = [own[4], -own[3]];
    else { const a = r.entre(0, 2 * Math.PI); fwd = [Math.sin(a), Math.cos(a)]; }
    let x, z, spin = scalaire(r, 6), ovx = vx, ovz = vz;
    const bord = r.choix([0, 0, 0, 1, 2, -1, -2]);
    if (genre < 2 && bord !== 0) {
      // juste à la distance de contact, plus ou moins quelques ulps
      const ecart = r.choix([2 * HALF_LENGTH, 2 * HALF_WIDTH]);
      const dir = ecart === 2 * HALF_LENGTH ? [own[3], own[4]] : [own[4], -own[3]];
      let d = ecart;
      for (let i = 0; i < Math.abs(bord); i++) d = bord > 0 ? d * (1 + 2.2e-16) : d * (1 - 1.1e-16);
      x = own[0] + dir[0] * d; z = own[2] + dir[1] * d;
      ovx = 0; ovz = 0; spin = 0;
    } else if (genre === 2) { x = own[0]; z = own[2]; }
    else if (genre < 9) { x = own[0] + r.entre(-4.5, 4.5); z = own[2] + r.entre(-4.5, 4.5); }
    else { x = own[0] + r.entre(-12, 12); z = own[2] + r.entre(-12, 12); }
    const y = oy + r.choix([0, 0, HEIGHT, HEIGHT * (1 + 2.2e-16), -HEIGHT, r.entre(-1.5, 1.5), 0.89999999]);
    const miseAJour = (x, y, z, fx, fz, vx, vz, spin) => {
      X.collide_ob_update(bloc, x, y, z, fx, fz, vx, vz, spin);
      note(1, [x, y, z, fx, fz, vx, vz, spin], 0, NUL);
    };
    miseAJour(x, y, z, fwd[0], fwd[1], ovx, ovz, spin);
    // un état voulu : âge, armé, côté, réaction attendue, décalage
    const regler = (i, v) => { f64(bloc, 16)[i] = v; note(5, [i, v], 0, NUL); };
    regler(OB_AGE, r.choix([0, 0, 1, STALE_MS - 1, STALE_MS, STALE_MS + 1, r.entier(300)]));
    regler(OB_ARMED, r.entier(2));
    regler(OB_SIDE, r.choix([-1, -1, 0, 2, 4, 6]));
    regler(OB_PX, scalaire(r, 5)); regler(OB_PZ, scalaire(r, 5)); regler(OB_CX, scalaire(r, 0.5)); regler(OB_CZ, scalaire(r, 0.5));
    if (r.unite() < 0.3) miseAJour(x + r.entre(-1, 1), y, z + r.entre(-1, 1), fwd[0], fwd[1], scalaire(r, 20), scalaire(r, 20), scalaire(r, 6));
    for (let pas = 0; pas < 3; pas++) {
      f64(propre, 5).set(own);
      const code = X.collide_ob_probe(bloc, propre);
      note(3, own, code, NUL);
      comptes[['loin', 'proche', 'nonArme', 'contact'][code]]++;
      if (code === 3) {
        const F = [r.entre(-30, 30), r.entre(-30, 30), r.entre(-8, 8), r.choix([1 / 1000, 1 / 1200, 0.01]), r.choix([1 / 800, 1 / 500, 0.002])].map(f32);
        if (r.unite() < 0.2) { F[0] = 0; F[1] = 0; F[2] = 0; }
        const pousse = X.collide_ob_response(bloc, propre, F[0], F[1], F[2], F[3], F[4], sortie);
        note(4, [...own, F[0], F[1], F[2], F[3], F[4]], pousse, [...f64(sortie, 4)]);
        if (pousse) comptes.pousse++;
        if (f64(sortie, 4)[3] >= 0) comptes.bruit++;
      }
      if (r.unite() < 0.05) { X.collide_ob_disarm(bloc); note(2, [], 0, NUL); }
    }
  }
  ecrire('collisions_obstacles.f64', enr);

  // direction, distance
  const direction = [], distance = [];
  const sortieDirection = X.alloc_f64(2);
  for (let i = 0; i < m; i++) {
    const qq = quaternion(r).map(r.unite() < 0.5 ? f32 : (v => v));
    const derniere = [r.entre(-1, 1), r.entre(-1, 1)];
    f64(sortieDirection, 2).set(derniere);
    X.collide_heading(qq[0], qq[1], qq[2], qq[3], sortieDirection);
    direction.push(...qq, ...derniere, ...f64(sortieDirection, 2));
    const a = [scalaire(r, 100), scalaire(r, 100), scalaire(r, 100)];
    const b = r.unite() < 0.3 ? a.slice() : [scalaire(r, 100), scalaire(r, 100), scalaire(r, 100)];
    if (r.unite() < 0.02) a[r.entier(3)] = r.choix([NaN, Infinity, -Infinity]);
    distance.push(...a, ...b, X.collide_distance3(a[0], a[1], a[2], b[0], b[1], b[2]));
  }
  ecrire('collisions_direction.f64', direction);
  ecrire('collisions_distance.f64', distance);
  X.free_f64(sortieDirection, 2);

  // vitesse, horloge, pose
  const vitesse = [], horloge = [], pose = [];
  const ioV = X.alloc_f64(21), ioP = X.alloc_f64(20);
  for (let i = 0; i < m; i++) {
    const p1 = [scalaire(r, 300), scalaire(r, 20), scalaire(r, 300)], q1 = quaternion(r);
    const proche = r.unite() < 0.3;
    const p2 = proche ? [p1[0] + r.entre(-1, 1), p1[1], p1[2] + r.entre(-1, 1)] : [scalaire(r, 300), scalaire(r, 20), scalaire(r, 300)];
    const q2 = r.unite() < 0.2 ? q1.slice() : quaternion(r);
    const dt = r.choix([0.001, 0.05, 0.1, r.entre(0.001, 2), 1e-9, 0, NaN]);
    const io = f64(ioV, 21);
    io.set([...p1, ...q1, ...p2, ...q2, dt, 0, 0, 0, 0, 0, 0]);
    X.collide_velocity(ioV);
    vitesse.push(...io);

    const decalage = r.choix([Infinity, scalaire(r, 1e5)]), maintenant = r.entre(0, 1e6), frames = r.entier(3e5);
    const off2 = maintenant - frames - r.entre(-400, 400);
    horloge.push(decalage, maintenant, frames, X.collide_offset(decalage, maintenant, frames), X.collide_ahead(maintenant, decalage, frames), off2, X.collide_ahead(maintenant, off2, frames));

    const v = [io[15], io[16], io[17]], w = r.unite() < 0.2 ? [0, 0, 0] : [io[18], io[19], io[20]];
    let montree = [scalaire(r, 300), scalaire(r, 20), scalaire(r, 300), ...quaternion(r)];
    if (r.unite() < 0.3) montree = [p2[0] + r.entre(-1, 1), p2[1], p2[2] + r.entre(-1, 1), ...q2];
    const saut = r.unite() < 0.3 ? 1 : 0;
    const avance = r.choix([0, r.entre(0, 0.25), 0.25, 0.05]);
    const dti = r.choix([1 / 60, 0.016, r.entre(0, 0.1), 0, 1e-7]);
    const ip = f64(ioP, 20);
    ip.set([...p2, ...q2, ...v, ...w, ...montree]);
    const entree = [...ip];
    X.collide_place(ioP, avance, dti, saut);
    pose.push(...entree, avance, dti, saut, ...f64(ioP, 20).slice(13, 20));
  }
  ecrire('collisions_vitesse.f64', vitesse);
  ecrire('collisions_horloge.f64', horloge);
  ecrire('collisions_pose.f64', pose);
  X.free_f64(ioV, 21); X.free_f64(ioP, 20); X.free_f64(bloc, 16); X.free_f64(propre, 5); X.free_f64(sortie, 4);
  return { scenarios, evenements, ...comptes, poses: pose.length / 30 };
}
