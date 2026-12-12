// Strox, moteur physique de GoofyTrack.
// Copyright (c) 2026 Pierre Mouilleseaux Lhuillier (Shyn), développeur principal.
// Libre d'utilisation et de modification, à condition de citer le développeur principal : voir strox/LICENSE
// (et strox/AUTRES-LICENCES.md pour le code de Bullet et de musl porté ici).

//! Les systèmes du mod de GoofyTrack autour de chaque pas de Strox, sans aucune interface : sable et herbe,
//! endurance, collisions entre voitures et boîte de vitesses, tous par `goofy-logic` (`goofy_logic::natif`).
//!
//! [`SimulationJeu`] enveloppe [`SimulationCourse`] et joue, à chaque pas de 1 ms, dans le même ordre que le jeu
//! actuel (`worker.rs` de `goofy-build` : filtres, pas, collisions, sable, endurance) :
//!
//! 1. le filtre du sable ([`sable`], d'après la surface relue au pas précédent, le compteur de pas et la vitesse) ;
//! 2. le filtre de l'endurance, s'il est activé ([`endurance`], limites calculées après le pas précédent) ; sa
//!    sortie est celle du sable. `reset` n'est jamais touché ;
//! 3. le pas de [`SimulationCourse`] (réapparition, physique, compteur, détecteurs) ;
//! 4. les collisions avec les obstacles ([`collisions`]) : la réponse s'ajoute à la vitesse du châssis pour le pas
//!    suivant (le miroir du châssis de `strox.js`) ;
//! 5. la surface sous la voiture et sa vitesse (sable) ;
//! 6. la vitesse du filtre puis, comme la page à chaque image, carburant, usure, stands et limites (endurance) ;
//! 7. la boîte de vitesses (son, rapport, voyants), à l'horloge de la course (`pas / 1000` s) : affichage et son
//!    seulement, elle ne touche jamais à la physique.
//!
//! Les commandes données à [`SimulationJeu::pas`] sont les commandes **brutes** du pilote : ce sont celles qu'un
//! replay enregistre, et le rejeu repasse par les mêmes filtres. Sans sable, sans endurance et sans obstacle, les
//! pas sont identiques au bit près à ceux de [`SimulationCourse`].
//!
//! Écarts avec le jeu, voulus : le carburant, l'usure et les stands avancent à chaque pas de 1 ms (la page les
//! avance à chaque image), et leur temps est celui de la course (pas de `performance.now()`). Les collisions du
//! jeu ne touchent pas les replays et les fantômes (`userControls == null`) : ici elles ne dépendent que des
//! obstacles que l'appelant a ajoutés, il n'en met donc pas pour un rejeu.

pub mod collisions;
pub mod endurance;
pub mod sable;

use goofy_logic::natif::{BoiteDeVitesses, SonMoteur};
use strox::{Commandes, Etat, Simulation};
use strox_course::fichier::PisteFichier;
use strox_course::{Course, SimulationCourse};

pub use endurance::{DonneesStands, EtatEndurance, Stands, ZoneStands};
pub use goofy_logic::natif::Surface;

use collisions::Collisions;
use endurance::EnduranceJeu;
use sable::SableJeu;

/// Pas de la simulation, en secondes : l'horloge de la boîte vaut `pas × PAS_S`.
pub const PAS_S: f64 = 0.001;

/// Les numéros de carrosserie de la boîte de vitesses du jeu (`BODY_GEARS`) : 3 la Laguna GT, 4 la Calibra, 0 les F1.
pub const CARROSSERIE_F1: i32 = 0;
pub const CARROSSERIE_LAGUNA: i32 = 3;
pub const CARROSSERIE_CALIBRA: i32 = 4;

/// Une voiture sur sa piste avec les systèmes du mod.
pub struct SimulationJeu {
    course: SimulationCourse,
    sable: Option<SableJeu>,
    endurance: Option<EnduranceJeu>,
    /// Réglages demandés (jauges valides, rythme), pour refaire l'endurance au redémarrage.
    reglage_endurance: Option<([f64; 3], f64)>,
    stands: Option<Stands>,
    collisions: Collisions,
    boite: BoiteDeVitesses,
    carrosserie: i32,
    en_marche: bool,
    son: SonMoteur,
    etat: Etat,
}

impl SimulationJeu {
    /// La voiture sur le départ de la piste d'un fichier. Le sable vient des types de pièce du fichier ; l'endurance
    /// est désactivée, il n'y a ni stands ni obstacle.
    pub fn depuis_fichier(piste: &PisteFichier) -> SimulationJeu {
        let course = SimulationCourse::depuis_fichier(piste);
        let etat = course.etat();
        SimulationJeu {
            course,
            sable: SableJeu::depuis_fichier(piste),
            endurance: None,
            reglage_endurance: None,
            stands: None,
            collisions: Collisions::nouvelles(),
            boite: BoiteDeVitesses::nouvelle(CARROSSERIE_F1),
            carrosserie: CARROSSERIE_F1,
            en_marche: true,
            son: SON_AU_REPOS,
            etat,
        }
    }

