# PolyTrack et Kodub dans GoofyTrack

Ce fichier rassemble ce que GoofyTrack doit à PolyTrack et toutes les mentions de PolyTrack et de Kodub dans le dépôt. Il sert de référence : pour un crédit, une licence ou une mention à changer, on part d'ici.

## 1. Crédits

GoofyTrack est un mod de **PolyTrack 0.6.3**, jeu créé par **Kodub** (<https://www.kodub.com>).

- Les fichiers de `game/base/` (code compilé, sons, modèles, images, pistes) viennent de PolyTrack 0.6.3. Ils appartiennent à Kodub et sont distribués avec son accord. Ils ne sont pas sous la licence MIT du mod.
- Le code du mod (`game/mod/`, `crates/`, `src-tauri/`, `src/`, `scripts/`) est sous licence MIT (`LICENSE`).
- Crédit affiché dans le jeu, en bas du menu principal : « "PolyTrack" copy by Julio & Shyn - All Credits to Kodub.com ».

## 2. Bibliothèques tierces dans le moteur

Le moteur compilé (`game/base/main.bundle.js` et les chunks) contient des bibliothèques dont les mentions de licence doivent rester dans les fichiers distribués :

| Bibliothèque | Licence | Où |
| --- | --- | --- |
| PolyTrack | © 2026 Kodub.com | `main.bundle.js` (en-tête `@license Copyright 2026 Kodub.com`) |
| Three.js r181 | MIT, © 2010-2025 Three.js Authors | `main.bundle.js` |
| js-sha256 0.11.1 | MIT, © 2014-2025 Chen, Yi-Cyuan | `main.bundle.js` |
| Capacitor | MIT | `546.bundle.js` et les plugins (`186`, `168`, `321`, `57`, `615`, `789`) |
| Draco (décodeur) | Apache 2.0 (Google) | `lib/draco/` |

## 3. Où PolyTrack et Kodub apparaissent

### 3.1 Crédits et attribution (à garder)

| Fichier | Mention |
| --- | --- |
| `README.md` | Origine du jeu (l. 3, 5, 105), fichiers de base (l. 134, 237, 242), serveurs (l. 153-154, 159, 176), licence (l. 274) |
| `crates/goofy-build/src/patch/menus.rs` | Ligne de crédit du menu principal (`footer_json`), qui remplace le lien « © 2026 kodub.com » du jeu |
| `package.json` | `description` et `keywords` |
| `crates/goofy-build/src/main.rs` | En-tête : fichiers de PolyTrack 0.6.3 distribués avec l'accord de Kodub |
| `docs/PATCHNOTES.md` | Historique (19 mentions : installation, serveurs, crédits) |

### 3.2 Identifiants techniques du moteur (ne pas renommer)

Ces noms font partie du fonctionnement du jeu. Les changer casse les pistes, les sauvegardes ou la physique.

| Identifiant | Rôle | Où |
| --- | --- | --- |
| `PolyTrack1`, `PolyTrack2`, `PolyTrack24...` | Préfixe du format des pistes (codes d'export et fichiers `.track`) | `main.bundle.js`, `simulation_worker.bundle.js`, `604.bundle.js`, les 87 pistes de `game/base/tracks/` et les 8 de `assets/tracks/*.track` |
| `polytrack_v3_*`, `polytrack_v4_prod_*`, `polytrack_v5_prod_*` | Clés des sauvegardes (`localStorage`) | `main.bundle.js`, `error_screen.bundle.js`, `game/mod/apex-account.js` et `apex-livery.js` (`GAME`) |
| `polytrack_v6_settings`, profil `PolyTrack` | Reprise des sauvegardes de l'ancienne app Electron | `src-tauri/src/migration/mod.rs`, `migration/leveldb.rs` (tests) |
| `window.polytrackModConfiguration` | Interface de mod prévue par le jeu | `main.bundle.js`, `error_screen.bundle.js` |
| `PolyTrackPhysics` | Nom du module physique d'origine (le fichier est renommé `goofytrack_physics` ; le jeu construit ne l'utilise plus, c'est Strox) | `game/base/goofytrack_physics.js` et `.wasm`, `simulation_worker.bundle.js`, `crates/goofy-build/src/main.rs`, `patch/worker.rs` |
| `author:"Kodub"` | Auteur des pistes officielles, lu pour trouver leurs identifiants | `main.bundle.js`, `crates/goofy-build/src/main.rs` (l. 139) |

### 3.3 Serveurs et liens de Kodub

| Mention | Ce qu'en fait le mod | Où |
| --- | --- | --- |
| `https://vps.kodub.com/` (13 fois) | Remplacé par le serveur GoofyTrack au build : classements, rooms, serveurs ICE | `main.bundle.js` ; remplacement dans `crates/goofy-build/src/patch/server.rs` |
| `https://www.kodub.com` et `/privacy`, `/terms`, `/discord`, `/reddit`, `/googleplay` `/polytrack` | Liens du jeu. Celui du bas du menu principal est remplacé par les crédits (`menus.rs`) | `main.bundle.js` |
| `www.kodub.com` | Seul site externe que l'app ouvre dans le navigateur | `src-tauri/src/window/mod.rs` (`is_external_allowed` et tests), `src-tauri/src/lib.rs` (commentaire) |

### 3.4 Images

| Fichier | Mention |
| --- | --- |
| `game/base/images/icon.svg`, `images/icons/icon.svg`, `images/logo.svg`, `images/reddit.svg` | `aria-label="PolyTrack"` (texte pour les lecteurs d'écran) |

### 3.5 Commentaires du code (documentation, sans effet)

| Fichier | Sujet |
| --- | --- |
| `crates/goofy-build/Cargo.toml`, `src/config.rs`, `src/paths.rs`, `src/tracks.rs`, `src/patch/mod.rs`, `patch/server.rs`, `patch/track_lists.rs` | Version de PolyTrack visée par les patchs, serveurs remplacés, identifiants libres |
| `crates/goofy-models/src/car/mod.rs` | Champ `generator` du `car.glb` (« PolyTrack F1 mod ») |
| `serveur/src/records/mod.rs`, `signaling.rs`, `tournaments/mod.rs`, `weekly.rs` | Le serveur parle le même format que celui de PolyTrack et le remplace |
| `src-tauri/src/shim/electron.js` | En-tête : code du jeu PolyTrack 0.6.3 |
| `game/mod/apex-account.js`, `apex-livery.js`, `apex-records.js`, `apex-room.js`, `apex-rarity.js`, `apex-collide.js` | Identifiants webpack de PolyTrack 0.6.3, jeton PolyTrack, profils |
| `game/mod/apex-theme.css` | En-tête : « design system for the PolyTrack mod » |

## 4. Changer une mention

- Les fichiers de `game/base/` ne se modifient pas à la main : tout changement visible passe par un patch de `goofy-build` (`crates/goofy-build/src/patch/`), puis `npm run game:build`.
- Les identifiants de la section 3.2 restent tels quels.
- Les crédits de Kodub (section 1) et les mentions de licence (section 2) restent dans le jeu distribué.
- Nouvelle version de PolyTrack : mettre à jour la version dans `crates/goofy-build/src/config.rs` et vérifier les sections 2 et 3.
