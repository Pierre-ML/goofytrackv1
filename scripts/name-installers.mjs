// Donne à l'installateur Windows un NOM FIXE, quelle que soit la version, après `tauri build`.
//
//   GoofyTrack_<version>_x64-setup.exe  ->  GoofyTrack-Setup.exe
//
// La copie va dans target/release/bundle/release, dossier vidé puis recréé à chaque fois.
// Nom stable = lien de téléchargement direct stable (releases/latest/download/GoofyTrack-Setup.exe).
// Les mises à jour de l'app passent, elles, par le plugin updater de Tauri (latest.json).
//
// Variables d'environnement facultatives :
//   GOOFY_BUNDLE_DIR  dossier contenant le setup versionné (défaut : target/release/bundle/nsis)
//   CARGO_TARGET_DIR  dossier target de Cargo, s'il est absolu (défaut : target à la racine du dépôt)
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const log = (m) => console.log(`[name-installers] ${m}`);
const fail = (m) => { console.error(`[name-installers] ERREUR : ${m}`); process.exit(1); };
const isFile = (p) => { try { return fs.statSync(p).isFile(); } catch { return false; } };

// Hors Windows, il n'y a pas de setup NSIS : rien à faire (sauf dossier forcé).
if (process.platform !== 'win32' && !process.env.GOOFY_BUNDLE_DIR) {
  log('Pas de setup NSIS hors Windows : rien à faire.');
  process.exit(0);
}

// 1. Version (package.json, seule source) et nom du produit
let version, productName;
try {
  version = JSON.parse(fs.readFileSync(path.join(root, 'package.json'), 'utf8')).version;
  productName = JSON.parse(fs.readFileSync(path.join(root, 'src-tauri', 'tauri.conf.json'), 'utf8')).productName;
} catch (e) {
  fail(`lecture de package.json ou de src-tauri/tauri.conf.json impossible (${e.message}).`);
}
if (!version || !productName) fail('"version" ou "productName" introuvable.');
log(`${productName} ${version}`);

// 2. Dossiers
const targetDir = process.env.CARGO_TARGET_DIR && path.isAbsolute(process.env.CARGO_TARGET_DIR)
  ? process.env.CARGO_TARGET_DIR
  : path.join(root, 'target');
const bundleDir = path.resolve(process.env.GOOFY_BUNDLE_DIR || path.join(targetDir, 'release', 'bundle', 'nsis'));
const outDir = path.join(path.dirname(bundleDir), 'release');

// 3. Fichier source
const src = path.join(bundleDir, `${productName}_${version}_x64-setup.exe`);
if (!isFile(src)) {
  fail(`installateur introuvable :\n  ${src}\n  Lancez d'abord « npm run desktop:build » sous Windows.`);
}

// 4. Dossier de sortie vidé puis recréé, copie sous le nom fixe
fs.rmSync(outDir, { recursive: true, force: true });
fs.mkdirSync(outDir, { recursive: true });
const to = path.join(outDir, 'GoofyTrack-Setup.exe');
fs.copyFileSync(src, to);
const size = fs.statSync(to).size;
if (size === 0) fail(`${to} est vide.`);
log(`${path.basename(src)} -> ${to} (${(size / 1024 / 1024).toFixed(1)} Mo)`);
log('Terminé.');
