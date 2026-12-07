// Builds GoofyTrack: the game goes to app/public/game/, which the Tauri app (app/) copies and serves at /game/index.html.
//
//   node sources/build.js                  then: cd app && npm run tauri dev
//
// Everything the game is made of is in this folder: its base files (game/, from PolyTrack 0.6.3, distributed with
// Kodub's agreement) and the mod. Every run rebuilds the modified files from game/, so it is safe to run again after
// editing the code. It also keeps the version of app/package.json equal to MOD_VERSION.
const fs = require('fs');
const path = require('path');
const { execFileSync } = require('child_process');

const { ROOT, APP, GAME_FILES, ORIGINALS, MOD_NAME, MOD_VERSION, SERVER_URL, EDITOR_CHUNK, GARAGE_CHUNK, GITHUB_REPO } = require('./config');

// An old install (Electron: resources/app, GoofyTrack.exe or GoofyTrack.app next to this folder) whose old updater has
// just downloaded this code and runs the build: GoofyTrack is now a Tauri app, to install from the releases.
// GOOFYTRACK_FORCE_BUILD=1 skips this check.
const RELEASES = `https://github.com/${GITHUB_REPO}/releases/latest`;
if (!process.env.GOOFYTRACK_FORCE_BUILD && ['resources/app', 'GoofyTrack.exe', 'GoofyTrack.app'].some(f => fs.existsSync(path.join(ROOT, f)))) {
  console.log('\nGoofyTrack passe à Tauri : cette installation (Electron) ne se met plus à jour ici.');
  console.log('Installez la nouvelle version depuis la page des releases :');
  console.log('  ' + RELEASES + '\n');
  try {
    if (process.platform === 'win32') execFileSync('cmd', ['/c', 'start', '', RELEASES], { stdio: 'ignore' });
    else execFileSync(process.platform === 'darwin' ? 'open' : 'xdg-open', [RELEASES], { stdio: 'ignore' });
  } catch { /* no browser: the address is above */ }
  process.exit(0);
}

// 1. The game's base files, copied over app/public/game (the mod's files already there are kept, then rebuilt below).
fs.mkdirSync(APP, { recursive: true });
for (const old of [path.join(APP, 'lib', 'polytrack_physics.js'), path.join(APP, 'polytrack_physics.wasm')]) fs.rmSync(old, { force: true });
fs.cpSync(GAME_FILES, APP, { recursive: true, force: true });

// The app's version follows the mod's ('2.30' -> '2.30.0'): the tag of a release is v + this
const appPackage = path.join(ROOT, 'app', 'package.json');
if (fs.existsSync(appPackage)) {
  const semver = MOD_VERSION.split('.').concat(['0', '0']).slice(0, 3).join('.');
  const text = fs.readFileSync(appPackage, 'utf8');
  const json = JSON.parse(text);
  if (json.version !== semver) {
    json.version = semver;
    fs.writeFileSync(appPackage, JSON.stringify(json, null, 2) + (text.endsWith('\n') ? '\n' : ''));
    console.log(`app/package.json: version ${semver}`);
  }
}

// 2. Copies of the files the build transforms
fs.mkdirSync(ORIGINALS, { recursive: true });
for (const [inner, name] of [['models/car.glb', 'car.glb'], ['main.bundle.js', 'main.bundle.js'], ['simulation_worker.bundle.js', 'simulation_worker.bundle.js'], [EDITOR_CHUNK, EDITOR_CHUNK], [GARAGE_CHUNK, GARAGE_CHUNK], ['index.html', 'index.html']])
  fs.copyFileSync(path.join(GAME_FILES, inner), path.join(ORIGINALS, name));

// 3. Build
const run = script => process.stdout.write(execFileSync(process.execPath, [path.join(__dirname, script)], { encoding: 'utf8', env: process.env }));
run('build_car.js');
run('build_patterns.js');
run('patch_bundle.js');

