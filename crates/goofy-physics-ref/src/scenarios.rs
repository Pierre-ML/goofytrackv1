//! Scénarios d'entrées déterministes : une liste de (pas de début, commandes) et une durée en pas.
//! Les commandes d'un segment restent appliquées jusqu'au segment suivant. 1 pas = 1 ms.

use crate::Commandes;

pub struct Scenario {
    pub nom: &'static str,
    /// Segments triés par pas de début ; le premier commence au pas 0.
    pub segments: Vec<(u32, Commandes)>,
    /// Durée totale en pas.
    pub duree: u32,
}

impl Scenario {
    /// Commandes à appliquer au pas `k` (le pas 0 est le premier appel du moteur).
    pub fn commandes_au_pas(&self, k: u32) -> Commandes {
        self.segments
            .iter()
            .rev()
            .find(|(debut, _)| *debut <= k)
            .map(|(_, c)| *c)
            .unwrap_or_default()
    }
}

fn c(up: bool, right: bool, down: bool, left: bool) -> Commandes {
    Commandes { up, right, down, left, reset: false }
}

const RIEN: fn() -> Commandes = || c(false, false, false, false);
const UP: fn() -> Commandes = || c(true, false, false, false);

fn sc(nom: &'static str, segments: Vec<(u32, Commandes)>, duree_ms: u32) -> Scenario {
    Scenario { nom, segments, duree: duree_ms }
}

/// Noms de tous les scénarios, dans l'ordre d'exécution.
pub fn noms() -> Vec<&'static str> {
    tous().iter().map(|s| s.nom).collect()
}

pub fn tous() -> Vec<Scenario> {
    let mut slalom = Vec::new();
    for i in 0..(12_000 / 700 + 1) {
        let gauche = i % 2 == 0;
        slalom.push((i * 700, c(true, !gauche, false, gauche)));
    }
    let mut pulse = Vec::new();
    for i in 0..(10_000 / 40) {
        pulse.push((i * 40, UP()));
        pulse.push((i * 40 + 20, RIEN()));
    }
    vec![
        sc("repos", vec![(0, RIEN())], 5_000),
        sc("acceleration", vec![(0, UP())], 15_000),
        sc("freinage", vec![(0, UP()), (6_000, c(false, false, true, false))], 12_000),
        sc("marche_arriere", vec![(0, c(false, false, true, false))], 8_000),
        sc("roue_libre", vec![(0, UP()), (6_000, RIEN())], 14_000),
        sc("virage_gauche", vec![(0, UP()), (4_000, c(true, false, false, true))], 12_000),
        sc("virage_droite", vec![(0, UP()), (4_000, c(true, true, false, false))], 12_000),
        sc(
            "braquage_arret",
            vec![(0, c(false, false, false, true)), (2_000, c(false, true, false, false)), (4_000, RIEN())],
            5_000,
        ),
        sc("slalom", slalom, 12_000),
        sc("freinage_en_virage", vec![(0, UP()), (5_000, c(false, false, true, true))], 9_000),
        sc("pulse", pulse, 10_000),
    ]
}
