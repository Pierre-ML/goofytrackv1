//! La classe Godot `SimulationStrox` : une couche fine sur `strox::Simulation`.

use godot::prelude::*;
use strox::{Commandes, Etat, Simulation};
use strox_course::{PiecePosee, SimulationCourse, fichier::{self, PisteFichier}};

use crate::rendu::{self, BoiteSon};
use crate::sol_plat::{etat_en_octets, simulation_sol_plat};

struct ExtensionStrox;

#[gdextension]
unsafe impl ExtensionLibrary for ExtensionStrox {}

/// Une voiture Strox. Un appel à `pas` avance la simulation d'exactement 1 ms.
#[derive(GodotClass)]
#[class(init, base=RefCounted)]
struct SimulationStrox {
    /// Mode sol plat (`creer_sol_plat`).
    sim: Option<Simulation>,
    /// Mode piste (`charger_piste`) : la simulation de course et le fichier dont elle vient (pour recommencer).
    course: Option<(SimulationCourse, PisteFichier)>,
    etat: Etat,
    /// Dernières commandes jouées (le son en a besoin : frein, marche arrière).
    commandes: Commandes,
    /// La boîte de vitesses du son (elle n'agit pas sur la physique).
    boite: BoiteSon,
    base: Base<RefCounted>,
}

impl SimulationStrox {
    /// La physique de la voiture, en mode piste comme sur le sol plat.
    fn simulation(&self) -> Option<&Simulation> {
        self.course.as_ref().map(|(c, _)| c.simulation()).or(self.sim.as_ref())
    }
}

#[godot_api]
impl SimulationStrox {
    /// Pose une voiture au départ du sol plat (même piste et même pose que les tests de Strox).
    #[func]
    fn creer_sol_plat(&mut self) {
        let sim = simulation_sol_plat();
        self.etat = sim.etat();
        self.sim = Some(sim);
        self.course = None;
        self.commandes = Commandes::default();
        self.boite.recommencer();
    }

    /// Charge un fichier de piste `.piste` (octets du fichier) et pose la voiture sur son départ ; remplace la
    /// simulation en cours. `false` (avec une erreur en console) si le fichier est invalide : rien n'est changé.
    #[func]
    fn charger_piste(&mut self, octets: PackedByteArray) -> bool {
        let fichier = match fichier::lire(octets.as_slice()) {
            Ok(f) => f,
            Err(e) => {
                godot_error!("SimulationStrox.charger_piste : fichier de piste invalide : {e}");
                return false;
            }
        };
        let course = SimulationCourse::depuis_fichier(&fichier);
        self.etat = course.etat();
        self.course = Some((course, fichier));
        self.sim = None;
        self.commandes = Commandes::default();
        self.boite.recommencer();
        true
    }

    /// Nom de la piste chargée (vide en mode sol plat).
    #[func]
    fn nom_piste(&self) -> GString {
        self.course.as_ref().map_or_else(GString::new, |(_, f)| GString::from(f.nom.as_str()))
    }

    /// Clé de la piste chargée (vide en mode sol plat).
    #[func]
    fn cle_piste(&self) -> GString {
        self.course.as_ref().map_or_else(GString::new, |(_, f)| GString::from(f.cle.as_str()))
    }

    /// Environnement du terrain de la piste chargée : `ete`, `hiver` ou `desert` (pistes officielles) ; vide pour un
    /// circuit qui a son propre décor, pour une piste d'une ancienne version du format et sur le sol plat.
    #[func]
    fn environnement_piste(&self) -> GString {
        self.course.as_ref().map_or_else(GString::new, |(_, f)| GString::from(f.environnement.as_str()))
    }

    /// Index du prochain point de passage à franchir, c'est-à-dire le nombre de points franchis (0 sur le sol plat).
    #[func]
    fn prochain_point(&self) -> i64 {
        self.course.as_ref().map_or(0, |(c, _)| i64::from(c.prochain_point()))
    }

    /// Nombre de points de passage de la piste (0 sur le sol plat).
    #[func]
    fn nombre_points(&self) -> i64 {
        self.course.as_ref().map_or(0, |(c, _)| i64::from(c.course().nombre_points))
    }

