# Patch notes de GoofyTrack

Chaque nouvelle version ajoute son paragraphe en haut de cette liste (le jeu l'affiche avec le bouton « Patch notes » du menu principal) et met à jour la version (`npm run version:set`) : c'est le numéro affiché sous le logo du menu principal (« VERSION … »).

<!-- Modèle pour une nouvelle version (à copier au-dessus de la plus récente) :

## V2.x : titre court

**Nouveautés**
- …

**Corrections**
- …

**Mise à jour** : ce qu'il faut faire pour passer à cette version (rebuild, serveur…).
-->

## V3.1 : Strox, le nouveau moteur physique

_11 décembre 2026_

**Nouveautés**
- **Strox**, un moteur physique écrit pour GoofyTrack, reproduit la conduite du moteur d'origine : même voiture, mêmes réglages, même comportement sur les pistes. Il prépare le passage du jeu sur un nouveau moteur de jeu.
- En version de développement, un bouton en haut à gauche permet de passer du moteur d'origine à Strox pour comparer. Avec Strox, les temps ne sont pas encore envoyés aux classements.

**Mise à jour** : rien à faire, le moteur d'origine reste celui utilisé par défaut.

## V3.0 : Refonte complète de l'UX/UI et mode manette

_8 décembre 2026_

**Nouveautés : l'interface**
- **Nouvel accueil** : une barre en haut avec votre profil à gauche, et à droite les Classements, vos Goofy Coins, les amis et les Paramètres. Quitter devient la dernière entrée de la liste, sous l'Éditeur. Le lecteur « En écoute » montre la pochette, le titre et l'artiste, l'avancement du morceau, lecture / pause (qui remplace « Musique : On/Off ») et le morceau suivant. « Ambiance » dans la barre du bas choisit l'heure du jour.
- **Le chrono de course** façon télé, dans tous les modes (course, replays, spectateur) : meilleur temps à gauche, chrono au milieu, écart à droite, et en dessous **un secteur par checkpoint** (vert si plus rapide que la référence, violet pour le meilleur de la session, jaune si plus lent). Avec beaucoup de checkpoints, la rangée défile au fil de la course.
- **Spectateur et replays** repensés : en haut qui on regarde (son nom, sa place ou son temps), les pilotes à droite quand il y en a plusieurs (un clic pour le suivre), les caméras en bas à gauche, Retour à la conduite à droite. La barre de temps d'un replay va jusqu'à la course la plus lente, et Paramètres est accessible depuis le replay.
- **Statistiques d'un replay** : une croix pour fermer, le type de courbe sous le titre, « Plus de stats » pour les autres, le temps et la hauteur sous la souris, et un clic sur une courbe amène le replay à ce moment.
- **Afficher les touches** : les touches pressées se montrent ou se cachent avec une touche (I par défaut, partie Spectateur des commandes), et le choix est gardé d'une partie à l'autre.
- **Page d'une piste** comme la maquette : la piste dans une grande carte (son tracé, son nom, son auteur et son environnement), les tuiles Longueur, Votre record et Meilleur temps, l'auteur dans sa carte (un clic ouvre son profil). Le classement se filtre en **Monde / Amis / Pays**.
- **Classements des pistes plus simples** : un clic sur un temps le choisit, un second le retire ; jusqu'à 10 temps choisis, à affronter ou à regarder ensemble.
- **Éditeur de pistes** comme la maquette : en haut, retour, le nom de la piste (le crayon ouvre ses réglages), les outils en icônes au milieu et Tester à droite ; les pièces dans un panneau à gauche, filtrées par catégorie (Départ · arrivée, Routes, Virages, Murs, Panneaux…) ; les outils d'édition et de placement à droite. Chaque outil affiche son nom au survol.
- **Garage** : la voiture se recentre dans l'espace libre quand le panneau de gauche change de taille.
- **Carte du pilote** : sa bordure est le cadre choisi (ou celui d'un VIP) ; sans cadre, une bordure simple. La carte change de hauteur en douceur d'un onglet à l'autre.
- **Boutique** : un en-tête comme la maquette (flèche, BOUTIQUE, onglets, porte-monnaie) et des boutons d'ouverture plus lisibles (blanc si offert, rouge avec la pièce si payant).
- **Remerciements** et **patch notes** s'ouvrent dans une fenêtre du jeu ; la liste des versions montre leur date (7/12/26).
- **Les icônes de la maquette Figma** remplacent celles de PolyTrack un peu partout.
- **Les classements affichent la date du record** (ex. 07/12/26) au lieu de « Il y a 1 mois ».

**Nouveautés : le mode manette**
- **GoofyTrack se joue à la manette** (Xbox, PlayStation et les autres manettes reconnues par Windows), branchée en USB ou en Bluetooth : un message « Manette connectée » s'affiche dès qu'on appuie sur un bouton.
  - **En course**, par défaut : gâchette droite (RT / R2) pour accélérer, gâchette gauche (LT / L2) pour freiner et reculer, stick gauche ou croix pour tourner ; A / ✕ revient au dernier checkpoint passé, Y / △ recommence du départ, B / ○ passe en vue cockpit, Start met en pause.
  - **La direction reste « tout ou rien »** comme au clavier : manette et clavier sont à égalité, les records et les rooms ne changent pas.
  - **Dans les menus** : un curseur rouge passe d'un bouton à l'autre avec la croix ou le stick gauche, A / ✕ valide, B / ○ revient en arrière, LB / RB (L1 / R1) passent d'un onglet à l'autre (paramètres, boutique, listes de pistes…), le stick droit fait défiler les listes, gauche / droite règlent les curseurs (volume…). Quand l'écran change, le curseur se place sur son bouton principal (en ouvrant une piste, directement sur « Jouer »). Écrire du texte (compte, recherche, code de room) demande encore le clavier.
  - **Dans les paramètres**, B / ○ revient pas à pas : d'un réglage à sa section à gauche (Langue, Jouabilité, Graphismes…), puis sur la croix de fermeture, puis ferme les paramètres.
  - **En pause**, le curseur va sur les boutons de la course (Quitter, Paramètres, Garage, Piste suivante) ; B / ○ ou Start reprend la course. Sans pause, le bouton Vue / Share y amène aussi le curseur.
  - **Paramètres > Commandes manette** : chaque action de course peut changer de bouton (clic, puis appui sur le bouton voulu), avec la zone morte du stick et le seuil des gâchettes. La section des touches s'appelle maintenant « Commandes clavier ».
  - Un rappel des boutons s'affiche quelques secondes quand on utilise la manette ; bouger la souris enlève le curseur.
- **Les records faits à la manette** ont une petite icône de manette à côté du nom dans les classements.
- **Les replays d'un record fait à la manette** montrent une manette au lieu des 4 flèches : les gâchettes s'allument quand la voiture accélère ou freine, le stick penche du côté où elle tourne (tout ou rien, comme ce que la voiture a réellement reçu). Pareil en course quand on conduit à la manette.

**Correctifs**
- **Record de Julio retiré du Monaco GP** (52.898) : il datait d'avant la V2.19, quand la voiture tombait de 0,35 m au départ, et son fantôme ne retombait plus sur son temps. Julio en signera un nouveau.
- **Fini les saccades en course.** Depuis la 2.30, le jeu tournait à plus de 140 images par seconde mais saccadait. Les images arrivaient par rafales, et la voiture restait figée sur environ 70 % d'entre elles avant de sauter d'un coup. Le jeu est de nouveau synchronisé sur l'écran (V-Sync) : la physique et l'image avancent ensemble, à chaque image.
- Le réglage « Limite de FPS » (Paramètres › Graphismes) propose 30, 60, 120, 144, 240 ou **V-Sync** (par défaut, à la fréquence de l'écran) à la place d'« Illimité ». Une limite proche de la fréquence de l'écran suit l'écran, pour rester régulière.
- Les badges de distance et de temps de conduite sont vérifiés toutes les 10 secondes en roulant, au lieu de toutes les 600 images : plus de petit gel régulier à haut FPS.

**Mise à jour** : rien à faire, l'application se met à jour toute seule.

## V2.30 : la nouvelle interface et le Marché

**Nouveautés**
- **Tout l'outillage du mod est réécrit en Rust** : construction du jeu, voiture, livrées, circuits, sons, et le serveur multijoueur. Plus de Node.js pour construire ou héberger GoofyTrack. Les calculs du mod en course (collisions, sable, endurance, boîte de vitesses) passent aussi en Rust, compilé en WebAssembly, avec exactement les mêmes résultats : replays et records ne changent pas.
- **GoofyTrack passe à Tauri.** L'application de bureau n'est plus Electron : GoofyTrack s'installe depuis les [Releases GitHub](https://github.com/galmichedany7-jpg/goofytrackv1/releases/latest) (installeur Windows, `.dmg` macOS, AppImage ou `.deb` Linux) et se met à jour toute seule depuis son écran d'accueil. Plus de lanceur, plus de reconstruction du jeu chez le joueur.
- Vos sauvegardes (temps, pistes, réglages) de l'ancienne version sont reprises automatiquement au premier lancement.
- Le jeu lui-même ne change pas : même moteur, même multijoueur, mêmes comptes.
- **Compteur d'images par seconde** : un réglage « Afficher les FPS » (Paramètres › Graphismes, désactivé par défaut) affiche les FPS en bas à droite, dans les menus comme en course.
- **FPS débridés** : sous Windows, le jeu n'est plus calé à 60 images par seconde (ni sur la fréquence de l'écran). Un réglage « Limite de FPS » (Paramètres › Graphismes) propose 30, 60, 120, 144 (par défaut), 240 ou Illimité (plafonné à 360). Les images sont cadencées et laissent la main aux entrées entre deux images, pour que les menus restent fluides ; hors course, le jeu ne dépasse pas 144 images par seconde. Sur macOS et Linux, la fréquence reste calée sur celle de l'écran.
- **Optimisations** : la densité de pixels est plafonnée à 2 sur les écrans très haute définition (aucune différence visible, jusqu'à 2 à 4 fois moins de pixels à dessiner), et le HUD de course ne réécrit plus l'écart et la mini-carte que quand ils changent.
- **Nouvelle interface « Pit Wall TV »** sur tous les écrans, d'après la maquette Figma : polices Barlow et Barlow Condensed, panneaux sombres à angles nets, titres en capitales avec un repère rouge, choix sélectionnés en blanc, chiffres façon télé F1. Accueil, sélection des pistes, page d'une piste et classement, paramètres, multijoueur et liste des rooms, garage, boutique, carte du pilote, patch notes, classements des joueurs, tournois spéciaux, stratégie d'endurance, fenêtres et messages.
- **Les écrans reprennent la mise en page de la maquette**, pas seulement ses couleurs :
  - **Sélection des pistes** : barre en haut (retour, onglets, recherche), la piste de la semaine dans une colonne à gauche, les pistes en grille de cartes avec leur carte en grand.
  - **Page d'une piste** : grande zone à gauche, classement à droite.
  - **Garage** : les pièces dans une grille de tuiles à gauche, les couleurs dans un panneau à droite (deux colonnes), la voiture au milieu, les onglets en bas.
  - **Multijoueur** : barre en haut avec le code et Rejoindre, les rooms dans un grand tableau à gauche, le panneau « Héberger une room » à droite ; l'écran pour héberger montre la piste en grand à gauche et les options à droite.
  - **Paramètres** : barre en haut (retour, Réinitialiser, Appliquer), les catégories dans une liste à gauche (un clic y mène, celle à l'écran s'allume), les réglages dans un grand panneau.
  - **Amis** : l'onglet Amis de la carte du pilote passe en plein écran, la liste des amis à gauche, « Ajouter un ami » à droite.
  - **Tournois spéciaux** : plein écran, les tournois à gauche, « Comment ça marche » à droite.
  - **Patch notes** : une grande fenêtre, les versions dans une liste à gauche, les notes de celle choisie à droite avec son titre en grand.
  - **Room avant la course** : le panneau de la room range ses réglages comme la maquette (format en segments, tours avec − et +, interrupteurs pour les qualifs et le tour de formation, grand bouton Lancer).
  - **Connexion** (premier lancement) : le logo et « Votre compte GoofyTrack » en grand à gauche, le formulaire dans un panneau à droite.
  - **Chargement** : le logo en grand au milieu, la barre de chargement plus bas.
  - **Éditeur** : la hauteur dans une barre en bas au centre, les outils et la colonne des pièces en panneaux sombres.
- **Nouvel accueil** : le menu devient une liste à gauche (Jouer en grand et rouge, puis Multijoueur, Garage, Boutique, Marché, Éditeur, Paramètres) ; à droite, une colonne avec le tournoi en cours, vos amis en ligne (Rejoindre en un clic) et le lecteur « En écoute ».
- **Le Marché** (onglet Marché de la Boutique, et sur l'accueil) : vendez vos pièces aux autres joueurs pour des Goofy Coins et achetez les leurs.
  - **Acheter** : filtres par type et rareté, tri, « Seulement ce qui me manque », chaque pièce montrée sur votre voiture ; une annonce ouverte montre son prix moyen sur 30 jours, sa tendance et le vendeur ; l'achat se confirme en deux clics.
  - **Vendre** : un doublon ou une pièce du garage, au prix conseillé (Rapide, Conseillé, Patient), pour 24 h, 3 ou 7 jours ; « Tu reçois » affiche le montant après les frais.
  - **Mes annonces** : les ventes en cours (à retirer quand vous voulez, la pièce revient) et l'historique.
  - Règles : seules les pièces des coffres se vendent (ni communes, ni Icônes, ni récompenses) ; de 50 à 20 000 GC ; 10 annonces au plus ; 5 % de frais pour le vendeur, qui quittent le jeu. Tout se paie en GC, jamais en argent réel.
- **La carte du pilote** devient une grande carte : votre voiture en grand devant les stands de Monaco, votre nom en très gros, les statistiques sur quatre colonnes.
- **Le HUD de course façon télé** : grand chrono souligné de rouge, record et écart à côté, vitesse en gros avec le rapport engagé dans sa case et un **compte-tours** de 12 voyants (vert, jaune, rouge), écart en direct dans une case verte ou rouge, classement de la room en colonne de télé (votre ligne en blanc, meilleur tour en violet).

**Mise à jour** : mise à jour par le lanceur (le jeu se reconstruit), et **redéploiement du serveur sur Render** : le Marché est sur le serveur (`server/market.js`) ; sans lui, l'onglet Marché dit que le serveur doit être mis à jour. Les polices viennent de Google Fonts au lancement ; hors ligne, le jeu garde celles du système.

## V2.29.1 : le lanceur s'ouvre sur Mac

**Corrections**
- **Le lanceur Mac s'ouvre de nouveau après une mise à jour** : un ZIP fait sur Windows faisait perdre à `GoofyTrack Launcher.command` son droit d'exécution, et macOS refusait alors de l'ouvrir d'un double-clic. Le lanceur le lui rend à chaque mise à jour depuis une release.
- **Le README explique quoi faire si le lanceur ne s'ouvre pas sur Mac** (depuis macOS 15, le clic droit > Ouvrir ne suffit plus) : ouvrir le Terminal, taper `bash ` puis glisser le fichier ; ou `chmod +x`, et **Réglages Système > Confidentialité et sécurité > Ouvrir quand même**.

**Mise à jour** : rien à faire de spécial ; le jeu ne change pas. Sur Mac, si le lanceur refuse de s'ouvrir, suivez la section « Sur Mac » du README une fois.

## V2.29 : GoofyTrack tient tout seul

**Nouveautés**
- **Plus besoin de PolyTrack pour installer le jeu** : tous les fichiers du jeu sont dans le dossier GoofyTrack (avec l'accord de Kodub). La première installation ne télécharge plus que le moteur de l'application (Electron, depuis GitHub).
- **Plus besoin d'installer Node.js** : si le PC n'en a pas, le lanceur télécharge sa propre copie (environ 30 Mo, vérifiée) dans le dossier du jeu. Rien n'est installé sur le système. Il suffit donc de télécharger le ZIP, de l'extraire et d'ouvrir GoofyTrack Launcher.
- **Les sauvegardes de GoofyTrack sont à part** : temps, pistes et réglages sont dans `%APPDATA%\GoofyTrack`. Au premier lancement, celles de PolyTrack y sont copiées (celles de PolyTrack ne bougent pas).
- **Tous les classements sur le serveur GoofyTrack**, pistes officielles comprises : le jeu n'envoie plus rien aux serveurs de PolyTrack. Chaque record garde la voiture avec laquelle il a été fait. Les records faits avant la 2.29 sur les pistes officielles restent sur le classement de PolyTrack.
- **La musique de Teknah partout** : un lecteur « En écoute » sur l'écran d'accueil (pochette, titre, morceau suivant, musique on/off). Deux nouveaux morceaux : **GALACTIV**, qui alterne avec « Vroum Vroum » dans les menus, et **EMPTY** dans la Boutique. « SPACING OUT » joue dans le garage, « RÉSULTATS » sur les résultats et le podium.
- **Un écran « Remerciements »** à la place de « Conditions et confidentialité » dans le menu.
- **Le coffre du jour devient le Coffre régulier** : gratuit, **toutes les heures** au lieu d'une fois par jour, avec le temps restant affiché sur le bouton.
- **La Boutique prend tout l'écran** : les cinq coffres tiennent sur une ligne, plus de barres de défilement.
- **Piste de la semaine validée** : dans « Gagner des GoofyCoins », la ligne de la Piste de la semaine affiche **✓ Validée** une fois que vous l'avez bouclée cette semaine (« À faire » sinon).
- **Le garage enregistre tout seul** : chaque modification de la voiture est sauvegardée automatiquement (« Voiture sauvegardée » en bas), le bouton Enregistrer disparaît. Deux nouveaux boutons, **Annuler** et **Remettre** (Ctrl+Z, Ctrl+Y), pour revenir sur vos modifications. Changer de livrée repart d'un historique neuf.

**Corrections**
- Plus de notification « Coffre à ouvrir ! » à chaque fois que vos GC atteignent le prix d'un coffre (seuls les coffres gratuits sont annoncés).
- L'onglet des pistes personnalisées n'accepte plus de codes de piste collés : il ne garde que les pistes faites dans l'éditeur (l'export depuis l'éditeur et les pistes envoyées par l'hôte d'une room restent).

**Mise à jour** : mise à jour par le lanceur (le jeu se reconstruit), et **redéploiement du serveur sur Render** : sans lui, les classements des pistes officielles, le Coffre régulier toutes les heures et la coche de la Piste de la semaine ne marchent pas.

## V2.28.1 : la Calibra de Coyotte et 5000 GC pour tous

**Nouveautés**
- **Tout le monde à 5000 Goofy Coins** : à sa prochaine connexion, chaque joueur repart avec exactement 5000 GC, quel que soit son solde d'avant, pour que tout le monde soit sur un pied d'égalité. Les nouveaux comptes démarrent aussi avec 5000 GC.
- **Nouvelle carrosserie mythique : Calibra de Coyotte**, la voiture de Coyotte : une Opel Calibra 2.0 16V de 1996, dans l'onglet Carrosserie du garage, tirée d'un vrai modèle 3D : ses phares fins, la petite calandre et le logo Opel, le toit ouvrant, la longue vitre arrière, les badges Calibra 16V et les feux arrière qui s'allument au freinage.
- Comme la Laguna, ce n'est qu'un design : mêmes roues, même physique et même hitbox que les autres carrosseries. Elle prend tous les motifs, toutes les jantes et tous les ailerons : elle sort sans aileron (l'aileron Standard n'en met aucun), à vous d'en choisir un, qui se pose alors sur le coffre.
- **Le Pack Calibra de Coyotte, à la une de la Boutique** : une nouvelle section « À la une » au-dessus des coffres met en avant la carrosserie, les jantes et le motif de la Calibra, les trois d'un coup pour **5000 GC** (si vous en avez déjà une partie, le pack vous donne celles qui manquent). Elles sortent aussi toujours des coffres.
- **Nouveau motif mythique : Calibra Ceramic Blue**, le bleu de la voiture de Coyotte, qui ne se change pas (comme le blanc de la Laguna). Il va aussi sur les autres carrosseries.
- **Nouvelles jantes mythiques : Calibra**, cinq larges branches creusées vers le moyeu et une lèvre polie, à gagner à part dans les coffres.
- **Son moteur de la Calibra** : un 4 cylindres 2.0 16 soupapes qui monte haut dans les tours, et une **boîte 5 rapports** à elle.

**Mise à jour** : rebuild du jeu, et **redéploiement du serveur sur Render** (les pièces, le pack et la remise à 5000 GC sont gérés par le serveur) : sans lui, la Calibra reste verrouillée et le pack n'apparaît pas.

## V2.28 : six motifs et seize pièces

**Nouveautés**
- **Six nouveaux motifs**, à gagner dans les coffres de la Boutique (et à recycler) :
  - **Damier** (rare) : l'arrière de la voiture et l'aileron avant en drapeau à damier ;
  - **Circuit imprimé** (épique) : des pistes électroniques dans votre deuxième couleur, des plots dorés à leurs bouts et une puce sur le nez ;
  - **Vague de Monaco** (légendaire) : des vagues qui déferlent depuis l'arrière, écume et reflets dorés ;
  - **Nuit étoilée** (légendaire) : un ciel noir semé d'étoiles dorées, vos couleurs sur les flancs, une comète sur le nez dont la queue file vers l'aileron ;
  - **Holographique** (mythique) : des reflets en diagonale qui passent de votre deuxième couleur à l'or puis à la première ;
  - **Lave** (mythique) : une roche noire craquelée de partout, les fissures brûlantes dans votre couleur principale, avec un cœur doré.
- **Six nouvelles jantes** :
  - **Cinq branches** (rare) : cinq larges branches ;
  - **Turbine GT** (très rare) : dix-huit pales inclinées comme une turbine, un moyeu pointu ;
  - **Mesh** (épique) : des rayons croisés en treillis ;
  - **Enjoliveur lisse** (épique) : un disque bombé, un anneau chromé et le monogramme GT ;
  - **Fil à rayons** (légendaire) : quarante rayons croisés et un écrou papillon chromé ;
  - **Néon** (mythique) : un anneau lumineux cyan autour de la jante et du moyeu.
- **Cinq nouveaux échappements** :
  - **Double sortie** (rare) et **Quadruple** (très rare) ;
  - **Trompette** (épique) : une sortie qui s'évase en pavillon ;
  - **Orgue** (légendaire) : sept tuyaux debout, le plus haut au milieu ;
  - **Réacteur** (mythique) : une tuyère à volets avec une lueur bleue au fond.
- **Cinq nouveaux ailerons** :
  - **Double étage** (rare) : un second étage plus large au-dessus de l'aileron arrière ;
  - **Col de cygne** (très rare) : l'aileron arrière suspendu par deux mâts qui passent par-dessus ;
  - **Requin** (épique) : un grand aileron dorsal sur le capot moteur et des dérives dentelées ;
  - **Ventilateur** (légendaire) : une turbine carénée au milieu de l'aileron arrière ;
  - **Ailes d'ange** (mythique) : deux ailes de plumes qui s'ouvrent vers le ciel, l'aileron avant relevé au bout.

**Mise à jour** : rebuild du jeu, et **redéploiement du serveur sur Render** (le catalogue des pièces, `server/catalogue.json`, a changé) : sans lui, les nouveaux motifs et les nouvelles pièces restent verrouillés et ne sortent pas des coffres.

## V2.27 : les Goofy Coins

**Nouveautés**
- **Les Goofy Coins (GC)**, la monnaie du jeu, et la **Boutique** : une nouvelle tuile **Boutique** sur l'écran d'accueil, juste avant Jouer, cerclée d'or, ouvre un écran à part, avec son propre décor (lumière dorée, pièces qui flottent), et trois onglets : **Coffres**, **Recyclage** et **Gagner des GoofyCoins**. Votre solde reste affiché sur l'accueil, sous Classements : un clic dessus déroule vos Goofy Coins, un coffre gratuit s'il y en a un, et **Accéder à la boutique**. Il faut être connecté à son compte GoofyTrack. Le serveur tient les comptes : le jeu dit seulement ce qui s'est passé, le serveur décide de ce que ça rapporte.
- **Gagner des GC** :
  - **course en multijoueur**, selon votre place : 20 à l'arrivée, +15 par pilote battu, +30 pour la victoire. ×1,5 à partir de 3 minutes de course, ×2 à partir de 8 minutes ou en endurance, ×1,5 en tournoi. Les 10 premières courses du jour sont payées en entier, la moitié jusqu'à 25, puis un quart. La course compte dès que deux joueurs connectés à leur compte envoient le même classement : un joueur seul ne peut pas inventer une course ;
  - **arrivée en solo** : 5 GC (100 par jour au plus), et 25 de plus la première fois sur chaque piste officielle ;
  - **Piste de la semaine** : 150 GC et un **coffre gratuit** la première fois que vous la bouclez, chaque semaine ;
  - **record perso** sur un circuit du mod : 30 GC (5 par jour) ;
  - **tournoi spécial**, à la fin du tournoi : 600 au vainqueur, 300 sur le podium, 100 pour chaque participant, et un coffre secret à chacun ;
  - **connexion du jour** : 20 GC, puis 10 de plus chaque jour de suite, jusqu'à 70 ;
  - **paliers de badges** (distance, temps, victoires, tournois, pistes) : 100 à 1 000 GC, une fois par palier. Ceux déjà atteints sont payés au premier lancement.
  Chaque gain s'annonce dans un bandeau doré.
- **Les coffres**, tous à **3 cartes** : le **coffre du jour** (gratuit, un par jour, de retour à 1 h du matin en hiver, minuit UTC), le **coffre épique** (1 000 GC, une épique ou mieux garantie, plus d'épiques), le **coffre légendaire** (2 000 GC, une épique ou mieux garantie, plus de légendaires et de mythiques), le **coffre de la semaine** (gratuit, une rare ou mieux) et le **coffre secret**, en chrome, qu'on ne voit qu'une fois gagné : chaque participant d'un **tournoi spécial** (créé par les créateurs) en reçoit un, avec une légendaire ou mieux garantie. **Un clic sur un coffre affiche ses chances par carte** : rare 50 %, très rare 28 %, épique 14 %, légendaire 6,5 %, mythique 1,5 % pour ceux du jour et de la semaine ; 44 / 27 / 20 / 7 / 2 pour l'épique ; 38 / 25 / 18 / 14 / 5 pour le légendaire ; 30 / 24 / 20 / 17 / 9 pour le secret. Une épique ou mieux est garantie au plus tard à la 10ᵉ carte, une légendaire ou mieux à la 40ᵉ. **Chaque carte peut sortir, même une pièce que vous avez déjà** (« Déjà à vous ») : les coffres ne finissent pas par ne donner que ce qui vous manque.
- **Des coffres en 3D** : de vraies caisses en bois, cerclées et à la couleur de chacun (bois brut pour celui du jour, violet pour l'épique, jaune pour le légendaire, turquoise pour la semaine, chrome pour le secret), qui tournent doucement dans la Boutique et entrouvrent leur couvercle au survol.
- **Les coffres s'ouvrent dans les stands du Monaco GP** : le coffre tombe dans la voie des stands, entre les garages des équipes et leurs stands sur le muret. **Un clic l'ouvre** : il tremble, son couvercle bascule sur sa charnière puis s'envole, une lumière en sort et **3 cartes en jaillissent**, face cachée, toutes pareilles (le logo GoofyTrack en blanc) : rien ne dit ce qu'il y a dessous. **Vous les retournez une par une** d'un clic (ou « Tout retourner »). Plus la carte est rare, plus elle brille dans sa couleur et plus elle met de temps à se retourner : une rare s'illumine à peine, une très rare et une épique tremblent avant de tourner (anneaux, onde violette) ; pour une **légendaire les stands s'assombrissent**, puis rayons dorés, reflet et éclair ; pour une **mythique ils s'assombrissent bien plus**, teintés de rouge, la carte se soulève en tremblant puis une onde de choc rouge part jusqu'aux murs. Sous chaque carte retournée, **Équiper** met aussitôt la pièce sur votre voiture (la livrée choisie). Une fois les 3 cartes retournées : **Ouvrir un autre coffre** ou **Quitter**, et les cartes s'envolent. Échap ou Retour quitte aussi.
- **Les vraies pièces** : chaque carte montre **votre propre voiture équipée de la pièce**, vue du bon côté (les jantes de profil, l'échappement et l'aileron de l'arrière).
- **Coffre à ouvrir** : comme pour un badge gagné, une annonce en haut de l'écran (même en course) quand un coffre gratuit arrive (celui de la semaine, ou celui du jour au premier lancement de la journée) ou quand vos Goofy Coins atteignent le prix d'un coffre, et une fois au lancement s'il y en a un qui attend. Un clic depuis l'accueil ouvre la Boutique.
- **Le garage se débloque** : les pièces **communes** restent à tout le monde. Les autres se gagnent dans les coffres ; une pièce pas encore à vous affiche un cadenas. Les **icônes** (McLaren, Renault) ne sont jamais dans les coffres : elles se gagnent en tournoi ou en événement. **Champion** et **Goofy Signature** sont maintenant des motifs mythiques comme les autres, à tirer dans les coffres.
- **Tout le monde repart de zéro** : les pièces du garage (motifs, jantes, échappements, ailerons, carrosseries) sont retirées à tous les joueurs, à réobtenir dans les coffres de la Boutique et en jouant. Il reste à chacun les pièces **communes** et la **carrosserie GoofyTrack F1**. Champion et Goofy Signature sont retirés aussi ; seules les **icônes** (McLaren, Renault) déjà gagnées sont gardées, et **Dash garde sa Laguna GT**. Au retour sur l'accueil, une voiture qui portait une pièce retirée reprend la pièce de base à sa place, sur le profil, ses livrées et les autres profils du PC.
- **Le recyclage** : chaque carte « Déjà à vous » tirée dans un coffre est gardée en double. Avec **3 fois la même**, l'onglet **Recyclage** les remet en jeu : elles se mélangent en **une carte tirée au hasard**, d'une rareté au moins égale, avec plus de chances d'être rare que dans n'importe quel coffre (rare 20 %, très rare 26 %, épique 27 %, légendaire 18 %, mythique 9 %). La carte s'ouvre dans les stands de Monaco, comme un coffre, et la pièce recyclée reste dans votre garage. L'onglet compte les recyclages possibles, et chaque doublon tiré dit où vous en êtes (« 2/3 pour le recyclage »). Un **tri par rareté** (Toutes, Rare… Mythique, avec le nombre de pièces de chacune) filtre les doublons, et les chances de la carte sont rappelées en bas.
- **Nouveaux crédits** en bas de l'accueil : « 2026 - GoofyGames® », « "PolyTrack" copy by Julio & Shyn - All Credits to Kodub.com », « Game Music by Teknah ».
- Pour l'équipe : `ApexAccount.giveCoins(numéro, montant)` donne des GC (un montant négatif en retire), et `ApexAccount.unlock('pattern:34', numéro)` donne une pièce du garage (ici Champion).

**Mise à jour** : rebuild du jeu, et **redéploiement du serveur sur Render** (nouveaux fichiers `server/economy.js` et `server/catalogue.json`). Tant que le serveur n'est pas à jour, rien n'est verrouillé dans le garage.

## V2.26 : la grosse mise à jour

**Nouveautés**
- **Classements des joueurs** : un bouton **🏆 Classements** en haut à droite de l'écran d'accueil classe tous les joueurs GoofyTrack sur chaque stat de la carte de profil : **distance parcourue**, **temps au volant**, **vitesse moyenne** (à partir de 30 minutes de course chronométrée), **vitesse max**, **arrivées**, **courses terminées**, **victoires**, **podiums**, les parties **jouées** et **gagnées** de chaque format (**Course : Grand Prix**, **Course : Endurance**, **Tournoi : Grand Prix**, **Tournoi : Endurance**), puis **tous les tournois joués** et **gagnés**. Le top 100 s'affiche, le podium en or, argent et bronze. Votre place reste visible en bas même hors du top 100. Le classement se met à jour toutes les 30 secondes pendant qu'il est ouvert. Un clic sur un joueur ouvre son profil. Il faut être connecté à son compte pour y figurer.
- **Votre badge de joueur en partie** : en haut à droite, un bouton **☰** et votre voiture dans son cadre, avec un point rouge quand une demande d'ami attend. Le menu ouvre :
  - **votre profil**, qui s'affiche en bas à droite pour garder la piste visible ;
  - **vos amis** (pour accepter une demande sans quitter la partie) ;
  - **le garage** ;
  - **le changement de livrée** ;
  - **les paramètres**.
  En multijoueur, le classement de la room se décale juste en dessous. Tant que la carte de profil est ouverte, les touches ne conduisent plus la voiture.
- **Le garage en pleine partie** : un bouton **Garage** dans la barre du jeu (à côté de Paramètres), dans le menu ☰ ou la touche F4. Le jeu est **mis en pause** pendant que vous changez de voiture ou modifiez vos livrées, et reprend tel quel en sortant du garage, avec la nouvelle voiture. En multijoueur, les autres la voient, et votre tour repart de zéro (un tour mis en pause ne compte pas). Le bouton est grisé pendant une course (rooms en mode Course) et pendant un tournoi chrono spécial.
- **Garage : onglets dans un ordre plus logique**, de la voiture à sa livrée puis à ses pièces : **Carrosserie**, **Motif**, **Peinture**, **Aileron**, **Échappement**, **Jantes**. Le garage s'ouvre toujours sur Carrosserie.
- **La couleur du casque** : un nouveau sélecteur **Casque** dans l'onglet Peinture. Le casque garde sinon la couleur de sa carrosserie (gris, jaune sur la McLaren MP4/7A, bleu sur la R26), et le bouton **Origine** la remet. Les autres joueurs la voient en ligne et sur vos fantômes. Le sélecteur est grisé sur la Laguna GT de Dash, où on ne voit pas de pilote. Le design complet du casque viendra dans une prochaine mise à jour.
- **Nouveau logo GoofyTrack** sur l'écran d'accueil, et **nouvelle icône** « GT » pour la fenêtre du jeu, la barre des tâches et le lanceur.
- **Plus d'écran blanc au lancement** : la fenêtre s'ouvre directement sur fond sombre, avec l'écran **GoofyGames** (le nom s'affiche, souligné de rouge, « présente »), puis l'écran de chargement de GoofyTrack. Le jeu charge pendant ce temps, et la **barre de chargement** est déjà là, au même endroit que celle du jeu : elle continue sans saut quand l'écran GoofyGames s'efface. Un clic ou une touche le passe, et il ne revient pas quand le jeu se recharge tout seul (après la connexion au compte).
- **Nouveau GoofyTrack Launcher**, façon écran titre : le départ de Monaco GP en fond, le logo en grand en haut à gauche, l'état du jeu juste dessous, et les actions en bas à gauche : **Mettre à jour le jeu**, **Reconstruire le jeu**, puis le gros bouton rouge **Jouer à GoofyTrack**. Les versions s'affichent en bas à droite ; le journal s'ouvre à droite pendant une mise à jour, ou avec « Afficher le journal ». La fenêtre s'agrandit et reste nette sur les écrans à 125 % ou 150 %.
- **Liste des pistes** : les onglets sont maintenant **Pistes officielles**, **Pistes perso**, puis **Tournois spéciaux**.
- **Une carte de profil plus claire** :
  - les onglets sont dans l'ordre **Profil**, **Badges**, **Stats**, **Amis** ;
  - l'onglet Profil se termine par le nom du compte et l'état de la synchronisation, à la place du long texte d'explication ;
  - le bouton **Changer de profil** disparaît (le compte suit déjà vos profils sur chaque PC). À la place, un bouton **Modifier mes badges** ouvre l'éditeur directement sur les badges ;
  - l'onglet Badges commence par **Badges gagnés : x / y**, avec le même bouton **Modifier mes badges** ;
  - les **circuits créés** passent dans l'onglet Stats, à la fin, à la place de la note sur ce qui est compté ;
  - **retirer un ami** demande confirmation : « Êtes-vous sûr de vouloir retirer *Nom* de vos amis ? ».
- **Les raccourcis expliqués dans les Paramètres** : dans **Commandes**, une partie **GoofyTrack** (juste après Véhicule) les liste comme les autres touches, en solo comme en partie :
  - **F2** : profil ;
  - **F3** : livrée ;
  - **F4** : garage ;
  - **Échap** : quitter.
- **Alertes en course** : un bandeau en haut de l'écran, avec un petit son, prévient sans interrompre la conduite :
  - quand une **demande d'ami** arrive, avec un bouton « Voir » ;
  - en endurance, **« Box, box »** quand l'essence passe sur la réserve ou que les pneus sont usés : un arrêt aux stands est conseillé. L'alerte revient après l'arrêt suivant.
- **Changer de livrée en un clic : touche F3** (ou ☰ › Changer de livrée). Vos 3 livrées du garage s'affichent par-dessus la piste ; cliquez sur l'une d'elles (ou tapez 1, 2 ou 3) et elle passe sur la voiture tout de suite. Elle devient la voiture de votre profil, comme dans le garage. En multijoueur, les autres joueurs la voient aussi (ils doivent avoir cette version). Impossible pendant une endurance ou un tournoi officiel : chacun garde la voiture du départ.
- **Cliquer sur un temps du classement** d'une piste ouvre maintenant un choix : **affronter son fantôme** (comme avant) ou **voir son profil** GoofyTrack, retrouvé même quand son pseudo diffère de son nom de compte. La fenêtre rappelle qu'on peut choisir jusqu'à **10 fantômes** à la fois. Un clic sur votre propre temps le choisit directement, comme avant.
- **Nouveaux badges à paliers**, sur le modèle des badges distance et temps :
  - **Courses gagnées** en multijoueur : 1, 10, 25, 50, 100, 250 (drapeau à damier) ;
  - **Tournois gagnés** : 1, 3, 5, 10, 25, 50 (coupe) ;
  - **Pistes officielles bouclées** : 10, 25, 50, 75 et les 95 (repère sur la carte).
  Les victoires et pistes déjà comptées avant cette version donnent leurs badges dès le premier lancement.
- **Endurance : le meilleur tour de chacun** s'affiche dans le classement, à côté du nombre de tours. Le meilleur tour de la course est en violet, comme à la télé. Votre meilleur tour s'affiche aussi sous le compteur de tours.
- **Didacticiel** : une fois le tour du didacticiel bouclé, un bouton **« Terminer le didacticiel »** apparaît. Qu'on le quitte par ce bouton ou plus tôt avec Échap, le jeu revient au **menu principal**, où la création du compte est demandée. Avant, on arrivait sur la liste des pistes et on pouvait jouer en « Anonymous ».
- **Des modes plus clairs**, avec les mêmes noms partout (écran Héberger, changement de piste, liste des rooms) et des descriptions plus courtes :
  - **Occasionnel** (avant « Décontracté ») : roulez à votre rythme et battez votre record entre joueurs, sans classement dans la partie ;
  - **Compétitif** : devenez le joueur le plus rapide de la session, avec un classement entre joueurs ;
  - **Course**, uniquement sur les circuits en boucle, avec deux formats :
    - **Grand Prix**, qui remplace le Sprint : une course sans contraintes sur n'importe quel circuit en boucle, avec ou sans qualifications et tour de formation, et le nombre de tours au choix ;
    - **Endurance** : le mode le plus difficile, un Grand Prix avec arrêts aux stands, où l'on choisit sa stratégie (réservoir, vitesse, usure des pneus) pour faire le plus de tours dans le temps imparti ;
  - les **Tournois spéciaux** de l'onglet Jouer restent les tournois officiels, avec récompenses : leur Grand Prix garde ses règles (circuits avec grille et stands, 2 tentatives en qualifications).
- **Fantômes invalides** : quand un fantôme ne retombe plus sur son temps, parce que la piste ou le jeu a changé depuis, le message dit maintenant **de qui** il s'agit. Sur une piste du mod, il est signalé au serveur. Dès que **deux joueurs différents** l'ont vu échouer, le record est retiré du classement, ce qui laisse son pilote en signer un nouveau. Un record n'est jamais retiré par des joueurs qui ont la même version du jeu que lui. Les fantômes de Monaco GP faits avant la dernière modification du circuit partiront ainsi d'eux-mêmes. Un replay ne peut pas être « remis sur la piste » : c'est une suite de touches, et sur une route modifiée elle ne mène plus au même endroit.
- **Endurance de 10 minutes** : une course d'endurance peut maintenant durer de 10 à 20 minutes (avant, 15 au minimum), en Multijoueur › Héberger › Course comme dans les Tournois spéciaux. Sur une course plus courte que 15 minutes, l'essence et les pneus s'usent plus vite, dans la même proportion : on fait autant d'arrêts, et l'équilibre des réglages ne change pas.
- **« PIT » au classement** : en endurance, une étiquette jaune **PIT** s'affiche à côté du nom d'un pilote tant qu'il est dans la voie des stands, comme à la télé.
- **Des stats par format** : la carte de profil sépare maintenant quatre sections, chacune avec ses parties **jouées** et **gagnées** (et le pourcentage) :
  - **Course : Grand Prix** : un Grand Prix entre joueurs (Multijoueur › Héberger › Course), terminé sur **Forest Speedway ou Monaco GP**, les circuits avec grille et stands. Sur une autre piste, un Grand Prix compte seulement comme une course ;
  - **Course : Endurance** : une endurance entre joueurs ;
  - **Tournoi : Grand Prix** : le Grand Prix d'un tournoi spécial ;
  - **Tournoi : Endurance** : l'endurance d'un tournoi spécial.
  Le vainqueur voit **GRAND PRIX GAGNÉ**, **ENDURANCE GAGNÉE** ou **TOURNOI GAGNÉ** à l'arrivée. Quitter en pleine course compte comme une partie jouée.
- **Tournois joués** : la section **Tous les tournois** compte maintenant les tournois joués, à côté des tournois gagnés. Seuls les tournois spéciaux comptent : un Grand Prix ou une endurance une fois terminé, un tournoi chrono dès qu'on y signe un temps. Une course entre joueurs (Grand Prix ou Endurance) n'est plus un tournoi : elle ne compte plus pour le badge **Coupe**. Les comptes démarrent à cette version.
- **Échap demande toujours avant de quitter** : en solo aussi, la touche Échap ouvre une confirmation au lieu de quitter la piste d'un coup. Pendant une course contre d'autres joueurs, la fenêtre prévient que **quitter compte comme un abandon**, et c'est le cas : la course est comptée en **dernière place** dans vos stats (et comme tournoi joué si c'en est un). Le bouton Quitter de l'écran d'arrivée ne demande rien.
- **Des livrées faciles à reconnaître** : dans la fenêtre Livrées du garage, sous le nom de chaque livrée, s'affichent maintenant **sa carrosserie et son motif** (par exemple « GoofyTrack F1 · Monaco GP Edition »), chacun dans la **couleur de sa rareté** (gris Commun, vert Rare, bleu Très rare, violet Épique, jaune Légendaire, rouge Mythique, bleu-vert Icône). Avant, seul le motif était indiqué.
- **L'écart avec le fantôme au millième** : le chiffre en bas de l'écran, qui dit pendant le tour si vous êtes en avance (vert) ou en retard (rouge) sur votre meilleur fantôme, a maintenant **3 décimales** (+0.123 au lieu de +0.12), comme les écarts des classements de room et de tournoi.
- **Co-créateur et VIP : des statuts, plus des badges** : ils s'affichent maintenant **d'office à côté du pseudo**, pour tout le monde (carte de profil, liste d'amis, accueil, page d'une piste, classements des joueurs, rooms), **sans prendre une des deux places de badge**. Les co-créateurs gardent leur coche dorée. Les VIP ont un nouvel **emblème VIP** (un écusson violet bordé d'or), leur **pseudo souligné d'un contour violet**, et un **contour violet** autour de leur voiture tant qu'ils n'ont pas choisi un autre cadre. En multijoueur aussi : la coche et l'emblème s'affichent dans la **liste des joueurs** et le **classement de la room**, et l'étiquette au-dessus de la voiture d'un VIP a un **cadre violet**. L'onglet Badges montre votre statut à part.
- **Nouveaux VIP : Buns et Teknah** reçoivent le statut et le cadre VIP. L'équipe peut maintenant donner le VIP par nom de connexion, en plus du numéro (`VIP_IDS=2,3,befasel,teknah`).
- **Le rapport engagé plus lisible** : à côté du compteur, le rapport s'affiche maintenant plus petit, en rouge, dans une petite pastille. Avant, il avait la même taille et la même couleur que la vitesse : en 7e à 200 km/h, on pouvait lire « 7 200 ».

**Corrections**
- **Renommer une livrée** : le crayon ✎ à côté d'une livrée (garage › Livrées) ne réagissait pas, le clic passait à travers et choisissait la livrée. Il ouvre maintenant un champ à la place du nom : **Entrée** (ou un clic ailleurs) garde le nouveau nom, **Échap** annule, et un nom vide remet « Livrée 1, 2 ou 3 ». Le nom s'affiche aussi dans le changement de livrée en partie (F3). 24 caractères au plus.
- **Points de contrôle en Grand Prix et en endurance** : à partir du 2e tour, le compteur restait bloqué au maximum (« 3/3 »), la flèche du prochain point de contrôle disparaissait, et une réapparition renvoyait au dernier point de contrôle du 1er tour. Maintenant, le compteur et la flèche repartent de zéro à chaque tour. Sur Forest Speedway et Monaco GP, la réapparition se fait au dernier point de contrôle passé dans le tour en cours.
- **Anciens records de « Julio » retirés** des classements de Killer Loop (13.985), Monaco GP (1:48.884) et Montbéliard (34.299) : ils venaient d'un ancien compte qui n'existe plus. Julio roule maintenant avec son compte #7777.

**Retraits**
- La stat **« Circuits du mod »** et la section **« Classements des circuits du mod »** de la carte de profil disparaissent. Les **badges P1, P2 et P3** restent sur **Killer Loop**, **Monaco GP**, **Forest Speedway**, **Strasbourg**, **Goofy Coaster**, **Dijon** et **Spa-Francorchamps**, dans une section **Podiums des circuits** de l'onglet Badges. Ils disparaissent sur Montbéliard. Monter sur le podium de n'importe quel circuit du mod débloque toujours les cadres **Bronze** (top 3), **Argent** (P1 ou P2) et **Or** (P1).

**Mise à jour** : ouvrez GoofyTrack Launcher et cliquez sur Mettre à jour. Tous les joueurs d'une room doivent avoir la même version. Le serveur doit être redéployé (Render) pour le VIP de Buns et Teknah, le retrait des anciens records de Julio, les badges de podium limités à sept circuits, le compteur de tournois joués, les stats par format vues par les autres joueurs, les classements des joueurs, le statut VIP vu par tous, les nouveaux badges, la recherche d'un profil depuis un classement et le retrait des records dont le fantôme ne rejoue plus. Si la variable `VIP_IDS` est définie sur Render, elle doit inclure `befasel,teknah` (ou leurs numéros).

## V2.25 : la Laguna de Dash

**Nouveautés**
- **Nouvelle carrosserie mythique : Laguna GT de Dash**, la voiture de Dash. Un vrai coupé de route (Renault Laguna Coupé GT phase 2, édition Monaco GP) au milieu des F1, dans l'onglet Carrosserie du garage. Le badge **monaco gP** est sur la calandre, à côté de la plaque, et les étriers de frein sont rouges.
- Ce n'est qu'un design : la voiture garde les roues, la physique et la hitbox des autres carrosseries, rien n'est avantagé. Les porte-à-faux ont été raccourcis pour rester au plus près de la hitbox.
- Elle prend **tous les motifs et toutes les peintures**, toutes les jantes, et **tous les ailerons** : l'aileron arrière se pose sur le coffre, l'aileron avant devient une lame sous le pare-chocs. Ses feux arrière s'allument au freinage.
- **Nouveau motif mythique : Laguna GT Monaco GP**, le blanc nacré de la vraie voiture, qui ne se change pas (comme les couleurs d'une Icône). Il va aussi sur les autres carrosseries.
- **Nouvelles jantes mythiques : Laguna GT Monaco GP**, les jantes de la Monaco GP : dix branches par paires, cinq écrous, le losange au centre. En noir dans la couleur des jantes, comme sur la voiture de Dash.
- **Son moteur de la Laguna** : le V6 3.0 dCi 235 de la vraie voiture, un V6 diesel. Un ralenti grave vers 750 tr/min, le claquement du diesel à chaque explosion, le sifflement des turbos, et une **boîte 6 rapports** à elle, longue, qui passe les vitesses bas dans les tours comme un diesel. Les F1 gardent leur son et leurs 7 rapports.
- Toute la panoplie de la Laguna (carrosserie, motif, jantes) est offerte à tous les joueurs, sans rien à débloquer.
- **Le compte de Dash s'appelle maintenant « Dash »** (au lieu de « ffff ») : c'est son identifiant de connexion et celui affiché sous son nom. Il peut se connecter avec « Dash » ou avec l'ancien nom, avec le même mot de passe, sa sauvegarde et son code de secours ne changent pas. L'équipe peut renommer d'autres comptes avec la variable `RENAMED_ACCOUNTS` du serveur (par exemple `ffff:Dash`).

**Mise à jour** : ouvrez GoofyTrack Launcher et cliquez sur Mettre à jour. Tous les joueurs d'une room doivent avoir la même version. Le serveur doit être redéployé (Render) pour le renommage du compte de Dash ; pour se connecter en tapant « Dash », il faut la version 2.25 du jeu (avant, il faut taper l'ancien nom).

## V2.24.3 : bienvenue à Dash

**Nouveautés**
- **Dash** (#0003) rejoint les VIP de GoofyTrack : il reçoit le badge et le cadre VIP, ainsi que l'Icône **Renault R26 2006** au complet (motif, carrosserie, jantes et aileron).
- **Pseudo imposé** : l'équipe peut maintenant fixer le pseudo affiché d'un compte (variable `NICKNAMES` du serveur, par exemple `3:Dash`). Le jeu renomme le profil tout seul, et les classements suivent au prochain temps. Le nom de connexion et le mot de passe ne changent pas.

**Mise à jour** : ouvrez GoofyTrack Launcher et cliquez sur Mettre à jour. Le serveur doit être redéployé (Render). Si les variables `VIP_IDS`, `UNLOCKS` ou `NICKNAMES` y sont définies, elles doivent inclure le #0003 (`VIP_IDS=2,3`, `r26:7777+1+3`, `3:Dash`).

## V2.24.2 : stands à Monaco, réglages d'endurance et tournois spéciaux

**Nouveautés**
- **Stands à Monaco GP** : en endurance, la voie des stands s'ouvre sur le circuit de Monaco, comme à Forest Speedway. On y entre au milieu de la ligne droite et on en ressort juste avant la ligne de départ. Elle est longée de garages aux couleurs des écuries, avec les emplacements peints, un auvent et les postes des écuries sur le muret. Dans les autres modes, la piste ne change pas : les records de Monaco restent valables.
- **Un box par pilote** : au départ d'une course d'endurance, chaque pilote reçoit un garage tiré au sort, avec sa couleur. Seul son emplacement fait le plein et change les pneus. La jauge indique son box, la distance qui reste pour l'atteindre dans la voie, et le nom de chaque pilote s'affiche au-dessus de son garage.
- **Vitesse dans les stands** : plus de limiteur automatique, c'est au pilote de rester sous **100 km/h**. Plus de 2 s au-dessus sur un même passage vaut un **stop-and-go** : la voiture reste bloquée 5 s dans son box au prochain arrêt. Une pénalité pas purgée à la fin ajoute 10 s au résultat.
- **Réglages de la voiture en endurance** : les 3 stratégies toutes faites laissent la place à 3 jauges liées (réservoir, moteur, pneus et freins), avec 15 points à répartir. Monter une jauge baisse les autres. L'équilibrage a été fait pour qu'aucune répartition ne domine.
- **La jauge d'endurance** est maintenant au-dessus du compteur de vitesse.
- **Boîte de vitesses** : le son du moteur passe 7 rapports, avec une coupure et une chute du régime à chaque passage, et des rétrogradages par paliers au freinage. Le rapport engagé s'affiche à côté du compteur. Ça ne touche que le son et l'affichage, pas la physique.
- **Fenêtre multijoueur** : le bouton s'appelle « Héberger », et chaque mode a une description plus claire. Les formats du mode Course deviennent **Sprint**, **Grand Prix** et **Endurance**. En Grand Prix et en Endurance, seuls les circuits avec une grille et des stands sont proposés : Forest Speedway et Monaco GP.
- **Tournois spéciaux** : l'onglet Tournois de Jouer devient « Tournois spéciaux », les tournois officiels de GoofyTrack où des récompenses seront à gagner. Seuls les créateurs peuvent en créer (tournoi chrono, Grand Prix ou Endurance). Les autres joueurs sont prévenus quand un nouveau tournoi ouvre et peuvent rejoindre sa room depuis l'onglet. Les tournois entre amis se font dans Multijoueur › Héberger › Course.

**Mise à jour** : ouvrez GoofyTrack Launcher et cliquez sur Mettre à jour. Le serveur doit être redéployé (Render) pour les tournois spéciaux.

## V2.24.1 : nom affiché, identifiant et alerte de mise à jour

**Nouveautés**
- Le jeu prévient quand une nouvelle version de GoofyTrack est publiée : au lancement, une fenêtre propose de quitter le jeu et d'ouvrir GoofyTrack Launcher pour faire la mise à jour (ou de jouer quand même). Une version en retard ne retrouve plus les autres joueurs en multijoueur, et sa progression peut ne pas être gardée.
- À la création du compte, on choisit maintenant deux choses : le **nom affiché**, celui des classements et du multijoueur, qu'on peut changer à tout moment dans « Modifier le profil » ; et l'**identifiant**, qui sert à se connecter et s'affiche sous le nom avec le numéro (#0001), et ne change pas.
- Un badge offert par l'équipe (VIP) s'annonce comme un badge gagné, une seule fois, au lancement qui suit.

**Corrections**
- Le nom choisi restait « Anonymous » après la création du compte, et « Modifier le profil » ne l'enregistrait pas. La fenêtre du jeu bloquait le rechargement qui suit la connexion, et le jeu ignorait ensuite tout ce qu'il fallait enregistrer, records compris, jusqu'au prochain lancement. Le jeu se recharge maintenant normalement. Un profil encore nommé « Anonymous » prend le nom de l'identifiant au lancement, et se renomme ensuite dans « Modifier le profil ».

**Mise à jour** : ouvrez GoofyTrack Launcher et cliquez sur Mettre à jour.

## V2.24 : plus besoin de PolyTrack, un compte pour chaque pilote

**Nouveautés**
- Plus besoin de télécharger PolyTrack : l'installation télécharge tout seule le jeu (PolyTrack 0.6.3, depuis la version web officielle de Kodub) et son moteur (Electron, depuis GitHub), environ 150 Mo. Chaque fichier est vérifié. Un PolyTrack déjà installé à côté du dossier GoofyTrack sert encore à la place du téléchargement.
- Le lanceur ne demande plus le dossier de PolyTrack : **Installer** suffit.
- Un compte GoofyTrack est maintenant obligatoire. Juste après le tutoriel, un écran demande de créer un compte ou de se connecter, et on ne peut pas le fermer. Les joueurs déjà installés qui n'ont pas de compte le voient au prochain lancement.
- Le pseudo « Anonymous » et les pseudos vides sont refusés, à la création du compte comme dans « Modifier le profil ». Un profil qui s'appelle encore « Anonymous » prend le nom du compte.
- Si le serveur ne répond pas (pas d'internet, serveur endormi), on peut choisir au moins un pseudo et jouer quand même. Le compte est redemandé au lancement suivant.

**Corrections**
- Les records nommés « Anonymous » sont supprimés des classements des circuits du mod, et le serveur n'en accepte plus de nouveaux.

**Mise à jour** : ouvrez GoofyTrack Launcher et cliquez sur Mettre à jour. Les joueurs déjà installés ne retéléchargent rien et gardent leurs sauvegardes. Le serveur doit aussi être redéployé.

## V2.23 : GoofyTrack sur Mac

**Nouveautés**
- GoofyTrack s'installe aussi sur macOS, à partir de PolyTrack 0.6.3 pour Mac : le jeu devient `GoofyTrack.app`, avec le nom et l'icône de GoofyTrack.
- Sur Mac, **GoofyTrack Launcher.command** remplace le lanceur Windows : un double-clic ouvre le Terminal avec le même menu (Installer, Mettre à jour, Reconstruire, Jouer). Pour l'installation, `PolyTrack.app` est cherchée à côté du dossier, dans Applications et dans Téléchargements, ou se glisse dans la fenêtre.
- Le dossier n'affiche que le jeu et le lanceur de votre système : le lanceur de l'autre système est masqué.

**Mise à jour** : sur Windows, ouvrez GoofyTrack Launcher.exe et cliquez sur Mettre à jour. Sur Mac, téléchargez la release, puis faites un clic droit sur GoofyTrack Launcher.command > Ouvrir la première fois.

## V2.22 : le lanceur GoofyTrack

**Nouveautés**
- **GoofyTrack Launcher.exe** remplace « Construire GoofyTrack.bat » et « Mettre a jour GoofyTrack.bat ». Une seule fenêtre affiche la version installée et la dernière publiée, et propose selon le cas Installer, Mettre à jour, Reconstruire ou Jouer, avec le journal de l'installation.
- Plus besoin de token GitHub : le dépôt est public, la recherche de nouvelles versions est automatique.
- Le dossier GoofyTrack est rangé : on n'y voit plus que GoofyTrack Launcher.exe et GoofyTrack.exe. Le code (`sources`) est masqué comme les fichiers du jeu.

**Corrections**
- La mise à jour utilise le `tar` de Windows pour décompresser la nouvelle version, même quand un autre `tar` (celui de Git) passe en premier.

**Mise à jour** : lancez une dernière fois « Mettre a jour GoofyTrack.bat ». Il installe la 2.22, puis les deux fichiers .bat disparaissent : utilisez ensuite GoofyTrack Launcher.exe. Si l'ancien script demande un token, supprimez `sources/update-settings.json` et relancez-le.

## V2.21 : les tournois

Trois formes de tournoi : chrono, course et endurance. Chaque victoire compte dans les statistiques du joueur.

**Tournoi chrono**
- Un onglet **Tournois** remplace l'onglet Communauté dans la sélection des pistes.
- **Créer un tournoi** : on choisit le type (chrono, course ou endurance). Pour un chrono, « Choisir la piste » ramène à la liste des pistes du jeu : un clic sur une piste officielle ou un circuit du mod la choisit. Puis une durée de 10 minutes à 3 jours. Vous en êtes l'hôte et pouvez le terminer plus tôt.
- Pour un tournoi course ou endurance, « Préparer la room » emmène sur l'écran Héberger avec tout déjà réglé (mode Course, format, tours ou durée, Forest Speedway) : il ne reste qu'à cliquer sur Héberger.
- Pendant ce temps, chaque tour bouclé sur la piste compte, en solo comme en room. Un bandeau en haut de l'écran donne le temps restant, votre place et votre meilleur temps.
- La liste montre les tournois en cours (avec leur classement complet) et ceux terminés depuis une semaine, avec leur vainqueur. « Jouer » ouvre directement la piste du tournoi.
- À la fin, le meilleur temps gagne : le jeu du vainqueur compte la victoire dès qu'il voit le résultat, même s'il n'était pas connecté à la fin.

**Tournoi course**
- Dans Héberger > Course, un **format** : Course libre, Tournoi course ou Endurance. L'hôte peut encore le changer dans la room, entre deux courses.
- **Qualifications en 2 tentatives** : deux tours chronométrés complets par pilote, le meilleur fixe la place sur la grille. La course passe à la suite quand tout le monde a fait ses deux tentatives (ou quand l'hôte le décide). Sans qualifications, la grille est tirée au sort.
- Le tour de formation reste optionnel, et l'hôte peut lancer la course sans attendre les retardataires.
- Le vainqueur gagne le tournoi.

**Tournoi endurance**
- Une course contre la montre de **15 à 20 minutes**.
- **Choix de la stratégie** avant le départ, pour que tout le monde ne parte pas avec la même voiture :
  - **Grand réservoir** : 110 L, moins d'arrêts, mais un moteur bridé, donc moins de vitesse.
  - **Petit réservoir** : 55 L, le moteur à fond, mais plus d'arrêts.
  - **Freins et pneus** : 80 L, des freins qui ne faiblissent pas et des pneus qui s'usent beaucoup moins.
- Une jauge montre l'essence et les pneus. L'accélérateur consomme l'essence, la distance, les freinages et les virages usent les pneus : la voiture tourne et freine de moins en moins bien. Réservoir vide, elle se traîne jusqu'aux stands.
- **Stands** : la voie des stands de Forest Speedway est ouverte pendant l'endurance. S'arrêter devant les garages remplit le réservoir, y rester 4 secondes met des pneus neufs. Limiteur à 80 km/h dans la voie.
- Quand le temps est écoulé, chaque voiture termine en repassant la ligne, par la piste ou par les stands. Le plus de tours gagne.

**Circuits des tournois**
- Les tournois course et endurance demandent une vraie grille de départ et des stands : pour l'instant seul **Forest Speedway** convient. Ailleurs, la room l'indique et le bouton Lancer reste grisé.

**Profil**
- Nouvelle statistique **Tournois gagnés** sur la carte de joueur, la vôtre comme celle des autres.
- La liste des rooms affiche « Tournoi course » ou « Tournoi endurance ».

**Corrections**
- La mini-carte et le jeu ne plantent plus au lancement (une ligne de `apex-hud.js` mettait la déclaration de `mapHidden` en commentaire).

**Mise à jour** : « Mettre a jour GoofyTrack.bat » (ou `git pull` puis « Construire GoofyTrack.bat »). Nouvelle empreinte de build : tous les joueurs doivent passer en V2.21. Le serveur (Render) doit être redéployé pour les tournois chrono et la statistique des tournois sur les cartes ; avec `GITHUB_TOKEN`, les tournois sont gardés dans un troisième Gist secret (« GoofyTrack tournaments »). Les records de Forest Speedway ne changent pas : la route sans le mur des stands est une pièce à part, utilisée seulement en endurance.

## V2.20.2 : mode spectateur, vote de session et cartes de joueurs

On peut maintenant regarder une room sans rouler, voler librement autour des replays, voter pour la session suivante, et ouvrir la carte de n'importe quel joueur.

**Mode spectateur**
- **Regarder une room** : le bouton « Regarder » du tableau de la room (ou de la liste des rooms, à côté de « Rejoindre ») gare votre voiture, la cache aux autres et met la caméra sur un autre pilote. « Reprendre le volant » vous remet en piste.
- **Suivre un pilote** : ← → (ou Q D) pour changer de pilote, C pour changer de vue (Poursuite, Large, Embarquée, TV). La molette rapproche ou éloigne la caméra. Un bandeau donne le nom du pilote et son meilleur temps, ou en course sa position et son tour.
- Un spectateur n'a pas de place sur la grille, pas de collisions, et la course ne l'attend ni au départ ni à l'arrivée. Le tableau compte les spectateurs, et la liste des joueurs les grise.

**Caméra libre**
- En spectateur et dans les replays des fantômes (F, ou le bouton en haut de l'écran) : Z Q S D ou les flèches pour avancer, E et A pour monter et descendre, Maj pour aller vite, la molette pour la vitesse, cliquer-glisser pour regarder. Le replay continue de défiler pendant qu'on vole autour. F ou Échap pour en sortir.

**Rooms**
- **Changer de piste** rouvre l'écran de l'hôte : le mode (Décontracté, Compétitif, Course) et la piste se choisissent ensemble.
- **Vote** : avec au moins deux joueurs, la session proposée par l'hôte passe au vote (majorité absolue, l'hôte compte pour, 20 s pour répondre). Les résultats annoncent la session suivante.
- **Tableau de la session** façon F1 : 8 lignes plus la vôtre, les places qui glissent, le record personnel en violet, les places gagnées et un bandeau sous le tableau quand quelqu'un s'améliore.

**Profil et amis**
- Un clic sur un joueur de la liste des joueurs de la room, ou sur un ami, ouvre sa carte (avec un retour vers l'onglet Amis). Les cartes des autres joueurs montrent toutes leurs statistiques.
- Nouveau badge **Record du TGV** : atteindre 574,8 km/h.

**Classements**
- Un record garde la voiture avec laquelle il a été fait, sur les circuits du mod comme sur les classements officiels (pour les temps envoyés à partir de cette version).

**Mise à jour** : « Mettre a jour GoofyTrack.bat » (ou `git pull` puis « Construire GoofyTrack.bat »). Nouvelle empreinte de build : tous les joueurs doivent passer en V2.20.2. Le serveur (Render) doit être redéployé pour les statistiques des cartes, le badge TGV et la voiture des records officiels. Le mode spectateur, lui, ne demande rien au serveur.

## V2.20.1 : le moteur et l'échappement de la R26

La Renault R26 2006 a maintenant son propre bruit de moteur et son échappement, et des cartes simples montrent où tombe un design sur la voiture.

**Pack Renault R26 2006**
- **Moteur** : la carrosserie R26 a son propre bruit de V8, calqué sur un enregistrement embarqué de la vraie voiture. C'est un grondement grave, avec une note forte et un souffle derrière, plutôt qu'un sifflement aigu.
- **Échappement** d'époque : deux sorties ovales qui remontent à travers le dessus des pontons, de part et d'autre du capot moteur, juste devant l'aileron arrière. Elles sont tournées vers le haut et l'arrière, noires à l'intérieur, chacune dans un creux sombre de la carrosserie. C'est une Icône, comme le reste du pack.

**Designs de voitures**
- Trois cartes, `docs/livery_map_standard.svg`, `docs/livery_map_mp4_7a.svg` et `docs/livery_map_r26.svg`, montrent où chaque partie de la voiture tombe sur l'image d'un motif (1024 × 1024) : ailerons, nez, cockpit, capot moteur, flancs et pontons, arrière. L'avant est en haut, et la moitié droite de l'image peint le flanc gauche de la voiture. On peut les garder sous son dessin dans un logiciel graphique.

**Mise à jour** : « Mettre a jour GoofyTrack.bat » (ou `git pull` puis « Construire GoofyTrack.bat »). Nouvelle empreinte de build : tous les joueurs doivent passer en V2.20.1. Le serveur n'a pas besoin d'être redéployé pour cette version.

## V2.20 : Renault R26 2006 et les spins de Forest Speedway

Une deuxième Icône, la Renault de 2006, un garage qui s'ouvre sur la carrosserie, et deux tonneaux sans barrières sur Forest Speedway.

**Pack Renault R26 2006**, la deuxième Icône (à gagner en tournoi ou lors d'un événement GoofyTrack)
- **Motif** : le bleu et le jaune de la voiture championne du monde en 2006, son nez jaune barré d'une bande bleue bordée de blanc, du bleu marine sur le nez, les déflecteurs et les ailerons, une bande jaune le long des pontons et des plumes blanches sur le capot moteur. Ses sponsors revisités : TEAM SPIROU, elfe, HANJINX, RENAUD, Telefolica, i-moche, MARELLE et un « 1 » bleu marine sur le nez.
- **Carrosserie** : sans halo, un petit pare-brise, un nez haut qui plonge vers la suspension avant avec l'aileron avant suspendu dessous, une prise d'air étroite avec sa caméra en T et ses deux petites ailettes, des pontons creusés qui filent vers la boîte de vitesses avec leurs cheminées, des déflecteurs devant eux, et un casque bleu.
- **Aileron** d'époque : à l'avant, un plan principal sous le nez et deux volets sur l'extérieur seulement, entre de hautes dérives courbes ; à l'arrière, un volet très incliné, le petit aileron bas et un seul support.
- **Jantes** à dix branches fines et écrou central, aux couleurs de vos jantes, avec **MICHOULIN** sur les pneus (blanc sur des jantes sombres, noir sur des jantes claires).
- Comme pour la MP4/7A, chaque pièce du pack se monte aussi sur les autres voitures, et les couleurs du motif sont verrouillées tant qu'il est posé.

**Garage**
- Les onglets vont maintenant de la forme de la voiture à ses couleurs : **Carrosserie**, **Aileron**, **Jantes**, **Échappement**, **Motif**, **Peinture**. Le garage s'ouvre sur Carrosserie.

**Forest Speedway**
- **Deux spins** : la route fait faire un tonneau complet à la voiture, sur le mur, la tête en bas au plafond, puis de l'autre côté, avant de la reposer une soixantaine de mètres sur le côté. Le premier remplace la chicane avant la vallée, le second se trouve en haut de la descente vers le pont.
- **Sans barrières** : il faut arriver vite (environ 130 km/h au moins, sinon on tombe au sommet) et garder la voiture au milieu de la bande en corrigeant au volant. Qui le rate part dans le décor, au-dessus d'une fosse.
- **Deux checkpoints de plus**, un avant chaque spin, avec assez d'élan pour repartir depuis l'arrêt après une chute (R) : le tour en compte maintenant 5. La ligne droite principale passe à 570 m environ.
- **Route plus lisse** : les virages qui montent ou descendent (les esses, les épingles de la montagne, l'approche du second spin) ne font plus sentir de petites bosses, et la pente ne casse plus d'un coup aux checkpoints de la montagne.
- La piste a changé : les records de Forest Speedway repartent de zéro.

**Mise à jour** : « Mettre a jour GoofyTrack.bat » (ou `git pull` puis « Construire GoofyTrack.bat »). Nouvelle empreinte de build : tous les joueurs doivent passer en V2.20. Le serveur (Render) doit être redéployé : pour l'Icône R26, et parce que Forest Speedway a changé d'identifiant (liste des pistes de la semaine). Par défaut la Renault va, comme la McLaren, aux comptes #7777 et #0001 (variable `UNLOCKS`, par exemple `mp4_7a:7777+1,r26:7777+1`), et un créateur peut la donner depuis la console du jeu : `ApexAccount.unlock('r26', numéro)`.

## V2.19 : rareté Icône, McLaren MP4/7A 1992 et Forest Speedway

Une nouvelle rareté pour les vraies légendes de la F1, à gagner en tournoi, un nouvel onglet Carrosserie, et un nouveau circuit avec des bacs à graviers.

**Rareté Icône**
- Nouvelle rareté **Icône**, au-dessus de Mythique, avec son cadre bleu-vert : un contour qui tourne, un reflet qui balaie la tuile et des étincelles. Ce sont de vrais designs de F1, sponsors compris (en version parodique), qui ne se gagnent qu'en tournoi ou lors d'événements.
- Sans l'Icône, sa tuile montre la voiture en silhouette noire, « À débloquer » et un cadenas. Un clic dit comment la gagner, sans l'équiper. Le bouton « Aléatoire » ne la tire jamais.
- Une Icône garde ses couleurs d'origine : avec son motif, les couleurs Principale, Secondaire et d'Aileron sont verrouillées, et un message explique pourquoi. Vos couleurs sont gardées et reviennent avec un autre motif. Le châssis et les jantes restent libres.

**Pack McLaren MP4/7A 1992**, la première Icône (à gagner au premier tournoi GoofyTrack)
- **Motif** : les chevrons rouges sur fond blanc de la voiture de Senna en 1992, avec ses sponsors revisités : Malbarré, Pelle (et sa pelle dorée), POWERED by HONTA, COURT-JUS, BOSSE, GOOFYEAR et le « 1 » rouge sur le nez.
- **Carrosserie** : sans halo, un petit pare-brise, un nez bas et arrondi, une grande prise d'air au-dessus du pilote qui file vers le capot moteur, des pontons carrés avec leurs ouïes, et un casque jaune.
- **Jantes** à six branches et écrou central, aux couleurs de vos jantes, avec **GOOFYEAR** et **BEAGLE** en relief sur les pneus (dorés sur des jantes sombres, noirs sur des jantes claires), lisibles des deux côtés.
- **Échappement** à deux sorties ovales et **aileron** d'époque : avant à deux éléments, arrière haut à trois éléments.
- **Son de moteur** : un V12 propre à cette carrosserie, calé sur un enregistrement embarqué de la RA122E à Kyalami en 1992.
- Chaque pièce du pack se monte aussi sur les autres voitures.

**Garage**
- Nouvel onglet **Carrosserie**, en premier : la F1 GoofyTrack ou la MP4/7A. Ailerons, jantes et échappements vont sur les deux.
- Le logo GT sur le nez du motif **Goofy Signature** se lit enfin à l'endroit.

**Forest Speedway**
- Un circuit de Grand Prix imaginaire de 3,1 km dans une vallée boisée au pied des montagnes, dans l'esprit de Trial Mountain : un tracé en 8 qui repasse sur un pont au-dessus de sa propre route, des esses serrés, une montée en lacets entre des parois de roche, un tunnel sous le sommet, puis la descente vers le pont.
- Une route de 18 m de large pour doubler, une grille de départ peinte de 16 cases (le mode Course y place les voitures), une voie des stands (fermée pour l'instant), des stands aux couleurs des équipes, une tour de contrôle, des tribunes, des sapins, des rochers et un lac.
- **Bacs à graviers et herbe** : les barrières sont en retrait, l'herbe freine un peu et les graviers beaucoup. Une voiture qui passe par-dessus une barrière retombe sur l'herbe.
- Sur Forest Speedway et Monaco GP, la voiture apparaît posée sur la route au départ au lieu d'y retomber.

**Mise à jour** : « Mettre a jour GoofyTrack.bat » (ou `git pull` puis « Construire GoofyTrack.bat »). Nouvelle empreinte de build : tous les joueurs doivent passer en V2.19. Le serveur (Render) doit être redéployé pour les Icônes. Qui possède quelle Icône se règle avec la variable `UNLOCKS` (par défaut, la McLaren va aux comptes #7777 et #0001), et un créateur peut en donner une depuis la console du jeu : `ApexAccount.unlock('mp4_7a', numéro)`.

## V2.18 : badges de distance et de temps, chargement 4 fois plus rapide

Douze nouveaux badges à gagner en roulant, un mur pour voir tous les badges du jeu, un démarrage bien plus court et un dossier GoofyTrack enfin rangé.

**Badges**
- **Badges de distance**, gagnés pour de bon quand l'un de vos profils a roulé assez loin, tous vos PC compris : **Baroudeur** (500 km, vert), **Routard** (1 000 km, bleu), **Grand voyageur** (2 500 km, violet), **Globe-trotteur** (5 000 km, or), **Légende du bitume** (10 000 km, rouge) et **Tour du monde** (40 075 km, le tour de la Terre, arc-en-ciel).
- **Badges de temps au volant**, sur le même principe : **Pilote du dimanche** (5 h), **Habitué** (10 h), **Passionné** (25 h), **Accro du volant** (50 h), **Pilote d'endurance** (100 h) et **Une vie au volant** (250 h). Seul compte le temps passé à rouler, pas les menus.
- **Notification** : un bandeau « Nouveau badge ! » s'affiche en haut de l'écran dès qu'un palier est franchi, même en pleine course. Deux badges gagnés en même temps s'affichent l'un après l'autre. Un clic sur le bandeau ouvre vos badges. Chaque badge n'est annoncé qu'une fois, même sur vos autres PC.
- **Onglet Badges** sur votre carte de profil : tous les badges du jeu, distance, temps au volant, podiums des circuits et badges spéciaux. Ceux qui vous manquent sont grisés, avec une jauge jusqu'au palier. Un clic sur un badge gagné le met à côté de votre pseudo, ou l'enlève (deux au plus).
- La distance et le temps au volant sont comptés depuis la V2.17 : ce qui a été fait avant ne compte pas.

**Performances**
- **Chargement du jeu environ 4 fois plus rapide** (de 20 s à 5 s environ sur le même PC) : les pièces des circuits du mod se préparent sans tous les calculs inutiles d'avant, et leurs versions Hiver et Désert ne sont construites que si une piste en a besoin. Le rendu et la physique ne changent pas.
- Connecté à un compte, le jeu n'attend plus que **3 s** au lieu de 8 votre sauvegarde en ligne au démarrage. Le serveur gratuit met souvent plus longtemps à se réveiller : le jeu démarre alors avec la sauvegarde du PC, et vous propose de recharger si une sauvegarde plus récente arrive ensuite.

**Dossier GoofyTrack**
- Le dossier ne montre plus que **`GoofyTrack.exe`**, **`Mettre a jour GoofyTrack.bat`**, **`Construire GoofyTrack.bat`** (reconstruit le jeu) et **`sources`** (tout le code du mod). Les fichiers du jeu sont masqués, comme `.git`.
- « Jouer a GoofyTrack.bat » disparaît : lancez directement `GoofyTrack.exe`, et mettez à jour avec « Mettre a jour GoofyTrack.bat ».
- La mise à jour depuis la V2.17 range le dossier toute seule : les anciens fichiers sont retirés, votre token GitHub est gardé.

**Corrections**
- Crédits du menu principal : « Musics by Teknah ».

**Mise à jour** : « Mettre a jour GoofyTrack.bat » (ou `git pull` puis « Construire GoofyTrack.bat »). Nouvelle empreinte de build : tous les joueurs doivent passer en V2.18. Le serveur (Render) doit être redéployé pour les badges de distance et de temps, avec son dossier racine (Root Directory) à `sources/server`.

## V2.17 : ailerons, statistiques et cadres de profil

Huit ailerons à choisir au garage, un onglet de statistiques sur votre carte, des cadres pour votre profil et la Piste de la semaine choisie par GoofyTrack.

**Garage**
- Nouvel onglet **Aileron** : huit ailerons avant et arrière, chacun avec son nom et sa rareté. *Communs* : **Standard** et **Basse traînée**. *Rares* : **DRS ouvert** et **Haut appui**. *Très rare* : **Cuillère**. *Épique* : **Années 70**. *Légendaire* : **Biplan**. *Mythique* : **Mouette**.
- **Couleur d'aileron** : un nouveau sélecteur sous Peinture. Tant que vous n'y touchez pas, les ailerons gardent le motif et la couleur principale. Le bouton **Auto** les y ramène.
- **Nom de livrée** : le crayon d'une livrée lui donne un nom (« Monaco », « Pluie »…).

**Profil**
- Onglet **Stats** sur votre carte de profil. *Au volant* : distance, temps au volant, vitesses moyenne et max, arrivées. *Mode Course en multijoueur* : courses, victoires, podiums, place moyenne. *Pistes* : pistes officielles, circuits du mod, pistes perso. Et votre place au classement de chaque circuit du mod.
- La carte de profil montre aussi la **distance parcourue** et les **courses gagnées**. Ces compteurs démarrent avec cette version et se cumulent sur tous vos PC.
- **Cadre de profil** (dans Modifier le profil) : sept couleurs au choix, plus des cadres à gagner. **Bronze**, **Argent** et **Or** viennent avec un badge de podium P3, P2 ou P1. Les cadres **Créateur** et **VIP** sont réservés. Vos amis voient votre cadre.
- **Meilleure place affichée** : si vous êtes premier sur plusieurs circuits, choisissez lequel montrer sur votre carte.

**Compte**
- **Sécurité** : changez votre mot de passe, et créez un **code de secours**. Avec ce code, un mot de passe oublié se remplace sans perdre votre sauvegarde. Sans lui, il est perdu : créez-le !
- Julio passe au numéro **#7777** et Shyn au **#0001**. Vos listes d'amis suivent toutes seules.

**Pistes**
- Les pistes communautaires rejoignent les pistes officielles, rangées par environnement (Été, Hiver, Désert, Riviera). L'onglet Communauté disparaît : les tournois prendront sa place.
- La **Piste de la semaine** est maintenant choisie par le serveur GoofyTrack parmi toutes les pistes officielles, circuits du mod compris. Elle s'affiche en haut de l'onglet officiel.

**Interface**
- Le bouton **Patch notes** passe à droite, au-dessus de Conditions et confidentialité.

**Mise à jour** : `git pull` puis `node build.js` (ou `Mettre a jour GoofyTrack.bat`). Nouvelle empreinte de build : tous les joueurs doivent passer en V2.17. Le serveur (Render) doit être redéployé : Piste de la semaine, code de secours, cadres, nouveaux numéros. Sur Render, retirez `RESERVED_IDS` et `CREATOR_IDS` s'ils sont définis, ou mettez-les à `julio:7777,shyn:1` et `7777,1`.

## V2.16 : 18 nouveaux designs et des badges

Dix-huit nouveaux motifs, des raretés pour les jantes et les échappements, et un profil qui se modifie sans quitter l'accueil, avec des badges à côté de votre pseudo.

**Nouveaux motifs**
- *Mythiques* : **Goofy Signature** (le logo GoofyTrack sur les pontons et le nez) et **Champion** (des couronnes de lauriers, des ailerons en damier).
- *Légendaires*, une édition par circuit, aux côtés de la Monaco GP Edition : **Spa Edition** (la vague de l'Eau Rouge et la pluie des Ardennes), **Strasbourg Edition** (les colombages alsaciens et la flèche de la cathédrale), **Dijon Edition** (une bande moutarde et les tuiles vernissées de Bourgogne), **Montbéliard Edition** (les bandes de sécurité des usines, un écusson, les rouleaux de la chaîne), **Goofy Coaster Edition** (des rails qui serpentent sur toute la voiture) et **Killer Loop Edition** (des bandes qui s'enroulent comme la boucle).
- *Épiques* : **Camouflage**, **Flammes**, **Tigre**. *Très rares* : **Éclair**, **Code-barres**, **Carbone**.
- *Rare* : **Numéro géant**. *Communs* : **Bande diagonale**, **Bouts d'ailerons**, **Pointillés**.

**Raretés**
- Les **jantes** et les **échappements** ont aussi un nom et une rareté, avec le même cadre de couleur que les motifs. Légendaires : la jante **Turbine** et l'échappement **Canon XXL**.
- Les trois listes du garage sont triées par rareté : les plus communes en haut, les plus rares en bas.
- Les noms longs passent sur deux lignes dans les tuiles.
- Pour l'instant toutes les pièces restent libres : les coffres pour les débloquer viendront plus tard.

**Profil et badges**
- **Modifier le profil** (sur votre carte de profil, clic sur le badge en haut à gauche) ouvre une fenêtre juste là, sur l'accueil : votre pseudo, votre drapeau (avec une recherche) et vos badges. Plus de détour par le garage.
- **Badges** : jusqu'à deux à côté de votre pseudo, sur l'accueil, votre carte, la liste d'amis de vos amis et la page des pistes. Pour commencer : **Co-créateur de GoofyTrack**, **VIP** (un diamant violet et rose, pour nos amis et les premiers joueurs) et le **podium** de chaque circuit du mod : un bouton doré **P1**, argenté **P2** ou bronze **P3** avec le tracé du circuit (au survol, « P1 de Monaco GP » par exemple), que vous gardez tant que vous gardez votre place au classement de ce circuit.

**Mise à jour** : `git pull` puis `node build.js` (ou `Mettre a jour GoofyTrack.bat`). Nouvelle empreinte de build : tous les joueurs doivent passer en V2.16. Le serveur (Render) doit être redéployé pour les badges.

## V2.15 : trois livrées, des motifs rares et la Monaco GP Edition

Le garage ne s'occupe plus que de la voiture : votre pseudo et votre drapeau restent sur votre carte de profil. Et chaque motif a maintenant un nom et une rareté.

**Raretés**
- Chaque motif de l'onglet **Motif** porte un nom et une rareté, dont la couleur fait le cadre : **Commun** (gris), **Rare** (vert), **Très rare** (bleu), **Épique** (violet), **Légendaire** (jaune), **Mythique** (rouge). Le motif choisi est entouré de blanc.
- Nouveau motif **Monaco GP Edition**, *légendaire* : le partage du drapeau monégasque (votre couleur principale en haut, la secondaire sur le bas des flancs, sous un filet), des ailerons et une bande en damier, et les losanges des Grimaldi sur le nez.
- Les livrées affichent le motif qu'elles portent et sa rareté.
- Pour l'instant tous les motifs restent libres : les coffres pour les débloquer viendront plus tard.

**Livrées**
- Le bouton **Changer de profil** du garage devient **Livrées** : trois designs de voiture enregistrés, à choisir en un clic. La livrée choisie passe tout de suite sur votre voiture, dans les classements comme en ligne.
- **Enregistrer** garde vos modifications dans la livrée choisie, sans rouvrir la fenêtre du pseudo et du drapeau. Changer de livrée garde d'abord ce que vous avez modifié.
- Un emplacement vide part d'une copie de votre voiture actuelle : de quoi essayer une variante sans perdre l'original.
- Les deux autres livrées sont garées à côté de votre voiture dans le garage.
- Vos livrées suivent votre compte GoofyTrack sur tous vos PC. Au premier lancement, votre voiture actuelle devient la livrée 1.

**Profil**
- Le pseudo et le drapeau ne se changent plus au garage, mais avec **Modifier le profil** sur votre carte de profil (clic sur le badge en haut à gauche).
- **Changer de profil** (et l'import d'un profil) passe aussi sur la carte de profil.

**Mise à jour** : `git pull` puis `node build.js` (ou `Mettre a jour GoofyTrack.bat`). Nouvelle empreinte de build : tous les joueurs doivent passer en V2.15. Rien à changer sur le serveur.

## V2.14 : fini les codes, rejoignez d'un clic

**Liste des rooms**
- L'écran **Multijoueur** affiche maintenant les **rooms en cours** : l'hôte et son drapeau, la piste, le mode (Casual, Compétitif, Course et son nombre de tours), où en est la course (essais, qualifications, en course…) et le nombre de joueurs. Un clic sur **Rejoindre** et vous y êtes, plus besoin de s'échanger un code.
- La liste se met à jour toute seule toutes les 4 secondes. Une room pleine est marquée « Pleine ».
- Le code d'invitation marche toujours, sur une ligne sous la liste.
- Sur l'écran **Héberger**, le bouton **Visible dans la liste des rooms** (activé par défaut) permet de garder une room pour soi : seuls vos amis et ceux qui ont le code peuvent alors la rejoindre.
- Seules les rooms du même build apparaissent : celles que vous pouvez vraiment rejoindre.

**Rejoindre un ami**
- Dans l'onglet **Amis**, le bouton **Rejoindre** apparaît dès qu'un ami est **dans une room**, qu'il l'héberge ou qu'il l'ait rejointe (« Dans une room »). Avant, il fallait que l'ami soit l'hôte.
- Vos amis voient votre room tout de suite, sans attendre la présence suivante.

**Mise à jour** : `git pull` puis `node build.js` (ou `Mettre a jour GoofyTrack.bat`). Nouvelle empreinte de build : tous les joueurs doivent passer en V2.14. Le serveur (Render) doit être redéployé avec cette version : sans lui, la liste reste vide (« Serveur injoignable »), mais les codes marchent toujours.

## V2.13 : votre compte GoofyTrack, vos amis, partout

Une version tournée vers les joueurs : un compte pour retrouver sa progression sur tous ses PC, un profil qui a enfin une tête, et des amis à rejoindre en un clic.

**Votre profil, en haut à gauche**
- Un badge sur l'écran d'accueil : **votre voiture** telle qu'elle apparaît dans les classements, votre drapeau et votre pseudo. Changez de livrée au garage ou de profil : il suit tout de suite.
- Juste en dessous, votre compte et son numéro (par exemple « Julio · #0001 »), avec un point vert quand tout est synchronisé, « Hors ligne » si le serveur ne répond pas, ou « Se connecter » tant que vous n'avez pas de compte.
- Un clic ouvre votre **carte de profil** : pistes bouclées, circuits du mod bouclés, **meilleure place en ligne** (par exemple « P1 Monaco GP »), pistes perso, et les circuits que vous avez créés.
- **Modifier le profil** : changez de pseudo et de drapeau sans passer par le garage. La fenêtre du jeu s'ouvre directement, et vous revenez au menu une fois enregistré.

**Votre compte GoofyTrack**
- Un pseudo et un mot de passe, et votre progression vous suit sur chaque PC : profils (pseudo, voiture, identité sur les classements), **records et leurs fantômes**, pistes perso, réglages et touches, ambiance, mini-carte et options de course.
- **Rien n'est perdu** : à la connexion, ce que le PC avait déjà est fusionné avec le compte. Pour chaque piste, le meilleur temps est gardé. Pour une piste perso ou un réglage, la version la plus récente l'emporte.
- **Zéro effort ensuite** : la sauvegarde part quelques secondes après chaque record et revient au lancement du jeu. Serveur endormi ou pas d'internet ? Le jeu démarre quand même, la synchronisation se fera plus tard.
- **Privée** : la sauvegarde est chiffrée sur votre PC avec une clé tirée de votre mot de passe. Le serveur ne voit ni le mot de passe, ni vos données. En contrepartie, **un mot de passe oublié ne se réinitialise pas** : la copie en ligne serait perdue, pas celle de vos PC.
- « Se déconnecter » arrête la synchronisation et laisse tout sur le PC.

**Sur un autre PC**
1. Installez GoofyTrack comme d'habitude, puis lancez-le.
2. Cliquez sur le badge en haut à gauche, puis « Se connecter ».
3. Entrez votre pseudo et votre mot de passe : le jeu récupère tout et redémarre. Vous retrouvez votre voiture, vos temps et vos pistes.

**Amis et rooms**
- Chaque compte a un **numéro de joueur** unique : #0001, #0002… Un clic sur le vôtre, dans la carte du profil, le copie pour le donner.
- Onglet **Amis** : ajoutez un ami avec son numéro. Il reçoit une demande (point rouge sur son badge) et l'accepte d'un clic. Si vous vous ajoutez tous les deux, c'est immédiat.
- Pour chaque ami : sa voiture, son drapeau, et ce qu'il fait (en ligne, en jeu, **héberge une room**, ou « vu il y a 2 h »).
- **Rejoindre** : quand un ami héberge une room, un bouton vous y emmène directement, sans taper de code. Le code n'est montré qu'à ses amis.

**Les créateurs des maps**
- Sur la page d'une map, le nom de son créateur devient cliquable quand il a un compte GoofyTrack : il ouvre sa **fiche de joueur**, avec ses stats, sa meilleure place, les circuits qu'il a créés, et un bouton pour l'ajouter en ami.
- Killer Loop et Monaco GP mènent à Julio, les autres circuits du mod à Shyn dès qu'il aura son compte.
- Les co-créateurs du jeu ont une **coche dorée** à côté de leur nom (« Co-créateur de GoofyTrack »). Le #0001 revient à Julio.

**Comment c'est fait**
- [`apex-account.js`](apex-account.js) : badge, cartes, amis et synchronisation. Le stockage du jeu est surveillé (`Storage.prototype.setItem`) pour savoir quoi envoyer, et le jeu attend la sauvegarde du compte (8 s au plus) avant de lire la sienne ([`patch_bundle.js`](patch_bundle.js)).
- La sauvegarde est une liste d'entrées (profil, record, piste, réglage), chacune avec l'heure de sa dernière modification. Une suppression est gardée pour être reportée sur les autres PC. Elle est compressée puis chiffrée en AES-GCM, avec une clé PBKDF2 (310 000 tours). Une deuxième clé tirée du même mot de passe sert à se connecter, et le serveur n'en garde qu'une empreinte scrypt.
- Deux PC qui envoient en même temps ne s'écrasent pas : le second reçoit la version la plus récente, la fusionne et renvoie.
- La miniature de la voiture est celle des classements du jeu, cadrée de face pour tenir dans le rond, et gardée en mémoire pour le lancement suivant.
- « Rejoindre » ouvre le menu multijoueur et entre le code comme le ferait le joueur. « Modifier le profil » ouvre la fenêtre de profil du garage puis referme le garage derrière elle.

**Serveur**
- Comptes ([`server/accounts.js`](server/accounts.js)) : un fichier par compte dans un second Gist secret (« GoofyTrack accounts »). Routes `/account/register`, `/login`, `/save`, `/presence` (toutes les 30 s), `/friends`, `/player` (fiche publique, sans compte).
- Le jeu qui héberge une room indique au serveur multijoueur à quel compte elle appartient, pour la montrer à ses amis.
- `RESERVED_IDS` (`julio:1`) garde le #0001 pour Julio, `CREATOR_IDS` (`1`) donne la coche dorée.

**Mise à jour** : `Jouer a GoofyTrack.bat` (ou `git pull` puis `node build.js`). Nouvelle empreinte de build : tous les joueurs d'une room doivent passer en V2.13. Le serveur doit être redéployé **avec `GITHUB_TOKEN` sur Render**, sinon les comptes et les classements sont effacés à chaque mise en veille du serveur.

## V2.12 : GoofyTrack.exe, patch notes dans le jeu, Dijon en détail

**Le jeu**
- GoofyTrack devient un jeu à part entière : `GoofyTrack.exe`, avec son icône et son nom (Explorateur, raccourcis, Gestionnaire des tâches, titre de la fenêtre), à la place de `PolyTrack.exe`.
- Un seul dossier : le jeu, son code et sa mise à jour (`Jouer a GoofyTrack.bat`, `Mettre a jour GoofyTrack.bat`) sont au même endroit. Le dossier de PolyTrack n'est plus utilisé, vous pouvez le supprimer.
- Vos sauvegardes (temps, pistes, réglages) sont conservées.

**Patch notes**
- Nouveau bouton **Patch notes** en bas du menu principal : le détail de chaque version, la plus récente dépliée. Un point rouge signale une version pas encore lue.

**Dijon**
- La ville est dessinée en détail le long du circuit, comme Monaco GP : façades avec fenêtres, appuis et volets, boutiques et auvents au rez-de-chaussée, corniches, balcons, toits mansardés en ardoise avec lucarnes, cheminées sur les toits de tuiles.
- Platanes et réverbères le long des boulevards.
- Le détail s'efface avec la distance à la route, et les façades qu'on ne voit pas depuis la piste restent simples.

**Courses (mode Course)**
- Les tours de qualifications comptent comme en contre-la-montre : record personnel, classement de la piste, fantôme. Le tour de formation et la course ne comptent toujours pas.

**Serveur**
- Sur Render sans `GITHUB_TOKEN`, le serveur prévient que les records seront perdus à chaque redémarrage ; la page `/health` indique où ils sont gardés.

**Outils**
- [`setup.js`](setup.js) copie PolyTrack dans le dossier et le transforme en `GoofyTrack.exe` ([`tools/rebrand_exe.ps1`](tools/rebrand_exe.ps1)) ; `uninstall.js` est retiré (pour désinstaller, supprimez le dossier).
- Les patch notes passent du README à ce fichier, que `build.js` intègre au jeu ([`apex-notes.js`](apex-notes.js)).

**Mise à jour** : `Jouer a GoofyTrack.bat` (ou `git pull` puis `node build.js`). La première fois, le jeu est copié depuis votre dossier PolyTrack (retrouvé tout seul ou demandé). Nouvelle empreinte de build : tous les joueurs d'une room doivent passer en V2.12. Le serveur doit être redéployé pour l'avertissement sur les records.

## V2.11 : présentation du circuit, podium, Goofy Coaster sans secousses

**Courses (mode Course)**
- **Présentation du circuit** : au lancement de la course, la caméra survole le circuit pendant 3 secondes, puis replonge derrière la voiture ; les feux s'allument ensuite. Espace ou un clic pour passer. Le départ reste le même pour tout le monde : passer la présentation rend seulement la caméra plus tôt.
- **Podium** : quand tous les pilotes ont fini leurs tours, une estrade se dresse sur la ligne droite de départ, avec les voitures des trois premiers sur les marches 1, 2 et 3 (les suivants à côté, sur la route), leur nom et leur temps au-dessus, et des confettis. Espace ou un clic pour reprendre la main ; l'estrade disparaît alors pour ce joueur. La voiture n'est pas pilotée pendant qu'on regarde le podium.
- Les deux scènes ne déplacent la caméra que pour l'image affichée ([`apex-show.js`](apex-show.js)) : la caméra du jeu, la physique et le chronométrage ne changent pas.

**Goofy Coaster**
- Dans le mur, le tire-bouchon et le looping, la voiture sautillait comme sur une route bosselée. La route y était découpée trop grossièrement : un rectangle vrillé coupé en deux triangles fait une arête de près de 10 cm le long de sa diagonale. Ces passages ont maintenant jusqu'à huit fois plus de sections, sur une courbe continue, et des bandes quatre fois plus étroites. Mesuré sur le moteur physique du jeu, à 200 km/h : les secousses sont divisées par 3 environ dans les virages relevés, par 50 là où la route est presque verticale.
- Le tracé, les points de contrôle et l'identifiant de la piste ne changent pas : les records sont conservés. Le jeu met environ une seconde de plus à démarrer.

**Mise à jour** : `git pull` puis `node build.js` (ou `Mettre a jour GoofyTrack.bat`). Nouvelle empreinte de build : tous les joueurs d'une room doivent passer en V2.11.

## V2.10 : Goofy Coaster

Une piste pour s'amuser, dans la catégorie « Circuits » : un grand huit en boucle de 3,7 km, 60 m de dénivelé.

**Le tour**
- Départ en haut d'une tour, puis la grande descente : 45 m plus bas, la voiture dépasse 240 km/h.
- Le looping, 48 m de haut. La route fait un léger coude juste avant et juste après : une voiture qui suit la route traverse le looping sans toucher au volant.
- Une bosse, puis le premier saut : la route s'arrête net et reprend 3 m plus bas, sur une réception large.
- Le mur : un demi-tour de 65 m de rayon sur une route relevée à 72°.
- Le tire-bouchon : un tour et quart en montée, relevé à 68°, qui regagne 50 m.
- Trois vagues où les roues décollent, puis le saut du canyon : 26 m de vide, 5 m de chute.
- Le dos de chameau (20 m de creux puis une bosse) et un S relevé pour revenir au départ.
- Quatre points de contrôle, arrivée juste derrière la grille : la piste se joue aussi en course à plusieurs tours, avec collisions, et a son classement en ligne.

**Comment c'est fait**
- La piste n'est pas un assemblage de pièces : [`tools/make_stunt.js`](tools/make_stunt.js) la décrit comme une suite de mouvements (tout droit, virage, pente, dévers, looping, saut) suivis par un crayon dans l'espace, et en tire une route en dalle, sans rien dessous, qui peut passer au-dessus d'elle-même, se relever à la verticale et se retourner. Elle est posée sur des piliers.
- Elle a été mise au point hors du jeu, sur le moteur physique du jeu lui-même, avec un pilote automatique : il boucle le tour entre 140 et 240 km/h de vitesse maximale (1 min 05 à 1 min 40), et aussi pied au plancher, à près de 300 km/h, avec quelques touchettes.
- Ce que ces essais ont appris : une route relevée doit se remettre à plat lentement (sinon elle se dérobe sous les roues plus vite que la voiture ne peut pivoter), le virage doit se resserrer en même temps que la route se relève, et la largeur ne doit jamais changer d'un coup.

**À savoir en piste**
- Le mur et le tire-bouchon demandent de la vitesse : en dessous de 140 km/h environ, la voiture glisse vers le bas de la pente.
- Toucher un mur à grande vitesse peut arrêter net la voiture (le moteur physique accroche parfois sur les joints entre deux facettes).

**Mise à jour** : `git pull` puis `node build.js` (ou `Mettre a jour GoofyTrack.bat`). Nouvelle empreinte de build : tous les joueurs d'une room doivent passer en V2.10.

## V2.9 : Spa-Francorchamps, Strasbourg, Dijon

Trois circuits de plus dans la catégorie « Circuits », construits comme Montbéliard à partir de données réelles, et des outils communs pour en ajouter d'autres.

**Spa-Francorchamps**
- Le tracé du Grand Prix, à l'échelle : 7,00 km dans le jeu pour 7,004 km en vrai. La ligne vient du même relevé que Monaco GP ([`tools/spa_gps.json`](tools/spa_gps.json), projet f1-circuits, licence MIT). Départ sur la ligne de départ du Grand Prix, avant la Source ; sens horaire.
- Le relief est le vrai : les altitudes du tour et du terrain autour viennent du modèle européen EU-DEM (Copernicus), récupérées par [`tools/heights.js`](tools/heights.js). Le tour va de 368 m à 470 m d'altitude, soit 102 m de dénivelé : descente de la Source vers l'Eau Rouge, montée du Raidillon et de Kemmel jusqu'aux Combes, longue descente vers Stavelot, remontée par Blanchimont.
- Les pentes sont plafonnées à 9 % comme à Monaco GP (le Raidillon réel monte à 17 %) et les virages serrés sont remis presque à plat : sur une pente forte, la voiture perd son adhérence dans le jeu. Le dénivelé total, lui, est conservé.
- Décor : le terrain suit le relief réel et rejoint la route sur ses bords ; forêts plantées là où la carte en a (30 000 sapins), prairies ailleurs ; les stands F1 et Endurance, les tribunes, l'hôtel de la Source et les bâtiments du circuit sur leur emprise réelle, la voie des stands et les routes de service.
- La route garde ses glissières des deux côtés : les dégagements et les bacs à gravier ne sont pas reproduits.

**Strasbourg**
- Le tour de la Grande Île par les quais extérieurs, 4,0 km : quai Kléber, quai Sturm, place de la République, avenue de la Liberté, quai Koch, pont Royal, quai des Pêcheurs, quai des Bateliers, quai Saint-Nicolas, quai Finkwiller, Ponts Couverts, quai Turckheim, quai Saint-Jean. Le tracé emprunte aussi des quais aujourd'hui piétons ou réservés au tram.
- Ville : 4 600 bâtiments sur leur emprise réelle, l'Ill, le fossé du Faux-Rempart et les canaux de la Petite France. Façades blanches, crème et ocre sous des toits bruns très pentus.
- Monuments : la cathédrale Notre-Dame en grès rose avec sa flèche unique (142 m), les quatre tours des Ponts Couverts, Saint-Thomas, Saint-Paul et ses deux flèches, le palais Rohan, le palais du Rhin et son dôme, la Bibliothèque nationale universitaire, l'Opéra, l'Aubette, l'ancienne douane.
- Un bâtiment sur cinq a son nombre d'étages dans OpenStreetMap ; les autres sont estimés.

**Dijon**
- Le tour des boulevards de la vieille ville, 4,4 km : boulevard de la Trémouille, place de la République, boulevard Thiers, place du 30 Octobre, boulevard Carnot, rue de Tivoli, rempart de la Miséricorde, boulevard de Sévigné, place Darcy, boulevard de Brosses.
- Ville : 4 000 bâtiments sur leur emprise réelle, en pierre de Bourgogne.
- Monuments : le palais des Ducs et la tour Philippe le Bon (46 m), la cathédrale Saint-Bénigne avec son toit de tuiles vernissées et sa flèche de 93 m, Notre-Dame, Saint-Michel, Saint-Philibert, les halles, le théâtre, la porte Guillaume.
- Le circuit est à plat : le centre de Dijon ne varie que de quelques mètres.

**Outils**
- Les outils de Montbéliard deviennent communs et sont pilotés par [`tools/circuits.js`](tools/circuits.js), qui décrit chaque circuit (origine de la carte, points de passage ou relevé GPS, monuments, numéros de pièces) :
  - [`tools/town_osm.js`](tools/town_osm.js) réduit un extrait OpenStreetMap et trouve le tour sur les rues ;
  - [`tools/heights.js`](tools/heights.js) récupère les altitudes du tour et du terrain ;
  - [`tools/make_circuit.js`](tools/make_circuit.js) construit la route et le fichier du décor ;
  - [`tools/circuit_track.js`](tools/circuit_track.js) refait le fichier de piste dans le jeu.
- [`apex-town.js`](apex-town.js) remplace `apex-montbeliard.js` et dessine les quatre décors ; ce qui fait le style de chaque lieu (couleurs, pente des toits, monuments) est décrit en tête de fichier.
- Montbéliard est reconstruit par les outils communs à l'identique : même route, mêmes empreintes, même identifiant de piste, donc mêmes records.
- Chaque triangle de route coûte du temps au démarrage du jeu : les routes à plat (Strasbourg, Dijon) sont faites de grandes facettes, celle de Spa de facettes deux fois plus grandes que celles de Monaco GP (réglage `facets`). `apex-gfx.js` ne recalcule plus trois fois le lissage des mêmes routes.
- Un numéro de pièce de piste tient sur un octet : il reste de la place pour une vingtaine de circuits (numéros 149 à 235).

**Données** : plans © les contributeurs d'OpenStreetMap (ODbL) ; altitudes EU-DEM v1.1, produites avec des données Copernicus financées par l'Union européenne ; tracé de Spa du projet f1-circuits de Tomislav Bacinger (MIT).

**Mise à jour** : `git pull` puis `node build.js` (ou `Mettre a jour GoofyTrack.bat`). Nouvelle empreinte de build : tous les joueurs d'une room doivent passer en V2.9. Le dépôt grossit d'environ 10 Mo (routes et plans des trois circuits). Le jeu met quelques secondes de plus à démarrer : il prépare la route de chaque circuit au lancement.

## V2.8 : circuit de Montbéliard

Un deuxième circuit de ville dans la catégorie « Circuits », construit sur le vrai plan du centre de Montbéliard.

**Circuit**
- **Montbéliard**, 1,8 km, à l'échelle réelle : départ avenue des Alliés devant la gare, rue de l'Étuve, avenue du Maréchal de Lattre de Tassigny, rue Charles Contejean, avenue du Président Wilson le long de l'Allan, avenue d'Helvétie, puis avenue Aristide Briand au pied du château. Route de 15 m avec vibreurs et glissières, quatre points de contrôle, arrivée juste derrière la grille (courses en plusieurs tours possibles).
- Le tracé suit les vraies rues ; leurs angles droits sont arrondis en virages (rayon le plus serré : 21 m) et la route est plus large que les boulevards qu'elle emprunte. La ville étant plate à cet endroit, le circuit l'est aussi.
- Comme Monaco GP, le circuit a son classement en ligne sur le serveur GoofyTrack et fonctionne en room, collisions comprises.

**Ville** (`apex-montbeliard.js`, devenu [`apex-town.js`](apex-town.js) en V2.9)
- La ville n'est pas inventée : le plan vient d'[OpenStreetMap](https://www.openstreetmap.org/copyright). 1 900 bâtiments sont posés sur leur emprise réelle, avec les rues, les places, les parcs, l'Allan, le canal du Rhône au Rhin et les voies de la gare. Les 78 bâtiments qui se trouvaient sur la route élargie sont retirés.
- Façades aux couleurs de la vieille ville (ocre, rose, vert et bleu pâles) sous des toits de tuiles ; fenêtres sur les bâtiments proches de la route.
- Monuments : le château des ducs de Wurtemberg sur son rocher, avec ses deux tours rondes, le temple Saint-Martin, l'hôtel de ville, les halles, l'église Saint-Maimbœuf et ses deux clochers.
- Arbres dans les parcs et le long de l'Allan, tribunes là où la ville laisse de la place, collines boisées à l'horizon.
- OpenStreetMap donne les emprises mais presque jamais les hauteurs : le nombre d'étages est estimé d'après la taille de chaque bâtiment, et le rocher du château est modelé à la main.
- Le décor est seulement affiché, comme à Monaco : ce sont les glissières qui gardent les voitures sur la piste. Il compte environ 210 000 triangles, moitié moins que Monaco GP.

**Outils**
- `tools/montbeliard_osm.js` réduit un extrait OpenStreetMap du centre à ce qui sert ([`tools/montbeliard_osm.json`](tools/montbeliard_osm.json)) et calcule le tour sur les rues (depuis la V2.9 : `tools/town_osm.js`, réglages dans `tools/circuits.js`).
- `tools/make_montbeliard.js` en tire la route et les fichiers de [`tracks/montbeliard/`](tracks/montbeliard) ; il reprend le générateur de route de `tools/make_monaco.js`. `tools/montbeliard_track.js` refait le fichier de piste dans le jeu (depuis la V2.9 : `tools/make_circuit.js` et `tools/circuit_track.js`).
- Dans `patch_bundle.js`, les pièces de piste de Monaco et de Montbéliard sont déclarées par une même liste de circuits : en ajouter un troisième ne demande plus de nouveau patch.

**Données** : plan de la ville © les contributeurs d'OpenStreetMap, sous licence ODbL.

**Mise à jour** : `git pull` puis `node build.js` (ou `Mettre a jour GoofyTrack.bat`). Nouvelle empreinte de build : tous les joueurs d'une room doivent passer en V2.8.

## V2.7 : interface rouge, réglages des joueurs, mises à jour automatiques

**Interface**
- La couleur d'accent passe du vert citron au rouge GoofyTrack (`#f20d16`) : boutons principaux (Jouer, Appliquer, Lancer la course), barre de chargement, voyants des touches, flèche de la mini-carte. Le texte et les icônes sur ces boutons passent en blanc.
- Les curseurs des paramètres affichent leur valeur, de 0 à 100, à leur droite.

**Paramètres > Joueurs**
- Nouvelle section, après le son, pour les étiquettes au-dessus des autres voitures (fantômes, adversaires, fantôme de la room) : « Afficher l'UI des joueurs », « Montrer le nom », « Montrer le temps » et « Opacité de l'UI ». Quand l'UI des joueurs est coupée, les autres réglages de la section sont grisés.
- Les changements s'appliquent tout de suite, même en pleine partie (bouton Paramètres en jeu).
- Les textes de la section, et le nom de la mini-carte, sont traduits dans toutes les langues du jeu.

**Contre la montre**
- Les fantômes ont maintenant une étiquette comme en multijoueur : drapeau, pseudo et temps du record (votre drapeau pour votre propre fantôme). Elle s'efface avec la voiture quand le fantôme vous chevauche.

**Musique**
- « WAITING » de Teknah dans le menu de choix des pistes et sur la page d'une piste ; « Vroum Vroum » partout ailleurs, avec un fondu entre les deux.

**Mises à jour automatiques**
- [`update.js`](update.js), `Jouer a GoofyTrack.bat` et `Mettre a jour GoofyTrack.bat` : la dernière release est téléchargée et installée dans le jeu sans rien faire à la main (voir [Mises à jour automatiques](README.md#mises-à-jour-automatiques)).

**Mise à jour** : une dernière fois à la main (`git pull` ou nouveau ZIP, puis `node build.js`), ensuite `Jouer a GoofyTrack.bat` s'en charge. L'empreinte du build change, donc tous les joueurs d'une room doivent passer en V2.7.

## V2.6 : Monaco GP, environnement Riviera

**Circuit**
- Monaco est remplacé par **Monaco GP**, une copie du vrai circuit : le tracé vient des coordonnées GPS du Circuit de Monaco ([`tools/monaco_gps.json`](tools/monaco_gps.json)), à l'échelle réelle. 3,3 km : la ligne droite des stands, Sainte-Dévote, la montée de Beau Rivage, Massenet et le Casino, la descente vers Mirabeau, l'épingle du Fairmont, Portier, le tunnel, la chicane, Tabac, la Piscine, la Rascasse et Anthony Noghès.
- Le relief suit celui du circuit, un peu adouci : 35 m de montée entre Sainte-Dévote et la place du Casino (9 % au plus raide), puis la descente jusqu'au port. Il n'y a plus de pont : le vrai circuit ne se croise pas.
- Route de 15 m avec glissières des deux côtés, élargie à l'extérieur des virages serrés (jusqu'à 19 m dans l'épingle) pour laisser la place de tourner ; vibreurs rouges et blancs dans les virages, ligne blanche ailleurs. L'épingle et les deux branches de Mirabeau ont été un peu écartées pour que les glissières passent.
- Quatre points de contrôle (place du Casino, Portier, Tabac, Piscine), chacun sur une portion à plat, arrivée juste derrière la grille : compatible avec les courses en plusieurs tours.
- Les virages serrés (épingle, Mirabeau, Sainte-Dévote, chicane) sont presque à plat : la montée et la descente se font sur les portions droites, à 9 % au plus. La surface de la route est découpée finement, sans les petits plis qui secouaient la voiture dans les virages en pente.
- Les lignes peintes en travers de la route (départ, points de contrôle, arrivée) sont dessinées par le décor et ne font plus partie de la collision : la voiture ne rebondit plus dessus.
- Nouvel identifiant de piste : les records de l'ancien Monaco ne s'appliquent pas à Monaco GP.

**Décor**
- Principauté en low poly générée par [`apex-monaco.js`](apex-monaco.js) à partir du tracé : ville sur les pentes à la hauteur de la route, tours blanches à fenêtres bleues et couronne sombre, immeubles roses et jaunes, piscines sur les toits, maisons à toits de tuiles.
- Port Hercule entre la Piscine et le tunnel : pontons, environ 250 yachts amarrés en rangées, jetée nord et digue avec leur phare, enrochements.
- Les stands le long de la ligne droite (voie des stands, garages à toits rouges, rangée d'arbres), la passerelle verte au-dessus de la ligne droite, des tribunes bleues (ligne droite, Sainte-Dévote, Casino, chicane, Tabac, Piscine, Rascasse) et des grillages sur les glissières.
- La place du Casino : le Casino ocre à toit bleu, placé à l'écart de la route, ses deux tours à horloge et ses dômes, l'Hôtel de Paris, le jardin rond et sa fontaine.
- Le Fairmont au-dessus de l'entrée du tunnel, en gradins face à la mer, puis le tunnel continue en galerie ouverte côté mer.
- Le Rocher de Monaco-Ville au sud du port : falaises, vieille ville, palais princier et cathédrale. Collines en terrasses avec arbres ronds au nord, montagnes à l'horizon.
- Le sol du décor reste toujours sous la route : plus de « bosses » de terrain qui traversaient l'asphalte dans certains virages.
- Le décor apparaît aussi dans les replays.
- Le décor est construit en arrière-plan (un worker) dès le lancement du jeu : il est prêt quand on choisit la piste, et le jeu ne gèle plus pendant sa construction. Il est gardé pour les sessions suivantes. Les arbres des collines sont plus simples (environ 330 000 triangles au lieu de 410 000).

**Environnement Riviera**
- Quatrième bouton « Riviera » dans les réglages de la piste de l'éditeur, à côté d'Été, Hiver et Désert. La piste est enregistrée, exportée et partagée avec cet environnement comme avec les trois autres.
- Le fond de la piste devient une côte méditerranéenne ([`apex-scenery.js`](apex-scenery.js)) : collines de maquis, falaises calcaires, villages aux toits de tuiles, pins parasols et cyprès ; d'un côté de la piste, une baie avec sa plage, ses palmiers et la mer jusqu'à l'horizon, avec des yachts au mouillage. Plus de forêt de sapins ni de neige.
- Les pièces de piste et les ombres gardent les couleurs d'Été ; le sol est vert olive, avec une icône propre dans les listes de pistes.
- Les collines restent celles du jeu, qui servent aussi aux collisions ; du côté de la mer, elles sont dessinées plus basses, mais leur forme d'origine reste solide sous l'eau (on ne s'en approche qu'en sortant largement de la piste).
- Une piste Riviera n'existe que dans le mod : le jeu d'origine refuse de l'ouvrir.

**Outils**
- [`tools/make_monaco.js`](tools/make_monaco.js) n'a plus besoin du modèle 3D : il part du tracé GPS, l'arrondit, laisse la place aux glissières, ajoute le relief et place les points de contrôle.
- [`tools/monaco_track.js`](tools/monaco_track.js), à coller dans la console du jeu, produit le fichier de piste, son identifiant et sa miniature.

**Classements des circuits**
- Killer Loop et Monaco GP ont maintenant un classement en ligne, partagé entre tous les joueurs du mod. Le jeu l'affiche comme celui des pistes officielles : votre position dans la barre en haut à gauche, la liste des records sur la page de la piste, les fantômes à affronter et « Regarder » pour les replays.
- Ils sont tenus par le serveur GoofyTrack ([`server/records.js`](server/records.js)), et non par celui de PolyTrack qui ne connaît pas ces pistes. Les records faits avant cette version (restés sur votre machine) sont envoyés automatiquement à la première ouverture de la piste.
- Votre jeton PolyTrack n'est jamais envoyé au serveur GoofyTrack : un record est signé avec une clé tirée de ce jeton ([`apex-records.js`](apex-records.js)). Les autres pistes passent toujours par le classement officiel, sans changement.

**Menu principal**
- Nouveau logo GoofyTrack, et nouvelle icône du jeu dans la barre des tâches et Alt+Tab ([`images/goofytrack_icon.svg`](images/goofytrack_icon.svg), convertie en `.ico`).
- Sous le logo, « VERSION 2.6 » à la place de « GoofyTrack 2.6 ».
- Nouvelle musique : « Vroum Vroum » de Teknah.
- En bas, trois lignes : « "PolyTrack" Game Remastered by Julio & Shyn », « All Credits to © 2026 kodub.com », « Music : "Vroum Vroum" by Teknah ».
- Pistes officielles : la catégorie Circuits (Killer Loop, Monaco GP) passe en tête de liste, avant Été, Hiver et Désert. Auteur affiché : Julio.

**Contrôles**
- Les touches sont nommées d'après votre clavier : en AZERTY, Z / Q / S / D au lieu de W / A / S / D. Seuls les noms changent, les touches restent les mêmes.
- La mini-carte s'ouvre avec la touche M de votre clavier. En AZERTY, elle était sur la touche « , » (le M d'un clavier QWERTY) : elle passe sur M, sauf si vous aviez déjà changé cette touche.

**En jeu**
- Bouton **Paramètres** dans la barre en haut à gauche, dans tous les modes (solo, Casual, Compétitif, Course) : on change ses touches ou ses graphismes sans quitter la partie. Pendant que le menu est ouvert, la voiture ne réagit plus au clavier, et Échap ferme le menu sans quitter la piste.
- La barre en haut à gauche (Quitter, Regarder, nom de la piste et record) remonte dans le coin de l'écran.

**Corrections**
- Écran « Héberger », mode Course : la jauge du nombre de tours ne bougeait pas. Elle fonctionne, et les options sont espacées (nombre de tours au-dessus de la jauge, puis Qualifications et Tour de formation).
- Dans une room Course, les boutons − et + du nombre de tours ne répondaient pas : on était bloqué à la valeur choisie en créant la room.

**Mise à jour** : `git pull` puis `node build.js`. L'empreinte du build change (nouveau circuit, nouvel environnement), donc tous les joueurs d'une room doivent passer en V2.6. Le build modifie maintenant aussi l'éditeur du jeu (`112.bundle.js`). Le serveur doit être redéployé sur Render pour les classements, avec la variable `GITHUB_TOKEN` pour qu'ils survivent aux redémarrages (voir [Classements des circuits du mod](README.md#classements-des-circuits-du-mod)).

## V2.5 : nouveau Monaco, nouveau logo

**Monaco**
- Nouveau décor, entièrement généré par le mod ([`apex-monaco.js`](apex-monaco.js)) à partir du tracé du circuit : plus aucun modèle 3D ni texture extérieurs. La même ville est construite chez tous les joueurs, au chargement de la piste (environ une seconde).
- La mer au sud, avec un port : quais, pontons, yachts amarrés, une digue et son phare, quelques grands yachts au large.
- Une ville dense le long de la route : immeubles aux façades pastel, volets, commerces et auvents au rez-de-chaussée, tours plus haut sur la pente, villas sur les collines.
- Une place de casino avec jardins, fontaine, dôme et tourelles ; des tribunes le long de la ligne droite et face au port ; des palmiers en bord de mer et sur les boulevards.
- Un tunnel sous un hôtel, le long de la mer, à la place du tunnel de l'ancien décor. Les bâtiments, le tunnel et les tribunes projettent leur ombre sur la route.
- Les montagnes boisées sont remplacées, sur Monaco seulement, par des collines de maquis et des sommets de calcaire.
- Le circuit lui-même (route, vibreurs, glissières, points de contrôle) ne change pas : les temps restent comparables.
- L'ancien décor (`tracks/monaco/monaco_decor.bin` et `.jpg`, 4,8 Mo) est supprimé du dépôt et de l'installation.

**Mini-carte**
- Nouvelle touche « Mini-carte » pour l'afficher ou la masquer en pleine course : M par défaut, réglable dans Paramètres > Contrôles > Véhicule, sous « Caméra cockpit ». Le choix est gardé d'une partie à l'autre.
- M était aussi la deuxième touche de la caméra cockpit : la caméra garde C. Les touches enregistrées avant cette version sont reprises une fois de cette façon, ensuite vos réglages sont respectés.

**Interface**
- Nouveau logo GoofyTrack dans le menu principal ([`goofytrack-logo.svg`](goofytrack-logo.svg)) : lettres carrées penchées, bleu lavande cerné de bleu marine, traits de vitesse. Le thème ne le passe plus en niveaux de gris.

La V2.5 contient aussi le correctif des collisions de la V2.4.1.

**Mise à jour** : `git pull` puis `node build.js`. L'empreinte du build change (nouvelle version), donc tous les joueurs d'une room doivent passer en V2.5. Le décor de Monaco (`apex-monaco.js`) ne compte pas dans l'empreinte : il ne change que l'affichage.

## V2.4.1 : correctif des collisions

- **Correctif** : en V2.4 les voitures se traversaient la plupart du temps. Le mod retrouvait la voiture dans la mémoire du moteur physique grâce à trois copies de sa position, dont l'une n'est pas toujours identique aux autres au dernier chiffre près ; la recherche échouait alors et le choc n'était pas appliqué. La voiture est maintenant reconnue par les deux copies fiables et par d'autres champs du corps rigide.
- Les collisions sont actives en permanence dans une room « Course » : essais libres avant le lancement, qualifications, tour de formation et course. En V2.4 elles ne l'étaient que pendant le tour de formation et la course, donc pas tant que l'hôte n'avait pas lancé l'épreuve, ni en qualifications.
- Hors grille, tout le monde part du même point : une voiture à l'arrêt sur la ligne n'est pas solide, et une voiture qui démarre à l'intérieur d'une autre ne le devient qu'une fois dégagée.
- La mention « Collisions activées » s'affiche sous le classement de la room quand elles le sont.
- Une mise à jour de position arrivée en retard (après une plus récente) n'est plus prise pour un redémarrage de la voiture, ce qui la rendait traversable un instant.

**Mise à jour** : `git pull` puis `node build.js`. Nouvelle empreinte de build : tous les joueurs d'une room doivent passer en V2.4.1.

## V2.4 : collisions entre voitures

En course, les voitures se percutent. Le fantôme du meilleur temps se fait plus discret.

**Collisions**
- Dans une room « Course », pendant le tour de formation et la course, les voitures sont solides les unes pour les autres : on se pousse, on se bloque, un choc à l'arrière propulse la voiture de devant et freine celle de derrière, un choc de côté fait tourner. Pas de collisions en qualifications ni dans les rooms Casual / Compétitif, où tout le monde part du même point.
- Fonctionnement ([`apex-collide.js`](apex-collide.js)) : le moteur physique du jeu (Bullet) simule chaque voiture seule, sur la machine de son pilote. Après chaque pas de simulation (1000 par seconde), la voiture du joueur est comparée aux autres ; au contact, sa vitesse et sa rotation sont modifiées directement dans la mémoire du moteur. Chaque joueur ne déplace que sa propre voiture : les deux machines voient le contact et chacune écarte la sienne.
- Les autres voitures sont affichées là où elles sont maintenant (position extrapolée à partir de leurs dernières mises à jour), et non plus 150 ms en arrière : ce qu'on voit est ce qu'on touche. Elles ne deviennent plus transparentes de près.
- La grille de départ est réelle : la physique fait partir chaque voiture de son emplacement (avant, seule l'image y était, et toutes les voitures partaient en fait de la ligne).
- Une voiture qui réapparaît (retour au checkpoint, redémarrage) dans une autre ne la percute pas : elle redevient solide une fois dégagée.
- Un choc se voit et s'entend chez les deux joueurs (bruit de collision du jeu).

**Fantôme**
- Le fantôme du meilleur temps de la room est plus transparent, et son étiquette (nom et temps) aussi.

**Mise à jour** : `git pull` puis `node build.js`. Nouvelle empreinte de build : tous les joueurs d'une room doivent passer en V2.4. `apex-collide.js` compte dans l'empreinte, puisqu'il change la physique.

## V2.3 : circuit de Monaco

Un circuit entier au tracé libre, avec sa ville, dans la catégorie « Circuits ».

**Circuit**
- Monaco : 1,9 km, route de 15 m de large avec vibreurs et glissières, épingles, tunnel sous un immeuble et un pont, là où la route passe au-dessus d'elle-même. Départ, quatre points de contrôle et arrivée juste derrière la grille (compatible avec les courses en plusieurs tours).
- Le tracé n'est pas fait de pièces de 20 m : c'est un ruban continu, construit à partir de la route d'un modèle 3D de la ville. Le jeu accepte n'importe quel maillage comme pièce de piste, et la physique le prend tel quel ; quatre nouvelles pièces sont déclarées (route, départ, point de contrôle, arrivée), dans le jeu et dans son moteur physique.
- La ville autour (immeubles, port, collines) est ce même modèle, allégé et texturé. Elle est seulement affichée : on ne la percute pas, ce sont les glissières qui gardent les voitures sur la piste.
- Les records sur Monaco restent locaux, comme pour les autres pistes du mod.

**Outils**
- [`tools/make_monaco.js`](tools/make_monaco.js) régénère le circuit à partir du modèle (un `output.obj` et sa texture, non inclus dans le dépôt) : il suit la route du modèle, l'élargit là où une glissière ne passerait pas, et produit les fichiers de [`tracks/monaco/`](tracks/monaco). Les réglages (échelle, largeur, hauteur du pont, départ) sont en tête de fichier.
- Après une régénération, le fichier de piste, sa miniature et les empreintes des pièces (`tracks/monaco/checksums.json`) doivent être recréés dans le jeu ; sans empreintes à jour, le jeu signale ses pièces comme modifiées et n'envoie plus aucun temps au classement officiel.

**Mise à jour** : `git pull` puis `node build.js`. Nouvelle empreinte de build : tous les joueurs d'une room doivent passer en V2.3.

## V2.2.1 : correctif des invitations

**Corrections**
- Deux joueurs avec exactement la même version pouvaient être refusés dans la room de l'autre (« votre version de GoofyTrack n'est pas celle de l'hôte »). L'empreinte du build dépendait des fins de ligne des fichiers, que git peut convertir sous Windows selon les réglages de chacun (et qui diffèrent entre un clone et un ZIP). Elle est maintenant calculée sans en tenir compte.

**Mise à jour** : `git pull` (ou nouveau téléchargement du ZIP) puis `node build.js` chez **tous** les joueurs. L'empreinte change (`2.2.1-…`), et elle doit maintenant être la même pour tout le monde : comparez la ligne `build …` affichée par `node build.js`. Le serveur n'a pas besoin d'être mis à jour.

## V2.2 : décors, aides au pilotage, ambiances

Le jeu est plus beau et donne plus d'informations au pilote, sans toucher à la physique ni au protocole multijoueur.

**Décors**
- Montagnes redessinées dans [`apex-scenery.js`](apex-scenery.js) : relief plus fin, seconde chaîne plus haute à l'horizon, faces colorées selon la pente et l'altitude (herbe, roche et neige en été ; neige, roche nue et glace en hiver ; sable et roche rouge stratifiée dans le désert).
- Forêts de sapins sur les contreforts (été, hiver), rochers dans le désert.
- Le maillage d'origine des montagnes est conservé tel quel pour les collisions : seul ce qui est affiché change.

**Graphismes**
- Ombres plus douces et un peu plus marquées, ciel plus profond avec un halo autour du soleil.
- Pièces de piste ombrées en lissé : virages, pentes, loopings, barrières et piliers n'ont plus de facettes visibles. La géométrie, qui sert aux collisions, est identique.
- Ambiances au choix (jour, heure dorée, crépuscule, couvert) avec le bouton « Ambiance » de l'écran d'accueil. Le choix est propre à chaque joueur.

**Aides au pilotage** (solo et multijoueur, dans [`apex-hud.js`](apex-hud.js))
- Mini-carte : tracé de la piste, votre voiture en flèche, les autres joueurs de la room en points.
- Écart en direct sur votre meilleur tour de la session, mesuré en continu le long de la piste.

**Interface**
- Écran d'accueil : pastille « GoofyTrack 2.2 » sous le logo, icônes et libellés des tuiles recentrés.
- Les liens du bas du menu ne sont plus cliquables (plus aucune redirection vers l'extérieur).

**Corrections**
- Le fichier du thème contenait une marque d'encodage invisible (BOM) qui pouvait casser toute l'interface ; elle est retirée des sources et tolérée par `build.js`.

**Mise à jour** : `git pull` puis `node build.js`. L'empreinte du build change (nouvelle version), donc tous les joueurs d'une room doivent passer en V2.2. Les fichiers `apex-gfx.js`, `apex-hud.js` et `apex-scenery.js` ne comptent pas dans l'empreinte : ils ne changent que l'affichage.

## V2.1 : mise à jour des serveurs

Le multijoueur ne dépend plus des serveurs de PolyTrack.

**Serveur multijoueur GoofyTrack**
- Nouveau serveur de mise en relation dans [`server/`](server/server.js), qui remplace celui de PolyTrack pour héberger et rejoindre une room. La partie reste en pair-à-pair entre les joueurs ; les classements officiels passent toujours par les serveurs de PolyTrack.
- Codes d'invitation à 6 caractères (sans 0/O ni 1/I), valables tant que l'hôte est dans la room : plus d'expiration ni de renouvellement. Minuscules, espaces et tirets sont acceptés à la saisie.
- Déploiement gratuit sur Render avec [`render.yaml`](render.yaml) ; l'adresse du serveur se règle dans `SERVER_URL` de [`config.js`](config.js) (voir [Serveur multijoueur](README.md#serveur-multijoueur)).
- Le jeu réveille le serveur dès son lancement, pour qu'il soit prêt quand on ouvre le multijoueur.
- Serveurs TURN optionnels (variable `ICE_SERVERS`) pour les réseaux qui bloquent le pair-à-pair direct.

**Jeu modifiable**
- Le jeu d'origine bloque le multijoueur quand il détecte une physique ou des fichiers modifiés. Ce blocage est levé pour les rooms GoofyTrack : on peut modifier le jeu comme on veut, du moment que tout le monde a le même build.
- Chaque build calcule une empreinte des fichiers du mod (affichée dans le terminal après `node build.js`, et dans l'infobulle de la ligne « Mod GoofyTrack » du menu). Le serveur ne réunit dans une room que des joueurs qui ont la même empreinte.

**Corrections**
- Mode course visible seulement chez l'hôte : l'hôte n'envoyait la course qu'aux joueurs ayant le même mod que lui et laissait les autres rouler librement, sans aucun message. Un joueur avec un autre build est maintenant refusé dès l'entrée dans la room, avec le message « votre version de GoofyTrack n'est pas celle de l'hôte ».
- L'outil de développement `ApexRoom.debugLap()` (console) compte de nouveau un tour.

**Interface**
- Bas du menu principal : les boutons Google Play, Discord et r/PolyTrack sont retirés. Le copyright Kodub et le crédit de la musique restent, et une ligne « Mod GoofyTrack V2.1 » indique la version installée.

**Mise à jour** : mettre le serveur en ligne (une seule fois), renseigner son adresse dans `config.js`, puis relancer `node build.js` chez **tous** les joueurs avec les mêmes fichiers. Un joueur resté en V2.0 ne peut plus rejoindre une room V2.1.

## V2.0 : mode course

**Mode course**
- Troisième mode **Course** sur l'écran « Héberger », à côté de Casual et Competitive.
- Options : nombre de tours (1 à 20), qualifications et tour de formation, modifiables aussi dans la room entre deux courses.
- Déroulé : entraînement → qualifications (tours chronométrés libres, le meilleur fixe la grille) → tour de formation depuis la grille → départ arrêté aux cinq feux rouges → course en N tours → résultats.
- Classement en direct (tour en cours, écarts) et bandeau avec votre tour et votre dernier temps au tour.
- Les tours faits pendant une course (qualifications, formation, course) ne sont jamais enregistrés comme records.

**Courses en plusieurs tours**
- Sur un circuit dont l'arrivée est juste derrière le départ, la course se fait en plusieurs tours ; sur une piste classique, en un seul.

**Nouvelle catégorie « Circuits »**
- Ajoutée aux pistes officielles, après Été, Hiver et Désert.
- Premier circuit : **Killer Loop**, un rectangle en route large.
- Les records des pistes du mod restent sur votre machine et ne sont pas envoyés au classement en ligne.

**Divers**
- Nouveau logo « GoofyTrack » dans le menu principal.
- Les textes du mod suivent la langue choisie dans le jeu.

## V1.0 : première version

- Voiture de F1 : carrosserie complète, suspension animée, 16 livrées ; physique et forme de collision d'origine.
- Interface « Apex » : surfaces sombres translucides, coins arrondis, police Bahnschrift.
- Multijoueur : tableau des 5 meilleurs temps de la room et fantôme du meilleur tour.
- Code d'invitation renouvelé automatiquement à son expiration (remplacé en V2.1 par des codes sans expiration).
