# Architecture de GoofyTrack

Vue d'ensemble technique, au niveau des fichiers et des modules (les noms de fonctions changent vite, pas les modules). Version décrite : 3.1.0. Guide rapide : `CLAUDE.md`.

## 1. Vue d'ensemble

GoofyTrack est un jeu de course : le moteur de PolyTrack 0.6.3 (JS) modifié par un mod, dans une app de bureau Tauri 2. Le dépôt contient trois ensembles :

- **L'app de bureau** : une fenêtre Tauri (Rust, `src-tauri/`) qui affiche d'abord le **launcher** Astro (`src/`), puis le jeu (`/game/index.html`).
- **Le jeu** : le moteur de course reste celui de PolyTrack, en JS. Ses fichiers compilés sont distribués ici avec l'accord de Kodub (`game/base/`). Les `apex-*.js` (`game/mod/`) sont les accroches du mod dans ce moteur. Le jeu construit va dans `public/game/` (jamais commité).
- **Les crates Rust du workspace** (`crates/`) : tout le code du mod autour du jeu (construction, modèles 3D, serveur, outils d'assets et de circuits).
- **Strox** (`strox/`) : le moteur physique de la voiture réécrit en Rust (reproduction du moteur d'origine, Bullet), ses outils de comparaison, une démo, et sa version WebAssembly que le jeu peut utiliser à la place du module d'origine.

Le jeu ne parle à Rust que par un `window.electron` de compatibilité (`shim/electron.js`), pour que le code du jeu reste le même qu'avec l'ancienne app Electron (jusqu'à 2.29).

## 2. Arborescence

| Chemin | Rôle |
| --- | --- |
| `src/` | Launcher Astro + Tailwind 4 |
| `src-tauri/` | App Tauri 2 (crate `goofytrack`, bibliothèque `goofytrack_lib`) |
| `crates/goofy-build` | Binaire : construit le jeu dans `public/game/` |
| `crates/goofy-logic` | Bibliothèque compilée en WebAssembly : calculs du mod (collisions, sable, endurance, boîte de vitesses, géométrie des décors) |
| `crates/goofy-models` | Bibliothèque : voiture F1 et motifs de livrée |
| `crates/goofy-server` | Binaire axum : serveur multijoueur |
| `crates/goofy-assets` | Binaire : outils d'assets (carrosseries, sons moteur, cartes de livrée, icône macOS) |
| `crates/goofy-circuits` | Binaire : outils de circuits (route, décor, relief, cartes OpenStreetMap) |
| `strox/moteur` | Bibliothèque `strox` : moteur physique de la voiture en Rust pur |
| `strox/wasm` | Bibliothèque `strox-wasm` compilée en `strox_physics.wasm` : Strox avec l'interface du module physique d'origine |
| `strox/ref` | `strox-ref` : moteur d'origine rejoué sous wasmtime, comparaisons (`comparer`, `octets`) |
| `strox/demo` | `strox-demo` : démo 3D pour conduire Strox au clavier |
| `game/` | `base/` : jeu de PolyTrack ; `mod/` : scripts `apex-*.js`, thème, écran d'accueil ; `mod/dev/` : scripts à coller dans la console du jeu |
| `assets/` | Audio, images, modèles, pistes (`tracks/`), cartes (`maps/`) |
| `scripts/` | `set-version.mjs` |
| `docs/` | Cette documentation, patch notes, captures (`images/`) |
| `.github/workflows/build.yml` | CI : installeurs Windows, macOS, Linux et release |
| `package.json` | Scripts npm et version (seule source de vérité) |
| `Cargo.toml` | Workspace Cargo (`src-tauri`, `crates/*` et `strox/*`) |
| `render.yaml` | Déploiement de `goofy-server` sur Render |

## 3. Version

`package.json` porte la version (`3.1.0`). `tauri.conf.json` la lit (`"version": "../package.json"`) et `goofy-build` aussi. Pour la changer : `npm run version:set 2.31.0` (`scripts/set-version.mjs`).

## 4. App Tauri (`src-tauri/src`)

Un dossier par module, avec `mod.rs` et, si utile, `commands.rs`. `lib.rs` ne fait que brancher les plugins (instance unique, mise à jour, processus, ouverture de liens), les modules et `generate_handler!`.

| Module | Rôle |
| --- | --- |
| `window/mod.rs` | Création de la fenêtre principale (plein écran, 1024x800 minimum 320x200), navigation autorisée (`is_app_origin` : seulement le launcher et le jeu), liens externes autorisés (`is_external_allowed` : kodub.com, opengameart, dépôt GitHub), retour de la première fenêtre au second lancement, suivi du plein écran (événement `fullscreen-change`) |
| `window/commands.rs` | `quit`, `log_message`, `set_fullscreen`, `is_fullscreen`, `open_external`, `app_args` |
| `migration/mod.rs` | Reprise des sauvegardes de l'ancienne app Electron : copie du LevelDB du profil (`GoofyTrack` ou `PolyTrack`) dans un dossier temporaire, lecture, marqueur `electron-migrated` |
| `migration/leveldb.rs` | Décodage des clés et valeurs Chromium (Latin-1 ou UTF-16LE) de l'origine `file://` |
| `migration/commands.rs` | `mark_storage_migrated` |
| `shim/mod.rs` | Construit le script d'init : `window.__GOOFY_ARGV__`, `window.__GOOFY_MIGRATION__`, puis `electron.js` |
| `shim/electron.js` | `window.electron` du jeu (quitter, plein écran, arguments, journal, retour au launcher), copie unique des sauvegardes, F11 et Alt+Entrée, `window.open` vers le navigateur |

Rien dans la migration ne doit empêcher le jeu de démarrer : toute erreur donne « pas de sauvegarde à reprendre ». Les tests sont dans les modules (`cargo test -p goofytrack`).

## 5. Launcher (`src/`)

| Fichier | Rôle |
| --- | --- |
| `layouts/Layout.astro` | `html`, titre, polices, thème (`styles/global.css`) |
| `components/Header.astro` | Logo et version installée |
| `components/PlayButton.astro` | Bouton Jouer |
| `components/UpdatePanel.astro` | Panneau « Mises à jour » (statut, progression, bouton, lien vers les releases) |
| `components/Footer.astro` | Case « Lancer directement le jeu », Plein écran, Quitter |
| `pages/index.astro` | Assemble le tout |
| `lib/client/tauri.js` | Détection de Tauri, `invoke` sûr (le launcher marche aussi dans un navigateur), actions Quitter, plein écran, liens |
| `lib/client/updater.js` | Vérification, téléchargement et installation d'une mise à jour, redémarrage |
| `lib/client/launcher.js` | Logique de la page : Jouer, lancement direct (`--play` ou case cochée), délai de 4 s sur la vérification |

Le launcher est statique (`astro build` vers `dist/`, lu par Tauri). `?update=1` met en évidence le panneau de mise à jour (le jeu y renvoie par `openLauncher`).

## 6. Crates du workspace (`crates/`)

- **`goofy-build`** (binaire) : construit le jeu dans `public/game/` à partir de `game/base/` et du mod (`apex-*.js`, pistes, audio), puis applique les modifications du moteur. Remplace les anciens `build.js`, `patch_bundle.js`, `tracks/index.js` et `track_outlines.js`. Compile aussi `goofy-logic` en `goofy_logic.wasm` (cible `wasm32-unknown-unknown`, à installer une fois avec `rustup target add wasm32-unknown-unknown`) et le copie à côté du jeu, de même que Strox (`strox-wasm` en `strox_physics.wasm`, avec sa colle `game/mod/strox.js`). Lancé par `npm run game:build`, et avant `tauri dev` et `tauri build`.
- **`goofy-logic`** (bibliothèque, compilée en WebAssembly) : les calculs de `apex-collide.js`, `apex-sand.js`, `apex-endurance.js` et `apex-gearbox.js`, portés en Rust, ainsi que la géométrie des décors (montagnes de `apex-scenery.js`, villes des circuits de cartes de `apex-town.js`, principauté de `apex-monaco.js`) : le JS ne fait plus que créer les maillages three.js à partir des tableaux du wasm. `game/mod/apex-logic.js` (chargé en premier) charge le module dans la page (en asynchrone, `ApexLogic.ready`) et dans le worker physique (en synchrone), et lui passe les `Math.*` du moteur : les résultats sont identiques au bit près à ceux de l'ancien JS (replays et records en dépendent). `parity/*.mjs` comparent le wasm à l'ancien code JS (ex. `node crates/goofy-logic/parity/sand.mjs`, après `npm run game:build`).
- **`apex-moteur.js`** (`game/mod/`, dernier script chargé) : en développement seulement (`location.hostname === "localhost"`), bouton en haut à gauche (ou F8) pour choisir le moteur physique, « Origine » (Bullet de PolyTrack) ou « Strox » (`strox/`). Il écrit la clé `localStorage` `goofytrack.moteurPhysique` (`"origine"` par défaut, ou `"strox"`) puis recharge la page ; le worker physique la lit à sa création. En mode Strox, il bloque l'envoi des temps au serveur (`leaderboard`, `invalidRecord`, `tournaments/time`).
- **`goofy-models`** (bibliothèque) : génère la voiture F1 (`car.glb`) et les motifs de livrée. Remplace les anciens `build_car.js`, `build_patterns.js` et `meshlib.js`.
- **`goofy-server`** (binaire axum) : serveur multijoueur (codes d'invitation, mise en relation), comptes, records des pistes, économie, marché et tournois, hébergé sur Render (`render.yaml`). Remplace les anciens `sources/server/*.js`. En local : `cargo run -p goofy-server` (port 8787, variable `PORT` ; données dans `GOOFY_DATA_DIR`).
- **`goofy-assets`** (binaire) : fabrique les assets du mod : `calibra` et `laguna` (carrosseries depuis un OBJ), `engine-sound` (sons moteur), `livery-map` (cartes de livrée), `icns` (icône macOS). Ex. `cargo run -p goofy-assets -- engine-sound`.
- **`goofy-circuits`** (binaire) : outils de circuits : `circuit <nom>` (route, modèle et données d'un circuit sur carte réelle), `monaco`, `stunt` (Goofy Coaster), `forest` (Forest Speedway), `osm` (réduit une extraction OpenStreetMap), `heights` (altitudes EU-DEM). Ex. `cargo run -p goofy-circuits -- circuit spa`. Écrit dans `assets/maps/` et `assets/tracks/<circuit>/`.

Les circuits `montbeliard`, `strasbourg`, `dijon` et `spa` commités sont plus anciens que les générateurs : les régénérer avec `goofy-circuits`, puis recalculer `checksums.json` dans le jeu (`game/mod/dev/circuit_track.js`).

### Strox (`strox/`)

Le moteur physique de la voiture réécrit en Rust, à partir du source de Bullet 2.82 et de mesures du moteur d'origine (le wasm d'origine n'est jamais désassemblé). Détails dans le README de chaque crate.

- **`strox/moteur`** (bibliothèque `strox`) : le moteur, std seule, déterministe, `f32` opération par opération comme l'original.
- **`strox/wasm`** (bibliothèque `strox-wasm`, `strox_physics` une fois compilée) : Strox avec la même interface que `goofytrack_physics.wasm` (`createCarModel`, `updateCarModel`, état de 227 octets…) et la logique de jeu du module d'origine (pose des pièces, points de passage, arrivée, réapparition). `goofy-build` le copie dans `public/game/` avec `game/mod/strox.js`, la colle qui le présente au worker comme le module Emscripten d'origine. Le joueur choisit le moteur par la clé `localStorage` `goofytrack.moteurPhysique` (`"strox"` ; absente ou `"origine"` : moteur d'origine) : la page crée alors le worker avec `?moteur=strox`, et le worker charge Strox au lieu de `PolyTrackPhysics()` (patchs de `patch/worker.rs`). `apex-collide.js` lit et écrit alors les vitesses du châssis dans un miroir que Strox lui expose (`stroxCorps`) au lieu de chercher le `btRigidBody` dans la mémoire de Bullet.
- **`strox/ref`** (`strox-ref`) : le moteur d'origine rejoué sous wasmtime (polysim vendu), courses de référence, `comparer` (trajectoires) et `octets` (les 227 octets de l'état, original contre `strox-wasm` en natif), `REGLAGES.md` et `APPELS.md`.
- **`strox/demo`** (`strox-demo`) : démo macroquad pour conduire Strox au clavier, avec le moteur d'origine en fantôme.

## 7. Le jeu et le mod

Le moteur de course reste celui de PolyTrack en JS : ses fichiers compilés sont distribués avec l'accord de Kodub, avec les textes renommés en GoofyTrack. Les `apex-*.js` sont les accroches du mod dans ce moteur (menus, garage, rooms, tournois, économie, comptes…). Ils sont injectés dans `public/game/` par `goofy-build`. On ne modifie pas le moteur à la main : toute modification passe par `goofy-build`. `game/mod/dev/` contient des scripts à coller dans la console du jeu (génération de fichiers de piste : `circuit_track.js`, `monaco_track.js`, `make_loop_track.js`) ; ils ne sont pas injectés dans le jeu.

## 8. Commandes

| Commande | Effet |
| --- | --- |
| `npm run dev` | Launcher seul, dans un navigateur (port 4321) |
| `npm run build` | Launcher vers `dist/` |
| `npm run check` | `astro check` |
| `npm run game:build` | `cargo run -p goofy-build --release` |
| `npm run desktop:dev` | `tauri dev` (construit le jeu, lance Astro, puis l'app) |
| `npm run desktop:build` | `tauri build` (installeurs) |
| `npm run version:set X.Y.Z` | Change la version |
| `cargo test --workspace` | Tests Rust |
| `cargo run -p goofy-server` | Serveur multijoueur en local |
| `cargo run -p goofy-circuits -- circuit spa` | Outils de circuits (`circuit`, `monaco`, `stunt`, `forest`, `osm`, `heights`) |
| `cargo run -p goofy-assets -- engine-sound` | Outils d'assets (`calibra`, `laguna`, `engine-sound`, `livery-map`, `icns`) |
| `cargo run -p strox-ref --release --bin octets -- --piste spa --scenario pilote` | Strox contre le moteur d'origine, octet par octet (aussi `--bin comparer`, `--bin strox-ref`) |
| `cargo run -p strox-demo --release` | Démo de conduite de Strox |

## 9. CI

`.github/workflows/build.yml` : sur un push de `main` (ou à la main), lit la version de `package.json` et s'arrête si le tag `v<version>` existe déjà ; sinon construit l'app sur Windows, macOS (ARM et Intel) et Linux avec `tauri-action` à la racine du dépôt et publie la release GitHub. Les installeurs ne sont pas signés : pas d'artefacts de mise à jour, le launcher renvoie vers la page des releases.