    /// Pas auquel la ligne d'arrivée a été franchie ; -1 si la course n'est pas finie (ou sur le sol plat).
    #[func]
    fn pas_arrivee(&self) -> i64 {
        self.course.as_ref().and_then(|(c, _)| c.pas_arrivee()).map_or(-1, i64::from)
    }

    /// Les pièces à afficher, une par pièce posée dont le type a un maillage d'affichage : des `Dictionary`
    /// `{affichage: String ("circuits/<cle>/<cle>.glb#<Maillage>"), position: Vector3, rotation: Quaternion}`,
    /// position et rotation exactement comme la pose physique (tuile × 5 m, l'une des 24 orientations).
    #[func]
    fn pieces_affichage(&self) -> VarArray {
        let mut resultat = VarArray::new();
        let Some((_, fichier)) = self.course.as_ref() else { return resultat };
        for p in &fichier.pieces {
            let Some(type_) = fichier.types.iter().find(|t| t.id == p.id) else { continue };
            if type_.affichage.is_empty() {
                continue;
            }
            let posee = PiecePosee { id: 0, tuile: [p.x, p.y, p.z], rotation: p.rotation, axe: p.axe, ordre: -1 };
            let (pos, q) = (posee.position(), posee.orientation());
            let entree = vdict! {
                "affichage" => &GString::from(type_.affichage.as_str()),
                "position" => Vector3::new(pos[0], pos[1], pos[2]),
                "rotation" => Quaternion::new(q[0], q[1], q[2], q[3]),
            };
            resultat.push(&entree.to_variant());
        }
        resultat
    }

    /// Remet la voiture au départ, compteur de pas à 0, comme une nouvelle simulation (la boîte du son aussi). En
    /// mode piste, la course repart de zéro (points de passage, arrivée).
    #[func]
    fn recommencer(&mut self) {
        if let Some((course, fichier)) = self.course.as_mut() {
            *course = SimulationCourse::depuis_fichier(fichier);
            self.etat = course.etat();
        } else if let Some(sim) = self.sim.as_mut() {
            sim.recommencer();
            self.etat = sim.etat();
        }
        self.commandes = Commandes::default();
        self.boite.recommencer();
    }

    /// Avance d'un pas de 1 ms avec ces commandes. Sans effet si aucune voiture n'a été créée. En mode piste,
    /// `reset` ramène la voiture au dernier point de passage franchi.
    #[func]
    fn pas(&mut self, haut: bool, droite: bool, bas: bool, gauche: bool, reset: bool) {
        let commandes = Commandes { haut, droite, bas, gauche, reset };
        if let Some((course, _)) = self.course.as_mut() {
            self.commandes = commandes;
            self.etat = course.pas(commandes);
        } else if let Some(sim) = self.sim.as_mut() {
            self.commandes = commandes;
            self.etat = sim.pas(commandes);
        }
    }

    /// Position monde du centre de la roue `i` (0, 1 avant, 2, 3 arrière) après le dernier pas. `Vector3.ZERO` si
    /// `i` n'est pas entre 0 et 3 ou sans voiture.
    #[func]
    fn roue_position(&self, i: i64) -> Vector3 {
        let p = self.simulation().zip(indice(i)).and_then(|(sim, i)| rendu::roue_position(sim, i)).unwrap_or([0.0; 3]);
        Vector3::new(p[0], p[1], p[2])
    }

    /// Orientation monde de la roue `i` après le dernier pas, braquage et rotation compris : l'axe de la roue est
    /// l'axe X local du nœud (voir le README). `Quaternion.IDENTITY` si `i` est hors de 0..3 ou sans voiture.
    #[func]
    fn roue_rotation(&self, i: i64) -> Quaternion {
        let q = self.simulation().zip(indice(i)).and_then(|(sim, i)| rendu::roue_rotation(sim, i)).unwrap_or([0.0, 0.0, 0.0, 1.0]);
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
        let sim = self.course.as_ref().map(|(c, _)| c.simulation()).or(self.sim.as_ref());
        let son = match sim {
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
