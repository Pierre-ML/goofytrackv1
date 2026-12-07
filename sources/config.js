// Settings of the build. The game is built into app/public/game/: the Tauri app (app/) copies it as it is and serves it
// at /game/index.html. The code of the mod, its base game files and its tools are all in sources/.
const path = require('path');

const ROOT = path.join(__dirname, '..');                     // the repository: app/ (the Tauri app), sources/
module.exports = {
  ROOT,
  APP: path.join(ROOT, 'app', 'public', 'game'),              // the built game, from GAME_FILES and the mod (never committed)
  GAME_FILES: path.join(__dirname, 'game'),                   // the game's base files, before the mod's changes (committed)
  ORIGINALS: path.join(__dirname, 'original'),                // copies of the base files the build transforms (build cache, never committed)
  SUPPORTED_VERSION: '0.6.3',                                 // the PolyTrack version GAME_FILES come from (the code patches target it)
  EDITOR_CHUNK: '112.bundle.js',                              // the game's editor, loaded on demand (patched for the Riviera environment)
  GARAGE_CHUNK: '604.bundle.js',                              // the garage, loaded on demand (patched for the liveries, apex-livery.js)
  MOD_NAME: 'GoofyTrack',                                     // shown on the home screen, with the version
  MOD_VERSION: '2.30',                                        // home screen badge, menu footer, build fingerprint
  // The GitHub repository whose releases the app installs (tauri-plugin-updater) and the game checks at launch (apex-update.js)
  GITHUB_REPO: 'galmichedany7-jpg/goofytrackv1',
  // Our matchmaking server (server/), in place of the PolyTrack one. GOOFY_SERVER overrides it, e.g. for a local test.
  SERVER_URL: process.env.GOOFY_SERVER || 'https://goofytrack.onrender.com/',
};