// The mod's scripts, loaded before the game in this order (the game calls into them from the hooks of patch_bundle.js)
// (the account first: it watches the storage from the start)
const MOD_SCRIPTS = ['apex-account.js', 'apex-gfx.js', 'apex-hud.js', 'apex-records.js', 'apex-monaco.js', 'apex-town.js', 'apex-scenery.js', 'apex-collide.js', 'apex-show.js', 'apex-spectate.js', 'apex-endurance.js', 'apex-room.js', 'apex-tournament.js', 'apex-lobby.js', 'apex-notes.js', 'apex-update.js', 'apex-rarity.js', 'apex-livery.js', 'apex-gearbox.js', 'apex-rankings.js', 'apex-economy.js', 'apex-music.js', 'apex-home.js', 'apex-screens.js'];
for (const file of MOD_SCRIPTS) fs.copyFileSync(path.join(__dirname, file), path.join(APP, file));
// The account keeps its save on our server, whose address it is handed in front of its script, with the mod's
// tracks (the profile card counts the circuits finished and asks the server for their boards; the P1 badges
// draw their outline, track_outlines.js), and the game's own official tracks, read from its code (the card counts
// the official tracks finished)
// (with the community tracks, listed with them since 2.17: patch_bundle.js)
const gameTracks = [...fs.readFileSync(path.join(ORIGINALS, 'main.bundle.js'), 'utf8').matchAll(/\{id:"([0-9a-f]{64})",(?:trackMetadata:\{name:"[^"]+",author:"Kodub"|group:"[^"]+",trackMetadata:\{name:"[^"]+",author:)/g)].map(m => m[1]);
if (gameTracks.length === 0) throw new Error('main.bundle.js: the official tracks were not found');
// The server draws the Track of the Week among the same tracks (server/weekly.js): their ids, rewritten only when
// they change (the file is committed, and the update script pulls over it)
const weeklyFile = path.join(__dirname, 'server', 'official_tracks.json');
const weeklyTracks = [...gameTracks, ...require('./tracks').map(t => t.id)];
let weeklyKept = null;
try { weeklyKept = JSON.parse(fs.readFileSync(weeklyFile, 'utf8')); } catch {}
if (JSON.stringify(weeklyKept) !== JSON.stringify(weeklyTracks)) fs.writeFileSync(weeklyFile, JSON.stringify(weeklyTracks, null, 1) + '\n');
// The mod's own circuits among them: the ones whose records pay coins and give the podium badges (server/records.js)
const modFile = path.join(__dirname, 'server', 'mod_tracks.json');
const modTracks = require('./tracks').map(t => t.id);
let modKept = null;
try { modKept = JSON.parse(fs.readFileSync(modFile, 'utf8')); } catch {}
if (JSON.stringify(modKept) !== JSON.stringify(modTracks)) fs.writeFileSync(modFile, JSON.stringify(modTracks, null, 1) + '\n');
// The garage's items and their rarities (apex-rarity.js), for the crates the server draws (server/economy.js, 2.27): the
// script run with a stand-in page, written like the tracks only when they change
const rarityPage = { window: {}, navigator: { language: 'fr' }, document: { createElement: () => ({}), head: { appendChild() {} } } };
require('vm').runInNewContext(fs.readFileSync(path.join(__dirname, 'apex-rarity.js'), 'utf8'), rarityPage);
const catalogue = rarityPage.window.ApexRarity.catalogue().map(({ id, rarity, unlock, reward }) => ({ id, rarity, unlock, reward }));
const catalogueFile = path.join(__dirname, 'server', 'catalogue.json');
let catalogueKept = null;
try { catalogueKept = fs.readFileSync(catalogueFile, 'utf8'); } catch {}
const catalogueText = '[\n' + catalogue.map(i => ' ' + JSON.stringify(i)).join(',\n') + '\n]\n';
if (catalogueKept !== catalogueText) fs.writeFileSync(catalogueFile, catalogueText);
fs.writeFileSync(path.join(APP, 'apex-account.js'), 'window.GOOFY_SERVER = ' + JSON.stringify(SERVER_URL) + ';\n'
  + 'window.GOOFY_GAME_TRACKS = ' + JSON.stringify(gameTracks) + ';\n'
  + 'window.GOOFY_MOD_TRACKS = ' + JSON.stringify(require('./tracks').map(t => ({ id: t.id, name: t.name, author: t.author, outline: require('./track_outlines').outline(t) }))) + ';\n'
  + fs.readFileSync(path.join(__dirname, 'apex-account.js'), 'utf8'));
// The physics worker slows the cars down in the gravel traps and, a little, on the grass (apex-sand.js): the traps of each
// circuit and where its barriers stand, in front of its script
const sandData = {};
for (const [key, c] of Object.entries(require('./tools/circuits'))) {
  if (c.stunt) continue;
  const data = JSON.parse(fs.readFileSync(path.join(__dirname, 'tracks', key, key + '.json'), 'utf8'));
  if (!data.sand || data.sand.length === 0) continue;
  sandData[c.ids.road] = { fine: data.fine.flatMap(p => [p[0], p[1], p[2]]), half: data.fine.flatMap(p => [p[3], p[4]]), sand: data.sand, edge: data.fine[0].length > 5 ? data.fine.flatMap(p => [p[5], p[6]]) : null };
  if (c.openRoad) sandData[c.openRoad] = sandData[c.ids.road];   // the same road, pit lane open (endurance races)
}
fs.writeFileSync(path.join(APP, 'apex-sand.js'), 'self.APEX_SAND = ' + JSON.stringify(sandData) + ';\n' + fs.readFileSync(path.join(__dirname, 'apex-sand.js'), 'utf8'));
// The room list asks the server for the rooms of this very build: the one the patched game connects with
const buildQuery = /multiplayer\/join(\?mod=[^"]+)"/.exec(fs.readFileSync(path.join(APP, 'main.bundle.js'), 'utf8'))[1];
fs.writeFileSync(path.join(APP, 'apex-lobby.js'), 'window.GOOFY_ROOMS = ' + JSON.stringify(SERVER_URL + 'rooms' + buildQuery) + ';\n' + fs.readFileSync(path.join(__dirname, 'apex-lobby.js'), 'utf8'));
// The patch notes button shows PATCHNOTES.md, handed to it in front of its script
fs.writeFileSync(path.join(APP, 'apex-notes.js'), 'window.GOOFY_PATCHNOTES = ' + JSON.stringify(fs.readFileSync(path.join(__dirname, 'PATCHNOTES.md'), 'utf8')) + ';\n' + fs.readFileSync(path.join(__dirname, 'apex-notes.js'), 'utf8'));
// The update popup compares this build's version with the latest release of the repository, handed to it in front of its script
fs.writeFileSync(path.join(APP, 'apex-update.js'), 'window.GOOFY_VERSION = ' + JSON.stringify(MOD_VERSION) + ';\nwindow.GOOFY_REPO = ' + JSON.stringify(GITHUB_REPO) + ';\n' + fs.readFileSync(path.join(__dirname, 'apex-update.js'), 'utf8'));
// The theme reads the version from a CSS variable (home screen badge)
fs.writeFileSync(path.join(APP, 'apex-theme.css'), `html:root { --apx-version: "VERSION ${MOD_VERSION}"; }\n` + fs.readFileSync(path.join(__dirname, 'apex-theme.css'), 'utf8').replace(/^\uFEFF/, ''));
fs.copyFileSync(path.join(__dirname, 'goofytrack-logo.svg'), path.join(APP, 'images', 'logo.svg'));
fs.copyFileSync(path.join(__dirname, 'audio', 'goofytrack_music.mp3'), path.join(APP, 'audio', 'goofytrack_music.mp3'));   // "Vroum Vroum" by Teknah
fs.copyFileSync(path.join(__dirname, 'audio', 'goofytrack_waiting.mp3'), path.join(APP, 'audio', 'goofytrack_waiting.mp3'));   // "WAITING" by Teknah (track selection menu)
fs.copyFileSync(path.join(__dirname, 'audio', 'goofytrack_garage.mp3'), path.join(APP, 'audio', 'goofytrack_garage.mp3'));   // "SPACING OUT" by Teknah (garage, car customization)
fs.copyFileSync(path.join(__dirname, 'audio', 'goofytrack_results.mp3'), path.join(APP, 'audio', 'goofytrack_results.mp3'));   // "RÉSULTATS" by Teknah (results, podium)
fs.copyFileSync(path.join(__dirname, 'audio', 'goofytrack_galactiv.mp3'), path.join(APP, 'audio', 'goofytrack_galactiv.mp3'));   // "GALACTIV" by Teknah (the menus, in turn with "Vroum Vroum")
fs.copyFileSync(path.join(__dirname, 'audio', 'goofytrack_shop.mp3'), path.join(APP, 'audio', 'goofytrack_shop.mp3'));   // "EMPTY" by Teknah (the Boutique)
fs.copyFileSync(path.join(__dirname, 'images', 'goofytrack_ost_cover.png'), path.join(APP, 'images', 'goofytrack_ost_cover.png'));   // the soundtrack's cover (apex-music.js, "Now playing")
fs.copyFileSync(path.join(__dirname, 'audio', 'engine_mp4_7a.wav'), path.join(APP, 'audio', 'engine_mp4_7a.wav'));   // the MP4/7A body's V12 (tools/make_engine_sound.js)
fs.copyFileSync(path.join(__dirname, 'audio', 'engine_r26.wav'), path.join(APP, 'audio', 'engine_r26.wav'));   // the R26 body's V8 (tools/make_engine_sound.js)
fs.copyFileSync(path.join(__dirname, 'audio', 'engine_laguna.wav'), path.join(APP, 'audio', 'engine_laguna.wav'));   // the Laguna's V6 dCi (tools/make_engine_sound.js)
fs.copyFileSync(path.join(__dirname, 'audio', 'engine_calibra.wav'), path.join(APP, 'audio', 'engine_calibra.wav'));   // the Calibra's 2.0 16V (tools/make_engine_sound.js)
for (const icon of ['riviera.svg', 'riviera_colored.svg']) fs.copyFileSync(path.join(__dirname, 'images', icon), path.join(APP, 'images', icon));   // Riviera environment
fs.copyFileSync(path.join(__dirname, 'images', 'wing.svg'), path.join(APP, 'images', 'wing.svg'));   // the garage's Wing tab
fs.copyFileSync(path.join(__dirname, 'images', 'body.svg'), path.join(APP, 'images', 'body.svg'));   // the garage's Body tab
fs.copyFileSync(path.join(__dirname, 'images', 'crate_stands.jpg'), path.join(APP, 'images', 'crate_stands.jpg'));   // the crates' scene: the Monaco GP pits (apex-economy.js)
// App icon: the web manifest's .svg
fs.copyFileSync(path.join(__dirname, 'images', 'goofytrack_icon.svg'), path.join(APP, 'images', 'icons', 'icon.svg'));
for (const track of require('./tracks')) {
  fs.copyFileSync(path.join(__dirname, 'tracks', track.file), path.join(APP, 'tracks', 'official', track.file));
  fs.copyFileSync(path.join(__dirname, 'tracks', track.thumbnail), path.join(APP, 'tracks', 'official', 'thumbnails', track.thumbnail));
}
// Monaco: its track parts go with the game's models; its centreline, from which apex-monaco.js builds the town
fs.copyFileSync(path.join(__dirname, 'tracks', 'monaco', 'monaco.glb'), path.join(APP, 'models', 'monaco.glb'));
fs.copyFileSync(path.join(__dirname, 'tracks', 'monaco', 'monaco.json'), path.join(APP, 'tracks', 'monaco.json'));
// The circuits built from real maps (tools/circuits.js): the same, with the map of the place in their json (apex-town.js draws it)
for (const key of Object.keys(require('./tools/circuits'))) {
  fs.copyFileSync(path.join(__dirname, 'tracks', key, key + '.glb'), path.join(APP, 'models', key + '.glb'));
  fs.copyFileSync(path.join(__dirname, 'tracks', key, key + '.json'), path.join(APP, 'tracks', key + '.json'));
}
fs.rmSync(path.join(APP, 'apex-montbeliard.js'), { force: true });   // scenery script of 2.8
for (const old of ['monaco_decor.bin', 'monaco_decor.jpg']) fs.rmSync(path.join(APP, 'tracks', old), { force: true });   // scenery of 2.3 and 2.4
const mainScript = '<script defer="defer" src="main.bundle.js">';
let html = fs.readFileSync(path.join(ORIGINALS, 'index.html'), 'utf8');
if (!html.includes(mainScript) || !html.includes('<head>') || !html.includes('</head>')) throw new Error('index.html does not look like the supported game version');
// wake the GoofyTrack server as the game starts: a free host can take ~30 s to come out of sleep
const wake = '<script>fetch(' + JSON.stringify(SERVER_URL + 'health') + ').catch(()=>{})</script>';
// <title>: the window's name
html = html.replace('<head>', `<head><title>${MOD_NAME}</title>`).replace(mainScript, wake + MOD_SCRIPTS.map(file => `<script defer="defer" src="${file}"></script>`).join('') + mainScript).replace('</head>', '<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin/><link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Barlow:wght@400;500;600;700;800&family=Barlow+Condensed:wght@500;600;700;800&display=swap"/><link rel="stylesheet" href="apex-theme.css"/></head>');
// the GoofyGames card, the page's first paint (apex-splash.html)
if (!html.includes('<body>')) throw new Error('index.html has no <body>');
html = html.replace('<body>', () => '<body>' + fs.readFileSync(path.join(__dirname, 'apex-splash.html'), 'utf8').replace(/^<!--[\s\S]*?-->\s*/, ''));
fs.writeFileSync(path.join(APP, 'index.html'), html);
console.log(`${MOD_NAME} ${MOD_VERSION} installed: apex-theme.css, ${MOD_SCRIPTS.join(', ')}, goofytrack-logo.svg, goofytrack_music.mp3, goofytrack_waiting.mp3, goofytrack_garage.mp3, goofytrack_results.mp3, goofytrack_galactiv.mp3, goofytrack_shop.mp3, ` + require('./tracks').map(t => t.file).join(', '));
console.log('Done. Run: cd app && npm run tauri dev');
