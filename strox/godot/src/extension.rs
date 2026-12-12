//! La classe Godot `SimulationStrox` : une couche fine sur `strox::Simulation`.

use godot::prelude::*;
use strox::{Commandes, Etat, Simulation};
use strox_course::{PiecePosee, SimulationCourse, fichier::{self, PisteFichier}, replay::{self, Replay}};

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
    /// Empreinte (`replay::empreinte`) du fichier `.piste` chargé.
    empreinte: u64,
    /// Les commandes de chaque pas joué depuis le départ en mode piste (`pas`, `pas_replay`).
    enregistrement: Vec<Commandes>,
    /// Le replay armé par `jouer_replay`.
    lecture: Option<Replay>,
    base: Base<RefCounted>,
}

impl SimulationStrox {
    /// Remet la course au départ et vide l'enregistrement (le replay armé reste).
    fn remettre_au_depart(&mut self) {
        if let Some((course, fichier)) = self.course.as_mut() {
            *course = SimulationCourse::depuis_fichier(fichier);
            self.etat = course.etat();
        } else if let Some(sim) = self.sim.as_mut() {
            sim.recommencer();
            self.etat = sim.etat();
        }
        self.enregistrement.clear();
        self.commandes = Commandes::default();
        self.boite.recommencer();
    }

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
        self.enregistrement.clear();
        self.lecture = None;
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
        self.empreinte = replay::empreinte(octets.as_slice());
        self.enregistrement.clear();
        self.lecture = None;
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
        self.remettre_au_depart();
    }

    /// Avance d'un pas de 1 ms avec ces commandes. Sans effet si aucune voiture n'a été créée. En mode piste,
    /// `reset` ramène la voiture au dernier point de passage franchi.
    #[func]
    fn pas(&mut self, haut: bool, droite: bool, bas: bool, gauche: bool, reset: bool) {
        let commandes = Commandes { haut, droite, bas, gauche, reset };
        if let Some((course, _)) = self.course.as_mut() {
            self.commandes = commandes;
            self.etat = course.pas(commandes);
            self.enregistrement.push(commandes);
        } else if let Some(sim) = self.sim.as_mut() {
            self.commandes = commandes;
            self.etat = sim.pas(commandes);
        }
    }

    /// Pour chaque point de passage franchi, dans l'ordre, le numéro de pas (compteur après le pas) où il l'a été,
    /// sans l'arrivée. Vide sur le sol plat.
    #[func]
    fn passages(&self) -> PackedInt32Array {
        let p: Vec<i32> = self.course.as_ref().map_or_else(Vec::new, |(c, _)| c.passages().iter().map(|&p| p as i32).collect());
        PackedInt32Array::from(p.as_slice())
    }

    /// Le replay de la course en cours (format `GTRP`, voir `strox_course::replay`) : clé et empreinte de la piste
    /// chargée, commandes de chaque pas joué depuis le départ, pas d'arrivée, passages. Vide sur le sol plat.
    #[func]
    fn replay_octets(&self) -> PackedByteArray {
        let Some((course, fichier)) = self.course.as_ref() else { return PackedByteArray::new() };
        let replay = Replay {
            cle_piste: fichier.cle.clone(),
            empreinte_piste: self.empreinte,
            commandes: self.enregistrement.clone(),
            pas_arrivee: course.pas_arrivee(),
            passages: course.passages().to_vec(),
        };
        PackedByteArray::from(replay.en_octets().as_slice())
    }

    /// Empreinte (FNV-1a 64 bits des octets du `.piste` chargé), un `int` qui garde les bits du `u64`. 0 sur le sol plat.
    #[func]
    fn empreinte_piste(&self) -> i64 {
        if self.course.is_some() { self.empreinte as i64 } else { 0 }
    }

    /// Arme un replay : vérifie le format puis que la clé et l'empreinte sont celles de la piste chargée (sinon
    /// erreur en console et `false`, rien de changé), remet la course au départ et prépare la lecture par `pas_replay`.
    #[func]
    fn jouer_replay(&mut self, octets: PackedByteArray) -> bool {
        let Some((_, fichier)) = self.course.as_ref() else {
            godot_error!("SimulationStrox.jouer_replay : aucune piste chargée");
            return false;
        };
        let replay = match Replay::depuis_octets(octets.as_slice()) {
            Ok(r) => r,
            Err(e) => {
                godot_error!("SimulationStrox.jouer_replay : replay invalide : {e}");
                return false;
            }
        };
        if replay.cle_piste != fichier.cle || replay.empreinte_piste != self.empreinte {
            godot_error!(
                "SimulationStrox.jouer_replay : le replay est d'une autre piste (replay « {} », piste chargée « {} », ou fichier de piste différent)",
                replay.cle_piste,
                fichier.cle
            );
            return false;
        }
        self.remettre_au_depart();
        self.lecture = Some(replay);
        true
    }

    /// Joue un pas avec les commandes du replay armé (enregistré comme `pas`). `false`, sans avancer, quand le replay
    /// est épuisé ou qu'aucun n'est armé.
    #[func]
    fn pas_replay(&mut self) -> bool {
        let Some(c) = self.lecture.as_ref().and_then(|r| r.commandes.get(self.enregistrement.len())).copied() else { return false };
        self.pas(c.haut, c.droite, c.bas, c.gauche, c.reset);
        true
    }

    /// Infos d'un replay sans l'armer : `{valide: bool, cle_piste: String, empreinte: int, nombre_pas: int,
    /// pas_arrivee: int (-1 si aucune), passages: PackedInt32Array}`. Un replay invalide donne `valide = false` et des
    /// valeurs vides.
    #[func]
    fn replay_infos(&self, octets: PackedByteArray) -> VarDictionary {
        match Replay::depuis_octets(octets.as_slice()) {
            Ok(r) => {
                let passages: Vec<i32> = r.passages.iter().map(|&p| p as i32).collect();
                vdict! {
                    "valide" => true,
                    "cle_piste" => &GString::from(r.cle_piste.as_str()),
                    "empreinte" => r.empreinte_piste as i64,
                    "nombre_pas" => r.commandes.len() as i64,
                    "pas_arrivee" => r.pas_arrivee.map_or(-1, i64::from),
                    "passages" => &PackedInt32Array::from(passages.as_slice()),
                }
            }
            Err(_) => vdict! {
                "valide" => false,
                "cle_piste" => &GString::new(),
                "empreinte" => 0i64,
                "nombre_pas" => 0i64,
                "pas_arrivee" => -1i64,
                "passages" => &PackedInt32Array::new(),
            },
        }
    }

    /// L'octet de commandes du pas `pas` (0 est le premier) du replay armé, pour afficher les touches : bits 1 haut,
    /// 2 droite, 4 bas, 8 gauche, 16 reset. -1 hors bornes ou sans replay armé.
    #[func]
    fn commandes_replay(&self, pas: i64) -> i64 {
        let Some(r) = self.lecture.as_ref() else { return -1 };
        usize::try_from(pas).ok().and_then(|i| r.commandes.get(i)).map_or(-1, |&c| i64::from(replay::commandes_en_octet(c)))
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
