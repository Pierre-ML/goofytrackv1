//! Sable et herbe : le filtre des commandes avant chaque pas, la surface relue après (port d'`apex-sand.js`).
//!
//! Le jeu donne à `goofy-logic` les tableaux de la route d'un circuit (`sand_add_part`), garde la voiture de la
//! première pièce qui en porte (`car`), et à chaque pas : filtre les commandes avec la surface connue, le compteur
//! de pas de la voiture et sa vitesse (`controls`), puis relit la position après le pas (`afterStep`). Ici les mêmes
//! tableaux viennent des types de pièce du fichier `.piste` (`TypePiece::sable`).

use goofy_logic::natif::{filtrer_commandes_sable, distance3, Sable, Surface};
use strox::{Commandes, Etat};
use strox_course::fichier::PisteFichier;
use strox_course::TAILLE_TUILE;

/// Le sable d'une piste et ce que la voiture en sait.
pub struct SableJeu {
    sable: Sable,
    /// Origine de la pièce de route (tuile × 5 m) : la position de la voiture est donnée au sable sans elle.
    origine: [f64; 3],
    /// Dernière position (repère du circuit) ; NaN avant le premier pas, comme le jeu.
    precedente: [f64; 3],
    /// Vitesse de la voiture (m/s) relue sur le déplacement du dernier pas.
    vitesse: f64,
    surface: Surface,
}

impl SableJeu {
    /// Le sable de la piste : celui de la première pièce posée (dans l'ordre du fichier) dont le type en porte, comme
    /// le jeu qui retient la première pièce de route trouvée. `None` si aucun type n'a de sable ou si ses tableaux
    /// sont incohérents (les longueurs que `Sable::ajouter_piece` exige).
    pub fn depuis_fichier(piste: &PisteFichier) -> Option<SableJeu> {
        for p in &piste.pieces {
            let Some(donnees) = piste.types.iter().find(|t| t.id == p.id).and_then(|t| t.sable.as_ref()) else { continue };
            let n = donnees.fine.len() / 3;
            let coherent = donnees.fine.len() % 3 == 0
                && donnees.sable.len() % 3 == 0
                && donnees.demi.len() == 2 * n
                && donnees.bord.as_ref().is_none_or(|b| b.len() == 2 * n);
            if !coherent {
                return None;
            }
            let mut sable = Sable::nouveau();
            sable.ajouter_piece(&donnees.fine, &donnees.sable, &donnees.demi, donnees.bord.as_deref());
            let origine = [f64::from(p.x) * TAILLE_TUILE, f64::from(p.y) * TAILLE_TUILE, f64::from(p.z) * TAILLE_TUILE];
            return Some(SableJeu { sable, origine, precedente: [f64::NAN; 3], vitesse: 0.0, surface: Surface::Route });
        }
        None
    }

    /// Origine de la pièce de route du circuit (mètres, repère de la piste).
    pub fn origine(&self) -> [f64; 3] {
        self.origine
    }

    pub fn surface(&self) -> Surface {
        self.surface
    }

    /// Avant un pas : sur le sable ou l'herbe, l'accélérateur ne passe que sur certains pas et les freins accrochent
    /// sur d'autres ; ailleurs rien n'est filtré. `frames` : pas déjà joués (le compteur de la voiture avant ce pas).
    pub fn filtrer(&self, c: Commandes, frames: u32) -> Commandes {
        if self.surface == Surface::Route {
            return c;
        }
        let (haut, bas) = filtrer_commandes_sable(self.surface, f64::from(frames), self.vitesse, c.haut, c.bas);
        Commandes { haut, bas, ..c }
    }

    /// Après un pas : la vitesse (déplacement d'un pas, 0 pour un saut de réapparition) et la surface sous la voiture
    /// (la route une fois la course finie).
    pub fn apres_pas(&mut self, etat: &Etat, fini: bool) {
        let p = etat.position;
        let o = self.origine;
        let (x, y, z) = (f64::from(p[0]) - o[0], f64::from(p[1]) - o[1], f64::from(p[2]) - o[2]);
        let deplace = distance3([x, y, z], self.precedente);
        self.vitesse = if deplace.is_finite() && deplace < 1.0 { deplace * 1000.0 } else { 0.0 };
        self.precedente = [x, y, z];
        self.surface = if fini { Surface::Route } else { self.sable.surface(0, x, y, z) };
    }
}

impl SableJeu {
    /// Sur quoi est le point `position` (repère de la piste, comme `Etat::position`), sans toucher à l'état de la voiture.
    pub fn surface_en(&self, position: [f64; 3]) -> Surface {
        let o = self.origine;
        self.sable.surface(0, position[0] - o[0], position[1] - o[1], position[2] - o[2])
    }
}
