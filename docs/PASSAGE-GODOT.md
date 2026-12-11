# Passage de GoofyTrack à Godot

Consigne de départ pour la session qui fera passer le jeu sur Godot. À coller tel quel, ou à donner avec : « Lis `docs/PASSAGE-GODOT.md` et commence ».

---

## Contexte

GoofyTrack (dépôt `Pierre-ML/goofytrackv1`, branche `main`, Windows) est un jeu de course. Aujourd'hui :

- **Le jeu tourne sur PolyTrack 0.6.3** (JS compilé, `game/base/`, distribué avec l'accord de Kodub), modifié par un mod (`game/mod/apex-*.js`) et emballé dans une app Tauri 2 avec un launcher Astro.
- **La physique de la voiture a déjà été réécrite** : c'est **Strox** (`strox/`), en Rust, qui reproduit le moteur d'origine (Bullet btRaycastVehicle). Il est le seul moteur physique du jeu actuel ; le wasm d'origine ne sert plus qu'à `strox-ref` pour les comparaisons.
- **Les calculs du mod sont déjà en Rust** dans `crates/goofy-logic` : collisions entre voitures, sable, endurance, boîte de vitesses, géométrie des décors.
- **Le reste du code Rust** : serveur axum (`serveur/`), voiture et livrées (`crates/goofy-models`), outils de circuits (`crates/goofy-circuits`) et d'assets (`crates/goofy-assets`).

Lis d'abord `CLAUDE.md`, `docs/ARCHITECTURE.md`, `docs/PATCHNOTES.md` (la liste des fonctionnalités vues par les joueurs), `strox/moteur/README.md`, `strox/ref/REGLAGES.md` et `strox/ref/APPELS.md`.

## Objectif

Refaire **tout le jeu sur Godot 4, sauf le moteur physique**. Strox reste le moteur physique, branché dans Godot en GDExtension Rust. À la fin, le jeu ne dépend plus de `game/base/`, ni de three.js, ni de Tauri.

Ce n'est **pas** une copie de PolyTrack : on reprend ce qui est à nous. **L'interface est déjà la nôtre** : la refonte V3.0 (maquette Figma, icônes Figma, thème `game/mod/apex-theme.css`, écrans des `apex-*.js`) est la référence à reproduire dans Godot, écran par écran. **Les circuits du mod sont à nous** (`assets/tracks/` : Spa, Monaco, Dijon, Montbéliard, Strasbourg, Goofy Coaster, Forest Speedway, Killer Loop…, adaptés et corrigés) : on les reprend tels quels. On garde aussi la conduite (les réglages de Strox) et les systèmes du mod. Ce qui vient de PolyTrack (modèles, pièces standard, pistes officielles, écrans non refaits) est refait pour Godot.

## Règles

- **Ne jamais décompiler ni désassembler** `game/base/` (bundles JS, `goofytrack_physics.wasm`). Les scripts du mod (`game/mod/`) et tout le Rust du dépôt sont à nous : on peut les lire et les reprendre.
- **Ne rien importer de `game/base/` dans Godot** : ni modèles, ni textures, ni sons, ni polices, ni pistes officielles, ni maillages des pièces. Tout vient du mod, des crates ou est fait pour Godot. Exception (décision 10) : le placement des pièces des 17 pistes officielles est lu dans leurs `.track` ; seul le tracé est repris, jamais un maillage, une texture ni un son.
- **Strox ne change pas de comportement.** Ne modifie pas la physique de `strox/moteur` pour Godot. Si quelque chose manque (API, accès), ajoute-le sans changer le résultat d'un pas. `cargo test -p strox -p strox-ref -p strox-wasm` et `cargo run -p strox-ref --release --bin comparer -- --piste plate` doivent rester identiques.
- **Le jeu actuel continue de marcher pendant tout le passage.** Le projet Godot vit à part (dossier `godot/` et crates nouveaux) ; on ne casse ni `npm run desktop:dev`, ni la CI, ni les releases Tauri. On ne retire Tauri et `game/` qu'à la fin, quand le jeu Godot fait tout, et seulement après accord du propriétaire.
- **Logique en Rust, présentation en Godot.** Les règles de course, les calculs et les formats de données vont dans des crates Rust testés ; les scripts Godot (GDScript) affichent, lisent les commandes et appellent le Rust.
- **Pas d'aléatoire et pas de temps variable dans la simulation** : Strox avance par pas fixes de 1 ms, et une course ne dépend que des commandes à chaque pas (les replays en dépendent).
- **Code, commentaires, textes visibles et documentation en français.**
- **Commits fréquents et clairs, sans co-auteur ni mention de Claude.** Ne pousse pas sans qu'on te le demande : chaque push de `main` avec une nouvelle version publie une release (`.github/workflows/build.yml`).
- **Vérifie la documentation à jour avec Context7** avant d'écrire du code Godot, godot-rust (gdext) ou d'une autre bibliothèque : version de Godot, API de GDExtension, export, entrées manette.

## Architecture visée

- **`strox/moteur`** : inchangé.
- **Logique de course partagée** : aujourd'hui, `strox/wasm` contient à la fois l'interface du wasm d'origine et la logique de jeu (pose des pièces, points de passage, arrivée, réapparition, `passage.rs`). Sors cette logique dans un crate commun (par exemple `strox/course`) utilisé par `strox/wasm` et par Godot, sans changer les octets produits par `strox/wasm` (`cargo run -p strox-ref --release --bin octets -- --piste spa --scenario pilote` doit rester identique).
- **`strox/godot`** : la GDExtension, une couche fine qui expose à Godot une simulation (créer une voiture sur une piste, faire un pas avec des commandes, lire l'état) et fait avancer Strox par pas de 1 ms, découplés de l'image affichée.
- **`goofy-logic`** : appelé directement en Rust depuis la GDExtension, sans passer par le wasm.
- **`goofy-models` et `goofy-circuits`** : produisent des fichiers que Godot importe (glTF, données de circuit).
- **`serveur/`** (crate `goofy-server`) : on garde le serveur, qui porte tout le multijoueur et les classements. Le client Godot lui parle en HTTP et WebSocket, et toute la course multijoueur passe par lui (plus de WebRTC entre joueurs) : le protocole entre joueurs est à définir dans `serveur/`. Pour le reste, lis `serveur/` et `game/mod/apex-account.js`, `apex-room.js`, `apex-records.js`, `apex-rankings.js`, `apex-economy.js`, `apex-tournament.js`.
- **`godot/`** : le projet Godot (scènes, GDScript, ressources importées).

## Étapes

Chaque étape se termine par une vérification mesurable et un commit. Après chaque étape, fais un compte rendu court au propriétaire et attends son accord avant de passer à la suivante.

0. **Inventaire et décisions.** Liste les fonctionnalités du jeu actuel (patch notes et `apex-*.js`) en trois colonnes : à refaire, à adapter, à abandonner. Pose ensuite les questions de la section « Décisions à demander ». Ne code rien avant les réponses.
1. **Socle.** Projet Godot dans `godot/`, GDExtension `strox/godot` compilée et chargée, extraction de la logique de course partagée. Vérification : une voiture posée sur un sol plat dans Godot, qui donne au bit près le même état que `strox` en natif pour les mêmes commandes (test automatique sans affichage, Godot en mode headless).
2. **Conduite.** Voiture affichée (modèle de `goofy-models`), caméras, clavier et manette, son moteur (`goofy-assets`). Vérification : sur la piste plate, les scénarios de `strox-ref` donnent les mêmes trajectoires dans Godot que dans `strox-ref`.
3. **Pistes.** Import des circuits du mod (`assets/tracks/*.track` et leurs dossiers : routes et décors `.glb`, `.json`, générés par `goofy-circuits`) dans un format de piste lu par Godot, sans changer leur tracé. Fais l'inventaire des pièces qu'ils utilisent : les pièces des circuits (ids 226 à 255) sont à nous et se reprennent ; les pièces standard de PolyTrack qu'ils contiennent (départ, points de passage, arrivée, routes, boucles…) sont refaites pour Godot (modèle et maillage de collision faits pour le jeu) aux mêmes dimensions (grille de 5 m, mêmes raccords), pour que les tracés restent valides. Décors de `goofy-logic`. Vérification : chaque circuit du mod se charge et se termine avec le pilote automatique de `strox-ref` (`pilote.rs`).
4. **Course.** Départ, points de passage, arrivée, réapparition, chrono avec secteurs, replays (commandes enregistrées pas par pas), fantôme. Vérification : un replay rejoué donne le même temps au millième.
5. **Systèmes du mod.** Sable, endurance, boîte de vitesses, collisions entre voitures, par `goofy-logic`. Vérification : mêmes résultats que les tests et les fichiers `parity/` de `goofy-logic`.
6. **Interface.** Reproduire l'interface V3.0 actuelle (accueil, chrono télé avec secteurs, spectateur et replays, page de piste, classements, garage et livrées, boutique, carte du pilote, paramètres, patch notes, remerciements, mode manette) d'après la maquette Figma et `apex-theme.css`. Lance le jeu actuel (`npm run desktop:dev`) pour comparer. Vérification : chaque écran de l'inventaire existe, ressemble à celui du jeu actuel et se parcourt au clavier et à la manette.
7. **En ligne.** Comptes, classements, records, multijoueur (codes d'invitation, rooms), spectateur, économie et boutique, tournois, entièrement par `serveur/` (HTTP et WebSocket, y compris la course entre joueurs, à définir dans `serveur/`). Vérification : avec `cargo run -p goofy-server` en local, une course Godot enregistre un temps et deux clients Godot courent ensemble.
8. **Éditeur de pistes** avec les pièces du jeu Godot. Vérification : une piste créée dans l'éditeur se teste, s'enregistre et se recharge.
9. **Livraison.** Pas de launcher : le jeu Godot démarre directement. Exports Windows, macOS et Linux, CI, mises à jour, reprise des sauvegardes des joueurs (profil, pièces, voitures, réglages, aujourd'hui dans le `localStorage` du jeu Tauri). Vérification : un joueur de la version Tauri retrouve son profil dans la version Godot. Ensuite seulement, et avec l'accord du propriétaire, retrait de Tauri, du launcher Astro, de `game/` et des patchs de `goofy-build`.

## Décisions du propriétaire (étape 0)

1. Godot 4.7.2 (stable), godot-rust (crate `godot`) 0.5.6.
2. Classements : tous les temps (Tauri, Strox, Godot) vont dans les mêmes classements ; le tri se fera plus tard.
3. Pas de convertisseur pour les pistes PolyTrack des joueurs ; l'éditeur Godot sert à les refaire.
4. Pas de launcher : le jeu Godot démarre directement.
5. Pas de maquette Figma : on reproduit l'interface actuelle du jeu (V3.0, `apex-theme.css` et écrans des `apex-*.js`), en comparant avec le jeu lancé.
6. Première sortie Godot avec conduite, circuits du mod, chrono et classements ; le reste ensuite.
7. Multijoueur et classements entièrement par le serveur Rust (plus de WebRTC entre joueurs) ; tout le code du serveur est dans `serveur/`.
8. Deux langues (français et anglais) avec la traduction de Godot, français par défaut.
9. L'ancien moteur physique (wasm Bullet de PolyTrack) n'est plus utilisé par le jeu : Strox est le seul moteur. `strox-ref` garde le wasm d'origine comme outil de comparaison, hors du jeu.
10. Les 17 pistes officielles de PolyTrack (`game/base/tracks/official/*.track` : summer1 à 7, winter1 à 5, desert1 à 5) sont reprises dans Godot avec leur tracé inchangé (placement des pièces lu dans les `.track`). Leurs pièces sont refaites par notre code aux mêmes dimensions (aucun maillage, texture ni son de `game/base`), et le décor autour (terrain, montagnes) est refait pour Godot. Les 70 pistes de la communauté ne sont pas reprises. Inventaire des pièces : `docs/GODOT-PISTES.md`, section « Pistes officielles de PolyTrack ».

## Décisions à demander au propriétaire (étape 0)

Elles sont prises : voir « Décisions du propriétaire (étape 0) » ci-dessus.
