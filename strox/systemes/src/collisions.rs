//! Collisions entre voitures : les autres voitures sont des obstacles que la voiture simulée sonde après chaque pas
//! (port d'`apex-collide.js`, partie worker de physique).
//!
//! Dans le jeu, la page donne au worker la position, la direction, la vitesse et la rotation des voitures distantes ;
//! après chaque pas il les teste contre la voiture et, au contact, modifie la vitesse linéaire et la rotation en y du
//! châssis (dans le miroir de Strox, `strox.js`, repris au pas suivant). Ici l'appelant tient les obstacles à jour
//! et le châssis est modifié directement entre deux pas : même résultat, le miroir étant la copie du châssis.

use std::collections::BTreeMap;

use goofy_logic::natif::collisions::VoiturePropre;
use goofy_logic::natif::{direction_voiture, distance3, Obstacle, Sonde};
use strox::{Etat, Simulation};

/// Saut de la voiture (mètres en un pas) à partir duquel c'est une réapparition : plus rien n'est solide tant qu'elle
/// est dedans (`TELEPORT` d'`apex-collide.js`).
const SAUT_VOITURE: f64 = 5.0;
/// Saut d'une voiture distante (mètres entre deux mises à jour) qui fait repartir son obstacle de zéro (`JUMP`).
const SAUT_OBSTACLE: f64 = 12.0;

/// Une voiture distante.
struct Suivi {
    obstacle: Obstacle,
    /// Direction (fx, fz) connue ; gardée quand la voiture est sur le nez.
    direction: [f64; 2],
    derniere: Option<[f64; 3]>,
    /// Tant qu'aucune position n'est arrivée, l'obstacle n'existe pas pour la voiture (il serait à l'origine).
    recu: bool,
}

/// Les obstacles d'une voiture et ce que ses collisions ont donné au dernier pas.
#[derive(Default)]
pub struct Collisions {
    obstacles: BTreeMap<u32, Suivi>,
    prochain: u32,
    /// Dernière position de la voiture (pour reconnaître une réapparition) ; `None` sans obstacle.
    derniere: Option<[f64; 3]>,
    /// Direction de la voiture (fx, fz), gardée quand elle est sur le nez ; elle regarde +z tant qu'elle n'est pas connue.
    direction: [f64; 2],
    contacts: u32,
    choc: Option<f64>,
}

impl Collisions {
    pub fn nouvelles() -> Collisions {
        Collisions { direction: [0.0, 1.0], ..Collisions::default() }
    }

    /// Une nouvelle voiture distante ; rend son identifiant. Elle ne compte qu'une fois
    /// [`mettre_a_jour`](Self::mettre_a_jour) appelé.
    pub fn ajouter(&mut self) -> u32 {
        let id = self.prochain;
        self.prochain += 1;
        self.obstacles.insert(id, Suivi { obstacle: Obstacle::nouveau(0.0, 0.0), direction: [0.0, 1.0], derniere: None, recu: false });
        id
    }

    pub fn retirer(&mut self, id: u32) {
        self.obstacles.remove(&id);
    }

    /// Position, orientation (quaternion x, y, z, w), vitesse (m/s) et rotation autour de la verticale (rad/s) de la voiture
    /// distante `id`. Un saut de plus de 12 m depuis la mise à jour précédente la fait repartir de zéro (sa
    /// réapparition ou une nouvelle manche), comme le jeu. Sans effet pour un identifiant inconnu.
    pub fn mettre_a_jour(&mut self, id: u32, position: [f64; 3], orientation: [f64; 4], vitesse: [f64; 3], rotation_y: f64) {
        let Some(s) = self.obstacles.get_mut(&id) else { return };
        if s.derniere.is_some_and(|d| distance3(position, d) > SAUT_OBSTACLE) {
            s.obstacle = Obstacle::nouveau(vitesse[0], vitesse[2]);
        }
        s.direction = direction_voiture(orientation, s.direction);
        s.obstacle.mettre_a_jour(position[0], position[1], position[2], s.direction[0], s.direction[1], vitesse[0], vitesse[2], rotation_y);
        s.derniere = Some(position);
        s.recu = true;
    }

    /// Nombre de contacts solides trouvés au dernier pas.
    pub fn contacts(&self) -> u32 {
        self.contacts
    }

    /// Volume (0 à 4000) du bruit de choc d'un contact qui a commencé au dernier pas.
    pub fn choc(&self) -> Option<f64> {
        self.choc
    }

    /// Remet à zéro ce qui dépend de la course (réapparition, nouveau départ) ; les obstacles restent.
    pub fn recommencer(&mut self) {
        self.derniere = None;
        self.direction = [0.0, 1.0];
        self.contacts = 0;
        self.choc = None;
    }

    /// Après un pas de la voiture (`etat`) : teste chaque obstacle et, au contact, ajoute la poussée à la vitesse
    /// linéaire (x, z) et à la rotation en y du châssis de `sim`, pour le pas suivant. Rien ne se passe sans obstacle ;
    /// une voiture arrivée n'est plus solide.
    pub fn apres_pas(&mut self, sim: &mut Simulation, etat: &Etat, fini: bool) {
        self.contacts = 0;
        self.choc = None;
        if !self.obstacles.values().any(|s| s.recu) {
            self.derniere = None;
            return;
        }
        let position = etat.position.map(f64::from);
        // une réapparition met la voiture n'importe où, peut-être dans une autre : rien n'est solide tant qu'elle n'en est pas sortie
        if self.derniere.is_none_or(|d| distance3(position, d) > SAUT_VOITURE) {
            for s in self.obstacles.values_mut() {
                s.obstacle.desarmer();
            }
        }
        self.derniere = Some(position);
        if fini {
            return;
        }
        let direction = direction_voiture(etat.rotation.map(f64::from), self.direction);
        self.direction = direction;
        let propre: VoiturePropre = [position[0], position[1], position[2], direction[0], direction[1]];
        for s in self.obstacles.values_mut().filter(|s| s.recu) {
            if s.obstacle.sonder(&propre) != Sonde::Contact {
                continue;
            }
            self.contacts += 1;
            // vitesses du châssis au moment du contact (celles que le miroir de Strox recopie après le pas)
            let corps = sim.corps_mut();
            let reponse = s.obstacle.reponse(
                &propre,
                f64::from(corps.vitesse.x),
                f64::from(corps.vitesse.z),
                f64::from(corps.vitesse_angulaire.y),
                f64::from(corps.masse_inverse),
                f64::from(corps.inertie_inverse_locale.y),
            );
            if let Some(bruit) = reponse.bruit {
                self.choc = Some(bruit);
            }
            if !reponse.pousse {
                continue;
            }
            // la vitesse gagnée s'ajoute en flottants 32 bits, comme le Float32Array du miroir
            corps.vitesse.x = (f64::from(corps.vitesse.x) + reponse.dvx) as f32;
            corps.vitesse.z = (f64::from(corps.vitesse.z) + reponse.dvz) as f32;
            corps.vitesse_angulaire.y = (f64::from(corps.vitesse_angulaire.y) + reponse.rotation) as f32;
        }
    }
}
