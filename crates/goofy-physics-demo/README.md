# goofy-physics-demo

Démo jouable : on conduit au clavier la voiture du moteur `goofy-physics` (Rust pur) pour juger les sensations, et on la compare au moteur d'origine (wasm Bullet, via `goofy-physics-ref`).

## Commande

```
cargo run -p goofy-physics-demo --release -- [--piste plate|summer1|spa|monaco|forest|…] [--moteur rust|original] [--fantome] [--aveugle]
```

Piste par défaut : `spa`. Autres options : `--wasm <chemin>`, `--essai <secondes>` (sans fenêtre : repos 1 s puis accélération, imprime vitesse et position chaque seconde ; avec `--fantome`, l'écart entre les deux moteurs), `--capture <image.png>` (conduite automatique 5 s, enregistre une image, quitte).

## Touches

| touche | effet |
|---|---|
| flèches ou ZQSD (WASD aussi) | haut : accélérer, bas : freiner / reculer, gauche / droite : braquer |
| R | recommencer au départ |
| C | caméra suivante : poursuite, capot, dessus |
| Tab | change le moteur piloté (Rust / Original) et recommence au départ |
| G | affiche ou cache le fantôme (l'autre moteur rejoue les mêmes commandes, en bleu transparent) et recommence |
| V | révèle le nom du moteur en mode `--aveugle` |
| Échap | quitter |

Le temps réel est converti en pas de 1 ms (au plus 100 par image), comme le jeu. Le HUD donne le moteur, la vitesse, le temps, le braquage, les roues au sol, les pas par seconde et l'écart au fantôme. Les points de passage et l'arrivée ne sont connus que du moteur d'origine (actif ou fantôme).

## Comparer à l'aveugle

`--aveugle` choisit un moteur au hasard et cache son nom. Conduire, appuyer sur Tab, conduire encore, puis dire lequel est lequel avant d'appuyer sur V.

## Ce qu'il faut regarder

- Accélération : poussée, vitesse atteinte après quelques secondes, tangage.
- Freinage : distance, stabilité de l'arrière, blocage.
- Prise de virage : rayon à vitesse donnée, sous-virage ou survirage, aide au contre-braquage en lâchant le volant.
- Tenue en appui : virages rapides, compression des suspensions, glissement.
- Sauts : trajectoire, réception, rebonds, roues qui décollent (indicateurs rouges), remise à plat.
- Sur Spa et Monaco, les deux moteurs restent à quelques centimètres l'un de l'autre pendant longtemps ; sur summer1 (sauts et murs) l'écart apparaît plus tôt.
