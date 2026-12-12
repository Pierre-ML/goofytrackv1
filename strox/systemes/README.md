# strox-systemes

Les systèmes du mod de GoofyTrack autour de chaque pas de Strox, sans interface ni Godot : sable et herbe, endurance (carburant, pneus, stands), collisions entre voitures, boîte de vitesses. Tous les calculs viennent de `goofy-logic` (`goofy_logic::natif`) : rien n'est recalculé ici, seulement branché dans l'ordre du jeu actuel.

`SimulationJeu` enveloppe `strox_course::SimulationCourse`. À chaque pas de 1 ms (commandes **brutes** du pilote) :

1. filtre du sable (surface relue au pas précédent, `frames` avant le pas, vitesse du dernier pas) ;
2. filtre de l'endurance, si elle est activée (sa sortie est celle du sable ; `reset` n'est jamais touché) ;
3. le pas de `SimulationCourse` ;
4. collisions avec les obstacles : la poussée s'ajoute à la vitesse du châssis pour le pas suivant ;
5. surface sous la voiture et vitesse (sable) ;
6. vitesse du filtre, carburant, usure, stands et limites du pas suivant (endurance) ;
7. boîte de vitesses (son, rapport, voyants) à l'horloge `pas / 1000` s : affichage et son seulement.

Le sable vient des types de pièce du `.piste` (`TypePiece::sable`, version 3 du format) : celui de la première pièce posée qui en porte, comme le jeu. Les stands viennent d'ailleurs (JSON du circuit) : `Stands` / `DonneesStands`, donnés par `definir_stands`. Sans sable, sans endurance et sans obstacle, les pas sont identiques au bit près à ceux de `SimulationCourse`.

Tests (`cargo test -p strox-systemes`) : piste sans sable identique à `SimulationCourse` sur 8 000 pas ; Forest dans le bac (le filtre agit : 4 pas de 20 passent, l'arrivée diffère de la course sans filtre) et rejeu par le format `GTRP` identique au bit près ; endurance (carburant qui baisse, à sec la voiture rampe à 60 km/h, rejeu identique) ; stands (plein, pneus, stop-and-go) ; deux voitures qui se rentrent dedans (contact, bruit, réponse appliquée, déterministe) ; boîte de vitesses.

L'API Godot (`SimulationStrox`) est décrite dans `strox/godot/README.md`.
