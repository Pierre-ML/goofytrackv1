# Guide du projet GoofyTrack

Vue d'ensemble technique : `docs/ARCHITECTURE.md`.

## Projet

- GoofyTrack : jeu de course (moteur PolyTrack 0.6.3 en JS, modifié par un mod) dans une app de bureau Tauri 2, avec un launcher Astro.
- Dépôt GitHub : `Pierre-ML/goofytrackv1`. Branche de travail : `main`.
- Le moteur de course reste celui de PolyTrack (fichiers compilés distribués avec l'accord de Kodub, `game/base/`). Les `apex-*.js` (`game/mod/`) sont les accroches du mod : on n'y touche que pour le mod du jeu.

## Commandes

- Une fois : `rustup target add wasm32-unknown-unknown` (le build du jeu compile `goofy-logic` en WebAssembly).
- `npm install` puis `npm run desktop:dev` : lance l'app (construit le jeu, Astro, Tauri).
- `npm run dev` : launcher seul dans un navigateur (port 4321).
- `npm run build`, `npm run check` : build et types du launcher.
- `npm run game:build` : construit le jeu dans `public/game/` (`cargo run -p goofy-build --release`).
- `npm run desktop:build` : installeurs.
- `npm run version:set 2.31.0` : change la version (`package.json` est la seule source).
- `cargo run -p goofy-server` : serveur en local. `cargo run -p goofy-circuits -- circuit spa` (aussi `monaco`, `stunt`, `forest`, `osm`, `heights`) et `cargo run -p goofy-assets -- engine-sound` (aussi `calibra`, `laguna`, `livery-map`, `icns`).
- `cargo run -p strox-ref --release --bin octets -- --piste spa --scenario pilote` : Strox contre le moteur d'origine (aussi `--bin comparer`) ; `cargo run -p strox-demo --release` : démo de conduite.
- `bash strox/godot/verifier.sh` : test du socle Godot (Strox dans Godot identique au natif).
- `cargo test -p goofytrack` (app) ou `cargo test --workspace` : tests Rust. Si `dist/` manque, `mkdir dist`.

## Où est quoi

- `src/` : launcher Astro (`layouts/`, `components/`, `lib/client/`, `pages/index.astro`, `styles/global.css`).
- `src-tauri/src/` : Rust, un dossier par module (`window/`, `migration/`, `shim/`), `lib.rs` ne fait que brancher.
- `crates/goofy-build` : construit le jeu. `crates/goofy-logic` : calculs du mod (collisions, sable, endurance, boîte de vitesses, géométrie des décors) en WebAssembly, chargés par `game/mod/apex-logic.js`. `crates/goofy-models` : voiture et livrées. `serveur/` : serveur multijoueur (Render). `crates/goofy-assets` : outils d'assets. `crates/goofy-circuits` : outils de circuits.
- `strox/` : Strox, le moteur physique de la voiture en Rust (`moteur/` crate `strox`, `wasm/` `strox_physics.wasm` pour le jeu avec la colle `game/mod/strox.js`, `ref/` comparaisons avec le moteur d'origine, `demo/`). Licence propre : `strox/LICENSE` (libre, en citant le développeur principal). Strox est le seul moteur physique du jeu ; le wasm d'origine `game/base/goofytrack_physics.wasm` ne sert plus qu'à `strox-ref` pour les comparaisons ; `apex-moteur.js` n'existe plus.
- `strox/course` : logique de course partagée (pièces, points de passage, arrivée, réapparition). `strox/godot` + `godot/` : GDExtension de Strox et projet Godot du passage.
- `game/base/` : jeu de PolyTrack. `game/mod/` : scripts du mod (`game/mod/dev/` : scripts à coller dans la console du jeu). `assets/` : audio, images, modèles, pistes, cartes. `docs/` : documentation et patch notes. `public/game/` et `dist/` : générés, jamais commités.
- `scripts/` : outils Node (`set-version.mjs`). `.github/workflows/build.yml` : CI.

## Règles

- Logique en Rust, interface en Astro et Tailwind (JS vanilla dans `src/lib/client`).
- Les noms de commandes Tauri (`quit`, `log_message`, `set_fullscreen`, `is_fullscreen`, `open_external`, `app_args`, `mark_storage_migrated`) et l'événement `fullscreen-change` sont utilisés par le jeu : ne pas les renommer.
- Commits fréquents et clairs, sans co-auteur ni mention de Claude.
- Textes visibles et documentation en français.
