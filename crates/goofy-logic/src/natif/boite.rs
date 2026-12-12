//! La boîte de vitesses : le son du moteur passe par les rapports, et le rapport engagé s'affiche.
//! Appelle `gearbox.rs`, le port de `game/mod/apex-gearbox.js`.

use crate::gearbox::{self, STATE_LEN};

/// Le son du moteur à jouer, rendu par [`BoiteDeVitesses::moteur`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SonMoteur {
    /// Hauteur (`playbackRate` du jeu) : 0,7 au ralenti, 2 au point de passage.
    pub hauteur: f64,
    /// Volume (entre 0 et 0,285 environ, plus faible levé, presque nul pendant la coupure d'allumage).
    pub gain: f64,
    /// L'allumage est coupé (changement de rapport en cours).
    pub coupure: bool,
}

/// La boîte d'une voiture : un bloc d'état que `gearbox.rs` fait avancer.
#[derive(Clone, Debug)]
pub struct BoiteDeVitesses {
    etat: [f64; STATE_LEN],
    /// Table des rapports passée à chaque appel du son : 0 la F1 (7 rapports), 3 la Laguna GT (6), 4 la Calibra (5).
    rapports: f64,
}

impl BoiteDeVitesses {
    /// Une boîte au point mort, au ralenti. `carrosserie` : le numéro de carrosserie de la voiture (3 la Laguna GT, 4 la
    /// Calibra, toute autre valeur la boîte à 7 rapports de la F1), comme `BODY_GEARS[body] ?? 0` du jeu. La table
    /// n'est adoptée qu'au premier appel de [`moteur`](Self::moteur), comme dans le jeu : un [`hud`](Self::hud) qui le précède
    /// utilise la table de la F1.
    pub fn nouvelle(carrosserie: i32) -> BoiteDeVitesses {
        let rapports = match carrosserie {
            3 => 3.0,
            4 => 4.0,
            _ => 0.0,
        };
        BoiteDeVitesses {
            etat: gearbox::new_block(),
            rapports,
        }
    }

    /// Du son du moteur, une fois par image audio ou par pas : prend la table de la carrosserie, note l'instant et fait
    /// avancer la boîte jusqu'à `maintenant` (secondes, une horloge qui ne recule pas : `performance.now() / 1000` dans le
    /// jeu). `kmh` : la vitesse de la voiture ; `accelere` : le moteur tire (le « accelerating » du jeu, qui compte la
    /// marche arrière) ; `freine` : le frein est pris avec les feux de stop allumés ; `marche_arriere` : la touche de frein
    /// fait reculer la voiture (touche prise, feux éteints, moteur qui tire) ; `au_sol` : une roue touche le sol ;
    /// `en_course` : la voiture est partie et n'a pas fini.
    #[allow(clippy::too_many_arguments)]
    pub fn moteur(
        &mut self,
        kmh: f64,
        accelere: bool,
        freine: bool,
        marche_arriere: bool,
        au_sol: bool,
        en_course: bool,
        maintenant: f64,
    ) -> SonMoteur {
        gearbox::engine(
            &mut self.etat,
            self.rapports,
            kmh,
            accelere,
            freine,
            marche_arriere,
            au_sol,
            en_course,
            maintenant,
        );
        SonMoteur {
            hauteur: self.etat[gearbox::OUT_PITCH],
            gain: self.etat[gearbox::OUT_GAIN],
            coupure: self.etat[gearbox::OUT_CUTTING] != 0.0,
        }
    }

    /// Du compteur de vitesse, à chaque image : si aucun son n'a joué depuis 0,2 s (son coupé ou pas encore chargé), la
    /// boîte avance ici jusqu'à `maintenant` et rend `true` ; sinon elle ne bouge pas (le son s'en charge) et rend `false`.
    /// `gaz` : l'accélérateur est pris, la voiture en course et sans frein ; `freine` : le frein est pris.
    pub fn hud(&mut self, kmh: f64, gaz: bool, freine: bool, en_course: bool, maintenant: f64) -> bool {
        let s = self.etat.as_mut_ptr();
        gearbox::gearbox_hud(s, kmh, gaz as i32 as f64, freine as i32 as f64, en_course as i32 as f64, maintenant) != 0.0
    }

    /// Le nombre de voyants de régime allumés, de 0 à 12.
    pub fn voyants(&self) -> f64 {
        gearbox::revs_lit(&self.etat)
    }

    /// Le rapport engagé : 0 point mort, -1 marche arrière, 1 et plus les rapports.
    pub fn rapport(&self) -> f64 {
        self.etat[gearbox::GEAR]
    }

    /// Le régime lissé (1 : le point de passage).
    pub fn regime(&self) -> f64 {
        self.etat[gearbox::RPM]
    }

    /// Le bloc d'état brut (disposition de `gearbox.rs`, pour les comparaisons de parité).
    pub fn etat(&self) -> &[f64; STATE_LEN] {
        &self.etat
    }
}
