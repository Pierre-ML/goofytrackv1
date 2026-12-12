//! Sable et herbe : où se trouve une voiture (route, bac à graviers, bord herbeux) et comment ses commandes sont filtrées.
//! Appelle `sand.rs`, le port de `game/mod/apex-sand.js`.

use crate::sand::{self, Part, ON_GRASS, ON_NONE, ON_SAND};

/// Ce sur quoi roule une voiture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    /// Route (ou hors de toute zone de sable ou d'herbe, ou au-dessus : en vol).
    Route,
    /// Bac à graviers.
    Sable,
    /// Bord herbeux entre le vibreur et la barrière.
    Herbe,
}

impl Surface {
    fn code(self) -> i32 {
        match self {
            Surface::Route => ON_NONE,
            Surface::Sable => ON_SAND,
            Surface::Herbe => ON_GRASS,
        }
    }

    fn depuis_code(code: i32) -> Surface {
        match code {
            ON_SAND => Surface::Sable,
            ON_GRASS => Surface::Herbe,
            _ => Surface::Route,
        }
    }
}

/// Bit de [`controles_sable`] : l'accélérateur passe à ce pas.
pub const SABLE_GAZ: u8 = 1;
/// Bit de [`controles_sable`] : les freins accrochent à ce pas (la voiture est freinée même sans toucher à la pédale).
pub const SABLE_FREIN: u8 = 2;

/// Les données de sable des pièces de route d'un circuit (`self.APEX_SAND` du jeu), rangées par numéro de pièce.
#[derive(Default)]
pub struct Sable {
    pieces: Vec<Part>,
}

impl Sable {
    /// Un sable sans aucune pièce.
    pub fn nouveau() -> Sable {
        Sable::default()
    }

    /// Enregistre une pièce de route et rend son numéro (0, 1, 2…). Mêmes données que `sand_add_part` :
    /// - `fine` : 3 * n nombres, (x, z, hauteur) de chaque point de l'axe de la route, en mètres, dans le repère du circuit
    ///   (la ligne de départ à l'origine) ;
    /// - `sable` : des triplets (indice du point, largeur du bac à gauche, largeur à droite) en mètres, pour les points
    ///   qui ont un bac ;
    /// - `demi` : 2 * n nombres, la demi-largeur de la route (gauche, droite) à chaque point ;
    /// - `bord` : 2 * n nombres, la distance de l'axe à la barrière (gauche, droite) ; `None` : pas d'herbe.
    ///
    /// À faire une fois par pièce, au chargement du circuit.
    ///
    /// # Panics
    /// Si `fine` n'a pas une longueur multiple de 3, ou `demi` (ou `bord`) pas 2 * n nombres.
    pub fn ajouter_piece(&mut self, fine: &[f64], sable: &[f64], demi: &[f64], bord: Option<&[f64]>) -> usize {
        assert!(fine.len().is_multiple_of(3), "fine : 3 nombres par point");
        let n = fine.len() / 3;
        assert!(demi.len() == 2 * n, "demi : 2 nombres par point");
        if let Some(b) = bord {
            assert!(b.len() == 2 * n, "bord : 2 nombres par point");
        }
        assert!(sable.len().is_multiple_of(3), "sable : des triplets");
        self.pieces
            .push(sand::make_part(fine.to_vec(), sable, demi.to_vec(), bord.map(|b| b.to_vec())));
        self.pieces.len() - 1
    }

    /// Le nombre de pièces enregistrées.
    pub fn nombre_de_pieces(&self) -> usize {
        self.pieces.len()
    }

    /// Sur quoi se trouve le point (x, y, z) (mètres, repère du circuit : x et z à plat, y la hauteur), pour la pièce
    /// `piece`. Une pièce inconnue donne `Route`. À appeler après chaque pas de physique avec la position de la voiture
    /// (retirer l'origine de la pièce) ; une position NaN ou infinie donne `Route`.
    pub fn surface(&self, piece: usize, x: f64, y: f64, z: f64) -> Surface {
        match self.pieces.get(piece) {
            Some(p) => Surface::depuis_code(sand::surface(p, x, y, z)),
            None => Surface::Route,
        }
    }
}

/// Le filtre des commandes pour une voiture sur `surface`, au pas `frames` (le compteur de pas de la voiture, un par
/// milliseconde) et roulant à `vitesse` m/s : `SABLE_GAZ` si l'accélérateur passe, `SABLE_FREIN` si les freins accrochent.
/// Sur la route : `SABLE_GAZ` seul (rien n'est filtré). À appeler avant chaque pas de physique.
pub fn controles_sable(surface: Surface, frames: f64, vitesse: f64) -> u8 {
    sand::sand_controls(surface.code(), frames, vitesse) as u8
}

/// Applique [`controles_sable`] aux touches du pilote, comme `apex-sand.js` : l'accélérateur ne passe que si `gaz` est
/// permis, le frein est pris si la pédale l'est ou si les freins accrochent. Rend (haut, bas) à donner à la physique ;
/// gauche et droite ne sont jamais touchés.
pub fn filtrer_commandes_sable(surface: Surface, frames: f64, vitesse: f64, haut: bool, bas: bool) -> (bool, bool) {
    let filtre = controles_sable(surface, frames, vitesse);
    (haut && filtre & SABLE_GAZ != 0, bas || filtre & SABLE_FREIN != 0)
}
