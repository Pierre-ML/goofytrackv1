# GoofyTrack

Jeu de course pour Windows, macOS et Linux, né de [PolyTrack](https://www.kodub.com) 0.6.3. Une application [Tauri](https://tauri.app) à installer depuis les [Releases](https://github.com/Pierre-ML/goofytrackv1/releases/latest) : elle contient le jeu et se met à jour toute seule.

> GoofyTrack part des fichiers de PolyTrack 0.6.3, distribués ici avec l'accord de Kodub ([`game/base/`](game/base/)). Ils sont dans l'application : pas besoin d'installer PolyTrack.

**Version actuelle : 2.30** 
Le détail de chaque version est dans les [patch notes](docs/PATCHNOTES.md).

![Menu principal](docs/images/menu.jpg)

## Ce que ça change

**Voiture**
- Nouvelles Carrosseries de F1, et la **Laguna GT de Dash** (mythique, avec son motif blanc et ses jantes Laguna GT Monaco GP) : une vraie voiture de route, posée sur les mêmes roues et la même hitbox que les F1, qui prend tous les motifs, ailerons et jantes
- Nouvelles personnalisations : 16 livrées redessinées pour la nouvelle carrosserie

![Garage](docs/images/garage.jpg)

**Interface « Apex »**
- Interfaces améliorées ; depuis la 2.30, le style « Pit Wall TV » de la maquette Figma sur tous les écrans (polices Barlow, angles nets), un accueil en liste avec une colonne tournoi / amis / musique (`apex-home.js`) et un HUD de course façon télé
- **Marché** (2.30) : les joueurs se vendent leurs pièces de coffre en Goofy Coins, 5 % de frais ; onglet Marché de la Boutique (`apex-economy.js`, `crates/goofy-server/src/market/`)
- Les couleurs, rayons et ombres sont des variables en tête de `apex-theme.css`.

**Graphismes**
- Ombres plus douces et un peu plus marquées.
- Ciel plus profond avec un halo autour du soleil, nuages plus lumineux.
- Pièces de piste ombrées en lissé : virages, pentes, loopings, barrières et piliers n'ont plus de facettes visibles. Seul l'ombrage change, calculé une fois au chargement ; la géométrie, qui sert aussi aux collisions, reste identique.
- Ambiances au choix depuis l'écran d'accueil (jour, heure dorée, crépuscule, couvert) : seules les couleurs du ciel et de la lumière changent, sans coût en performance.
- Montagnes redessinées : relief plus fin, chaîne lointaine, roche, neige, forêts de sapins ou rochers selon l'environnement (`apex-scenery.js`).
- Ces changements ne touchent ni les voitures ni la physique. Les réglages sont en tête de `apex-gfx.js` et `apex-scenery.js`.

**Aides au pilotage** (solo et multijoueur)
- Mini-carte : le tracé de la piste, votre voiture en flèche et, dans une room, les autres joueurs en points. La touche M (réglable dans Paramètres > Contrôles) l'affiche ou la masque.
- Les touches portent le nom de celles de votre clavier : en AZERTY, on accélère avec Z et on tourne avec Q et D.
- Le bouton **Paramètres** de la barre en haut à gauche ouvre les réglages pendant une partie, en solo comme dans une room : touches, graphismes, son, sans quitter la piste.
- Écart en direct : pendant le tour, votre avance ou votre retard sur votre meilleur tour de la session, mesuré en continu le long de la piste et pas seulement aux points de contrôle.

**Multijoueur**
- Liste des rooms : l'écran Multijoueur affiche les rooms ouvertes (hôte, piste, mode, joueurs) ; un clic sur « Rejoindre » suffit, sans code. Le code d'invitation reste possible en dessous, et l'hôte peut garder sa room hors de la liste.
- Tableau des 5 meilleurs temps de la room, affiché pendant la course.
- Fantôme du meilleur tour vu dans la room, rejoué à côté de vous.
- **Mode spectateur** : « Regarder » sur le tableau de la room (ou dans la liste des rooms, à côté de « Rejoindre ») gare votre voiture, la cache aux autres et met la caméra sur un autre pilote. ← → (ou Q D) change de pilote, C change de vue (poursuite, large, embarquée, TV), F passe en caméra libre. Un spectateur ne prend pas de place sur la grille d'une course, ne bloque pas son départ ni son arrivée et n'a pas de collisions. « Reprendre le volant » le remet en piste ([`apex-spectate.js`](game/mod/apex-spectate.js)).
- **Caméra libre** (spectateur et replays) : Z Q S D ou les flèches pour avancer, E et A pour monter et descendre, Maj pour aller vite, la molette règle la vitesse, cliquer-glisser pour regarder. Dans le visionneur de replays, F (ou le bouton en haut) l'active et F ou Échap en sort.
- Les rooms passent par le serveur GoofyTrack (voir plus bas) : un code d'invitation reste valable tant que l'hôte est dans la room, et seuls les joueurs qui ont exactement le même build du mod peuvent la rejoindre.

**Environnement Riviera**
- Un quatrième environnement, à côté d'Été, Hiver et Désert, à choisir dans l'éditeur (Réglages de la piste > Environnement) : la côte méditerranéenne de Monaco GP pour n'importe quelle piste.

**Circuits**
- Une catégorie « Circuits », en tête des pistes officielles, avec Killer Loop et **Monaco GP** : le vrai tracé du Grand Prix de Monaco, à l'échelle (3,3 km, 35 m de dénivelé), au milieu de la principauté en low poly.
- **Montbéliard** : la boucle des boulevards autour de la vieille ville (1,8 km), sur le vrai plan du centre : chaque bâtiment est à sa place, avec le château des ducs de Wurtemberg sur son rocher, le temple Saint-Martin, les halles, la gare, l'Allan et le canal.
- **Spa-Francorchamps** : le circuit du Grand Prix de Belgique à l'échelle (7 km), avec son vrai relief : la descente vers l'Eau Rouge, le Raidillon, la montée de Kemmel jusqu'aux Combes, 100 m plus haut que Stavelot. Forêts des Ardennes, stands et tribunes à leur place.
- **Strasbourg** : le tour des quais de la Grande Île (4 km), l'Ill tout autour, la cathédrale et sa flèche de 142 m au milieu, les Ponts Couverts et leurs tours, la place de la République.
- **Dijon** : le tour des boulevards de la vieille ville (4,4 km) : place Darcy et la porte Guillaume, la République, le boulevard Carnot ; au centre, le palais des Ducs et la tour Philippe le Bon, Saint-Bénigne et son toit de tuiles vernissées.
- **Forest Speedway** : un circuit de Grand Prix imaginaire dans une vallée boisée au pied des montagnes (3,1 km, un peu plus d'une minute au tour), dans l'esprit de Trial Mountain : un tracé en 8 qui repasse sur un pont au-dessus de sa propre route, des esses serrés, une montée en lacets à flanc de montagne entre des parois de roche, un tunnel sous le sommet, puis la descente vers le pont. Une ligne droite avec une grille de départ peinte (16 cases, où le mode Course place les voitures) et une voie des stands, fermée par un mur invisible sauf pendant les tournois endurance. Une route de 18 m de large pour doubler, des barrières en retrait : de l'herbe qui freine un peu et des bacs à graviers qui freinent beaucoup. Le sol est solide jusqu'à la forêt : une voiture qui passe par-dessus une barrière retombe sur l'herbe. Stands (garages aux couleurs des équipes, muret des stands), tour de contrôle, tribunes, sapins, rochers et un lac. Sur Forest Speedway et Monaco GP, la voiture apparaît posée sur la route au départ au lieu d'y retomber.
- **Goofy Coaster** : un grand huit de 3,7 km dessiné dans le vide, pour s'amuser : grande descente, looping, sauts, virage relevé à 72°, tire-bouchon, vagues et dos de chameau.
- Ces pistes ont leur propre classement en ligne, partagé entre tous les joueurs du mod et tenu par le serveur GoofyTrack : records, position, fantômes et replays comme sur les pistes officielles.

**Profil et compte GoofyTrack**
- Badge de profil en haut à gauche du menu principal : votre voiture (redessinée à chaque changement de livrée), votre drapeau, votre pseudo et l'état du compte. Un clic ouvre la carte du profil : pistes bouclées, meilleure place en ligne sur les circuits du mod, tournois joués et gagnés, pistes perso, garage. C'est là qu'on change de pseudo, de drapeau et de badges (« Modifier le profil », sans quitter l'accueil : le jeu expose ses profils à `apex-account.js` par `window.GoofyGame`) et de profil (« Changer de profil », import compris). Badges : jusqu'à deux à côté du pseudo, « creator » (`CREATOR_IDS`), « vip » (`VIP_IDS`, des numéros de joueurs ou des noms de connexion, `2,3,befasel,teknah` par défaut) et les badges comptés (distance, temps, vitesse). Depuis la 2.26, le podium d'un circuit du mod n'est plus un badge : il débloque les cadres bronze, argent et or. Le serveur sait qui possède quoi (`server/accounts.js`) ; il retire au démarrage les records listés dans `PURGED_RECORDS` (`nom:ms`, les anciens records de « Julio » par défaut, `server/records.js`).
- Garage : il ne s'occupe que de la voiture. Le bouton « Livrées » garde trois designs par profil : choisir une livrée la met sur la voiture, « Enregistrer » y garde les modifications, les deux autres sont garées à côté (`apex-livery.js`). Chaque motif, jante, échappement, aileron et carrosserie a un nom et une rareté (Commun gris, Rare vert, Très rare bleu, Épique violet, Légendaire jaune, Mythique rouge, Icône bleu-vert) qui fait le cadre de sa tuile, les plus rares en bas de la liste (`apex-rarity.js`). Les Icônes (de vrais designs de F1, comme la McLaren MP4/7A 1992) gardent leurs couleurs et ne se choisissent qu'une fois débloquées : le serveur dit qui les possède (`UNLOCKS`, `server/accounts.js`) ; les motifs 16 et suivants (Monaco GP Edition, les éditions des circuits, Goofy Signature…) sont ceux du mod (`build_patterns.js`, ajoutés à la liste du jeu par `patch_bundle.js`, dans un ordre à ne jamais changer).
- Depuis cette carte, avec un pseudo et un mot de passe, vos profils, records et fantômes, pistes perso et réglages vous suivent sur chaque PC où vous vous connectez.
- Chaque compte a un numéro de joueur (#0001, #0002…). Onglet **Amis** : ajoutez vos amis par leur numéro, voyez qui est en ligne, et rejoignez en un clic la room où se trouve un ami, qu'il l'héberge ou qu'il l'ait rejointe.
- Sur la page d'une map, le nom du créateur ouvre sa fiche de joueur quand un compte porte ce nom : stats, meilleure place, circuits créés, ajout en ami.
- La sauvegarde est fusionnée à la connexion (le meilleur temps de chaque piste est gardé), puis synchronisée toute seule. Elle est chiffrée avec votre mot de passe : le serveur ne peut pas la lire, et un mot de passe oublié ne se réinitialise pas. Détails dans les [patch notes V2.13](docs/PATCHNOTES.md) et dans [Comptes](#comptes).

**Collisions entre voitures**
- Dans une room « Course », les voitures sont solides les unes pour les autres, en permanence : essais libres, qualifications, tour de formation et course. On se pousse, on se bloque, un choc à l'arrière propulse la voiture de devant, un choc de côté fait tourner.
- « Collisions activées » s'affiche sous le classement de la room. Pas de collisions dans les rooms Casual et Compétitif.
- Détails et limites dans les patch notes [V2.4](docs/PATCHNOTES.md#v24--collisions-entre-voitures) et dans les [limites connues](#limites-connues).

**Mode course**

Sur l'écran « Héberger », un troisième mode **Course** s'ajoute à Casual et Competitive, avec ses options : nombre de tours (1 à 20), qualifications et tour de formation. L'hôte peut encore les changer dans la room, entre deux courses. Une course enchaîne :

1. **Entraînement** : chacun roule librement, le tableau affiche les 5 meilleurs temps.
2. **Qualifications** (optionnel) : tours chronométrés libres depuis le départ, le meilleur de chacun compte. L'hôte passe à la suite quand il veut.
3. **Tour de formation** (optionnel) : un tour non chronométré depuis la grille. La course part quand tout le monde l'a bouclé (ou quand l'hôte la lance).
4. **Course** : grille dans l'ordre des qualifications (ou des temps de la room), où chaque voiture part réellement de son emplacement, cinq feux rouges, puis N tours. Le tableau donne le classement en direct (tour en cours, écarts) et un bandeau affiche votre tour et votre dernier temps au tour.
5. **Résultats** : classement final, puis retour à l'entraînement.

Les courses en plusieurs tours demandent un **circuit** : une piste dont la ligne d'arrivée est posée juste derrière le départ (à moins de 50 m), avec ses checkpoints sur le tour. Sur une piste qui ne boucle pas, la course se fait en un seul tour. Le mod ajoute une catégorie **Circuits** en tête des pistes officielles, avec le circuit « Killer Loop », un rectangle en route large ([`tracks/killer_loop.track`](assets/tracks/killer_loop.track), généré par [`make_loop_track.js`](game/mod/dev/make_loop_track.js), à coller dans la console du jeu). Les pistes du mod sont déclarées dans [`tracks.rs`](crates/goofy-build/src/tracks.rs) ; le classement en ligne du jeu ne les connaît pas, leurs records vont donc au [serveur GoofyTrack](#classements-des-circuits-du-mod).

![Départ d'une course](docs/images/race.jpg)

**Tournois**

L'onglet **Tournois** de la sélection des pistes (à la place de l'ancien onglet Communauté) et le format des rooms Course proposent trois formes de tournoi. Gagner un tournoi compte +1 dans « Tournois gagnés » sur la carte de joueur.

- **Tournoi chrono** (onglet Tournois) : un joueur choisit une piste (officielle ou du mod) et une durée de 10 minutes à 3 jours, il devient l'hôte et peut le terminer plus tôt. Chaque tour bouclé sur la piste pendant ce temps est envoyé au serveur GoofyTrack, en solo comme en room (pas les tours d'une course, partis de la grille). Le meilleur temps à la fin gagne. Le jeu du vainqueur compte la victoire dès qu'il voit le résultat ([`apex-tournament.js`](game/mod/apex-tournament.js), [`tournaments/`](crates/goofy-server/src/tournaments/)).
- **Tournoi course** (Héberger > Course > format « Tournoi course ») : nombre de tours, tour de formation (l'hôte peut lancer la course avant que tout le monde l'ait bouclé), qualifications en **2 tentatives chronométrées** par pilote, sinon grille tirée au sort. Le premier arrivé gagne le tournoi.
- **Tournoi endurance** (format « Endurance ») : une course de 15 à 20 minutes. Avant le départ, chacun choisit sa stratégie : **grand réservoir** (110 L, moteur bridé), **petit réservoir** (55 L, moteur à fond) ou **freins et pneus** (80 L, freins qui ne faiblissent pas, pneus qui s'usent beaucoup moins). L'accélérateur consomme l'essence, la distance, les freinages et les virages usent les pneus (la voiture tourne et freine moins bien). La voie des stands est ouverte : s'y arrêter remplit le réservoir, y rester 4 secondes change les pneus, limiteur à 80 km/h. Réservoir vide : la voiture se traîne jusqu'aux stands. Quand le temps est écoulé, chaque voiture termine en repassant la ligne ; le plus de tours gagne ([`apex-endurance.js`](game/mod/apex-endurance.js)).
- Les tournois course et endurance demandent un circuit avec une vraie grille de départ et des stands : pour l'instant seul **Forest Speedway** (`TOURNAMENT_CIRCUITS` dans [`apex-room.js`](game/mod/apex-room.js)). Pour en ajouter un : une grille peinte (`PAINTED_GRIDS`), la position de sa voie des stands, et une seconde pièce de route sans le mur des stands (`open_road` dans [`goofy-circuits`](crates/goofy-circuits/), sa somme de contrôle dans `assets/tracks/<circuit>/checksums.json`).

## Patch notes

Le détail de chaque version est dans [PATCHNOTES.md](docs/PATCHNOTES.md), et dans le jeu avec le bouton **Patch notes** du menu principal.

## Installation

### Pour jouer

1. Téléchargez la dernière version sur la page des [Releases](https://github.com/Pierre-ML/goofytrackv1/releases/latest) : l'installeur Windows (`GoofyTrack-Setup.exe`, lien stable : `.../releases/latest/download/GoofyTrack-Setup.exe`), le `.dmg` pour macOS, ou l'`AppImage` / le `.deb` pour Linux.
2. Installez-la et lancez **GoofyTrack**. Pas besoin de PolyTrack, de Node.js ni de quoi que ce soit d'autre : tout est dans l'application.
3. Les mises à jour se font toutes seules : à chaque lancement, l'écran d'accueil de l'application vérifie s'il y a une nouvelle version, la télécharge, l'installe et relance le jeu.

**Si vous veniez de l'ancienne version (Electron)** : au premier lancement, l'application reprend automatiquement vos sauvegardes (temps, pistes, réglages) de l'ancien GoofyTrack, qu'elle trouve dans `%APPDATA%\GoofyTrack` (Mac : `~/Library/Application Support/GoofyTrack`). L'ancien dossier n'est pas modifié ; vous pouvez le supprimer ensuite. Si votre ancien updater lance la construction, il affiche le message qui renvoie vers la page des Releases.

Sur Mac et Linux, l'application n'est pas signée par un éditeur reconnu : macOS peut demander de l'ouvrir depuis **Réglages Système > Confidentialité et sécurité** (**Ouvrir quand même**). Pour désinstaller, utilisez le désinstalleur du système (ou supprimez l'application).

### Pour développer

Prérequis : [Node.js](https://nodejs.org) 22.12 ou plus récent, [Rust](https://www.rust-lang.org/tools/install) avec la cible WebAssembly (`rustup target add wasm32-unknown-unknown`), et les dépendances système de [Tauri 2](https://v2.tauri.app/start/prerequisites/) (sous Windows, WebView2, déjà présent sur Windows 10 et 11 ; sous Linux, webkit2gtk et ses outils).

```bash
npm install
npm run game:build     # construit le jeu dans public/game/ (crate Rust goofy-build)
npm run desktop:dev    # lance l'application (construit le jeu, puis Astro, puis Tauri)
npm run desktop:build  # fabrique les installeurs (dans target/release/bundle/) ; sous Windows, copie aussi le setup en GoofyTrack-Setup.exe (bundle/release/)
npm run dev            # le launcher seul, dans un navigateur (http://localhost:4321)
npm run check          # vérifie les types Astro
cargo test --workspace # tests Rust
cargo run -p goofy-server                      # le serveur multijoueur en local
cargo run -p goofy-circuits -- circuit spa     # outils de circuits (monaco, stunt, forest, osm, heights)
cargo run -p goofy-assets -- engine-sound      # outils d'assets (calibra, laguna, livery-map, icns)
npm run version:set 2.31.0   # change la version (package.json, seule source de vérité)
```

`npm run game:build` reconstruit le jeu à partir de `game/base/` : relancez-le après chaque modification du code du mod. La version vient de `package.json` (`2.30.0`) ; le jeu construit est servi par l'application sous `/game/index.html` (l'écran d'accueil est à `/`).

### Le dépôt

Les fichiers du jeu sont dans [`game/base/`](game/base/) : ceux de PolyTrack 0.6.3 (code, sons, modèles, pistes, images), avec les textes affichés renommés en GoofyTrack et le moteur physique appelé `goofytrack_physics`. Les préfixes des codes de piste (`PolyTrack1`, `PolyTrack2`) restent, pour que les pistes exportées se chargent toujours. Le crate `goofy-build` ([`crates/goofy-build`](crates/goofy-build/)) les copie dans `public/game/`, puis y applique le mod.

L'application (`src-tauri/` pour le Rust, `src/` pour le launcher Astro) est faite avec [Tauri 2](https://tauri.app) : une fenêtre qui affiche le jeu avec la vue web du système (WebView2 sous Windows). Elle donne au jeu un `window.electron` de compatibilité (quitter, plein écran, arguments, journal, retour à l'écran de mise à jour), pour que le code du jeu et des `apex-*.js` reste le même qu'avec l'ancienne application. Plein écran : F11, Alt+Entrée. Les sauvegardes (temps, pistes, réglages) restent dans le stockage de l'application.

### Publier une version

1. Ajoutez les [patch notes](docs/PATCHNOTES.md), lancez `npm run version:set X.Y.Z` (met `package.json` à jour) et commitez.
2. Poussez sur `main` : la CI [`.github/workflows/build.yml`](.github/workflows/build.yml) lit la version de `package.json`. Si le tag `vX.Y.Z` existe déjà, elle s'arrête là. Sinon elle construit l'application pour Windows (un seul installeur NSIS, aussi publié sous le nom fixe `GoofyTrack-Setup.exe`), macOS et Linux, publie la release `vX.Y.Z` avec les fichiers de mise à jour, puis supprime toutes les autres releases et leurs tags.
3. Les joueurs reçoivent la version à leur prochain lancement. Le jeu compare aussi sa version au dernier tag au lancement (`apex-update.js`) : `2.30` et `2.30.0` sont la même version.

Secrets à définir dans les réglages du dépôt (**Settings > Secrets and variables > Actions**) :

- `TAURI_SIGNING_PRIVATE_KEY` et `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` : la clé qui signe les mises à jour ;
- `TAURI_UPDATER_PUBKEY` : la clé publique correspondante, que l'application utilise pour vérifier les mises à jour.

Les deux clés se génèrent avec `npx tauri signer generate` (depuis la racine du dépôt). Gardez la clé privée : sans elle, plus aucune mise à jour ne peut être publiée pour les applications déjà installées.

## Compatibilité en ligne

- **Classements** : tous les classements, pistes officielles comprises, sont tenus par le serveur GoofyTrack. Le jeu n'envoie plus rien aux serveurs de PolyTrack, et les records faits avant la 2.29 sur les pistes officielles restent sur le classement de PolyTrack. Les temps faits pendant une course (qualifications, formation, course) ne sont ni enregistrés ni envoyés.
- **Rooms** : le mod n'utilise pas les serveurs de PolyTrack pour le multijoueur. Les joueurs sans le mod (ou avec un autre build) ne peuvent donc pas rejoindre une room GoofyTrack, et un joueur GoofyTrack ne peut pas rejoindre une room du jeu d'origine.
- **Jeu modifié** : le jeu d'origine refuse le multijoueur s'il détecte une physique ou des fichiers modifiés. Le mod lève ce blocage pour ses propres rooms : vous pouvez changer le jeu comme vous voulez, du moment que tous les joueurs installent le même build.

## Serveur multijoueur

La partie elle-même se joue en pair-à-pair (WebRTC entre l'hôte et chaque joueur). Un serveur ne sert qu'à distribuer les codes d'invitation et à mettre en relation l'hôte et les joueurs qui le rejoignent. Le mod utilise le sien, dans [`crates/goofy-server`](crates/goofy-server/) : un petit serveur Rust (axum) qui parle le même protocole que celui de PolyTrack.

- **Codes** : six caractères (sans 0/O ni 1/I), valables tant que l'hôte reste connecté. Minuscules, espaces et tirets sont acceptés à la saisie.
- **Liste des rooms** ([`apex-lobby.js`](game/mod/apex-lobby.js)) : le jeu qui héberge envoie toutes les 3 s, sur sa connexion au serveur, ce que la liste montre de la room (`roomInfo` : hôte, piste, mode, joueurs, phase de course, visible ou non). `GET /rooms?mod=<build>` rend les rooms visibles de ce build ; l'écran Multijoueur l'interroge toutes les 4 s et rejoint une room en remplissant son code à la place du joueur.
- **Build** : à chaque `npm run game:build`, une empreinte des fichiers du mod est calculée (affichée par le build, et dans l'infobulle de la première ligne en bas du menu). Le serveur refuse un joueur dont l'empreinte diffère de celle de l'hôte, avec un message clair dans le jeu. Après une modification, tout le monde doit donc installer la même version.
- **Adresse** : `DEFAULT_SERVER_URL` dans [`config.rs`](crates/goofy-build/src/config.rs). La variable d'environnement `GOOFY_SERVER` la remplace le temps d'un build (par exemple `http://localhost:8787/` pour un test local).

### Mettre le serveur en ligne (Render, gratuit)

1. Poussez ce dépôt sur GitHub.
2. Sur [render.com](https://render.com), créez un compte, puis **New > Blueprint** et choisissez le dépôt : le fichier [`render.yaml`](render.yaml) décrit le service (crate `crates/goofy-server`, offre gratuite).
3. Une fois le service déployé, copiez son adresse (`https://<nom>.onrender.com/`, avec la barre oblique finale) dans `DEFAULT_SERVER_URL` de `crates/goofy-build/src/config.rs`, puis publiez une nouvelle version (voir [Publier une version](#publier-une-version)).

Sur l'offre gratuite, le serveur s'endort après 15 minutes sans connexion et met jusqu'à une minute à se réveiller. Le jeu l'appelle dès son lancement pour qu'il soit prêt quand vous ouvrez le multijoueur. Une room déjà ouverte n'est pas concernée : la connexion de l'hôte le garde éveillé.

### Classements des circuits du mod

Le serveur tient aussi les classements, ceux des pistes du mod comme ceux des pistes officielles ([`records/`](crates/goofy-server/src/records/)) : un record par joueur et par piste, son meilleur temps, avec le replay. Le jeu les interroge avec les mêmes requêtes que le classement de PolyTrack ; un record ne compte que s'il vient du même joueur que les précédents (signature tirée de son jeton PolyTrack).

Sur l'offre gratuite de Render, le disque est effacé à chaque redémarrage. Pour garder les records, le serveur les écrit dans un **Gist secret** de votre compte GitHub :

1. Sur GitHub, **Settings > Developer settings > Personal access tokens > Tokens (classic) > Generate new token**, en ne cochant que **gist**, sans date d'expiration (ou en pensant à le renouveler).
2. Sur Render, dans le service, **Environment** : ajoutez la variable `GITHUB_TOKEN` avec ce jeton, puis redéployez.

Au démarrage, le serveur retrouve son Gist (« GoofyTrack records », fichier `goofytrack-records.json`) ou le crée. Les records arrivent quelques secondes après le réveil du serveur et sont enregistrés au plus 5 secondes après chaque nouveau temps. Sans `GITHUB_TOKEN`, ils vont dans `records.json` (dossier `GOOFY_DATA_DIR`, par défaut le dossier courant) (pratique en local). Le serveur ne rejoue pas les tours : comme entre amis, on fait confiance aux temps envoyés.

### Comptes

Le serveur garde aussi la sauvegarde de chaque compte ([`accounts/`](crates/goofy-server/src/accounts/), côté jeu [`apex-account.js`](game/mod/apex-account.js)), avec le même `GITHUB_TOKEN`, dans un second Gist secret (« GoofyTrack accounts », un fichier par compte). Sans `GITHUB_TOKEN`, ils vont dans `accounts.json`. **Sur Render, sans `GITHUB_TOKEN`, les comptes sont effacés à chaque mise en veille** (la page `/health` dit où ils sont gardés).

- **Mot de passe** : il ne quitte jamais le PC. Le jeu en tire deux clés (PBKDF2, 310 000 tours) : l'une chiffre la sauvegarde (AES-GCM, après compression), l'autre sert à se connecter et le serveur n'en garde qu'une empreinte (scrypt). Le serveur ne stocke donc qu'un bloc illisible, et ne peut pas réinitialiser un mot de passe.
- **Sauvegarde** : une liste d'entrées (profil, record, piste perso, réglage), chacune avec l'heure de sa dernière modification. Une suppression reste dans la liste, pour être reportée sur les autres PC. Deux sauvegardes se fusionnent entrée par entrée : le meilleur temps pour un record, la plus récente pour le reste.
- **Synchronisation** : au lancement, le jeu attend la sauvegarde du compte (8 secondes au plus) avant de lire la sienne. Ensuite, elle est envoyée 4 secondes après chaque changement. Chaque envoi porte le numéro de la version de départ : si un autre PC a envoyé entre-temps, le serveur répond 409 avec la version plus récente, que le jeu fusionne avant de renvoyer.
- **Renommer un compte** : `RENAMED_ACCOUNTS` (`ffff:Dash` par défaut) renomme un compte au démarrage du serveur. Le compte garde son premier nom pour dériver ses clés (le jeu le demande avant de se connecter, `POST /account/keyname`) : même mot de passe, même sauvegarde, même code de secours, et l'ancien nom se connecte encore.
- **Amis** : chaque compte reçoit un numéro public dans l'ordre de création (#0001, #0002…). `RESERVED_IDS` garde des numéros pour certains pseudos (`julio:7777,shyn:1` par défaut : le #7777 reste à Julio et le #0001 à Shyn même si un autre compte est créé avant ; un compte de ce pseudo qui a un autre numéro prend le sien au démarrage du serveur, ses amis suivent), `CREATOR_IDS` (`7777,1` par défaut) donne la coche « créateur ». Le jeu envoie sa présence toutes les 30 s (profil affiché, au menu ou en jeu). Un joueur est en ligne pendant 75 s après la dernière. Le jeu qui héberge une room ajoute la session du compte à l'adresse du serveur multijoueur (`&account=`) : le serveur sait ainsi à qui est la room. Un joueur qui a rejoint une room en donne le code avec sa présence ; il ne compte que tant que la room est ouverte. Le code n'est montré qu'aux amis du joueur. La présence et les rooms restent en mémoire, sans être enregistrées.
- **Fiches de joueur** : avec sa présence, le jeu envoie les stats de la carte de profil (pistes bouclées, circuits du mod, pistes perso) et l'identifiant public du joueur sur les classements. `/account/player?name=` les rend à n'importe qui, avec sa meilleure place sur les classements du serveur. Le nom du créateur d'une map est relié au compte de même nom (les noms de compte sont uniques). L'auteur des circuits du mod est donné dans [`tracks.rs`](crates/goofy-build/src/tracks.rs).
- **Limites** : 10 connexions ratées par pseudo toutes les 15 minutes, 5 créations de compte par adresse et par heure, 10 sessions (PC) par compte, 500 comptes, 8 Mo par sauvegarde, 100 amis et 50 demandes en attente par compte.

### Connexion entre joueurs

Le serveur fournit des serveurs STUN publics (Google, Cloudflare), qui suffisent sur la plupart des connexions domestiques. Si un joueur n'arrive pas à rejoindre (« la connexion a échoué »), son réseau bloque probablement le pair-à-pair direct (certains réseaux 4G, d'entreprise ou d'école) : il faut alors ajouter un serveur TURN. Créez-en un gratuitement (par exemple chez [Metered](https://www.metered.ca/stun-turn) ou Cloudflare Calls), puis renseignez-le sur Render dans la variable d'environnement `ICE_SERVERS`, au format `[{"urls":"turn:...","username":"...","credential":"..."}]`.

### Tester en local

```bash
cargo run -p goofy-server --release   # le serveur, sur le port 8787 (variable PORT)
```

Dans un autre terminal, construisez le jeu pointé sur ce serveur et lancez l'application :

```bash
GOOFY_SERVER=http://localhost:8787/ npm run game:build
npm run desktop:dev
```

## Limites connues

- Collisions : chaque joueur voit les autres avec un léger retard (le temps du réseau), compensé en prolongeant leur trajectoire. Un contact n'est donc pas exactement le même sur les deux écrans, et une voiture qui change brutalement de direction peut être touchée à quelques dizaines de centimètres de l'endroit où elle est dessinée. Les voitures sont testées comme des rectangles vues de dessus : on ne monte pas sur une autre voiture, et deux voitures à plus de 90 cm de hauteur d'écart se croisent sans se toucher.
- Les collisions s'appuient sur l'emplacement des données de la voiture dans la mémoire du moteur physique de la version 0.6.3 ; elles sont vérifiées à chaque utilisation et, si elles ne correspondent pas, les voitures se traversent simplement. Dans la console du jeu, `ApexCollide.debug().physics` indique chaque seconde le nombre de contacts traités et de recherches échouées (`failedScans`).
- Tours multiples : la physique du jeu termine une course dès l'arrivée franchie avec tous les checkpoints. Pendant une course en plusieurs tours, elle reçoit donc la piste avec un checkpoint de plus, hors d'atteinte au-dessus du circuit, et c'est le mod qui compte les tours. Conséquence : à partir du 2e tour, le compteur de checkpoints du jeu reste plein, et « revenir au dernier checkpoint » ramène au dernier checkpoint du tour (et non à celui que vous venez de passer).
- Recommencer pendant une course renvoie sur la grille et remet votre compteur de tours à zéro ; le chrono de course, lui, continue.
- Les temps de course sont mesurés sur l'horloge de chaque joueur depuis l'extinction des feux, à quelques centièmes près selon la latence.
- Le fantôme est reconstruit à partir des positions reçues pendant que vous êtes dans la room (20 par seconde). Un record établi avant votre arrivée n'a pas de fantôme.
- L'aileron avant dépasse la boîte de collision d'origine et peut traverser un mur lors d'un choc frontal.
- La version macOS n'a pas été vérifiée sur un vrai Mac : le premier lancement (et le message de macOS sur une app non signée par Apple) reste à confirmer.
- Le mod cible exactement la version 0.6.3 : les modifications du code s'appuient sur le code minifié de cette version et le script s'arrête si elles ne s'appliquent pas.

## Organisation du code

L'application de bureau (Tauri 2 et Astro) est à la racine du dépôt, le jeu et le mod dans `game/`, les données dans `assets/`, les crates Rust dans `crates/`, la CI dans `.github/workflows/`. Le détail est dans [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).

| Dossier | Rôle |
|---|---|
| `src/` | Le launcher Astro/Tailwind : écran d'accueil, mises à jour (`layouts/`, `components/`, `lib/client/`) |
| `src-tauri/` | L'application Tauri 2 en Rust : fenêtre, migration des sauvegardes Electron, shim `window.electron` |
| `crates/` | Crates Rust : `goofy-build` (construit le jeu dans `public/game/`, jamais commité), `goofy-logic` (calculs du mod en WebAssembly : collisions, sable, endurance, boîte de vitesses, géométrie des décors), `goofy-models` (voiture et livrées), `goofy-server` (serveur multijoueur), `goofy-assets` (outils d'assets), `goofy-circuits` (outils de circuits) |
| `scripts/` | `set-version.mjs` |
| `docs/` | `ARCHITECTURE.md`, `PATCHNOTES.md`, `images/` (captures) |
| `game/` | `base/` : les fichiers du jeu (PolyTrack 0.6.3) ; `mod/` : les scripts `apex-*.js`, le thème et l'écran d'accueil du mod ; `mod/dev/` : scripts à coller dans la console du jeu |
| `assets/` | Les données : `audio/`, `images/`, `models/`, `tracks/` (pistes du mod), `maps/` (cartes et relevés des circuits) |

| Fichier | Rôle |
|---|---|
| `game/base/` | Les fichiers de base du jeu (issus de PolyTrack 0.6.3), que le build copie puis modifie |
| `crates/goofy-models/`, `crates/goofy-build/src/patch/` | Génération procédurale du modèle 3D de la voiture et des 16 livrées ; points d'accroche ajoutés au code du jeu |
| `assets/models/laguna.bin`, `goofy-assets laguna` | Carrosserie Laguna Coupé : le modèle 3D de la Renault Laguna Coupé 2008 (OBJ) réduit à sa carrosserie, classée par matière (peinture, noir, chrome, vitres, phares, feux), que `goofy-models` cale sur les roues du jeu |
| `game/mod/apex-room.js` | Tableau de room, fantôme, mode course et tournois course et endurance |
| `game/mod/apex-tournament.js` | Onglet Tournois : tournois chrono (liste, création, classement, bandeau en piste, envoi des temps, victoires comptées) |
| `game/mod/apex-endurance.js` | Tournoi endurance : choix de la stratégie, essence, pneus, arrêts aux stands (page du jeu et moteur physique) |
| `game/mod/apex-show.js` | Présentation du circuit avant les feux et podium à la fin d'une course |
| `game/mod/apex-update.js` | Au lancement du jeu, la fenêtre « Mise à jour disponible » quand une release plus récente est publiée (le bouton renvoie à l'écran de mise à jour de l'app, par `window.electron.openLauncher`) |
| `docs/PATCHNOTES.md`, `apex-notes.js` | Notes de version, et le bouton « Patch notes » du menu principal qui les affiche (sans les paragraphes « Mise à jour » ni les sections « Outils ») |
| `game/mod/apex-gfx.js` | Rendu : ombres, ciel, ambiances, ombrage lissé des pièces de piste |
| `game/mod/apex-hud.js` | Mini-carte et écart en direct ; noms des touches selon le clavier (AZERTY) |
| `game/mod/apex-records.js` | Classements des pistes du mod : signature des records envoyés au serveur GoofyTrack |
| `game/mod/apex-account.js` | Badge et carte de profil du menu principal ; compte GoofyTrack : sauvegarde chiffrée, fusion et synchronisation avec le serveur ; amis, présence et « Rejoindre » |
| `game/mod/apex-scenery.js` | Décor : montagnes, forêts, rochers, côte de l'environnement Riviera ; affiche la ville des circuits qui en ont une |
| `game/mod/apex-monaco.js` | Décor de Monaco GP généré à partir du tracé : ville, port et yachts, Casino, Fairmont et tunnel, stands et tribunes, Rocher, collines |
| `game/mod/apex-town.js` | Décors des circuits construits sur des cartes réelles (Spa-Francorchamps, Montbéliard, Strasbourg, Dijon) et de Forest Speedway : bâtiments, rues, cours d'eau, forêts, relief, monuments |
| `game/mod/apex-collide.js` | Collisions entre voitures en course (page du jeu et moteur physique) |
| `game/mod/apex-sand.js` | Bacs à graviers et herbe : le moteur physique ralentit une voiture qui roule dedans (Forest Speedway) |
| `goofy-circuits monaco`, `assets/maps/monaco_gps.json`, `game/mod/dev/monaco_track.js`, `assets/tracks/monaco/` | Circuit Monaco GP : tracé GPS réel, générateur de la route, fichier de piste, fichiers produits |
| `goofy-circuits circuit`, `osm`, `heights`, `game/mod/dev/circuit_track.js` | Circuits sur cartes réelles : description de chaque circuit, extrait OpenStreetMap réduit, altitudes, générateur de la route, fichier de piste |
| `goofy-circuits forest`, `assets/maps/forest_line.json`, `assets/maps/forest_osm.json` | Forest Speedway : le tracé dessiné à la main (lignes droites et virages) et ses hauteurs, le pont, la voie des stands, les bacs à graviers et l'herbe, la grille et les abords, construit ensuite par `goofy-circuits circuit` (qui fait aussi le sol solide tout autour) ; `goofy-circuits forest --svg plan.svg` dessine le plan |
| `goofy-circuits stunt`, `assets/tracks/coaster/` | Goofy Coaster : la piste décrite mouvement par mouvement, et les fichiers produits |
| `assets/maps/*_osm.json`, `assets/maps/spa_gps.json`, `assets/maps/spa_heights.json`, `assets/tracks/<circuit>/` | Leurs données (plans réduits, relevé et altitudes de Spa) et les fichiers produits |
| `game/mod/apex-theme.css` | Thème de l'interface |
| `assets/images/` | Icône du jeu (`goofytrack_icon.svg`, sa version `.ico`, et `.icns` pour Mac, faite à partir du `.ico` par `goofy-assets icns` ; l'app Tauri s'en sert pour ses icônes), icônes de l'environnement Riviera |
| `assets/images/goofytrack-logo.svg` | Logo du menu principal |
| `assets/audio/` | Musiques du jeu, de Teknah (menus : « Vroum Vroum » et « GALACTIV » à tour de rôle ; « WAITING » au choix des pistes, « SPACING OUT » au garage, « EMPTY » à la Boutique, « RÉSULTATS » aux résultats) ; le lecteur « En cours » du menu : `apex-music.js` |
| `assets/tracks/` | Pistes du mod (catégorie Circuits) : liste, codes, miniatures |
| `crates/goofy-server/`, `render.yaml` | Serveur multijoueur (codes d'invitation, mise en relation, classements des pistes du mod, comptes, tournois chrono) et son déploiement sur Render |

## Licence

Le code du mod est sous licence MIT (voir [`LICENSE`](LICENSE)). Les fichiers de [`game/base/`](game/base/) viennent de PolyTrack, qui appartient à Kodub, et sont distribués avec son accord ; ils ne sont pas sous licence MIT.

Les musiques du dossier [`audio/`](assets/audio) (« Vroum Vroum », « GALACTIV », « WAITING », « SPACING OUT », « EMPTY », « RÉSULTATS ») et la pochette [`images/goofytrack_ost_cover.png`](assets/images/goofytrack_ost_cover.png) sont de Teknah / GoofyTrack.

Le tracé du Circuit de Monaco ([`assets/maps/monaco_gps.json`](assets/maps/monaco_gps.json)) vient de [bacinger/f1-circuits](https://github.com/bacinger/f1-circuits), sous licence MIT, Copyright (c) 2019-2025 Tomislav Bacinger.
