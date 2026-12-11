# Passage à Godot : inventaire (étape 0)

Inventaire des fonctionnalités du jeu actuel (patch notes, `game/mod/apex-*.js`, `apex-theme.css`, launcher et Tauri), pour l'étape 0 de `docs/PASSAGE-GODOT.md`. Fait sans lire `game/base/`.

Colonnes :

- **À refaire** : gardée telle quelle pour le joueur, réécrite pour Godot (calcul en Rust, affichage en Godot).
- **À adapter** : gardée, mais change de forme (dépend de Tauri, du navigateur, de three.js ou de ce qui vient de PolyTrack).
- **À abandonner** : n'existe que pour patcher PolyTrack, le navigateur ou Tauri, ou ne sert plus.

Total : 167 fonctionnalités, 76 à refaire, 70 à adapter, 21 à abandonner.

La colonne « Étape » renvoie aux étapes de `docs/PASSAGE-GODOT.md`.

## A. Jeu, conduite, pistes, affichage

| Fonctionnalité | Source | Colonne | Pourquoi (une ligne) | Étape |
|---|---|---|---|---|
| Moteur physique Strox (voiture, réglages, pas de 1 ms) | strox.js, apex-moteur.js, PATCHNOTES 3.1 | À adapter | Reste en Rust, mais branché par GDExtension au lieu de la colle wasm/worker Emscripten | 1 |
| Choix du moteur Origine / Strox (bouton dev, clé localStorage, blocage des temps Strox) | apex-moteur.js, PATCHNOTES 3.1 | À abandonner | Il n'y aura plus qu'un moteur (Strox) et plus de wasm d'origine à comparer | 1 |
| Miroir du châssis Strox (vitesses, masse inverse) lu par les collisions | strox.js, apex-collide.js | À adapter | Accès à l'état du châssis à exposer proprement dans la GDExtension, sans changer le résultat d'un pas | 1 |
| Chargeur wasm du mod (Math.* du moteur, wasm page + worker, ApexLogic.ready) | apex-logic.js | À abandonner | `goofy-logic` sera appelé directement en Rust depuis la GDExtension ; la parité au bit près vient des tests `parity/` | 1 |
| Découpage navigateur : page + worker physique, messages page/worker, importScripts | apex-sand.js, apex-endurance.js, apex-collide.js | À abandonner | Un seul processus Godot, simulation en pas fixes de 1 ms découplée de l'affichage | 1 |
| Recherche du châssis dans la mémoire de Bullet (trois copies de position, offsets) | apex-collide.js, PATCHNOTES 2.4.1 | À abandonner | Hack propre au wasm d'origine ; Strox expose l'état directement | 1 |
| Sable : gravier ralentit (gaz et freins filtrés), herbe un peu | apex-sand.js, PATCHNOTES 2.19 | À refaire | Règle du mod déjà en Rust (`sand.rs`), à brancher sur les commandes avant chaque pas | 5 |
| Données des bacs à sable par circuit (`APEX_SAND`, fichiers circuit .json) | apex-sand.js, goofy-build | À adapter | Les données viennent des circuits du mod, mais le format de piste Godot remplace l'injection par build.js | 3 |
| Endurance : carburant, usure des pneus, filtre des commandes | apex-endurance.js, PATCHNOTES 2.21, 2.24.2 | À refaire | Calcul déjà en Rust (`endurance.rs`) ; seul le filtre de commandes est à rebrancher | 5 |
| Réglage endurance : 3 jauges liées (réservoir, moteur, pneus), 15 points, courbes, modèle 10-20 min | apex-endurance.js, PATCHNOTES 2.24.2, 2.26 | À refaire | Courbes en Rust ; le sélecteur de jauges est à refaire en interface Godot | 5 |
| Stands : box par pilote, limite 100 km/h, stop-and-go, pénalité de fin de course, PIT, « Box, box » | apex-endurance.js, PATCHNOTES 2.24.2, 2.26 | À refaire | Machine à états de la voie des stands à réécrire (la décision de course vit côté salle : voir B/C) | 5 |
| Boîte de vitesses (7 rapports, 6 Laguna, 5 Calibra, coupure, rétrogradage, son) | apex-gearbox.js, PATCHNOTES 2.24.2, 2.25, 2.28.1 | À refaire | Calcul déjà en Rust (`gearbox.rs`), affichage et son seulement, sans effet sur la physique | 5 |
| Compte-tours 12 voyants et rapport engagé dans une pastille | apex-gearbox.js, PATCHNOTES 2.26, 2.30 | À adapter | Affichage DOM à refaire en nœuds Godot, d'après la maquette V3.0 | 6 |
| Collisions entre voitures (rectangles vus de dessus, poussée, extrapolation des voitures distantes) | apex-collide.js, PATCHNOTES 2.4, 2.4.1 | À refaire | Calcul en Rust (`collide.rs`) ; à rebrancher sur l'état Strox et les positions réseau | 5 |
| Règles d'activation des collisions (grille, réapparition, solide une fois dégagé, « Collisions activées ») | apex-collide.js, PATCHNOTES 2.4.1 | À refaire | Règle de jeu à réécrire ; l'annonce dépend de la salle (voir B/C) | 5 |
| Bruit de choc rejoué (impulsion ajoutée à l'état pour le son du jeu) | apex-collide.js, PATCHNOTES 2.4 | À adapter | Le son de collision était celui de PolyTrack, à refaire pour Godot | 2 |
| Son moteur par carrosserie (V8 R26, V12 MP4/7A, V6 diesel Laguna, 4 cylindres Calibra) | apex-gearbox.js, PATCHNOTES 2.19 à 2.28.1 | À adapter | Sons générés par `goofy-assets engine-sound` à reprendre, lecture à refaire dans Godot | 2 |
| Pistes du mod (Spa, Monaco GP, Dijon, Montbéliard, Strasbourg, Goofy Coaster, Forest Speedway, Killer Loop) | PATCHNOTES 2.0, 2.3 à 2.10, 2.19 | À adapter | Tracés repris tels quels (assets/tracks) mais lus dans un nouveau format de piste | 3 |
| Pièces des circuits (ids 226 à 255 d'après la consigne, à recompter à l'étape 3 ; rubans continus, empreintes `checksums.json`) | PATCHNOTES 2.3, 2.9, 2.10 | À adapter | Maillages à nous mais l'identifiant d'octet et les empreintes servaient à PolyTrack | 3 |
| Pièces standard utilisées par les circuits (départ, checkpoints, arrivée, routes, boucles) | PATCHNOTES 2.0, 2.10 | À adapter | Non importables de PolyTrack : à refaire pour Godot aux mêmes dimensions (grille de 5 m) | 3 |
| Pistes officielles de PolyTrack (Été, Hiver, Désert) et leurs classements | PATCHNOTES 2.0, 2.29 | À abandonner | Interdit d'importer ; remplacées par les circuits du mod et les pistes d'éditeur | 3 |
| Décor de Monaco GP généré (ville, port, yachts, casino, rocher, tunnel) | apex-monaco.js, PATCHNOTES 2.5, 2.6 | À adapter | Géométrie déjà en Rust (`monaco.rs`) ; la construction de maillages three.js devient des `ArrayMesh` Godot | 3 |
| Décors des villes OSM (Spa, Montbéliard, Strasbourg, Dijon) et Forest Speedway | apex-town.js, PATCHNOTES 2.8, 2.9, 2.12, 2.19 | À adapter | Géométrie en Rust (`town.rs`) ; maillages et worker de construction à refaire pour Godot | 3 |
| Montagnes, forêts, rochers, environnement Riviera (couleur par pente, second massif) | apex-scenery.js, PATCHNOTES 2.2, 2.6 | À adapter | Calcul en Rust (`scenery.rs`) mais dépend du maillage de montagnes de PolyTrack pour la collision : à refaire | 3 |
| Environnements Été, Hiver, Désert (sol, collision des collines) | apex-scenery.js, PATCHNOTES 2.2 | À adapter | Collines de PolyTrack non importables ; terrain et collision à recréer | 3 |
| Lignes peintes en travers de la route (départ, checkpoints, arrivée) dessinées par le décor | apex-town.js, apex-monaco.js, PATCHNOTES 2.6 | À adapter | Rendu dans les décors ; à refaire avec les pièces Godot | 3 |
| Outils de circuits (relief EU-DEM, OSM, ruban, empreintes) | PATCHNOTES 2.9, 2.10 | À refaire | `goofy-circuits` produit déjà les fichiers ; il doit sortir du glTF et des données lues par Godot | 3 |
| Grille de départ de 16 cases, voiture posée sur la route au départ (Forest, Monaco) | PATCHNOTES 2.4, 2.19 | À refaire | Règle de départ réelle à reproduire dans la logique de course | 4 |
| Points de passage, arrivée, réapparition, retour au dernier checkpoint | PATCHNOTES 2.26, 3.0 | À refaire | Logique de `strox/wasm` à sortir dans un crate commun (étape 1) puis à brancher | 4 |
| Chrono télé : meilleur / temps / écart + un secteur par checkpoint (vert, violet, jaune, gris) | apex-timer.js, PATCHNOTES 3.0 | À refaire | Calcul des secteurs en Rust ; affichage en Godot, d'après la maquette | 4 |
| Écart en direct au millième sur le meilleur tour (mesuré en continu le long de la piste) | apex-hud.js, PATCHNOTES 2.2, 2.26 | À refaire | Calcul de progression à porter en Rust ; affichage dans le chrono | 4 |
| Replays (commandes pas à pas), fantômes, relecture identique au millième | PATCHNOTES 2.0, 3.0 | À refaire | Dépend de Strox en pas fixes ; format de replay à nous | 4 |
| Secteurs cliquables dans un replay (chapitres) | apex-timer.js, PATCHNOTES 3.0 | À refaire | Le temps de passage de chaque checkpoint est calculé depuis le replay | 4 |
| Longueur de piste mesurée en fin de run (`apexTrackLength`) | apex-hud.js, apex-screens.js, PATCHNOTES 3.0 | À adapter | Stockée en localStorage ; à calculer à partir du tracé et à ranger dans les données du jeu | 4 |
| Présentation du circuit (survol caméra 3 s, saut avec Espace) | apex-show.js, PATCHNOTES 2.11 | À refaire | Caméra à refaire pour Godot, sans toucher la simulation | 2 |
| Podium en fin de course (estrade, trois premiers, caméra devant) | apex-show.js, PATCHNOTES 2.11 | À refaire | Scène et mesh de l'estrade à refaire ; dépend des résultats de salle (voir B/C) | 4 |
| Plaques de nom sur le podium (étiquettes tournées vers la caméra du mod) | apex-show.js | À adapter | Les étiquettes étaient celles de PolyTrack ; à refaire en Label3D | 4 |
| Caméras (Poursuite, Large, Embarquée, TV) | PATCHNOTES 2.20.2, 3.0 | À adapter | Caméras de PolyTrack non importables ; à refaire (voir aussi spectateur : B/C) | 2 |
| Mini-carte (tracé, flèche de la voiture, points des autres, touche M) | apex-hud.js, PATCHNOTES 2.2, 2.6 | À adapter | Le tracé venait de la miniature PolyTrack ; à redessiner depuis les données de piste | 6 |
| Touches nommées d'après le clavier du joueur (Z Q S D en AZERTY) | apex-hud.js, PATCHNOTES 2.6 | À adapter | Détection du navigateur ; Godot a ses propres noms de touches | 6 |
| Affichage des touches pressées (I par défaut, mémorisé) | apex-hud.js, PATCHNOTES 3.0 | À refaire | Fonction du joueur ; état en localStorage à déplacer dans les réglages Godot | 6 |
| Compteur FPS et limite de FPS (30, 60, 120, 144, 240, V-Sync) | apex-hud.js, apex-frame.js, PATCHNOTES 2.30, 3.0 | À adapter | Remplace le hack requestAnimationFrame ; Godot a V-Sync et `max_fps` natifs | 6 |
| Cadence de l'image sans saccades (dépendance au rAF du webview) | apex-frame.js, PATCHNOTES 3.0 | À abandonner | Venait du couplage page/worker ; la simulation à pas fixes de Godot l'évite | 1 |
| Ambiances (jour, heure dorée, crépuscule, couvert) | apex-gfx.js, PATCHNOTES 2.2 | À adapter | Réglages de couleurs à refaire en WorldEnvironment ; choix mémorisé en localStorage | 6 |
| Ombres douces, ciel profond avec halo du soleil, nuages | apex-gfx.js, PATCHNOTES 2.2 | À adapter | Rendu three.js et shaders de PolyTrack ; à refaire avec le rendu Godot | 2 |
| Ombrage lissé des pièces de piste (normales moyennées, géométrie de collision intacte) | apex-gfx.js, PATCHNOTES 2.2, 2.18 | À adapter | Les pièces seront refaites pour Godot : normales lissées à la génération | 3 |
| Chargement 4 fois plus rapide (fusion des sommets, couleurs Hiver/Désert à la demande) | apex-gfx.js, PATCHNOTES 2.18 | À abandonner | Optimisation du chargement des pièces PolyTrack | 3 |
| Choix de la musique par écran (EMPTY, SPACING OUT, RÉSULTATS, WAITING, Vroum Vroum, GALACTIV) | apex-music.js, PATCHNOTES 2.29 | À refaire | Pistes de Teknah à nous ; la sélection par écran est à refaire | 6 |
| Lecteur « En écoute » (pochette, titre, suivant, on/off) | apex-music.js, PATCHNOTES 2.29, 3.0 | À adapter | Remplace la lecture du bouton « Musique » de PolyTrack ; interface à refaire | 6 |
| Accueil V3.0 (barre du haut, liste à gauche, colonne tournoi / amis / lecteur) | apex-home.js, PATCHNOTES 2.30, 3.0 | À adapter | Déplace des éléments créés ailleurs dans le DOM ; à reconstruire en scène Godot (parties en ligne : voir B/C) | 6 |
| Paramètres : catégories à gauche, défilement, réglages en panneau | apex-screens.js, PATCHNOTES 2.30 | À adapter | Réglages de PolyTrack (langues, touches) à recréer ; la mise en page reste | 6 |
| Page d'une piste (carte, longueur, record, meilleur temps, auteur, filtre monde / amis / pays) | apex-screens.js, PATCHNOTES 2.30, 3.0 | À adapter | Données de classement en ligne (voir B/C) ; affichage à refaire | 6 |
| Patch notes dans une fenêtre (versions à gauche, dates, point « non lu ») | apex-notes.js, PATCHNOTES 2.12, 3.0 | À refaire | Lit `docs/PATCHNOTES.md` (injecté par build.js) : à intégrer au projet Godot | 6 |
| Remerciements dans la même fenêtre | apex-notes.js, PATCHNOTES 2.29, 3.0 | À refaire | Liste de personnes déjà à nous, à reprendre | 6 |
| Fenêtre « Nouvelle version disponible » (GitHub releases, popup, jouer quand même) | apex-update.js, PATCHNOTES 2.24.1 | À adapter | Dépend de `window.electron.openLauncher` et de Tauri ; à refaire pour le mécanisme de mise à jour Godot | 9 |
| Éditeur : en-tête (retour, nom, outils en icônes, Tester), panneau de pièces à catégories, bulles | apex-editor.js, PATCHNOTES 2.30, 3.0 | À adapter | Habille l'éditeur de PolyTrack et ses catégories de pièces ; à refaire avec les pièces Godot | 8 |
| Éditeur : réglages de piste (nom, auteur, environnement dont Riviera), hauteur, export | PATCHNOTES 2.6, 2.30 | À adapter | Format de piste Godot ; les anciennes pistes PolyTrack ne se rechargent pas | 8 |
| Rendu en jeu des décors dans les replays | PATCHNOTES 2.6 | À refaire | Les décors doivent s'afficher partout (course, replay, spectateur) | 4 |

### Points à signaler

- Tout le calcul du mod déjà en Rust (`goofy-logic`) se reprend, mais l'accès à l'état de la voiture (mémoire Bullet, miroir Strox) change : l'API de la GDExtension doit exposer position, quaternion, vitesses et masses sans toucher au résultat d'un pas.
- Dépendance forte à PolyTrack : pièces standard, caméras, étiquettes, collines de collision, sons de choc, polices et pistes officielles ne sont pas importables. Les circuits du mod en utilisent (départ, checkpoints, routes) : l'inventaire des pièces à refaire doit venir avant l'étape 3.
- Le mod mélange sans cesse les écrans de PolyTrack et les siens (home, settings, éditeur, paramètres de touches) : l'interface V3.0 devra être reconstruite à partir de la maquette et d'`apex-theme.css`, pas du DOM.
- Les secteurs, l'écart en direct et les replays déterministes dépendent de la reproductibilité de Strox ; les temps Strox ne sont pas envoyés aux classements aujourd'hui et la parité Godot demande une décision (classements séparés, étape 0).
- Les fichiers de sauvegarde passent par `localStorage` (ambiance, mini-carte, touches affichées, longueur de piste, musique, notes lues) : une reprise des sauvegardes est à prévoir à l'étape 9.

## B. Comptes, en ligne, économie

| Fonctionnalité | Source | Colonne | Pourquoi (une ligne) | Étape |
|---|---|---|---|---|
| Inscription et connexion (nom + mot de passe, clé dérivée PBKDF2 310 000 tours, moitié « auth » envoyée) | apex-account.js | À refaire | Même protocole `/account/register` et `/login` ; dérivation et chiffrement à porter en Rust (crate testé contre le JS) | 7 |
| Récupération par code et changement de mot de passe (clé enveloppée `wrapKey`) | apex-account.js | À refaire | Mêmes routes `recover`, `reset`, `password`, `recovery`, `keyname` ; format de l'enveloppe à garder identique | 7 |
| Session stockée (`goofytrack.account`) et déconnexion | apex-account.js | À adapter | Le localStorage disparaît : session et clé à ranger dans un fichier de config Godot (idéalement coffre du système) | 7 |
| Sauvegarde chiffrée dans le compte (GET/PUT `/account/save`, version, blob opaque) | apex-account.js | À adapter | Protocole gardé, mais le contenu (entrées par profil, record, piste, réglage) est celui de PolyTrack/localStorage : nouveau schéma de sauvegarde | 7 |
| Fusion entrée par entrée (meilleur temps, sinon le plus récent, entrées supprimées à null) | apex-account.js | À refaire | Logique pure : à écrire en Rust avec tests ; règles reprises, clés d'entrées nouvelles | 7 |
| Surveillance du stockage (`Storage.prototype.setItem`), attente au démarrage (3 s), envoi différé (4 s) | apex-account.js | À abandonner | Rustine navigateur ; Godot sait quand il écrit sa sauvegarde et la pousse lui-même | 7 |
| Les 3 emplacements de profil PolyTrack (`polytrack_v5_prod_user*`, jeton, `tokenHash`) | apex-account.js | À adapter | Identité de joueur (jeton, hash public) à garder comme clé des classements, mais profils refaits côté Godot | 7 |
| Reprise des sauvegardes Tauri (profils, records, réglages) | apex-account.js | À adapter | Import du localStorage Tauri vers la sauvegarde Godot, ou récupération depuis le compte | 9 |
| Présence (`POST /account/presence` : stats, salle ouverte, pays, badges) | apex-account.js | À refaire | Alimente amis, classements, cartes ; même charge utile | 7 |
| Statistiques comptées par PC (distance, temps, vitesse, arrivées ; `goofytrack.stats.<pc>`, somme des PC) | apex-account.js | À adapter | Comptage à refaire dans Godot, un fichier par PC ; mêmes clés envoyées | 7 |
| Amis (liste, demandes, statut en ligne, rejoindre un ami) | apex-account.js | À refaire | Routes `/account/friends` gardées ; écran refait avec l'interface V3.0 | 7 |
| Carte du pilote (profil public : voiture, drapeau, stats, badges, pistes faites) via `GET /account/player` | apex-account.js | À refaire | Même route et mêmes champs ; affichage Godot (maquette V3.0) | 7 |
| Éditeur de profil (pseudo, pays, badges affichés, meilleure piste, cadre) | apex-account.js | À refaire | Même données envoyées, formulaire refait | 7 |
| Badges du profil (mur, calcul des badges « comptés » et « offerts », annonces) | apex-account.js | À refaire | Règles dans un crate Rust, annonces en Godot ; icônes à refaire | 7 |
| Badge de profil de l'accueil et vignette de la voiture (`carImage`, `goofytrack.profile.thumbnail`) | apex-account.js | À adapter | Le rendu passe par la voiture du jeu : à refaire avec un rendu Godot (SubViewport), cache sur disque | 6 |
| Alertes en jeu (ami, badge, gain) et son d'alerte | apex-account.js | À refaire | Système de notifications à recréer dans Godot | 6 |
| Menu en jeu et bandeau de places (`boardPlaces`, `bestPlace`) | apex-account.js | À adapter | Dépend du HUD et des classements de pistes ; à recaler sur les temps du moteur Godot | 6 |
| Sélection de fantômes depuis les classements (`boardPick`, `boardWatch`, mode fantôme) | apex-account.js | À adapter | Lié à l'écran de classement PolyTrack et à son format de replay ; refait avec les replays Strox | 4 |
| Liste des pistes officielles (`GOOFY_GAME_TRACKS`, `MOD_TRACKS`) | apex-account.js | À adapter | Les pistes PolyTrack ne sont pas reprises ; ne restent que les circuits du mod (liste fournie par `goofy-circuits`) | 3 |
| Débloqués côté serveur (`UNLOCKS`, créateurs `CREATOR_IDS`) | apex-account.js | À refaire | Même protocole `/account/unlock`, logique serveur inchangée | 7 |
| Rejoindre une salle depuis une carte d'ami (`joinRoom(code)`) | apex-account.js | À adapter | Passe par le multijoueur du jeu (WebSocket + WebRTC) : voir la ligne du lobby | 7 |
| Enregistrement d'un temps (`POST /leaderboard`, signé par secret dérivé du jeton, voiture jointe) | apex-records.js | À adapter | Protocole gardé, mais le format de replay et de temps est celui de PolyTrack : à refaire sur les replays Strox | 7 |
| Signature de l'utilisateur (`sha256` du jeton, secret `goofytrack-records:`) | apex-records.js | À adapter | Aujourd'hui pris dans le webpack du jeu (module 1312) : à recoder en Rust, même sha256 | 7 |
| Lecture des classements et fantômes (`GET /leaderboard`, `leaderboardUserEntry`, `recordings`, `carStyles`) | apex-records.js | À adapter | Format PolyTrack ; le serveur devra distinguer les temps Godot (décision classements, étape 0) | 7 |
| Envoi de la voiture d'un record (`POST /carStyle`) | apex-records.js | À refaire | Même route ; les livrées viennent de `goofy-models` | 7 |
| Signalement de fantôme invalide (`POST /invalidRecord`, retrait après 2 joueurs sur autre build) | apex-records.js | À adapter | Utile (replay qui ne rejoue plus) mais dépend de la version du moteur : champ `build` à redéfinir pour Godot/Strox | 7 |
| Format de date des records (JJ/MM/AA) | apex-records.js | À abandonner | Rustine du bundle PolyTrack ; la date se formate dans l'interface Godot | 6 |
| Écran Classements des joueurs (distance, temps, vitesse, arrivées, victoires, podiums, GP, endurance, tournois ; top 100 + sa place, rafraîchi toutes les 30 s) | apex-rankings.js | À refaire | Aucun lien avec PolyTrack : `GET /account/rankings`, affichage refait | 7 |
| Bouton Classements de l'accueil et navigation clavier | apex-rankings.js | À adapter | Greffé sur le DOM de l'accueil PolyTrack ; refait dans l'écran d'accueil Godot | 6 |
| Pièces Goofy Coins : solde, gains annoncés (visite du jour, badge, course, tournoi, arrivée seule via `/account/finish`) | apex-economy.js | À refaire | Le serveur décide ; le client affiche et envoie les événements | 7 |
| Coffres (acheter, gratuits du jour/semaine/secret, cotes, ouverture avec 3 cartes) via `/account/chest` | apex-economy.js | À refaire | Protocole gardé ; scène du coffre (pit lane de Monaco) à refaire en Godot | 7 |
| Packs (`/account/bundle`) et pack mis en avant | apex-economy.js | À refaire | Même route, affichage refait | 7 |
| Recyclage des doublons (`/account/scrap`) et fabrication par fragments (`/account/craft`, désactivée côté serveur) | apex-economy.js | À refaire | Règles côté serveur ; onglets refaits (Making masqué si `rules.making` faux) | 7 |
| Marché entre joueurs (parcourir, vendre, offres, mes annonces, courbes de prix ; `/account/market`) | apex-economy.js | À refaire | Même route ; 5 vues à reproduire | 7 |
| Dons de pièces (`/account/coins`) et onglet « Gagner » (compteurs du jour) | apex-economy.js | À refaire | Même protocole, écran refait | 7 |
| Aperçu des objets sur la voiture du joueur (`previewStyle`, `drawPicture`) | apex-economy.js | À adapter | Rendu via le canvas du jeu PolyTrack : à refaire avec le modèle de `goofy-models` dans Godot | 6 |
| Scène du coffre (animation, sons, lumières par rareté) | apex-economy.js | À adapter | Dépend de la scène Monaco et de three.js ; à recomposer en Godot | 6 |
| Rareté des pièces (6 niveaux, couleurs, noms, tri, cadres de tuiles) | apex-rarity.js | À refaire | Données à passer dans un crate Rust partagé (catalogue), couleurs reprises | 6 |
| Pièces verrouillées (inventaire `pattern:12`…, silhouette noire, aléatoire sans les pièces non possédées) | apex-rarity.js | À refaire | Logique client simple, inventaire donné par le serveur | 6 |
| Catalogue des pièces écrit pour le serveur (`catalogue.json` généré par build.js) | apex-rarity.js | À adapter | Généré depuis le build JS actuel : à régénérer depuis les données Rust/`goofy-models`, sans casser les identifiants | 7 |
| Branchement au garage PolyTrack (`item(kind, button, index)`) | apex-rarity.js | À abandonner | Rustine du garage du jeu ; le garage Godot lit directement le catalogue | 6 |
| Liste des tournois (`GET /tournaments`, rafraîchie 15 s / 60 s / 2 min, décalage d'horloge) | apex-tournament.js | À refaire | Même route, onglet « Tournois spéciaux » refait | 7 |
| Tournoi chrono (10 min à 3 jours, `POST /tournaments/create`, `time`, `stop`), envoi de chaque tour bouclé | apex-tournament.js | À adapter | Protocole gardé, mais les temps viennent des replays Strox et de la piste choisie (plus la liste PolyTrack) | 7 |
| Choix de la piste d'un tournoi dans la liste du jeu (`startPicking`, `wrapPick`) | apex-tournament.js | À abandonner | Rustine sur la sélection de piste PolyTrack ; sélecteur refait | 6 |
| Tournois Grand Prix et Endurance (salles hébergées, circuits Forest Speedway et Monaco GP) | apex-tournament.js | À adapter | Passent par le multijoueur (WebSocket, `host?account=`) ; circuits du mod gardés | 7 |
| Création réservée aux créateurs (session de créateur) | apex-tournament.js | À refaire | Contrôle côté serveur (`creator_of`) ; le client envoie sa session | 7 |
| Comptage des victoires et participations (`CREDITED_KEY`, `ENTERED_KEY`, `SEEN_KEY` en localStorage) | apex-tournament.js | À adapter | Trois listes d'ids dans le localStorage, dont deux synchronisées : à ranger dans la sauvegarde du compte Godot | 7 |
| Annonce des nouveaux tournois spéciaux et salles ouvertes | apex-tournament.js | À refaire | Notification Godot, même interrogation de `/rooms` | 7 |
| Pastille de tournoi dans le HUD (temps restant, rang) | apex-tournament.js | À adapter | Dépend du HUD PolyTrack ; refait avec le chrono télé V3.0 | 6 |
| Serveur : liste des salles et pistes de la semaine (`GET /rooms?mod=`, `GET /trackOfTheWeek`) | goofy-server (main.rs, weekly.rs) | À adapter | Protocole gardé ; la piste de la semaine doit désigner un circuit du mod | 7 |
| Serveur : signalisation multijoueur (WebSocket `/multiplayer/host`, `/join`, `GET /iceServers`) | goofy-server (signaling.rs) | À refaire | Même protocole ; côté Godot, WebRTC (data channels) via le plugin webrtc-native | 7 |
| Serveur : stockage des comptes, records, tournois (`store.rs`, gists GitHub ou fichiers) | goofy-server (store.rs) | À refaire | Garder tel quel ; aucune dépendance côté client | 7 |

### Protocole serveur à reprendre

- `GET /health`, `GET /` : état du serveur (réveil, Render gratuit).
- `POST /account/register, /account/login, /account/keyname` : comptes ; `POST /account/recover, /account/reset` : code de récupération.
- `GET|PUT /account/save` (avec `?have=<version>`), `POST /account/logout` : sauvegarde chiffrée et session (en-tête `Authorization`).
- `POST /account/password, /account/recovery` : mot de passe et récupération.
- `POST /account/presence`, `GET|POST /account/friends` : présence et amis.
- `GET /account/player?hash=|name=`, `GET /account/rankings?stat=` : carte du pilote et classements des joueurs.
- `POST /account/unlock` : objets débloqués.
- `GET /account/economy`, `POST /account/chest, /bundle, /craft, /scrap, /race, /finish, /starter, /coins` : pièces, coffres, packs, recyclage, gains.
- `GET|POST /account/market` : marché entre joueurs.
- `GET|POST /leaderboard`, `GET /leaderboardUserEntry`, `GET /carStyles`, `POST /carStyle`, `POST /invalidRecord`, GET `recordings` (route par défaut) : classements, fantômes, voitures des records.
- `GET /tournaments[?userTokenHash=]`, `POST /tournaments/create, /time, /stop` : tournois chrono.
- `GET /rooms?mod=`, `GET /trackOfTheWeek`, `GET /iceServers` : salles, piste de la semaine, serveurs ICE.
- WebSocket `/multiplayer/host?mod=&account=` et `/multiplayer/join?mod=` : messages `ping`/`pong`, `createInvite` (inviteCode, key), `joinInvite` (session, offer, version), `iceCandidate`, `joinDisconnect`, `declineJoin` (IncompatibleMods), `error` (TotalHostLimit, ExpiredInvite).

### Points à signaler

- Classements : les temps, replays et fantômes sont au format PolyTrack, et le paramètre `mod` / `build` sépare déjà les versions ; avec Strox (écart de quelques cm à 1 m) et de nouvelles pièces, il faut des classements séparés ou un champ de version moteur, sinon `invalidRecord` retirera des fantômes valides.
- Les classements de joueurs (`/account/rankings`) et l'économie ne dépendent pas du moteur : seuls les temps de piste, tournois chrono et gains « course payée sur rapport d'un autre joueur » en dépendent.
- localStorage à reprendre : `goofytrack.account` (session + clé), `goofytrack.account.times`, `goofytrack.pc`, `goofytrack.stats.<pc>`, `goofytrack.profile`, `goofytrack.badges`, `goofytrack.badgesSeen`, `goofytrack.bestPlace`, `goofytrack.frame`, `goofytrack.liveries`, `goofytrack.raceSettings`, `goofytrack.specialSeen`, `goofytrack.tournaments.credited` / `.entered`, plus les clés `polytrack_v5_prod_*` (profils, réglages, voitures débloquées).
- Risque cryptographique : la clé du compte vient d'un PBKDF2 à 310 000 tours et la clé « enveloppée » ; le code Rust doit produire exactement les mêmes octets que le JS (tests croisés), sinon les comptes existants ne se rouvrent plus. Le sha256 du jeton est aujourd'hui emprunté au bundle PolyTrack (à recoder).
- Risque de dépendances : `apex-economy.js` et `apex-rarity.js` utilisent le canvas du jeu (`ApexAccount.carImage`) et `catalogue.json` généré par build.js ; les identifiants de pièces (`pattern:12`…) doivent rester identiques pour que l'inventaire des joueurs reste valable. Le multijoueur suppose WebRTC (plugin en plus dans Godot) et un `mod`/build identique des deux côtés.

## C. Interface, multijoueur, manette, launcher

| Fonctionnalité | Source | Colonne | Pourquoi (une ligne) | Étape |
|---|---|---|---|---|
| Liste des rooms ouvertes (hôte, piste, mode, joueurs) et clic pour rejoindre | apex-lobby.js | À refaire | Écran du mod, protocole HTTP `/rooms` de goofy-server à garder | 7 |
| Code d'invitation sous la liste | apex-lobby.js | À adapter | Aujourd'hui rempli dans le champ du jeu PolyTrack puis bouton Join ; devient un champ natif | 7 |
| Interrupteur « room hors liste » à l'écran d'hébergement | apex-lobby.js | À refaire | Option du mod (`goofytrack.listedRoom`), reprise telle quelle | 7 |
| Envoi des infos de room au serveur toutes les 3 s | apex-lobby.js | À refaire | Logique réseau du mod, client Godot même protocole | 7 |
| Présence : la room en cours suit le compte, amis rejoignent depuis l'onglet Amis | apex-lobby.js | À refaire | Fonction du mod liée à apex-account et goofy-server | 7 |
| Accrochage aux sockets du multijoueur PolyTrack (hooks patch_bundle) | apex-lobby.js | À abandonner | N'existe que pour lire les sockets du jeu d'origine | 7 |
| Écrans hôte / rejoindre (barre haute, grand tableau des rooms, panneau à droite, bouton Héberger rouge) | apex-lobby.js, apex-theme.css §04 | À adapter | Écran PolyTrack retouché par CSS, à redessiner d'après la maquette | 6 |
| Tableau de session en direct (places qui glissent, records perso en violet, bandeau « qui s'améliore ») | apex-room.js | À refaire | Style « timing tower TV » propre au mod | 7 |
| Fantôme de room (meilleure course vue, rejouée à côté) | apex-room.js | À refaire | Fonction du mod, à brancher sur les replays de l'étape 4 | 4 |
| Capture de la course propre (échantillonnage 50 images) | apex-room.js | À adapter | Dépend du format des données du jeu PolyTrack, remplacé par les commandes Strox pas à pas | 4 |
| Messages du mod (type 255) entre joueurs du mod | apex-room.js | À adapter | Canal réservé par le protocole PolyTrack ; à remplacer par un canal propre sur goofy-server | 7 |
| Compatibilité avec joueurs PolyTrack non modifiés | apex-room.js | À abandonner | Plus de joueurs PolyTrack d'origine dans un jeu Godot | 7 |
| Rooms de course : qualifications, tour de formation, course à N tours | apex-room.js | À refaire | Système du mod à garder tel quel | 7 |
| Grille de départ (positions, grilles peintes Forest et Monaco) | apex-room.js | À adapter | Dépend des ids de pièces de départ (229, 241) et de la géométrie des circuits | 7 |
| Format tournoi course (2 essais, grille tirée au sort, tournoi gagné) | apex-room.js | À refaire | Règle du mod, circuits Forest et Monaco | 7 |
| Format endurance (stratégie, 10 à 20 min, carburant, pneus, stands) | apex-room.js | À refaire | Système du mod (apex-endurance) à garder | 7 |
| Comptage des tours par détecteurs de checkpoint et arrivée avec piste truquée (checkpoint haut) | apex-room.js | À abandonner | Contournement du wasm PolyTrack ; la logique de course Rust gère les tours | 4 |
| Feux de départ (5 feux), HUD de course, classement live, record du tour en violet | apex-room.js | À refaire | Écrans du mod (timing tower) | 6 |
| Intro de course et podium (appelés depuis apex-room) | apex-room.js | À refaire | Scènes du mod (apex-show.js, hors périmètre de ce fichier) | 7 |
| Écran « Changer de piste » reconstruit avec les boîtes du jeu | apex-room.js | À adapter | Détourne l'écran PolyTrack ; refait en écran natif avec mode, piste, confirmer | 7 |
| Vote d'une nouvelle session (majorité absolue, compte à rebours) | apex-room.js | À refaire | Règle du mod, popup en haut au centre | 7 |
| Goofy Coins de course (classement envoyé au serveur, deux comptes d'accord) | apex-room.js | À refaire | Économie du mod via goofy-server | 7 |
| Statistiques de profil (courses, victoires, podiums, tournois gagnés) | apex-room.js | À refaire | Données de compte du mod | 7 |
| Carte du joueur ouverte depuis la liste des joueurs, ajout en ami | apex-room.js | À refaire | Fonction du mod | 7 |
| Musique des résultats déclenchée par hook | apex-room.js | À adapter | Idée à garder, accroche patch_bundle à remplacer par un signal de scène | 7 |
| Options de room (format, tours, voitures solides, durée endurance), lecture seule pour les non-hôtes | apex-room.js | À refaire | Réglages du mod | 7 |
| Spectateur : voiture garée et cachée, caméra sur un autre joueur, liste des pilotes | apex-spectate.js | À refaire | Fonction du mod, côté interface et réseau | 7 |
| Vues de caméra : poursuite, large, embarquée, TV (points fixes au bord de la route) | apex-spectate.js | À refaire | Réglages propres au mod (distances, TV_AHEAD, TV_SIDE…) | 7 |
| Caméra libre (ZQSD, molette, souris) en room et dans le visualiseur de replay | apex-spectate.js | À refaire | Fonction du mod, à reprendre avec les replays | 7 |
| Décalage de caméra le temps de l'image puis remise de la caméra du jeu | apex-spectate.js | À abandonner | Contournement du rendu three.js de PolyTrack | 7 |
| Pastilles de noms des voitures (distance max 160 m) | apex-spectate.js | À adapter | Existent aujourd'hui dans le DOM du jeu ; à refaire en Label3D | 7 |
| Conduite à la manette (RT/LT, stick ou croix, A dernier checkpoint, Y recommencer, B caméra, Start pause) | apex-gamepad.js | À adapter | Aujourd'hui simule les touches du jeu ; en Godot, actions d'entrée directes (direction toujours tout ou rien) | 2 |
| Réglages manette (boutons, zone morte du stick, seuil des gâchettes, `localStorage`) | apex-gamepad.js | À adapter | Écran de réglages PolyTrack détourné et stockage navigateur | 6 |
| Curseur de menu manette (contour rouge, directions, A, B, LB/RB onglets, stick droit défilement) | apex-gamepad.js | À adapter | Aujourd'hui cherche les boutons du DOM ; Godot a la navigation par focus native | 6 |
| Légende des boutons et notifications | apex-gamepad.js | À refaire | Écran du mod (noms Xbox et PlayStation) | 6 |
| Pause : curseur sur les boutons de la course | apex-gamepad.js | À adapter | Dépend de la barre d'outils de PolyTrack | 6 |
| Visualiseur de commandes dessiné en manette (gâchettes, stick) dans les replays | apex-gamepad.js | À refaire | Fonction du mod, remplace les quatre flèches | 6 |
| Marque « record fait à la manette » (padRun) sur les classements | apex-gamepad.js | À refaire | Champ envoyé à goofy-server avec le record | 7 |
| Détection de manette branchée avant la page et reprise souris/manette | apex-gamepad.js | À abandonner | Contournement des navigateurs ; Godot gère les périphériques | 2 |
| Garage : peinture, pièces, aperçu de la voiture, onglets | apex-livery.js | À adapter | Garage de PolyTrack retouché ; pièces et modèles à refaire avec goofy-models | 6 |
| Trois livrées par profil, nom modifiable (crayon), choix instantané | apex-livery.js | À refaire | Système du mod (`goofytrack.liveries`, synchronisé avec le compte) | 6 |
| Couleur d'aileron et de casque indépendantes (boutons Auto et Origine) | apex-livery.js | À refaire | Fonction du mod | 6 |
| Changer de livrée en roulant (F3) et garage en roulant (F4, jeu en pause) | apex-livery.js | À refaire | Fonctions du mod | 6 |
| Visite du garage d'un autre joueur et vitrine d'ouverture de caisses | apex-livery.js | À refaire | Fonctions du mod liées à l'économie | 7 |
| Enregistrement au fil de l'eau, Annuler / Remettre (Ctrl+Z, Ctrl+Y) | apex-livery.js | À refaire | Fonction du mod | 6 |
| Rareté des pièces (couleur par rareté), pièces non possédées remises à la base | apex-livery.js | À refaire | Règle du mod (économie des caisses) | 7 |
| Lecture du profil par la clé `polytrack_v5_prod_user_slot` et styles de voiture sérialisés | apex-livery.js | À adapter | Format de sauvegarde PolyTrack dans le localStorage ; à convertir à la reprise de sauvegardes | 9 |
| Hooks `garage(api)`, `saved`, `parked`, `wingShow`… | apex-livery.js | À abandonner | Colle avec patch_bundle.js, n'existe pas en Godot | 6 |
| Thème : jetons de couleur, rayons, flou, ombres | apex-theme.css | À refaire | Charte V3.0, devient un Theme Godot | 6 |
| Écrans PolyTrack restylés par CSS (sélecteurs `#ui`, remplacement des icônes via `img[src$=…]`) | apex-theme.css | À abandonner | Technique de patch du DOM de PolyTrack, inutile en Godot | 6 |
| Launcher : bouton Jouer, case « lancer directement », Entrée | src/pages/index.astro, launcher.js | À abandonner | Décision 4 en attente ; à défaut le jeu Godot démarre directement | 9 |
| Launcher : plein écran, Quitter, ouvrir un lien | src/lib/client/tauri.js | À adapter | Remplacé par `DisplayServer`, `get_tree().quit()` et `OS.shell_open` | 9 |
| Launcher : zone de mises à jour (vérifier, télécharger, installer, redémarrer) | UpdatePanel.astro, updater.js | À adapter | Plugin Tauri updater ; il faut un autre mécanisme de mise à jour pour Godot | 9 |
| Commandes Tauri `quit`, `log_message`, `set_fullscreen`, `is_fullscreen`, `open_external`, `app_args` | src-tauri/src/window/ | À adapter | Équivalents Godot natifs (arguments : `OS.get_cmdline_args`, `--play`) | 9 |
| Reprise des sauvegardes Electron (LevelDB Chromium) et `mark_storage_migrated` | src-tauri/src/migration/ | À abandonner | Concerne la 2.29 vers Tauri ; seule reste la reprise du localStorage Tauri (étape 9) | 9 |
| Reprise du localStorage de la version Tauri (profil, pièces, voitures, réglages) vers Godot | src-tauri/src/ | À refaire | Exigé par l'étape 9 ; nouveau lecteur à écrire (le LevelDB peut servir de base) | 9 |
| Shim `window.electron` injecté dans la page | src-tauri/src/shim/ | À abandonner | N'existe que pour le jeu PolyTrack dans Tauri | 9 |

### Écrans de l'interface V3.0

- Chargement : logo grand au milieu, barre rouge fine dessous ; apex-splash.html et apex-screens.js ; apex-theme.css « 20 · loading » (l. ~3458) et « loading » (l. ~3001).
- Connexion / création de compte (premier démarrage, plein écran) : apex-account.js (hors périmètre) ; apex-theme.css « 19 · log in » (l. ~3426) et dialogues de compte (l. ~3086).
- Accueil : logo + version à gauche, liste de menu (Jouer en grand rouge, Quitter en dernier), colonne amis à droite, lecteur « Now playing », barre haute (profil, classements, pièces, amis, réglages) et barre basse (ambiance, fenêtre, notes, crédits) ; apex-home.js ; apex-theme.css « home » (l. ~2562 à 2823).
- Carte du pilote (profil, voiture dans un cadre, bandeau héros) : apex-account.js ; apex-theme.css l. ~2797.
- Sélection de piste (barre haute retour/onglets/recherche, Piste de la semaine à gauche, cartes) : apex-theme.css « 05 » (l. ~3041, ~443).
- Page d'une piste (carte, meilleurs temps en timing tower, fantômes) : apex-theme.css « 06 » (l. ~3104, ~622).
- Garage (en-tête retour/GARAGE/onglets, pièces en tuiles à gauche, couleurs à droite, barre d'actions) : apex-livery.js ; apex-theme.css « 03 » (l. ~3129, ~3545, ~1242).
- Fenêtre des livrées (3 emplacements) : apex-livery.js ; apex-theme.css (garage).
- Boutique et caisses : apex-economy.js ; apex-theme.css « 05 · shop » (l. ~3600) et boutique broadcast (l. ~2783).
- Multijoueur (héberger / rejoindre, tableau des rooms, code, mode hôte) : apex-lobby.js ; apex-theme.css « 04 » (l. ~3163, ~2991, ~2133).
- Room avant la course (panneau en haut à droite, joueurs, spectateurs, format) : apex-room.js ; apex-theme.css « 12 » (l. ~3386, ~2425, ~2468).
- Course : HUD (chrono, record, écart live, vitesse, rapport, régime, checkpoints), timing tower de room, feux de départ, vote ; apex-hud.js, apex-timer.js, apex-room.js ; apex-theme.css l. ~2824 à 2920, ~838, ~1396, ~1622, ~1752, ~1917.
- Menu pause et fin de course : apex-theme.css l. ~1109 et ~3012.
- Spectateur et caméra libre (bandeau SPECTATEUR, liste des pilotes, vues, aide des touches) : apex-spectate.js ; apex-theme.css l. ~2283.
- Replay (barre de temps en bas, barre d'outils) : apex-theme.css l. ~1044 et ~2318.
- Paramètres (barre haute, catégories à gauche, contrôles segmentés, réglages manette) : apex-screens.js, apex-gamepad.js ; apex-theme.css « 07 » (l. ~3268, ~789, ~2982).
- Tournois spéciaux : apex-tournament.js ; apex-theme.css « 14 » (l. ~3311).
- Notes de version, remerciements, classements, stratégie d'endurance : apex-notes.js, apex-rankings.js, apex-endurance.js ; apex-theme.css « 18 » (l. ~3345) et l. ~3017.
- Éditeur de pistes (hauteur en barre basse, colonne de pièces) : apex-editor.js ; apex-theme.css « 21 » (l. ~3469, ~1300).
- Mode manette (curseur rouge, légende, visualiseur de commandes) : apex-gamepad.js.
- Launcher (étape 9, selon la décision 4) : src/pages/index.astro, composants Header, PlayButton, UpdatePanel, Footer.

### Thème

- Surfaces « ink » : #07080b (950), #0a0c11, #11141b, #171b24, #222835, #2f3747 (600), plus verre `rgba(10,12,17,.72)` et `.9` avec flou 22 px.
- Texte : #f3f5f8, atténué à 68 %, 62 % et 36 % ; lignes `rgba(255,255,255,.09)` et `.18`.
- Accent rouge #e00a14 (anneau `rgba(224,10,20,.55)`) ; bon #4ff0a1 (en ligne), mauvais #ff3d3d, alerte #ffb020, meilleur tour violet #9b5cff, record perso vert #2bb673, plus lent / or des Goofy Coins #f7c21a.
- Polices : Barlow (texte courant) et Barlow Condensed (titres, libellés, chiffres, majuscules espacées), chargées depuis Google Fonts dans `goofy-build` ; à embarquer en fichiers dans Godot (licence OFL).
- Rayons très petits (2, 4, 6, 8 px), coins nets dans les écrans « broadcast » ; boutons secondaire (fond sombre, bord clair), clair (sélection), primaire rouge ; contrôles segmentés à option choisie en blanc.
- Icônes : `assets/images/ui/` (21 SVG en traits de 24 px venant de Figma : back, play, gear, users, pencil, window, music, close, copy, trophy, flag, coin, coin-gold, eye, ghost, lock, recycle, replay, user, arrow, quit-red) ; logo `assets/images/goofytrack-logo.svg`, icône d'appli `goofytrack_icon.svg/.ico/.icns`.
- Le launcher utilise les mêmes jetons via Tailwind (`bg-ink-900`, `border-t-accent`, `font-cond`).

### Points à signaler

- Presque tout l'écran de PolyTrack (liste des pistes, paramètres, multijoueur, garage) est PolyTrack retouché par CSS : la maquette Figma est la vraie source, `apex-theme.css` ne donne que les valeurs ; décision 5 (lien Figma) bloquante pour l'étape 6.
- Toute la logique de room d'apex-room.js (2231 lignes) mêle règles du mod (vote, format, tournoi, endurance, grille) et accroches à PolyTrack ; à séparer en un crate Rust de règles et un client réseau Godot, sur le même protocole goofy-server.
- Les livrées et le profil sont lus dans les clés `localStorage` de PolyTrack (`polytrack_v5_prod_*`) : l'étape 9 doit définir un format de sauvegarde Godot et un convertisseur.
- apex-room.js appelle apex-show.js (intro, podium), apex-endurance.js et apex-town.js (grilles peintes), hors de mon périmètre : à inventorier ailleurs.
- Les textes sont bilingues (`tr(fr, en)`, bascule sur `window.apexLanguage`) alors que le projet dit « textes visibles en français » : décision de langue à confirmer pour Godot.

