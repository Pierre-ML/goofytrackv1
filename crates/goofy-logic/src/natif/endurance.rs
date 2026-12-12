//! Endurance : réglages de la voiture, filtre des commandes, carburant, pneus, ravitaillement et limites données à la
//! physique. Appelle `endurance.rs`, le port de `game/mod/apex-endurance.js`.

use crate::endurance as e;

/// Les touches de la voiture : haut (accélérateur), droite, bas (frein), gauche.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Commandes {
    pub haut: bool,
    pub droite: bool,
    pub bas: bool,
    pub gauche: bool,
}

/// Ce que les jauges de réglage font à la voiture, rendu par [`ReglagesEndurance::depuis_jauges`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReglagesEndurance {
    /// Capacité du réservoir, en litres.
    pub reservoir: f64,
    /// Part des pas de 1 ms où l'accélérateur passe (0 à 1).
    pub gaz: f64,
    /// Multiplicateur de consommation.
    pub consommation: f64,
    /// Multiplicateur d'usure des pneus.
    pub usure: f64,
    /// Perte de freinage à usure complète (0 à 1).
    pub fatigue_freins: f64,
}

impl ReglagesEndurance {
    /// Les réglages pour les trois jauges du pilote (réservoir, moteur, pneus ; des nombres de 0 à 10, 5 équilibré).
    /// Une fois, au choix des réglages.
    pub fn depuis_jauges(reservoir: f64, moteur: f64, pneus: f64) -> ReglagesEndurance {
        let mut sortie = [0.0f64; 5];
        // SAFETY : `sortie` a bien les 5 nombres que la fonction écrit.
        unsafe { e::endurance_setup_params(reservoir, moteur, pneus, sortie.as_mut_ptr()) };
        ReglagesEndurance {
            reservoir: sortie[0],
            gaz: sortie[1],
            consommation: sortie[2],
            usure: sortie[3],
            fatigue_freins: sortie[4],
        }
    }
}

/// Ce que la page dit au worker de physique, rendu par [`limites`] : les parts de pas où l'accélérateur, la direction
/// et le frein passent, et la vitesse maximale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LimitesEndurance {
    /// Part des pas où l'accélérateur passe (0 à 1).
    pub gaz: f64,
    /// Part des pas où la direction passe (1 - 0,35 * usure).
    pub direction: f64,
    /// Part des pas où le frein passe (1 - fatigue * usure).
    pub frein: f64,
    /// Vitesse maximale en m/s ; 0 : aucune.
    pub vmax: f64,
}

/// Le filtre des commandes avant un pas de physique (1 ms) : l'accélérateur, la direction et le frein ne passent que sur une
/// part des pas, selon `limites` ; au-delà de `limites.vmax` l'accélérateur est coupé ; sous 5 m/s le frein passe toujours
/// (c'est la marche arrière). `frames` : le compteur de pas de la voiture ; `vitesse` : m/s (voir [`vitesse`]).
pub fn controles(commandes: Commandes, frames: f64, vitesse: f64, limites: &LimitesEndurance) -> Commandes {
    let bits = e::endurance_controls(
        commandes.haut as i32,
        commandes.droite as i32,
        commandes.bas as i32,
        commandes.gauche as i32,
        frames,
        vitesse,
        limites.gaz,
        limites.direction,
        limites.frein,
        limites.vmax,
    );
    Commandes {
        haut: bits & 1 != 0,
        droite: bits & 2 != 0,
        bas: bits & 4 != 0,
        gauche: bits & 8 != 0,
    }
}

/// La vitesse (m/s) que le worker garde de la distance parcourue en un pas (mètres) ; un saut de réapparition (1 m ou
/// plus, ou NaN) n'est pas une vitesse : 0. À appeler après chaque pas de physique.
pub fn vitesse(deplacement: f64) -> f64 {
    e::endurance_speed(deplacement)
}

/// Le carburant restant (litres) après `dt` ms ; `gaz` : l'accélérateur est pris ; `consommation` : le multiplicateur des
/// réglages. À appeler à chaque image de la page avec le temps de course écoulé.
pub fn carburant(carburant: f64, gaz: bool, consommation: f64, dt: f64) -> f64 {
    e::endurance_fuel_burn(carburant, gaz as i32, consommation, dt)
}

/// L'usure des pneus (0 à 1) après `metres` parcourus en `dt` ms à `kmh` ; le frein à plus de 60 km/h et la direction à
/// plus de 120 km/h usent plus vite. Une distance trop longue pour le temps (réapparition) laisse l'usure telle quelle.
/// `mult` : le multiplicateur d'usure des réglages.
#[allow(clippy::too_many_arguments)]
pub fn usure_pneus(usure: f64, metres: f64, kmh: f64, bas: bool, gauche: bool, droite: bool, dt: f64, mult: f64) -> f64 {
    e::endurance_tyre_wear(usure, metres, kmh, bas as i32, gauche as i32, droite as i32, dt, mult)
}

/// Le carburant (litres) après `dt` ms de ravitaillement aux stands, sans dépasser `reservoir`.
pub fn plein(carburant: f64, reservoir: f64, dt: f64) -> f64 {
    e::endurance_refuel(carburant, reservoir, dt)
}

/// `true` quand `kmh` dépasse la limite de la voie des stands (100 km/h, plus 0,5 de tolérance).
pub fn trop_vite(kmh: f64) -> bool {
    e::endurance_over_limit(kmh) != 0
}

/// Les limites à donner à la physique. `vide` : le réservoir est vide (la voiture rentre en rampant : 60 km/h, accélérateur
/// à 0,3) ; `retenue` : la voiture est tenue dans son stand (0,5 km/h) ; `usure` : 0 à 1 ; `gaz` et `fatigue_freins` : les
/// réglages. À appeler à chaque image de la page.
pub fn limites(vide: bool, retenue: bool, usure: f64, gaz: f64, fatigue_freins: f64) -> LimitesEndurance {
    let mut sortie = [0.0f64; 4];
    // SAFETY : `sortie` a bien les 4 nombres que la fonction écrit.
    unsafe { e::endurance_limits(vide as i32, retenue as i32, usure, gaz, fatigue_freins, sortie.as_mut_ptr()) };
    LimitesEndurance {
        gaz: sortie[0],
        direction: sortie[1],
        frein: sortie[2],
        vmax: sortie[3],
    }
}
