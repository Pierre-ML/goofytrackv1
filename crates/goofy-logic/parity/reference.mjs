// Les références de la parité natif / wasm : joue des scénarios déterministes sur goofy_logic.wasm (le wasm du jeu, avec les
// `Math.*` du moteur JavaScript qui exécute ce script) et écrit les entrées et les sorties dans
// target/goofy-logic-parite/*.f64 (des f64 en little-endian, enregistrements de largeur fixe : voir chaque ref-*.mjs).
// `cargo test -p goofy-logic --test parite_native` relit ces fichiers, rappelle les mêmes fonctions en natif et exige
// l'égalité bit à bit.
//
//   cargo build -p goofy-logic --release --target wasm32-unknown-unknown
//   node crates/goofy-logic/parity/reference.mjs            (PARITE_N=1000000 par défaut ; PARITE_N=100000 pour aller vite)
import { chargerWasm, dossierSortie } from './outils.mjs';
import { ecrireMaths } from './maths.mjs';
import { ecrireSable } from './ref-sable.mjs';
import { ecrireEndurance } from './ref-endurance.mjs';
import { ecrireBoite } from './ref-boite.mjs';
import { ecrireCollisions } from './ref-collisions.mjs';

const n = Number(process.env.PARITE_N ?? 1000000);
const wasm = await chargerWasm();
const t0 = Date.now();
const trace = (nom, resume) => console.log(`${nom} : ${JSON.stringify(resume)} (${((Date.now() - t0) / 1000).toFixed(1)} s)`);

ecrireMaths(n);
trace('maths', { valeurs_par_fonction: n });
trace('sable', ecrireSable(wasm, n));
trace('endurance', ecrireEndurance(wasm, n));
trace('boite', ecrireBoite(wasm, n));
trace('collisions', ecrireCollisions(wasm, n));
console.log(`références écrites dans ${dossierSortie}`);