    /// Remet la voiture au départ (la course repart de zéro) en gardant ce qui a été réglé : endurance (réservoir
    /// plein, pneus neufs), stands, obstacles, carrosserie. `piste` est le fichier dont la simulation vient.
    pub fn recommencer(&mut self, piste: &PisteFichier) {
        self.course = SimulationCourse::depuis_fichier(piste);
        self.etat = self.course.etat();
        self.sable = SableJeu::depuis_fichier(piste);
        self.endurance = self.reglage_endurance.map(|(j, rythme)| nouvelle_endurance(j, rythme));
        self.collisions.recommencer();
        self.boite = BoiteDeVitesses::nouvelle(self.carrosserie);
        self.son = SON_AU_REPOS;
    }

    // ------------------------------------------------------------ le pas

    /// Un pas de 1 ms avec les commandes **brutes** du pilote (à enregistrer telles quelles pour un replay). Voir le module
    /// pour l'ordre des opérations. Rend l'état de la physique.
    pub fn pas(&mut self, brutes: Commandes) -> Etat {
        let frames = self.course.frames();
        let mut commandes = brutes;
        if let Some(s) = &self.sable {
            commandes = s.filtrer(commandes, frames);
        }
        if let Some(e) = &self.endurance {
            commandes = e.filtrer(commandes, frames);
        }
        let etat = self.course.pas(commandes);
        let fini = self.course.pas_arrivee().is_some();
        self.collisions.apres_pas(self.course.simulation_mut(), &etat, fini);
        if let Some(s) = &mut self.sable {
            s.apres_pas(&etat, fini);
        }
        if self.endurance.is_some() {
            let zone = self.zone_stands(&etat);
            if let Some(e) = &mut self.endurance {
                e.apres_pas(brutes, &etat, zone);
            }
        }
        self.avancer_boite(&etat, brutes, fini);
        self.etat = etat.clone();
        etat
    }

    /// La boîte de vitesses après le pas, avec les entrées du jeu (`ApexGearbox.engine`) : le moteur tire (une roue
    /// motrice a une force non nulle), frein pris avec les feux stop, marche arrière (« bas » sans feux stop avec le moteur
    /// qui tire), une roue au sol, voiture en course (partie et pas arrivée). `commandes` : celles du pilote (brutes), comme la page les donne à la boîte.
    fn avancer_boite(&mut self, etat: &Etat, commandes: Commandes, fini: bool) {
        let accelere = self.course.simulation().vehicule().roues.iter().any(|r| r.r.motrice && r.force_moteur != 0.0);
        let freine = commandes.bas && etat.feu_stop;
        let marche_arriere = commandes.bas && !etat.feu_stop && accelere;
        let au_sol = etat.contacts.iter().any(|c| *c);
        self.son = self.boite.moteur(
            f64::from(etat.vitesse_kmh),
            accelere,
            freine,
            marche_arriere,
            au_sol,
            self.en_marche && !fini,
            f64::from(etat.pas) * PAS_S,
        );
    }

    fn zone_stands(&self, etat: &Etat) -> Option<ZoneStands> {
        let stands = self.stands.as_ref()?;
        let origine = self.sable.as_ref().map_or([0.0; 3], SableJeu::origine);
        stands.zone(etat.position.map(f64::from), origine)
    }

    // ------------------------------------------------------------ la course

    /// Dernier état de la physique.
    pub fn etat(&self) -> &Etat {
        &self.etat
    }

    /// La simulation de course enveloppée (lecture seule : on n'avance qu'avec [`pas`](Self::pas)).
    pub fn base(&self) -> &SimulationCourse {
        &self.course
    }

    /// Nombre de pas joués.
    pub fn frames(&self) -> u32 {
        self.course.frames()
    }

    pub fn simulation(&self) -> &Simulation {
        self.course.simulation()
    }

    pub fn course(&self) -> &Course {
        self.course.course()
    }

    pub fn prochain_point(&self) -> u16 {
        self.course.prochain_point()
    }

    pub fn pas_arrivee(&self) -> Option<u32> {
        self.course.pas_arrivee()
    }

    pub fn passages(&self) -> &[u32] {
        self.course.passages()
    }

    // ------------------------------------------------------------ sable

    /// Ce sur quoi roule la voiture au dernier pas : route, sable ou herbe (la route sans sable sur la piste).
    pub fn surface(&self) -> Surface {
        self.sable.as_ref().map_or(Surface::Route, SableJeu::surface)
    }

    /// La piste a-t-elle des bacs à graviers ou de l'herbe ?
    pub fn a_du_sable(&self) -> bool {
        self.sable.is_some()
    }

