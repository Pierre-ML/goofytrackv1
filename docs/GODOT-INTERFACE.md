# Interface de GoofyTrack V3.0 : spécification pour Godot

Document de l'étape 6 du passage à Godot (`docs/PASSAGE-GODOT.md`). Il décrit, écran par écran, l'interface actuelle (jeu construit dans `public/game/`, observé dans Chrome sans affichage, 1600×900) pour la refaire dans Godot. Les captures sont dans `docs/interface/` (30 PNG).

## 1. Méthode et limites

- Observation du jeu en marche (captures, textes visibles) + lecture des scripts du mod (`game/mod/apex-*.js`, `apex-theme.css`) et de `docs/PATCHNOTES.md`. Les fichiers compilés de PolyTrack (`game/base/`, `*.bundle.js`) n'ont pas été lus.
- Les captures ont été prises hors ligne, sans compte, sauf les écrans qui exigent un compte (accueil connecté, garage, boutique, carte du pilote, profil, classements des joueurs) : ils ont été pris avec un compte de test (voir la note de fin). Les listes de pistes, de classements et de tournois montrent les données publiques du serveur (lecture seule).
- Non capturés : résultats de fin de course en solo (la voiture ne démarrait pas après la navigation par les menus), recyclage, onglets Vendre / Mes annonces, carte du pilote (statistiques, amis), sécurité du compte, mot de passe oublié, fenêtre de mise à jour (`apex-update.js`), barre de chargement, feux de départ / podium / vote en room, mode endurance, création d'un tournoi (réservée à son créateur). Leurs textes sont donnés d'après le code.
- Les textes du mod viennent de `tr(fr, en)` (la langue suit `window.apexLanguage`, français ou anglais, changée entre deux chargements). Quelques textes sont restés en français seulement (chaînes `content:` de `apex-theme.css`, voir l'annexe B).

## 2. Principes communs à tous les écrans

- **Thème « Pit Wall TV »** (`apex-theme.css`) : fond encre `#07080b` à `#2f3747` (du plus sombre au plus clair), texte `#f3f5f8`, accent rouge `#e00a14`, bon / vert `#4ff0a1`, meilleur temps violet `#9b5cff`, record personnel vert `#2bb673`, lent / or `#f7c21a`. Rayons de 2 à 8 px, filets fins, titres en capitales condensées.
- **Polices** : Barlow, Barlow Condensed (OFL, déjà dans le socle Godot), ForcedSquare (texte du jeu d'origine).
- **Barre du bas** (ambiance) : titre du morceau en cours (Teknah), bouton musique. Morceaux : `Vroum Vroum` (menu), `GALACTIV`, `EMPTY` (boutique), `SPACING OUT` (garage), `RÉSULTATS`, `WAITING` (attente en room). Clé `goofytrack_music_enabled`.
- **Bandeaux et toasts** : alertes en haut (mise à jour, tournoi, badge gagné, « Manette connectée : … »), fenêtres de confirmation modales.
- **Accès** : hors ligne, sans compte, un voile « OBLIGATOIRE POUR JOUER » (`apex-account.js`) couvre l'accueil. Décision à prendre pour Godot : le conserver ou laisser jouer en local (le chef a décidé la conduite et les classements d'abord, donc commencer sans voile).
- **Manette** (`apex-gamepad.js`) : curseur à contour rouge qui saute d'élément en élément ; croix ou stick gauche déplacent (répétition 380 ms puis 120 ms), A clique, B retour, LB / RB changent d'onglet, stick droit défile, gauche / droite règlent les curseurs. Légende « VALIDER / RETOUR / ONGLETS » affichée 6 s. En course : RT accélère, LT freine, stick gauche ou croix = direction (tout ou rien), A point de passage, Y recommencer, B caméra cockpit, Start / Menu pause. Réglages : zone morte 25 %, seuil des gâchettes 30 %, réaffectation des boutons.
- **Langue** : tous les textes passent par `godot/traductions/textes.csv` (`keys,fr,en`). La liste complète des paires du mod est en annexe A.

## 3. Carte de navigation

```
Splash/chargement -> Accueil
Accueil -> Jouer (liste des pistes) | Multijoueur | Garage | Boutique | Carte du pilote | Classements
          | Tournois | Éditeur | Paramètres | Patch notes | Remerciements | Connexion/Compte | Quitter
Liste des pistes -> Page de piste -> Course -> Pause -> (Reprendre | Recommencer | Réglages | Quitter vers la piste)
                                    Course -> Résultats -> (Rejouer | Page de piste) ; Page de piste -> Replay/Spectateur -> Statistiques
Multijoueur -> Héberger (réglages) -> Room/Lobby -> Course en room -> Podium / vote -> Lobby
Multijoueur -> Rejoindre (liste des rooms, code)
Garage -> Peinture / Livrées / Motifs -> retour Garage ; Boutique -> Coffres | Marché | Recyclage | Gagner
Carte du pilote -> Badges | Statistiques | Amis | Modifier le profil
Paramètres -> Graphismes | Audio | Commandes (clavier) | Commandes manette | Compte
```

## 4. Données : local et serveur

Local (localStorage) :
`goofytrack.account`, `.account.times`, `.profile`, `.profile.thumbnail`, `.stats.<pc>`, `.pc`, `.keyboardLayout`, `.minimapHidden`, `.inputsHidden`, `.raceSettings`, `.liveries`, `.badges`, `.badgesSeen`, `.badgesSeenVmax`, `.bestPlace`, `.frame`, `.tournaments.credited` / `.entered`, `.specialSeen`, `.enduranceSetup`, `.gamepad`, `.gamepad.runs`, `.listedRoom`, `goofytrack_patchnotes_seen`, `goofytrack_ambiance`, `goofytrack_music_enabled`, `apexTrackLength`. PolyTrack : `polytrack_v5_prod_{settings,key_bindings,user_N,unlocked_car_styles,is_music_enabled,totw_id,migrated,startup_info}`.

Serveur (`serveur/src/main.rs`, axum) :
`/health`, `/iceServers`, WebSocket `/multiplayer/host` et `/multiplayer/join`, `/rooms`, `/leaderboard`, `/leaderboardUserEntry`, `/recordings`, `/carStyle(s)`, `/invalidRecord`, `/trackOfTheWeek`, `/tournaments` (+ `/create`, `/stop`, `/time`), `/account/{register,login,logout,save,presence,friends,player,rankings,keyname,password,recovery,recover,reset,unlock,economy,chest,bundle,scrap,craft,market,finish,race,coins}`.

## 5. Écrans

Légende de priorité : **P1** premier jeu Godot (conduite, circuits du mod, chrono, classements), **P2** ensuite, **P3** plus tard. Origine : « mod » = écran du mod (script cité) ; « PolyTrack restylé » = écran du jeu d'origine habillé par `apex-theme.css` (à refaire entièrement).

### 01 Splash (`01-splash.png`)
- Origine : PolyTrack restylé. Logo centré sur fond sombre, courte attente puis accueil. P1 (minimal).
- Texte : le logo seul. Fin : arrivée à l'accueil.

### 02 Connexion (`02-connexion.png`)
- Origine : mod, `apex-account.js`. Fenêtre au centre : onglets Créer un compte / Se connecter, champs identifiant et nom affiché, mot de passe, boutons de validation, lien « mot de passe oublié ».
- Textes : voir annexe A (`apex-account.js`, 244 paires : erreurs « Identifiant ou mot de passe incorrect. » / « Wrong account ID or password. », « Serveur injoignable (pas d'internet ?). » / « Server unreachable (no internet?). », etc.).
- Données : `POST /account/register|login|logout`, clé `goofytrack.account`. Manette : curseur dans la fenêtre, clavier virtuel du système. P3 (P2 si le multijoueur arrive).

### 03 Accueil (`03-accueil.png`)
- Origine : mod, `apex-home.js`. Zones : bandeau haut (pseudo, drapeau, solde de GC, « Se connecter » hors ligne), grandes tuiles de navigation, piste de la semaine (avec ses dates), bandeau d'actualités, barre d'ambiance en bas.
- Hors ligne : « ANONYMOUS », « Se connecter », « – GC ».
- Textes : annexe A (`apex-home.js`, 16 paires) ; en anglais un résidu français sous la piste de la semaine (dates « 7 DÉC. - 14 DÉC. »).
- Données : `/trackOfTheWeek`, solde via `/account/economy`, `goofytrack.profile`. Destinations : voir la carte de navigation. Manette : curseur sur les tuiles, A ouvre. P1 (version minimale : Jouer, Paramètres, Quitter).

### 04 Liste des pistes (`04-pistes-liste.png`)
- Origine : PolyTrack restylé (`apex-screens.js` pour les compléments). Colonne d'onglets (Officielles, Mod, Communauté, Personnelles), liste défilante avec vignette, nom, longueur (`apexTrackLength`), difficulté, et mon meilleur temps. Fond : la piste survolée.
- Données : pistes de `assets/tracks/` (8 circuits du mod ; PolyTrack garde ses 17 pistes officielles, décision 10), records locaux. Manette : haut / bas, LB / RB onglets, A ouvre la page de piste. P1.

### 05 Page de piste (`05-page-piste.png`)
- Origine : PolyTrack restylé + mod. Gauche : nom, auteur, vignette, boutons Jouer, Replay, Éditer. Droite : classement (rang, drapeau, pseudo, temps, voiture, icône manette pour les records à la manette), onglets Global / Amis / Moi.
- Données : `/leaderboard`, `/leaderboardUserEntry`, `/recordings` pour les replays. Actions : Jouer lance la course ; clic sur une ligne lance le replay de ce pilote. P1 (classement lisible hors ligne en lecture seule).

### 06 Course et chrono télé (`06-course-hud.png`)
- Origine : mod, `apex-timer.js`, `apex-hud.js`, `apex-frame.js`. En haut au centre, le **chrono télé** : tuile « MEILLEUR / BEST » à gauche, bloc central (drapeau + nom du pilote, temps `m:ss.mmm` en gros, rangée de secteurs S1..Sn colorés vert / violet / jaune / gris), tuile « ÉCART / GAP » à droite (négatif vert « ahead », positif rouge « behind », format `±0.000`). Titre « CHRONO · EN COURS » pendant la course. Bas droite : compteur de vitesse avec rapport et 12 voyants de régime (7 verts, 3 jaunes, 2 rouges). Bas gauche : mini-carte (touche M, `goofytrack.minimapHidden`), affichage des touches (touche I, `goofytrack.inputsHidden`). Compteur de points de passage `0/3`. Delta en direct (`apex-hud.js`).
- Données : calculées par le moteur (Strox) ; meilleur temps de `goofytrack.account.times`. En replay, chaque secteur est un chapitre cliquable.
- Manette : voir section 2. P1 (premier écran à faire).

### 07 Pause (`07-pause.png`)
- Origine : PolyTrack restylé. Voile sombre, boutons : Reprendre, Recommencer, Réglages, Quitter. Manette : Start ouvre et ferme, B ferme. P1.

### 08 Replay / spectateur (`08-replay-spectateur.png`)
- Origine : mod, `apex-spectate.js`. Barre de temps du jeu d'origine + chrono télé en mode replay (secteurs cliquables = chapitres), pilote suivi, vitesses de lecture, caméra. Données : `/recordings` ou replay `.gtrp` local. P1 (lecture des replays déjà faite à l'étape 4, ajouter l'habillage).

### 09 Replay, statistiques (`09-replay-statistiques.png`)
- Origine : mod, `apex-show.js`. Panneau de statistiques du tour (vitesses, secteurs, comparaison au record). Calculé à partir du replay. P2.

### 10 Garage (`10-garage.png`)
- Origine : mod, `apex-livery.js`. Voiture 3D au centre sur plateau, onglets (Peinture, Livrées, Motifs, Pièces / Couleurs), panneau de choix à droite, bouton Équiper. Musique `SPACING OUT`. Données : `polytrack_v5_prod_unlocked_car_styles`, `goofytrack.liveries`, `/carStyle(s)`. Textes : annexe A (`apex-livery.js`, 27 paires) et chaînes du thème « PIÈCES », « COULEURS », « GARAGE ». P2.

### 11 Garage, peinture (`11-garage-peinture.png`)
- Nuancier de couleurs par pièce (carrosserie, jantes, aileron, etc.), aperçu en direct. P2.

### 12 Garage, livrées (`12-garage-livrees.png`)
- Liste de livrées enregistrées (`goofytrack.liveries`) avec vignettes, Enregistrer / Supprimer / Équiper. P2.

### 13 Boutique, coffres (`13-boutique-coffres.png`)
- Origine : mod, `apex-economy.js`. Onglets Coffres, Marché, Recyclage, Gagner ; cartes de coffres avec prix en GC, cadeau quotidien. Musique `EMPTY`. Données : `/account/economy`, `/account/chest`, `/account/bundle`. Textes : annexe A (`apex-economy.js`, 188 paires, `apex-rarity.js`, 5 paires). P3 (serveur).

### 14 Boutique, ouverture d'un coffre (`14-boutique-ouverture-coffre.png`)
- Animation d'ouverture, objet gagné avec sa rareté (couleur par rareté), bouton Continuer. P3.

### 15 Boutique, marché (`15-boutique-marche.png`)
- Annonces des autres joueurs, filtres, achat ; onglets Vendre et Mes annonces (non capturés : « Rien à vendre pour l'instant… », « EN VENTE · 0 / 10 », « HISTORIQUE »). Données : `/account/market`. P3.

### 16 Boutique, gagner (`16-boutique-gagner.png`)
- Liste des moyens de gagner des GC (défis, tournois, records). Données : `/account/coins`, `/account/race`, `/account/finish`. P3.

### 17 Carte du pilote (`17-carte-pilote.png`)
- Origine : mod, `apex-profile.js`. Carte façon licence : photo (`goofytrack.profile.thumbnail`), pseudo, numéro de pilote, drapeau, niveau, cadre (`goofytrack.frame`), meilleures places. Onglets Carte, Badges, Statistiques, Amis. Données : `/account/player`, `goofytrack.stats.<pc>`. P3.

### 18 Carte, badges (`18-carte-badges.png`)
- Grille de badges gagnés / à gagner, nouveaux marqués (`.badgesSeen`). P3.

### 19 Modifier le profil (`19-modifier-profil.png`)
- Pseudo, drapeau du pays, photo, cadre. Données : `/account/keyname`, `goofytrack.profile`. P3.

### 20 Classements des joueurs (`20-classements-joueurs.png`)
- Origine : mod, `apex-rankings.js` (36 paires). Tableau des meilleurs joueurs (rang, drapeau, pseudo, points), filtre par période. Données : `/account/rankings`. P2 (les classements par piste sont en P1, voir 05).

### 21 Paramètres (`21-parametres.png`)
- Origine : PolyTrack restylé. Onglets Graphismes, Audio, Commandes, Manette ; curseurs, cases, listes. Données : `polytrack_v5_prod_settings`, `key_bindings`. Manette : gauche / droite règlent les curseurs. P1 (volume, commandes, qualité).

### 22 Paramètres, commandes manette (`22-parametres-manette.png`)
- Origine : mod, `apex-gamepad.js` (27 paires). Zone morte 25 %, seuil de gâchette 30 %, réaffectation des boutons (« appuie sur un bouton »). Clé `goofytrack.gamepad`. P1.

### 23 Patch notes (`23-patch-notes.png`)
- Origine : mod, `apex-notes.js`, texte de `docs/PATCHNOTES.md`. Liste des versions défilante, point « nouveau » tant que `goofytrack_patchnotes_seen` n'est pas à jour. P3.

### 24 Remerciements (`24-remerciements.png`)
- Texte statique défilant (Kodub, musique de Teknah, polices, contributeurs). P3.

### 25 Tournois (`25-tournois.png`)
- Origine : mod, `apex-tournament.js` (66 paires). Liste des tournois en cours et à venir, piste, durée restante, inscription, classement. Données : `/tournaments`, `/tournaments/time`, clés `.tournaments.entered` et `.credited`. P3.

### 26 Multijoueur (`26-multijoueur.png`)
- Origine : mod, `apex-lobby.js` (25 paires). Liste des rooms (`/rooms`), champ de code, boutons Héberger et Rejoindre. P3.

### 27 Héberger une course (`27-heberger-course.png`)
- Origine : mod, `apex-room.js`. Choix de la piste, réglages de la course (tours, mode, endurance), « CRÉER LA ROOM », aide « COMMENT ÇA MARCHE » (chaînes en dur dans le thème). WebSocket `/multiplayer/host`. P3.

### 28 Room, lobby (`28-room-lobby.png`)
- Liste des joueurs avec statut prêt, code de la room (« CODE »), chat, bouton Lancer pour l'hôte, musique `WAITING`. En course : feux, podium, vote (non capturés). WebSocket `/multiplayer/join`. P3.

### 29 Éditeur de pistes (`29-editeur.png`)
- Origine : PolyTrack restylé + `apex-editor.js` (33 paires). Vue 3D, palette de pièces à gauche, outils en haut, réglages de piste. Écran lourd en 3D. P3 (déjà un projet à part).

### 30 Mode manette, menu (`30-manette-menu.png`)
- Curseur rouge sur un élément, légende « VALIDER / RETOUR / ONGLETS » en bas. À reproduire comme comportement du socle, pas comme écran. P1.

Écrans non capturés : résultats de course (temps final, record battu, meilleurs secteurs, boutons Rejouer / Page de piste, musique `RÉSULTATS`) ; popup de mise à jour (« Mise à jour disponible » / « Update available », boutons « Jouer quand même » / « Play anyway ») ; endurance (`apex-endurance.js`, 33 paires) ; chargement (barre de progression).

## 6. Priorité du premier jeu Godot (décision 6)

1. Conduite : HUD (06), pause (07), résultats, replay (08).
2. Circuits du mod et sélection : liste (04), page de piste (05).
3. Chrono et classements (06, 05, lecture seule du serveur).
4. Accueil et paramètres minimaux (03, 21, 22), mode manette (30).
5. Le reste (garage, boutique, profil, multijoueur, tournois, éditeur) ensuite.

## 7. Plan de lots (6 agents, fichiers disjoints)

Tous dépendent du socle d'interface (`godot/` : thème, composants, pile d'écrans, navigation clavier et manette, `textes.csv`). Chaque lot a son dossier de scènes et de scripts, et ajoute ses clés dans un fichier de traduction à part fusionné à la fin.

| Lot | Écrans | Données | Dépend de |
|---|---|---|---|
| L1 Course | 06, 07, résultats, 08, 09 | local (moteur, `.gtrp`) | socle |
| L2 Pistes | splash, 03 (minimal), 04, 05, classements par piste | local + `/leaderboard` en lecture | socle, L1 pour Jouer |
| L3 Réglages | 21, 22, 23, 24, popups, 30, curseur manette | local | socle |
| L4 Garage et boutique | 10 à 12, 13 à 16 | local + `/account/economy` | socle, L5 pour le compte |
| L5 Compte et social | 02, 17 à 20, 25 | serveur `/account/*`, `/tournaments` | socle |
| L6 Multijoueur et éditeur | 26 à 28, 29 | WebSocket `/multiplayer/*`, `/rooms` | socle, L1, L2 |

Ordre conseillé : L1, L2 et L3 en parallèle d'abord (tout en local), L5 puis L4 ensuite, L6 en dernier. Les lots L4 à L6 ont besoin d'un client du serveur (HTTP + WebSocket) commun, à écrire par L5.

## 8. Notes de fin

- Un compte de test a été créé par erreur sur le serveur de production au début de la session (identifiant `testgodot`, nom « Testeur Godot », numéro #0017, +5 020 GC de cadeau, un coffre gratuit ouvert). Aucune API ne permet de le supprimer : à retirer côté serveur (variable `REMOVED_ACCOUNTS`). Les captures 03, 10 à 19, 20 et 23 ont été prises avec lui ; les captures 05 et 20 montrent des pseudos publics du classement réel.
- Le reste des essais (créations de room, enregistrements) est passé par un serveur local.

## Annexe B. Textes en dur dans le thème et le jeu

Chaînes `content:` de `apex-theme.css`, en français seulement, à traduire : « PIÈCES », « COULEURS », « GARAGE », « HÉBERGER UNE ROOM », « CRÉER LA ROOM », « RÉGLAGES DE LA COURSE », « COMMENT ÇA MARCHE », « CODE », et la phrase d'aide de l'hôte.
Boutons de course : MEILLEUR / BEST, CHRONO · EN COURS, ÉCART / GAP. Morceaux : `Vroum Vroum`, `GALACTIV`, `EMPTY`, `SPACING OUT`, `RÉSULTATS`, `WAITING`.

## Annexe A. Paires français / anglais du mod

Extraites des appels `tr(fr, en)` de 14 fichiers `game/mod/apex-*.js` (719 paires). Format : français | anglais.

### apex-account.js

- La sauvegarde du compte ne se déchiffre pas avec ce mot de passe. | The account's save does not decrypt with this password.
- Serveur injoignable (pas d'internet ?). | Server unreachable (no internet?).
- Identifiant ou mot de passe incorrect. | Wrong account ID or password.
- Cet identifiant est déjà pris. | This account ID is taken.
- Trop d'essais, réessayez dans quelques minutes. | Too many attempts, try again in a few minutes.
- Session expirée : reconnectez-vous. | Session expired: log in again.
- Le serveur démarre, réessayez dans un instant. | The server is starting, try again in a moment.
- Erreur du serveur | Server error
- Sauvegarde récupérée depuis un autre PC. | Save received from another PC.
- Demande d'ami | Friend request
- ${out.requests} demandes en attente · F2 pour ouvrir votre profil | ${out.requests} requests waiting · F2 opens your profile
- Une demande en attente · F2 pour ouvrir votre profil | One request waiting · F2 opens your profile
- Voir | Show
- Voir le profil de  | See the profile of 
- fr | en
- Connectez-vous à votre compte GoofyTrack. | Log in to your GoofyTrack account.
- Pas assez de GC. | Not enough GC.
- Vous avez déjà toutes les pièces de ce pack. | You already own every part of this pack.
- Coffre régulier déjà ouvert : revenez dans un moment. | Regular crate already opened: come back in a while.
- Mon profil | My profile
- Amis | Friends
- Garage | Garage
- Changer de livrée | Switch livery
- Paramètres | Settings
- Menu du joueur | Player menu
- Échap | Escape
- Touche fixe | Fixed key
- Chrono sélectionné | Selected time
- ${n} chronos sélectionnés | ${n} times selected
- max | max
-  (vous) |  (you)
- Désélectionner | Deselect
- Tout désélectionner | Deselect all
- ${MAX_GHOSTS} chronos au plus à la fois. | ${MAX_GHOSTS} times at most at once.
- Voir le profil | See the profile
- Recherche du profil… | Looking for the profile…
- Pas de compte GoofyTrack | No GoofyTrack account
- Regarder le chrono | Watch the time
- Regarder les chronos | Watch the times
- Fantômes | Ghosts
- Cliquez sur plusieurs chronos de joueurs pour affronter et regarder plusieurs fantômes à la fois (jusqu'à ${MAX_GHOSTS}). | Click several players' times to race and watch several ghosts at once (up to ${MAX_GHOSTS}).
- Regarder mon chrono | Watch my time
- Affronter ce fantôme | Race this ghost
- Affronter les fantômes (${n}) | Race the ghosts (${n})
- Ne plus affronter son fantôme | Stop racing their ghost
- Affronter son fantôme | Race their ghost
- Voir son profil | See their profile
- Déjà ${MAX_GHOSTS} fantômes choisis : retirez-en un pour en ajouter un autre. | ${MAX_GHOSTS} ghosts picked already: take one off to add another.
- Astuce : choisissez jusqu'à ${MAX_GHOSTS} joueurs du classement pour affronter tous leurs fantômes en même temps. | Tip: pick up to ${MAX_GHOSTS} players of the board to race all their ghosts at once.
- Annuler | Cancel
- Recharger | Reload
- à l'instant | just now
- il y a ${m} min | ${m} min ago
- il y a ${Math.round(m / 60)} h | ${Math.round(m / 60)} h ago
- ${countText(family, n)} parcourus | ${countText(family, n)} driven
- ${countText(family, n)} au volant | ${countText(family, n)} at the wheel
- ${countText(family, n)} atteints | ${countText(family, n)} reached
- ${countText(family, n)} en multijoueur | ${countText(family, n)} online
- ${countText(family, n)} gagné${plural(n, '', 's')} | ${countText(family, n)} won
- ${countText(family, n)} officielle${plural(n, '', 's')} bouclée${plural(n, '', 's')} | ${countText(family, n)} finished
- Parcourir ${countText(family, n)} | Drive ${countText(family, n)}
- Rouler ${countText(family, n)} | Drive for ${countText(family, n)}
- Atteindre ${countText(family, n)} | Reach ${countText(family, n)}
- Gagner ${n} course${plural(n, '', 's')} en multijoueur | Win ${n} multiplayer race${plural(n, '', 's')}
- Gagner ${n} tournoi${plural(n, '', 's')} | Win ${n} tournament${plural(n, '', 's')}
- Boucler ${n} pistes officielles | Finish ${n} official tracks
- un circuit du mod | a mod circuit
- Co-créateur de GoofyTrack | GoofyTrack co-creator
- VIP de GoofyTrack | GoofyTrack VIP
- Nouveau statut ! | New status!
- Nouveau badge ! | New badge!
- Offert par l'équipe GoofyTrack : affiché d'office à côté de votre nom | Given by the GoofyTrack team: always shown next to your name
- ${done} : mettez-le sur votre profil | ${done}: put it on your profile
- ${done} : connectez-vous à un compte pour l'afficher | ${done}: log in to an account to show it
- Se connecter | Log in
- Synchronisation… | Syncing…
- Hors ligne | Offline
- Synchronisé | Synced
- Profil | Profile
- Compte  | Account 
- Aucun compte sur ce PC | No account on this PC
- Connectez-vous à un compte GoofyTrack pour gagner des badges et les afficher à côté de votre nom. | Log in to a GoofyTrack account to earn badges and show them next to your name.
- Badges gagnés :  | Badges won: 
- Modifier mes badges | Edit my badges
- Sur votre profil | On your profile
- Podiums des circuits | Circuit podiums
- Montez sur le podium du classement d'un de ces circuits : le badge reste tant que vous gardez la place. | Get on the podium of one of these circuits' boards: the badge stays while you hold the place.
- Votre statut | Your status
- Affiché d'office à côté de votre nom, avec un contour violet : il ne prend pas de place de badge | Always shown next to your name, with a violet ring: it takes no badge place
- Affiché d'office à côté de votre nom : il ne prend pas de place de badge | Always shown next to your name: it takes no badge place
- Au volant | Driving
- Distance parcourue | Distance driven
- Temps au volant | Time driving
- Vitesse moyenne | Average speed
- Vitesse max | Top speed
- Arrivées | Finishes
- Passages de la ligne d'arrivée, en solo comme en ligne | Finish line crossings, solo or online
- Mode Course en multijoueur | Multiplayer race mode
- Courses terminées | Races finished
- Victoires | Wins
- Podiums | Podiums
- Place moyenne | Average place
- Course : Grand Prix | Race: Grand Prix
- Grands Prix entre joueurs terminés sur Forest Speedway ou Monaco GP (comptés depuis la 2.26) | Grands Prix between players finished on Forest Speedway or Monaco GP (counted since 2.26)
- Course : Endurance | Race: Endurance
- Endurances entre joueurs terminées (comptées depuis la 2.26) | Endurance races between players finished (counted since 2.26)
- Tournoi : Grand Prix | Tournament: Grand Prix
- Grands Prix des tournois spéciaux terminés (comptés depuis la 2.26) | Special tournaments' Grands Prix finished (counted since 2.26)
- Tournoi : Endurance | Tournament: Endurance
- Endurances des tournois spéciaux terminées (comptées depuis la 2.26) | Special tournaments' endurance races finished (counted since 2.26)
- Joués | Played
- Gagnés | Won
- Tous les tournois | All tournaments
- Tournois joués | Tournaments played
- Tournois spéciaux Grand Prix et Endurance terminés, tournois chrono avec un temps (comptés depuis la 2.26) | Special Grand Prix and Endurance tournaments finished, time trial tournaments with a time (counted since 2.26)
- Tournois gagnés | Tournaments won
- Tournois chrono, Grand Prix et Endurance (le badge Coupe) | Time trial, Grand Prix and Endurance tournaments (the Cup badge)
- Pistes | Tracks
- Meilleure place | Best place
- Pistes officielles | Official tracks
- Bouclées au moins une fois | Finished at least once
- Pistes avec un record | Tracks with a record
- Pistes perso | Custom tracks
- Pays non choisi | No country set
- Votre numéro de joueur : cliquez pour le copier | Your player number: click to copy it
- Copié | Copied
- Fermer | Close
- Badges | Badges
- Stats | Stats
- Courses gagnées | Races won
- Pistes officielles bouclées au moins une fois, circuits du mod compris | Official tracks finished at least once, the mod's circuits included
- Comptée depuis la version 2.17, sur tous vos PC | Counted since version 2.17, on all your PCs
- Mode Course en multijoueur : ${s.races} course${s.races > 1 ? 's' : ''} terminée${s.races > 1 ? 's' : ''} contre d'autres joueurs | Race mode in multiplayer: ${s.races} race${s.races === 1 ? '' : 's'} finished against other players
- Sur les classements en ligne des circuits du mod | On the online boards of the mod's circuits
- Modifier le profil | Edit profile
- Synchroniser | Sync now
- Sécurité | Security
- Se déconnecter | Log out
- Pas encore de code de secours : sans lui, un mot de passe oublié ne se remplace pas. Créez-le dans Sécurité. | No recovery code yet: without it, a forgotten password cannot be replaced. Make one in Security.
- Profils, records et fantômes, pistes perso et réglages suivent ce compte sur chaque PC où vous vous connectez. | Profiles, records and ghosts, custom tracks and settings follow this account on every PC you log in on.
- synchronisé  | synced 
- Compte GoofyTrack | GoofyTrack account
- Connectez-vous pour retrouver vos profils, records, pistes perso et réglages sur tous vos PC. | Log in to find your profiles, records, custom tracks and settings on all your PCs.
- Créer un compte | Create an account
- Nom affiché | Display name
- Celui qu'on voit dans les classements et en multijoueur. Vous pourrez le changer. | The one shown in the leaderboards and in multiplayer. You can change it later.
- Identifiant | Account ID
- Mot de passe | Password
- Confirmer le mot de passe | Confirm password
- Identifiant : 3 à 20 lettres, chiffres, - _ ou point. Il sert à vous connecter, s'affiche sous votre nom avec votre numéro (#0001) et ne change pas. La sauvegarde est chiffrée avec votre mot de passe : créez ensuite un code de secours (Sécurité) pour pouvoir le remplacer si vous l'oubliez. | Account ID: 3 to 20 letters, digits, - _ or dot. It logs you in, shows under your name with your number (#0001) and does not change. The save is encrypted with your password: then make a recovery code (Security) to replace it if you forget it.
- Vos records, profils, pistes perso et réglages de ce PC sont fusionnés avec ceux du compte : rien n'est perdu. | This PC's records, profiles, custom tracks and settings are merged with the account's: nothing is lost.
- Créer le compte | Create account
- Mot de passe oublié ? | Forgot your password?
- Choisissez un vrai nom affiché, pas « Anonymous ». | Pick a real display name, not "Anonymous".
- Nom affiché trop long. | Display name too long.
- Identifiant : 3 à 20 lettres, chiffres, - _ ou point. | Account ID: 3 to 20 letters, digits, - _ or dot.
- Choisissez un vrai identifiant, pas « Anonymous ». | Pick a real account ID, not "Anonymous".
- Mot de passe : 8 caractères au moins. | Password: 8 characters at least.
- Les mots de passe ne correspondent pas. | The passwords do not match.
- Connexion… (le serveur peut mettre 30 s à se réveiller) | Connecting… (the server can take 30 s to wake up)
- Terminer le didacticiel | Finish the tutorial
- Votre compte GoofyTrack | Your GoofyTrack account
- Obligatoire pour jouer | Required to play
- Créez votre compte, ou connectez-vous si vous en avez déjà un. Vos records, profils et réglages vous suivent ensuite sur chaque PC. | Create your account, or log in if you already have one. Your records, profiles and settings then follow you on every PC.
- Serveur injoignable | Server unreachable
- Le serveur ne répond pas pour l'instant. Réessayez ci-dessus, ou choisissez au moins un nom affiché pour jouer : le compte vous sera redemandé au prochain lancement. | The server does not answer right now. Try again above, or pick at least a name to play: the account will be asked again at the next start.
- Jouer sans compte pour l'instant | Play without an account for now
- Entrez le code de secours créé dans Sécurité, puis un nouveau mot de passe. Les autres PC du compte seront déconnectés. | Enter the recovery code made in Security, then a new password. The account's other PCs will be logged out.
- Code de secours | Recovery code
- Nouveau mot de passe | New password
- Remplacer le mot de passe | Replace the password
- Retour à la connexion | Back to login
- Le code de secours a 20 lettres et chiffres. | The recovery code has 20 letters and digits.
- Vérification… (le serveur peut mettre 30 s à se réveiller) | Checking… (the server can take 30 s to wake up)
- Identifiant ou code de secours incorrect. | Wrong account ID or recovery code.
- Sécurité du compte | Account security
- Retour | Back
- Notez ce code maintenant et gardez-le à l'abri : il ne sera plus affiché. Avec votre identifiant, il permet de remplacer un mot de passe oublié. | Write this code down now and keep it safe: it will not be shown again. With your name, it replaces a forgotten password.
- Cliquez pour copier | Click to copy
- Copier | Copy
- Copié ! | Copied!
- Un code de secours est enregistré. En créer un nouveau remplace l'ancien, qui ne marchera plus. | A recovery code is set. Making a new one replaces the old one, which stops working.
- Aucun code de secours : si vous oubliez votre mot de passe, la copie en ligne de votre sauvegarde est perdue. | No recovery code: if you forget your password, the online copy of your save is lost.
- Remplacer le code | Replace the code
- Créer un code de secours | Make a recovery code
- Création… | Making it…
- Changer le mot de passe | Change the password
- Mot de passe actuel | Current password
- Changement… | Changing…
- Mot de passe changé. Vos autres PC restent connectés. | Password changed. Your other PCs stay logged in.
- Mot de passe actuel incorrect. | Wrong current password.
- Circuits créés | Tracks made
- Profil injoignable pour l'instant. | This profile cannot be reached right now.
- Nom affiché, drapeau et badges | Display name, flag and badges
- Votre nom affiché | Your display name
- Affiché dans les classements et en ligne. | Shown in the leaderboards and online.
- Drapeau | Flag
- Rechercher un pays | Search a country
- Aucun drapeau | No flag
- aucun | none
- Connectez-vous à un compte GoofyTrack pour gagner des badges. | Log in to a GoofyTrack account to earn badges.
- Pas encore de badge : roulez 500 km, ou passez 5 heures au volant. Tous les badges sont dans l'onglet Badges de votre carte. | No badge yet: drive 500 km, or spend 5 hours driving. Every badge is on the Badges tab of your card.
- Deux au plus, à côté de votre nom. | Two at most, next to your name.
- Cadre | Frame
- Meilleure place affichée | Best place shown
-  sur  |  at 
- Vous tenez cette place sur plusieurs circuits : choisissez celui que votre profil montre. | You hold this place on several circuits: pick the one your profile shows.
- Enregistrer | Save
- Explorer son garage | Explore their garage
- Voir sa voiture sous tous les angles | See their car from every side
- Pas pendant une course ni un tournoi | Not during a race or a tournament
- Connectez-vous à un compte GoofyTrack pour ajouter ce joueur en ami. | Log in to a GoofyTrack account to add this player as a friend.
- Vous êtes amis | You are friends
- Rejoindre sa room | Join their room
- Demande d'ami envoyée | Friend request sent
- Accepter sa demande d'ami | Accept their friend request
- Ajouter en ami | Add as a friend
- Distance, temps, vitesse et courses : visibles quand ce joueur aura lancé GoofyTrack 2.20.2. | Distance, time, speed and races: shown once this player has started GoofyTrack 2.20.2.
- Connectez-vous à un compte GoofyTrack pour ajouter vos amis, voir qui joue et rejoindre leurs rooms en un clic. | Log in to a GoofyTrack account to add your friends, see who is playing and join their rooms in one click.
- Numéro d'un ami, ex. #0002 | A friend's number, e.g. #0002
- Ajouter | Add
- Entrez le numéro d'un joueur, par exemple #0002. | Enter a player's number, e.g. #0002.
- Vous êtes maintenant amis. | You are now friends.
- Demande envoyée. | Request sent.
- Aucun joueur avec ce numéro. | No player with this number.
- C'est votre propre numéro. | That is your own number.
- Chargement… | Loading…
- Héberge une room | Hosting a room
- Dans une room | In a room
- En ligne | Online
- En jeu | Playing
- Vu  | Seen 
- Demandes reçues | Friend requests
- Accepter | Accept
- Refuser | Decline
- en ligne | online
- Pas encore d'amis : donnez votre numéro ${idText(account.id)} à vos amis, ou ajoutez le leur ci-dessus. | No friends yet: give your number ${idText(account.id)} to your friends, or add theirs above.
- Rejoindre | Join
- Demandes envoyées | Requests sent
- Êtes-vous sûr de vouloir retirer  | Are you sure you want to remove 
-  de vos amis ? |  from your friends?
- Retirer | Remove
- Retirer de vos amis | Remove from your friends
- Ce joueur n'est pas connecté à un compte GoofyTrack. | This player is not logged in to a GoofyTrack account.

### apex-economy.js

- Carrosserie | Body
- Motif | Pattern
- Aileron | Wing
- Échappement | Exhaust
- Jantes | Rims
- Connexion du jour · série de ${n.streak} ${plural(n.streak, 'jour', 'jours')} | Daily visit · ${n.streak}-day streak
- Palier de badge atteint | Badge tier reached
- Arrivée | Finish
- Première arrivée sur cette piste | First finish on this track
- Piste de la semaine bouclée · coffre gratuit ! | Track of the Week finished · free crate!
- Nouveau record perso | New personal best
- Course : P${n.place} sur ${n.grid} | Race: P${n.place} of ${n.grid}
- Cadeau de l'équipe GoofyTrack | A gift from the GoofyTrack team
- Vendu au Marché : ${itemOf(n.item)?.name ?? n.item} | Sold on the Market: ${itemOf(n.item)?.name ?? n.item}
- Boutique | Shop
- Coffre à ouvrir ! | A crate to open!
- Offert pour la Piste de la semaine · cliquez pour l'ouvrir | Given for the Track of the Week · click to open it
- Gagné en tournoi spécial · cliquez pour l'ouvrir | Won in a special tournament · click to open it
- Gratuit, un par heure · cliquez pour l'ouvrir | Free, one an hour · click to open it
- Vous avez ${number(eco()?.coins || 0)} GC · cliquez pour l'ouvrir | You have ${number(eco()?.coins || 0)} GC · click to open it
- ☀️ Votre coffre régulier vous attend | ☀️ Your regular crate is waiting
- ❔ ${e.secret > 1 ? e.secret + ' coffres secrets vous attendent' : 'Un coffre secret vous attend'} | ❔ ${e.secret > 1 ? e.secret + ' secret crates are' : 'A secret crate is'} waiting
- 🎁 ${e.free > 1 ? e.free + ' coffres gratuits vous attendent' : 'Un coffre gratuit vous attend'} | 🎁 ${e.free > 1 ? e.free + ' free crates are' : 'A free crate is'} waiting
- Connectez-vous pour gagner des Goofy Coins. | Log in to earn Goofy Coins.
- Le serveur GoofyTrack ne donne pas encore votre solde. | The GoofyTrack server does not give your balance yet.
- Accéder à la boutique | Go to the shop
- Un coffre gratuit vous attend | A free crate is waiting
- Vos Goofy Coins | Your Goofy Coins
- Retour | Back
- Coffres | Crates
- Marché | Market
- Recyclage | Recycling
- Fabrication | Making
- Gagner des GC | Earn GC
- Connectez-vous à votre compte GoofyTrack (badge en haut à gauche) pour gagner des GC et ouvrir des coffres. | Log in to your GoofyTrack account (badge at the top left) to earn GC and open crates.
- Le serveur GoofyTrack ne répond pas encore : réessayez dans un instant. | The GoofyTrack server is not answering yet: try again in a moment.
- Coffre régulier | Regular crate
- 3 cartes · gratuit, un par heure | 3 cards · free, one an hour
- Coffre épique | Epic crate
- 3 cartes, dont une épique ou mieux | 3 cards, one of them epic or better
- Coffre légendaire | Legendary crate
- 3 cartes, dont une épique ou mieux · plus de légendaires et de mythiques | 3 cards, one epic or better · more legendaries and mythics
- Coffre de la semaine | Crate of the week
- 3 cartes, dont une rare ou mieux · gagné en bouclant la Piste de la semaine | 3 cards, one rare or better · won by finishing the Track of the Week
- Pack Calibra de Coyotte | Coyotte's Calibra pack
- Coffre secret | Secret crate
- 3 cartes, dont une légendaire ou mieux · gagné en jouant un tournoi spécial | 3 cards, one legendary or better · won by playing a special tournament
- L'Opel Calibra 2.0 16V de 1996 de Coyotte, ses jantes et son bleu Ceramic Blue : les trois pièces mythiques d'un coup. | Coyotte's 1996 Opel Calibra 2.0 16V, its rims and its Ceramic Blue: the three mythic parts at once.
- À la une | Featured
- Pack mythique · 3 pièces | Mythic pack · 3 parts
- déjà à vous | already yours
- Vous avez déjà ${owned.length} des pièces : le pack vous donne celles qui manquent. | You already own ${owned.length} of the parts: the pack gives you the ones missing.
- Déjà à vous | Already yours
- Confirmer · ${number(rule.price)} GC | Confirm · ${number(rule.price)} GC
- Acheter · ${number(rule.price)} GC | Buy · ${number(rule.price)} GC
- Il vous manque ${number(rule.price - e.coins)} GC | ${number(rule.price - e.coins)} GC short
- Vous avez ${number(e.coins)} GC | You have ${number(e.coins)} GC
- Pack non acheté | Pack not bought
- 3 cartes par coffre · les communs ne sortent jamais | 3 cards a crate · commons never come out
- Gratuit | Free
- ${freeCount(type, e)} à ouvrir | ${freeCount(type, e)} to open
- Ouvrir | Open
- Revient dans ${untilTomorrow()} | Back in ${untilTomorrow()}
- Ouvrir (${freeCount(type, e)}) | Open (${freeCount(type, e)})
- Aucun pour l'instant | None yet
- Les communs sont à tout le monde. Chaque carte peut sortir, même une pièce que vous avez déjà : 3 fois la même se recyclent en une nouvelle carte (onglet Recyclage). | Commons are everybody's. Any card can come out, even an item you already own: 3 of the same recycle into a new card (Recycling tab).
- Chances · ${name} | Odds · ${name}
- , | .
- Recyclage impossible | Not recycled
- Coffre non ouvert | Crate not opened
- Cliquez sur le coffre pour l'ouvrir | Click the crate to open it
- NOUVEAU | NEW
- Doublon · +${g.frags} fragments | Duplicate · +${g.frags} fragments
- Déjà à vous · ${Math.min(g.copies, scrapNeed())}/${scrapNeed()} pour le recyclage | Already yours · ${Math.min(g.copies, scrapNeed())}/${scrapNeed()} to recycle
- Équiper | Equip
- Cliquez sur une carte pour la retourner | Click a card to turn it over
- Tout retourner | Turn them all
- Impossible pour l'instant | Not possible now
- Mettez la pièce depuis le garage. | Put the item on from the garage.
- Équipé ✓ | Equipped ✓
- Ouvrir le suivant (${freeCount(type, e)}) | Open the next one (${freeCount(type, e)})
- Ouvrir un autre coffre · ${number(rule.price)} GC | Open another crate · ${number(rule.price)} GC
- Quitter | Leave
- Les fragments viennent des pièces que vous aviez déjà. Fabriquez ici celles qui vous manquent. | Fragments come from items you already had. Make the ones you miss here.
- Vous avez toutes les pièces des coffres. Bravo ! | You own every crate item. Well done!
- fragments | fragments
- Fabriquer | Make
- Pièce fabriquée | Item made
- dans votre garage | in your garage
- Impossible | Not possible
- Chaque carte « Déjà à vous » tirée dans un coffre arrive ici. Avec ${need} fois la même, remettez-les en jeu : elles se mélangent en une carte tirée au hasard, d'une rareté au moins égale, avec plus de chances d'être rare qu'un coffre. La pièce reste dans votre garage. | Every "Already yours" card drawn in a crate comes here. With ${need} of the same, put them back in play: they mix into one card drawn at random, of a rarity at least as high, more likely to be rare than a crate's. The item stays in your garage.
- Toutes | All
- Pas encore de doublons : les cartes « Déjà à vous » de vos coffres arriveront ici. | No copies yet: the "Already yours" cards of your crates will come here.
- Recycler ${need} | Recycle ${need}
- Chances de la carte | Odds of the card
- Le serveur GoofyTrack n'a pas encore le Marché : il doit être mis à jour. | The GoofyTrack server has no Market yet: it needs an update.
- Le serveur ne répond pas. | The server is not answering.
- Prix hors limites. | Price out of bounds.
- Tu as déjà le maximum d'annonces. | You already have the most listings.
- Cette annonce n'est plus là : quelqu'un l'a achetée. | This listing is gone: someone bought it.
- C'est ton annonce. | That is your listing.
- Tu n'as plus cette pièce. | You no longer have this item.
- Cette pièce ne se vend pas. | This item cannot be sold.
- Pas assez de GC. | Not enough GC.
- Erreur du serveur | Server error
- il y a ${m} min | ${m} min ago
- il y a ${Math.round(m / 60)} h | ${Math.round(m / 60)} h ago
- il y a ${Math.round(m / 1440)} j | ${Math.round(m / 1440)} d ago
- ${h} h restantes | ${h} h left
- ${Math.round(h / 24)} j restants | ${Math.round(h / 24)} d left
- Acheter | Buy
- Vendre | Sell
- Mes annonces | My listings
- Chargement du Marché… | Loading the Market…
- TYPE | TYPE
- Tout | All
- RARETÉ | RARITY
- Seulement ce qui me manque | Only what I miss
- TENDANCES | TRENDS
- ${list.length} ${plural(list.length, 'annonce', 'annonces')} | ${list.length} ${plural(list.length, 'listing', 'listings')}
- Récentes | Newest
- Prix croissant | Price: low
- Prix décroissant | Price: high
- Rareté | Rarity
- Aucune annonce avec ces filtres. | No listing with these filters.
- Personne ne vend encore rien. Sois le premier : onglet Vendre. | Nobody sells anything yet. Be the first: Sell tab.
- Une seule vente pour l'instant. | Only one sale so far.
- Pas encore de vente de cette pièce. | No sale of this item yet.
- Prix moyen sur 30 jours | Average price over 30 days
- Toutes les annonces | All listings
- PRIX | PRICE
- Prix moyen sur 30 jours : ${number(s.avg)} GC. | 30-day average: ${number(s.avg)} GC.
- Première vente de cette pièce. | First sale of this item.
- Il te restera ${number(after)} GC. | You will have ${number(after)} GC left.
- Il te manque ${number(-after)} GC. | You are ${number(-after)} GC short.
- Confirmer · ${number(l.price)} GC | Confirm · ${number(l.price)} GC
- ACHETER | BUY
- Pièce achetée | Item bought
- ${itemOf(out.bought.item)?.name ?? ''} · dans ton garage | ${itemOf(out.bought.item)?.name ?? ''} · in your garage
- VENDEUR | SELLER
- Joueur #${String(l.seller.id).padStart(4, '0')} · en vente ${ago(l.created).replace(/^il y a /, 'depuis ')} · ${left(l.expires)} | Player #${String(l.seller.id).padStart(4, '0')} · listed ${ago(l.created)} · ${left(l.expires)}
- PRIX MOYEN · 30 JOURS | AVERAGE PRICE · 30 DAYS
- Rien à vendre pour l'instant : les pièces des coffres et leurs doublons se vendent ici. | Nothing to sell yet: the crates' items and their copies are sold here.
- Doublon × ${pick.copies} · ta voiture garde la sienne | Copy × ${pick.copies} · your car keeps its own
- Pièce de ton garage : elle le quitte pendant la vente | Item of your garage: it leaves it while on sale
- garage | garage
- TON PRIX | YOUR PRICE
- Baisser de 100 GC | 100 GC less
- Prix de vente en GC | Sale price in GC
- Monter de 100 GC | 100 GC more
- RAPIDE | QUICK
- CONSEILLÉ | SUGGESTED
- PATIENT | PATIENT
- Vendue ${st.count} fois ce mois, autour de ${number(st.avg)} GC. | Sold ${st.count} times this month, around ${number(st.avg)} GC.
- Jamais vendue encore : le prix conseillé suit sa rareté. | Never sold yet: the suggested price follows its rarity.
- EN VENTE PENDANT | ON SALE FOR
- ${d} jours | ${d} days
- Tu reçois | You get
- après ${rules.fee} % de frais | after the ${rules.fee} % fee
- ${rules.maxListings} annonces au plus | ${rules.maxListings} listings at most
- METTRE EN VENTE | PUT ON SALE
- En vente | On sale
- ${i.name} · ${number(mk.price)} GC | ${i.name} · ${number(mk.price)} GC
- Annulable tant que personne n'a acheté · payé en GC uniquement | Can be cancelled until someone buys · GC only
- EN VENTE · ${mine.list.length} / ${mk.data.rules.maxListings} | ON SALE · ${mine.list.length} / ${mk.data.rules.maxListings}
- Aucune annonce en cours. | No listing running.
- Retirer | Take back
- HISTORIQUE | HISTORY
- Pas encore de vente ni d'achat. | No sale or purchase yet.
- Vendu | Sold
- Acheté | Bought
- Course en multijoueur | Multiplayer race
- ${e.today.races} aujourd'hui | ${e.today.races} today
- Arrivée en solo | Solo finish
- 5 GC par arrivée (${r.clientCap} par jour au plus), 25 de plus la première fois sur chaque piste officielle. | 5 GC a finish (${r.clientCap} a day at most), 25 more the first time on each official track.
- Piste de la semaine | Track of the Week
- 150 GC et un coffre gratuit la première fois que vous la bouclez, chaque semaine. | 150 GC and a free crate the first time you finish it, each week.
- ✓ Validée | ✓ Done
- À faire | To do
- Record perso | Personal best
- 30 GC par nouveau record sur un circuit du mod (${r.recordsCap} par jour). | 30 GC a new best on a circuit of the mod (${r.recordsCap} a day).
- Tournoi spécial | Special tournament
- 600 GC au vainqueur, 300 sur le podium, 100 pour chaque participant, et un coffre secret à chacun, à la fin du tournoi. | 600 GC to the winner, 300 on the podium, 100 to every player, and a secret crate to each, once it ends.
- Connexion du jour | Daily visit
- 20 GC, puis 10 de plus chaque jour de suite, jusqu'à 70. | 20 GC, then 10 more each day in a row, up to 70.
- série : ${e.streak} ${plural(e.streak, 'jour', 'jours')} | streak: ${e.streak} ${plural(e.streak, 'day', 'days')}
- Badges | Badges
- 100 à 1 000 GC à chaque palier de badge atteint (distance, temps, victoires, tournois, pistes). | 100 to 1,000 GC each badge tier reached (distance, time, wins, tournaments, tracks).

### apex-editor.js

- Départ · arrivée | Start · finish
- Routes | Roads
- Virages | Turns
- Routes larges | Wide roads
- Plaques | Plates
- Blocs | Blocks
- Murs | Walls
- Piliers | Pillars
- Panneaux | Signs
- Tester la piste | Test the track
- Générer une piste au hasard | Generate a random track
- Charger une piste | Load a track
- Enregistrer | Save
- Exporter (code de la piste) | Export (track code)
- Aide et raccourcis | Help and shortcuts
- Réglages de la piste | Track settings
- Couper | Cut
- Copier | Copy
- Coller | Paste
- Annuler | Undo
- Rétablir | Redo
- Superposition des pièces : non | Overlapping pieces: off
- Superposition des pièces : oui | Overlapping pieces: on
- Taille de la grille | Grid size
- Tourner la pièce (R) | Rotate the piece (R)
- Gomme : effacer des pièces | Eraser: delete pieces
- Axe de rotation | Rotation axis
- Éditeur de piste · cliquez pour renommer | Track editor · click to rename
- Nom, auteur et environnement | Name, author and environment
- Pièces | Pieces
- Afficher les pièces | Show the pieces
- Replier le panneau | Fold the panel
- Gomme active : cliquez sur une pièce de la piste pour l’effacer. Choisissez une catégorie pour poser des pièces. | Eraser on: click a piece of the track to delete it. Pick a category to place pieces.

### apex-endurance.js

- Équilibré | Balanced
- Grand réservoir | Big tank
- Attaque | Attack
- Pneus durs | Hard tyres
- STOP-AND-GO | STOP-AND-GO
- STAND · ravitaillement | PIT STOP · refuelling
- pneus | tyres
- STAND · prêt, repartez ! | PIT STOP · ready, go!
- PÉNALITÉ · stop-and-go au prochain arrêt | PENALTY · stop-and-go at the next stop
- TROP VITE | TOO FAST
- STANDS | PIT LANE
- dans | in
- dépassé | passed
- PANNE SÈCHE · rentrez aux stands | OUT OF FUEL · back to the pits
- RÉSERVE · pensez aux stands | LOW FUEL · box soon
- Stop-and-go à faire au stand | Stop-and-go to serve in the pits
- Box, box | Box, box
- Réserve d'essence : arrêt aux stands conseillé | Low fuel: pit stop advised
- Pneus usés : arrêt aux stands conseillé | Worn tyres: pit stop advised
- Essence | Fuel
- Pneus | Tyres
- Votre box | Your box
- Réglez votre voiture | Set up your car
- Réservoir | Tank
- Plus d'essence : moins d'arrêts aux stands. | More fuel: fewer pit stops.
- Moteur | Engine
- Plus d'accélération et de vitesse, mais il consomme plus. | More acceleration and speed, but it burns more.
- Pneus et freins | Tyres and brakes
- Des pneus qui s'usent moins vite, des freins qui tiennent. | Tyres that wear more slowly, brakes that hold on.
- conso | burn
- usure | wear
- Réglages envoyés ✓ (modifiables jusqu'au départ) | Setup sent ✓ (can be changed until the start)
- Valider ces réglages | Confirm this setup

### apex-gamepad.js

- Accélérer | Throttle
- Freiner | Brake
- Dernier checkpoint | Last checkpoint
- Recommencer | Start over
- Menu | Menu
- Valider | Select
- Reprendre | Resume
- Conduire | Drive
- Retour | Back
- Onglets | Tabs
- Commandes clavier | Keyboard controls
- Commandes manette | Controller controls
- Course | Race
- Tourner | Turn
- Appuie sur un bouton… | Press a button…
- Branche la manette… | Connect the controller…
- Sensibilité | Sensitivity
- Zone morte du stick | Stick dead zone
- Seuil des gâchettes | Trigger threshold
- Commandes manette par défaut | Default controller controls
- Réinitialiser | Reset
- Manette :  | Controller: 
- Aucune manette : branche-la puis appuie sur un bouton. | No controller: connect it, then press a button.
- Stick gauche / croix | Left stick / D-pad
- Manette connectée | Controller connected
- Manette déconnectée | Controller disconnected
- Record fait à la manette | Set with a controller

### apex-home.js

- TOURNOI EN COURS | TOURNAMENT ON
- Tournoi chrono · fin dans ${remaining(Date.parse(t.end) - Date.now())} | Time trial · ends in ${remaining(Date.parse(t.end) - Date.now())}
- Pas encore de temps : à toi de jouer. | No time yet: your turn.
- VOIR LE TOURNOI | SEE THE TOURNAMENT
- AMIS EN LIGNE | FRIENDS ONLINE
- Aucun ami en ligne pour l'instant. | No friend online right now.
- Héberge une room | Hosting a room
- Dans une room | In a room
- En jeu | Playing
- Au menu | In the menus
- REJOINDRE | JOIN
- Tous mes amis | All my friends
- Amis | Friends
- Paramètres | Settings
- Marché | Market
- Quitter | Quit

### apex-livery.js

- Couleur d'origine de l'Icône « ${name} » : elle fait partie du design et ne se change pas. | The original colour of the Icon "${name}": it is part of the design and cannot be changed.
- Couleur d'origine du motif « ${name} » : elle fait partie du design et ne se change pas. | The original colour of the pattern "${name}": it is part of the design and cannot be changed.
- Pas de pilote visible sur cette carrosserie : le casque ne se voit pas. | No driver can be seen on this body: the helmet does not show.
- Changer de voiture | Change car
- Pas pendant une endurance ni un tournoi officiel : chacun garde la voiture du départ. | Not during an endurance race or an official tournament: everybody keeps the car they started with.
- Livrée  | Livery 
- Touches 1, 2, 3 · F3 ou Échap pour fermer. Les livrées se préparent dans le garage. | Keys 1, 2, 3 · F3 or Escape to close. Liveries are made in the garage.
- Retour au profil | Back to the profile
- Garage de  | Garage of 
- Glissez pour tourner autour de la voiture | Drag to turn round the car
- Garage (F4) : le jeu est mis en pause | Garage (F4): the game is paused
- Pas pendant une course ni un tournoi | Not during a race or a tournament
- Renommer la livrée | Rename the livery
- Livrées | Liveries
- Vide : nouvelle livrée | Empty: new livery
- sur la voiture | on the car
- Fermer | Close
- Annuler | Undo
- Annuler la dernière modification (Ctrl+Z) | Undo the last change (Ctrl+Z)
- Remettre | Redo
- Remettre la modification annulée (Ctrl+Y) | Redo the change undone (Ctrl+Y)
- Aileron | Wing
- L'aileron prend le motif et la couleur principale | The wings take the pattern and the primary colour
- Carrosserie | Body
- Casque | Helmet
- Origine | Default
- Le casque garde la couleur d'origine de la carrosserie | The helmet keeps the colour the body gives it

### apex-lobby.js

- Occasionnel | Casual
- Compétitif | Competitive
- Course · Grand Prix | Race · Grand Prix
- Course · Endurance | Race · Endurance
- Qualifications | Qualifying
- Tour de formation | Formation lap
- En course | Racing
- Résultats | Results
- Réglages | Setups
- Essais libres | Practice
- à l'instant | just now
- depuis ${m} min | ${m} min
- depuis ${Math.floor(m / 60)} h | ${Math.floor(m / 60)} h
- Aucune room ouverte pour l'instant. Créez la vôtre avec « Héberger » ! | No room open right now. Start yours with "Host"!
- ★ Tournoi spécial | ★ Special tournament
- Regarder | Watch
- Rejoindre la room en spectateur : votre voiture reste au garage, la caméra suit les pilotes. | Join the room as a spectator: your car stays parked, the camera follows the drivers.
- Pleine | Full
- Rejoindre | Join
- Serveur injoignable pour l'instant : nouvel essai dans quelques secondes. | Server unreachable for now: trying again in a few seconds.
- Rooms en cours | Open rooms
- Recherche des rooms… | Looking for rooms…
- Ou avec un code : | Or with a code:
- Visible dans la liste des rooms | Shown in the room list
- Sinon, seuls vos amis (onglet Amis) et ceux qui ont le code peuvent rejoindre. | Otherwise only your friends (Friends tab) and those with the code can join.

### apex-music.js

- En lecture | Now playing
- Musique coupée | Music off
- Couper la musique | Turn the music off
- Remettre la musique | Turn the music on
- Morceau suivant | Next track

### apex-rankings.js

- Au volant | Driving
- Distance parcourue | Distance driven
- Temps au volant | Time driving
- Vitesse moyenne | Average speed
- Vitesse max | Top speed
- Arrivées | Finishes
- Mode Course en multijoueur | Multiplayer race mode
- Courses terminées | Races finished
- Victoires | Wins
- Podiums | Podiums
- Course : Grand Prix | Race: Grand Prix
- Grands Prix | Grands Prix
- Course : Endurance | Race: Endurance
- Endurances | Endurance races
- Tournoi : Grand Prix | Tournament: Grand Prix
- Tournois Grand Prix | Grand Prix tournaments
- Tournoi : Endurance | Tournament: Endurance
- Tournois Endurance | Endurance tournaments
- Joués | Played
-  joués |  played
- Gagnés | Won
-  gagnés |  won
- Tous les tournois | All tournaments
- Tournois joués | Tournaments played
- Tournois gagnés | Tournaments won
- Chargement… | Loading…
- Serveur injoignable. | Server unreachable.
- Personne n'est encore classé ici. | Nobody is ranked here yet.
- Voir son profil | See their profile
- ${number(data.players)} joueur${data.players > 1 ? 's' : ''} classé${data.players > 1 ? 's' : ''} | ${number(data.players)} player${data.players > 1 ? 's' : ''} ranked
- à partir de ${Math.round(data.minSeconds / 60)} min de course chronométrée | from ${Math.round(data.minSeconds / 60)} min of timed driving
- connectez-vous pour y figurer | log in to be in it
- mis à jour toutes les 30 s | updated every 30 s
- Classements des joueurs | Player rankings
- Fermer | Close
- Classements | Rankings

### apex-rarity.js

- À gagner : premier tournoi GoofyTrack | To win: the first GoofyTrack tournament
- À gagner : tournoi ou événement GoofyTrack | To win: a GoofyTrack tournament or event
- À débloquer | To unlock
- À gagner : récompense de tournoi ou de saison | To win: a tournament or season reward
- Dans les coffres de la Boutique | In the crates of the Shop

### apex-screens.js

- fr | en
- Chargement de vos amis… | Loading your friends…
- Aucun ami dans ce classement. | No friend on this board.
- Aucun pays dans ce classement. | No country on this board.
- Longueur | Length
- , | .
- Mesurée sur votre tour le plus court | Measured on your shortest run
- Bouclez la piste une fois pour la mesurer | Finish the track once to measure it
- Ton record | Your record
- Meilleur temps | Best time
- Auteur | Author
- Créée le | Created

### apex-timer.js

- Meilleur | Best
- Écart | Gap

### apex-tournament.js

- Tournoi chrono | Time trial
- une piste, de 10 minutes à 3 jours, le meilleur temps réalisé pendant ce temps gagne. Chaque tour bouclé compte, en solo comme en room. | one track, 10 minutes to 3 days, the best time set in that time wins. Every finished lap counts, solo or in a room.
- une course en plusieurs tours, qualifications en 2 tentatives (sinon grille tirée au sort), tour de formation. Le premier arrivé gagne. | a race over several laps, qualifying in 2 attempts (otherwise a grid drawn at random), formation lap. The first car home wins.
- 10 à 20 minutes, chacun règle sa voiture (réservoir, moteur, pneus), ravitaillements dans son box, stands à 100 km/h. Le plus de tours gagne. | 10 to 20 minutes, everyone sets up their car (tank, engine, tyres), pit stops in your own box, 100 km/h in the pit lane. The most laps win.
- terminé | over
- j | d
- Nouveau tournoi spécial : ${fresh[0].name || '?'} ! Jouer › Tournois spéciaux | New special tournament: ${fresh[0].name || '?'}! Play › Special tournaments
- Aucun profil de joueur | No player profile
- Vous avez gagné le tournoi chrono sur ${won[0].trackName} ! | You won the time trial tournament on ${won[0].trackName}!
- Vous avez gagné ${won.length} tournois chrono ! | You won ${won.length} time trial tournaments!
- TOURNOI CHRONO | TIME TRIAL TOURNAMENT
- pas encore de temps | no time yet
- Nouveau tournoi spécial | New special tournament
- Tournois spéciaux | Special tournaments
- Les tournois officiels de GoofyTrack, organisés par l'équipe : des récompenses sont à gagner. | GoofyTrack's official tournaments, run by the team: there are rewards to win.
- Un tournoi entre amis ? Multijoueur › Héberger › Course, format Grand Prix ou Endurance. | A tournament with friends? Multiplayer › Host › Race, Grand Prix or Endurance format.
- Créer un tournoi spécial | Create a special tournament
- Le serveur GoofyTrack n'a pas encore la mise à jour des tournois : il doit être redéployé (Render). | The GoofyTrack server does not have the tournaments update yet: it must be redeployed (Render).
- Serveur GoofyTrack injoignable. Il se réveille peut-être (jusqu'à une minute). | GoofyTrack server unreachable. It may be waking up (up to a minute).
- En cours | Open
- Aucun tournoi spécial disponible actuellement ! Revenez plus tard ! | No special tournament right now! Come back later!
- Chargement… | Loading…
- Terminés | Finished
- Qualifications | Qualifying
- Tour de formation | Formation lap
- Réglages | Setups
- En course | Racing
- Résultats | Results
- room en direct | live room
- Organisé par | Run by
- Essais libres, avant le départ | Practice, before the start
- Pleine | Full
- Rejoindre | Join
- Regarder | Watch
- Fin dans  | Ends in 
- Terminé le  | Ended 
- Aucun temps | No time set
- Vous | You
- Jouer | Drive
- Piste inconnue de ce jeu | Track not in this game
- Ouvrez cet onglet depuis la sélection des pistes | Open this tab from the track selection
- Masquer | Hide
- Classement | Standings
- Terminer | End now
- Type de tournoi | Tournament type
- Piste | Track
- Choisir la piste | Pick the track
- Changer | Change
- Les circuits avec une vraie grille de départ et des stands. | The circuits with a proper grid and pits.
- Durée | Duration
- Vous devenez l'hôte du tournoi : vous pouvez le terminer plus tôt. Chaque tour bouclé sur la piste pendant la durée compte, le meilleur temps gagne. | You become the tournament's host: you can end it early. Every lap finished on the track in that time counts, the best time wins.
- Tours | Laps
- Qualifications (2 tentatives) | Qualifying (2 attempts)
- Sans qualifications, la grille est tirée au sort. Le premier arrivé gagne le tournoi. | Without qualifying, the grid is drawn at random. The first car home wins the tournament.
- Durée de la course | Race duration
- Chaque pilote règle sa voiture avant le départ. Le plus de tours à la fin du temps gagne. | Every driver sets up their car before the start. The most laps when the time is up wins.
- Retour | Back
- Lancer le tournoi | Start the tournament
- Impossible de créer le tournoi :  | Could not create the tournament: 
- Préparer la room | Set up the room
- Cliquez sur la piste du tournoi chrono | Click the time trial tournament's track
- Annuler | Cancel
- Choisissez une piste officielle ou un circuit du mod : les autres joueurs n'ont pas vos pistes perso. | Pick an official track or a mod circuit: the other players do not have your custom tracks.
- Ouvrez Multijoueur > Héberger, mode Course : les réglages du tournoi spécial sont prêts. | Open Multiplayer > Host, Race mode: the special tournament's settings are ready.
- Tournoi spécial prêt : vérifiez les réglages et cliquez sur Héberger. | Special tournament ready: check the settings and click Host.
- Ouvrez Multijoueur : le tournoi spécial est dans la liste des rooms. | Open Multiplayer: the special tournament is in the room list.
