//! La classe Godot `SimulationStrox` : une couche fine sur `strox::Simulation`.

use godot::prelude::*;
use strox::{Commandes, Etat, Simulation};

use crate::rendu::{self, BoiteSon};
use crate::sol_plat::{etat_en_octets, simulation_sol_plat};

struct ExtensionStrox;

#[gdextension]
unsafe impl ExtensionLibrary for ExtensionStrox {}

/// Une voiture Strox. Un appel à `pas` avance la simulation d'exactement 1 ms.
#[derive(GodotClass)]
#[class(init, base=RefCounted)]
struct SimulationStrox {
    sim: Option<Simulation>,
    etat: Etat,
    /// Dernières commandes jouées (le son en a besoin : frein, marche arrière).
    commandes: Commandes,
    /// La boîte de vitesses du son (elle n'agit pas sur la physique).
    boite: BoiteSon,
    base: Base<RefCounted>,
}

#[godot_api]
impl SimulationStrox {
    /// Pose une voiture au départ du sol plat (même piste et même pose que les tests de Strox).
    #[func]
    fn creer_sol_plat(&mut self) {
        let sim = simulation_sol_plat();
        self.etat = sim.etat();
        self.sim = Some(sim);
        self.commandes = Commandes::default();
        self.boite.recommencer();
    }

    /// Remet la voiture au départ, compteur de pas à 0, comme une nouvelle simulation (la boîte du son aussi).
    #[func]
    fn recommencer(&mut self) {
        if let Some(sim) = self.sim.as_mut() {
            sim.recommencer();
            self.etat = sim.etat();
        }
        self.commandes = Commandes::default();
        self.boite.recommencer();
    }

    /// Avance d'un pas de 1 ms avec ces commandes. Sans effet si aucune voiture n'a été créée.
    #[func]
    fn pas(&mut self, haut: bool, droite: bool, bas: bool, gauche: bool, reset: bool) {
        if let Some(sim) = self.sim.as_mut() {
            self.commandes = Commandes { haut, droite, bas, gauche, reset };
            self.etat = sim.pas(self.commandes);
        }
    }

    /// Position monde du centre de la roue `i` (0, 1 avant, 2, 3 arrière) après le dernier pas. `Vector3.ZERO` si
    /// `i` n'est pas entre 0 et 3 ou sans voiture.
    #[func]
    fn roue_position(&self, i: i64) -> Vector3 {
        let p = self.sim.as_ref().zip(indice(i)).and_then(|(sim, i)| rendu::roue_position(sim, i)).unwrap_or([0.0; 3]);
        Vector3::new(p[0], p[1], p[2])
    }

    /// Orientation monde de la roue `i` après le dernier pas, braquage et rotation compris : l'axe de la roue est
    /// l'axe X local du nœud (voir le README). `Quaternion.IDENTITY` si `i` est hors de 0..3 ou sans voiture.
    #[func]
    fn roue_rotation(&self, i: i64) -> Quaternion {
        let q = self.sim.as_ref().zip(indice(i)).and_then(|(sim, i)| rendu::roue_rotation(sim, i)).unwrap_or([0.0, 0.0, 0.0, 1.0]);
        Quaternion::new(q[0], q[1], q[2], q[3])
    }

    /// La roue `i` touche-t-elle le sol (au dernier pas) ?
    #[func]
    fn roue_contact(&self, i: i64) -> bool {
        indice(i).is_some_and(|i| self.etat.contacts[i])
    }

    /// Angle de braquage des roues avant, en radians, positif à gauche.
    #[func]
    fn braquage(&self) -> f32 {
        self.etat.braquage
    }

    /// Feux stop allumés : « bas » freine (et ne fait pas reculer) à ce pas.
    #[func]
    fn feu_stop(&self) -> bool {
        self.etat.feu_stop
    }

    /// Règle la boîte de vitesses et le son de la carrosserie : `r26` (défaut), `mp4_7a`, `laguna`, `calibra`.
    #[func]
    fn definir_carrosserie(&mut self, nom: GString) {
        if !self.boite.definir_carrosserie(&nom.to_string()) {
            godot_warn!("SimulationStrox.definir_carrosserie : carrosserie inconnue « {nom} », rien de changé");
        }
    }

    /// Le moteur est-il en marche ? (le jeu ne donne le moteur qu'à une voiture partie et pas arrivée ; vrai par
    /// défaut). Hors marche, la boîte retombe au point mort sous 5 km/h.
    #[func]
    fn definir_moteur_en_marche(&mut self, en_marche: bool) {
        self.boite.definir_en_marche(en_marche);
    }

    /// Le son du moteur, avancé au temps `numero_pas × 0,001 s` (à appeler une fois par image) : `hauteur` (facteur
    /// de pitch), `volume` (gain linéaire), `coupure` (allumage coupé), `rapport` (0 point mort, -1 marche arrière),
    /// `voyants` (compte-tours, sur 12). Sans voiture : moteur muet au ralenti.
    #[func]
    fn moteur_son(&mut self) -> VarDictionary {
        let son = match self.sim.as_ref() {
            Some(sim) => self.boite.son(sim, &self.etat, self.commandes),
            None => rendu::Son::AU_REPOS,
        };
        vdict! {
            "hauteur" => son.hauteur,
            "volume" => son.volume,
            "coupure" => son.coupure,
            "rapport" => i64::from(son.rapport),
            "voyants" => i64::from(son.voyants),
        }
    }

    /// Position du centre de masse (repère Godot : y vers le haut).
    #[func]
    fn position(&self) -> Vector3 {
        let p = self.etat.position;
        Vector3::new(p[0], p[1], p[2])
    }

    /// Orientation de la caisse.
    #[func]
    fn rotation(&self) -> Quaternion {
        let r = self.etat.rotation;
        Quaternion::new(r[0], r[1], r[2], r[3])
    }

    #[func]
    fn vitesse_kmh(&self) -> f32 {
        self.etat.vitesse_kmh
    }

    /// Nombre de pas joués depuis la création.
    #[func]
    fn numero_pas(&self) -> i64 {
        i64::from(self.etat.pas)
    }

    /// Tous les champs de l'état, bit à bit, en little-endian (voir `sol_plat::etat_en_octets`).
    #[func]
    fn etat_octets(&self) -> PackedByteArray {
        PackedByteArray::from(etat_en_octets(&self.etat).as_slice())
    }
}

/// Un indice de roue de Godot (entier) en indice valide 0..4.
fn indice(i: i64) -> Option<usize> {
    usize::try_from(i).ok().filter(|i| *i < rendu::NOMBRE_ROUES)
}