    // ------------------------------------------------------------ boîte de vitesses

    /// Règle les rapports de la carrosserie (voir `CARROSSERIE_*` ; toute autre valeur : les F1). La boîte repart du point mort.
    pub fn definir_carrosserie(&mut self, carrosserie: i32) {
        self.carrosserie = carrosserie;
        self.boite = BoiteDeVitesses::nouvelle(carrosserie);
        self.son = SON_AU_REPOS;
    }

    /// Le moteur est-il en marche ? Le jeu ne le donne qu'à une voiture partie ; une voiture arrivée est toujours au ralenti.
    pub fn definir_en_marche(&mut self, en_marche: bool) {
        self.en_marche = en_marche;
    }

    /// Le son du moteur au dernier pas.
    pub fn son(&self) -> SonMoteur {
        self.son
    }

    /// Rapport engagé : 0 point mort, -1 marche arrière, 1 et plus les rapports.
    pub fn rapport(&self) -> i32 {
        self.boite.rapport() as i32
    }

    /// Voyants du compte-tours allumés, de 0 à 12.
    pub fn voyants(&self) -> i32 {
        self.boite.voyants() as i32
    }

    /// Régime lissé : 1 au point de passage du rapport supérieur.
    pub fn regime(&self) -> f64 {
        self.boite.regime()
    }

    // ------------------------------------------------------------ endurance

    /// Active l'endurance : réservoir plein, pneus neufs. Les trois jauges sont celles du jeu (points entiers de 0 à 10,
    /// 15 en tout, 5 chacune pour l'équilibré ; les autres valeurs sont ramenées à des jauges valides comme le jeu le
    /// fait) ; `rythme` : 1 pour la course de référence de 15 minutes, `15 / minutes` pour une course plus courte.
    pub fn activer_endurance(&mut self, reservoir: f64, moteur: f64, pneus: f64, rythme: f64) {
        let jauges = endurance::jauges_valides(reservoir, moteur, pneus);
        let rythme = if rythme.is_finite() && rythme > 0.0 { rythme } else { 1.0 };
        self.reglage_endurance = Some((jauges, rythme));
        self.endurance = Some(nouvelle_endurance(jauges, rythme));
    }

    pub fn desactiver_endurance(&mut self) {
        self.endurance = None;
        self.reglage_endurance = None;
    }

    /// L'état de l'endurance, `None` quand elle n'est pas activée.
    pub fn etat_endurance(&self) -> Option<EtatEndurance> {
        self.endurance.as_ref().map(EnduranceJeu::etat)
    }

    /// Les jauges valides (réservoir, moteur, pneus) de l'endurance activée.
    pub fn jauges_endurance(&self) -> Option<[f64; 3]> {
        self.reglage_endurance.map(|(j, _)| j)
    }

    /// Les stands du circuit (`None` : pas de stands). Ces données viennent du JSON du circuit, pas du fichier `.piste` :
    /// sans elles la voiture n'est jamais aux stands (pas de plein, pas de pneus neufs, pas de limite de vitesse).
    pub fn definir_stands(&mut self, stands: Option<Stands>) {
        self.stands = stands;
    }

    // ------------------------------------------------------------ obstacles

    /// Ajoute une voiture distante ; rend son identifiant. Elle n'est solide qu'après sa première mise à jour.
    pub fn ajouter_obstacle(&mut self) -> u32 {
        self.collisions.ajouter()
    }

    /// Voir [`Collisions::mettre_a_jour`] : position, orientation (x, y, z, w), vitesse (m/s) et rotation en y (rad/s).
    pub fn mettre_a_jour_obstacle(&mut self, id: u32, position: [f64; 3], orientation: [f64; 4], vitesse: [f64; 3], rotation_y: f64) {
        self.collisions.mettre_a_jour(id, position, orientation, vitesse, rotation_y);
    }

    pub fn retirer_obstacle(&mut self, id: u32) {
        self.collisions.retirer(id);
    }

    /// Nombre de contacts solides au dernier pas.
    pub fn contacts(&self) -> u32 {
        self.collisions.contacts()
    }

    /// Volume (0 à 4000) du bruit de choc d'un contact commencé au dernier pas.
    pub fn choc(&self) -> Option<f64> {
        self.collisions.choc()
    }
}

/// La boîte au ralenti, muette.
const SON_AU_REPOS: SonMoteur = SonMoteur { hauteur: 0.7, gain: 0.0, coupure: false };

fn nouvelle_endurance(jauges: [f64; 3], rythme: f64) -> EnduranceJeu {
    EnduranceJeu::nouvelle(goofy_logic::natif::ReglagesEndurance::depuis_jauges(jauges[0], jauges[1], jauges[2]), rythme)
}

#[cfg(test)]
mod tests;
