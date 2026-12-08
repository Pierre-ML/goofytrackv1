// Usage : node scripts/set-version.mjs 2.31.0
// Écrit la version dans package.json, seule source de vérité (tauri.conf.json lit ../package.json, goofy-build aussi),
// et la recopie dans package-lock.json (la CI vérifie que les deux concordent).
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const version = process.argv[2];
if (!version || !/^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$/.test(version)) {
  console.error('Usage : node scripts/set-version.mjs <X.Y.Z>');
  process.exit(1);
}

const path = name => fileURLToPath(new URL('../' + name, import.meta.url));
const read = name => JSON.parse(readFileSync(path(name), 'utf8'));
const write = (name, json) => writeFileSync(path(name), JSON.stringify(json, null, 2) + '\n');

const pkg = read('package.json');
const old = pkg.version;
pkg.version = version;
write('package.json', pkg);

if (existsSync(path('package-lock.json'))) {
  const lock = read('package-lock.json');
  lock.version = version;
  if (lock.packages && lock.packages['']) lock.packages[''].version = version;
  write('package-lock.json', lock);
}
console.log(`Version : ${old} -> ${version}`);
