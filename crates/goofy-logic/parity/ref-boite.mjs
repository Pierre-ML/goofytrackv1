// Boîte de vitesses : des centaines de boîtes (la F1, la Laguna GT, la Calibra) conduites sur des profils de vitesse
// réalistes (départ, accélération, freinage, marche arrière, vol, arrêt, tour de piste) mélangés à des entrées aberrantes
// (vitesses négatives ou NaN, horloge qui recule), appels du son et du compteur mêlés. Jouées sur le wasm du jeu.
//
// boite.f64 : des enregistrements de 23 nombres
//   [boîte, opération, rapports, kmh, gaz, freine, recule, sol, course, maintenant, retour, état (11), voyants]
//   opération : 0 création (kmh... inutilisés, rapports = la carrosserie), 1 son (gearbox_engine), 2 compteur (gearbox_hud)
//   rapports : la table passée au son (0, 3 ou 4) ; retour : 1 ou 0 du compteur (0 pour les autres)
import { Alea, ecrire } from './outils.mjs';

export function ecrireBoite({ X, f64 }, n) {
  const r = new Alea(0xb017e001);
  const enregistrements = [];
  const etat = X.alloc_f64(11);
  const boites = Math.max(40, Math.floor(n / 6000));
  for (let b = 0; b < boites; b++) {
    const carrosserie = r.choix([0, 3, 4, 1, 2, 5]);
    const rapports = carrosserie === 3 ? 3 : carrosserie === 4 ? 4 : 0;
    X.gearbox_init(etat);
    const lu = (op, args, retour) => {
      const s = f64(etat, 11);
      enregistrements.push(b, op, ...args, retour, ...s, X.gearbox_revs_lit(etat));
    };
    lu(0, [carrosserie, 0, 0, 0, 0, 0, 0, 0], 0);
    let kmh = 0, maintenant = r.entre(0, 5000), cap = 0;
    const pas = r.choix([1 / 60, 0.005, 0.01, 0.02, 0.1, 0.3]);
    const longueur = 400 + r.entier(400);
    let phase = 0, dureePhase = 0;
    for (let i = 0; i < longueur; i++) {
      if (dureePhase <= 0) { phase = r.entier(7); dureePhase = 20 + r.entier(150); cap = r.entre(0, 330); }
      dureePhase--;
      let gaz = 0, freine = 0, recule = 0, sol = 1, course = 1;
      switch (phase) {
        case 0: gaz = 1; kmh += (cap - kmh) * 0.02 + 0.3; break;           // accélère
        case 1: freine = 1; kmh = Math.max(0, kmh - 3); break;             // freine
        case 2: kmh *= 0.995; break;                                       // lâche
        case 3: gaz = 1; recule = 1; kmh = -Math.min(40, Math.abs(kmh) + 0.5); break;   // marche arrière
        case 4: gaz = r.entier(2); sol = 0; kmh += r.entre(-2, 2); break;  // en vol
        case 5: course = 0; kmh *= 0.98; break;                            // pas en course
        default: gaz = r.entier(2); freine = r.entier(2); kmh += r.entre(-6, 6); break;
      }
      if (kmh > 400) kmh = 400;
      maintenant += pas * (r.unite() < 0.03 ? r.entre(0, 5) : 1);
      let k = kmh, t = maintenant;
      const aberrant = r.unite();
      if (aberrant < 0.01) k = r.choix([NaN, Infinity, -Infinity, 1e9, -1e9, 0, -0, 5, 4.999999999999999, 3]);
      else if (aberrant < 0.02) t = maintenant - r.entre(0, 3);
      else if (aberrant < 0.025) t = r.choix([NaN, Infinity, -1, 0]);
      if (r.unite() < 0.55) {
        X.gearbox_engine(etat, rapports, k, gaz, freine, recule, sol, course, t);
        lu(1, [rapports, k, gaz, freine, recule, sol, course, t], 0);
      } else {
        const retour = X.gearbox_hud(etat, k, course && gaz && !freine ? 1 : 0, freine, course, t);
        lu(2, [rapports, k, course && gaz && !freine ? 1 : 0, freine, 0, 1, course, t], retour);
      }
    }
  }
  X.free_f64(etat, 11);
  ecrire('boite.f64', enregistrements);
  return { boites, appels: enregistrements.length / 23 };
}
