// Usage : node scripts/set-version.mjs 2.31.0
// Écrit la version dans package.json, seule source de vérité (tauri.conf.json lit ../package.json, goofy-build aussi).
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const version = process.argv[2];
if (!version || !/^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$/.test(version)) {
  console.error('Usage : node scripts/set-version.mjs <X.Y.Z>');
  process.exit(1);
}

const file = fileURLToPath(new URL('../package.json', import.meta.url));
const pkg = JSON.parse(readFileSync(file, 'utf8'));
const old = pkg.version;
pkg.version = version;
writeFileSync(file, JSON.stringify(pkg, null, 2) + '\n');
console.log(`Version : ${old} -> ${version}`);
