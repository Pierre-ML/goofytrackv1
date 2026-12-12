// Endurance : réglages, filtre des commandes, vitesse, carburant, usure, plein, limite des stands et limites de la physique,
// sur des milliers d'entrées (valeurs limites comprises), jouées sur le wasm du jeu. Un fichier par fonction, des
// enregistrements de largeur fixe : les entrées puis la sortie (voir tests/parite_native.rs).
//   endurance_reglages.f64 [reservoir, moteur, pneus, o0..o4]            (8)
//   endurance_controles.f64 [haut, droite, bas, gauche, frames, vitesse, gaz, direction, frein, vmax, sortie]   (11)
//   endurance_vitesse.f64  [deplacement, sortie]                          (2)
//   endurance_carburant.f64 [carburant, gaz, consommation, dt, sortie]    (5)
//   endurance_usure.f64    [usure, metres, kmh, bas, gauche, droite, dt, mult, sortie]   (9)
//   endurance_plein.f64    [carburant, reservoir, dt, sortie]             (4)
//   endurance_limite.f64   [kmh, sortie]                                  (2)
//   endurance_limites.f64  [vide, retenue, usure, gaz, fatigue, o0..o3]   (9)
import { Alea, ecrire, scalaire } from './outils.mjs';

export function ecrireEndurance({ X, f64 }, n) {
  const r = new Alea(0xe4d0a001);
  const m = Math.max(2000, Math.floor(n / 10));
  const bit = () => r.entier(2);
  const nombre = (echelle) => r.choix([scalaire(r, echelle), r.entre(0, echelle), r.entre(-echelle, echelle), 0, echelle, NaN, Infinity, -Infinity, 1e-300]);
  const sortieTampon = X.alloc_f64(5);

  const reglages = [];
  for (let i = 0; i < m / 2; i++) {
    const [a, b, c] = i < 121 ? [Math.floor(i / 11), i % 11, Math.floor(i / 5) % 11] : [r.choix([r.entier(11), r.entre(0, 10), nombre(12)]), r.choix([r.entier(11), r.entre(0, 10), nombre(12)]), r.choix([r.entier(11), r.entre(0, 10), nombre(12)])];
    X.endurance_setup_params(a, b, c, sortieTampon);
    reglages.push(a, b, c, ...f64(sortieTampon, 5));
  }
  ecrire('endurance_reglages.f64', reglages);

  const controles = [];
  for (let i = 0; i < m; i++) {
    const haut = bit(), droite = bit(), bas = bit(), gauche = bit();
    const frames = r.choix([r.entier(40), r.entier(1e7), r.entre(0, 1e6), NaN, -r.entier(100), 1e15, 19.5, 20]);
    const vitesse = r.choix([r.entre(0, 90), 0, 4.999999999999999, 5, 5.000000000000001, r.entre(-3, 3), NaN, Infinity]);
    const gaz = r.choix([r.unite(), 0, 1, 0.3, 0.5, 0.86, 0.35, 1.2, -0.1, NaN]);
    const direction = r.choix([r.unite(), 0, 1, 0.65, 0.975, 1.2, NaN]);
    const frein = r.choix([r.unite(), 0, 1, 0.55, 0.5, NaN]);
    const vmax = r.choix([0, 0, r.entre(0, 50), 0.5 / 3.6, 60 / 3.6, 10, -4, NaN, Infinity]);
    controles.push(haut, droite, bas, gauche, frames, vitesse, gaz, direction, frein, vmax, X.endurance_controls(haut, droite, bas, gauche, frames, vitesse, gaz, direction, frein, vmax));
  }
  ecrire('endurance_controles.f64', controles);

  const vitesse = [], carburant = [], usure = [], plein = [], limite = [], limites = [];
  for (let i = 0; i < m; i++) {
    const d = r.choix([r.entre(0, 1.2), 0, 1, 0.999999999999, NaN, Infinity, -Infinity, r.entre(-5, 5), 1e-9, 0.0166]);
    vitesse.push(d, X.endurance_speed(d));

    const fuel = r.choix([r.entre(0, 100), 0, 45, 80, 0.005, NaN, 1e-12]);
    const cons = r.choix([r.entre(0.5, 1.3), 1, 0.8, 1.3, 0]);
    const dt = r.choix([r.entre(0, 2000), 1, 16, 1000, 0, 2000, NaN]);
    const gaz = bit();
    carburant.push(fuel, gaz, cons, dt, X.endurance_fuel_burn(fuel, gaz, cons, dt));

    const wear = r.choix([r.entre(0, 1), 0, 1, 0.9999, NaN]);
    const metres = r.choix([r.entre(0, 30), 0, 20, 19.999999999999996, r.entre(0, 1), r.entre(0, 1000), NaN, Infinity]);
    const kmh = r.choix([r.entre(0, 350), 0, 60, 60.000000000000014, 120, 120.00000000000003, 300, NaN, -50]);
    const bas = bit(), gauche = bit(), droite = bit();
    const mult = r.choix([r.entre(0.5, 1.3), 1.2, 0.93, 0, 1]);
    usure.push(wear, metres, kmh, bas, gauche, droite, dt, mult, X.endurance_tyre_wear(wear, metres, kmh, bas, gauche, droite, dt, mult));

    const reservoir = r.choix([r.entre(40, 120), 45, 80, 52, 0]);
    plein.push(fuel, reservoir, dt, X.endurance_refuel(fuel, reservoir, dt));

    const k = r.choix([r.entre(0, 200), 100, 100.5, 100.50000000000001, 99.99999999999999, NaN, Infinity, 0]);
    limite.push(k, X.endurance_over_limit(k));

    const vide = bit(), retenue = bit(), u = r.choix([r.entre(0, 1), 0, 1, NaN]), g = r.choix([r.entre(0.86, 1.1), 0.86, 1.1, 0.3]);
    const fatigue = r.choix([r.entre(0.27, 0.45), 0.45, 0.1, 0]);
    X.endurance_limits(vide, retenue, u, g, fatigue, sortieTampon);
    limites.push(vide, retenue, u, g, fatigue, ...f64(sortieTampon, 4));
  }
  ecrire('endurance_vitesse.f64', vitesse);
  ecrire('endurance_carburant.f64', carburant);
  ecrire('endurance_usure.f64', usure);
  ecrire('endurance_plein.f64', plein);
  ecrire('endurance_limite.f64', limite);
  ecrire('endurance_limites.f64', limites);
  X.free_f64(sortieTampon, 5);
  return { reglages: reglages.length / 8, controles: controles.length / 11, autres: m };
}
