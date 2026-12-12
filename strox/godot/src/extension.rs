//! La classe Godot `SimulationStrox` : une couche fine sur `strox::Simulation`.

use godot::prelude::*;
use strox::{Commandes, Etat, Simulation};
use strox_course::{PiecePosee, fichier::{self, PisteFichier}, replay::{self, Replay}};
use strox_systemes::{DonneesStands, SimulationJeu, Stands, Surface};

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
    /// Mode piste (`charger_piste`) : la simulation de course avec les systèmes du mod (sable, endurance, collisions,
    /// boîte de vitesses) et le fichier dont elle vient (pour recommencer).
    course: Option<(SimulationJeu, PisteFichier)>,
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
    /// Numéro de carrosserie de la boîte du mode piste (0 les F1, 3 la Laguna GT, 4 la Calibra), gardé d'une piste à l'autre.
    carrosserie: i32,
    /// Vrai quand `definir_moteur_en_marche(false)` a été demandé (le moteur est en marche par défaut).
    moteur_arrete: bool,
    /// Rythme de l'endurance (`definir_duree_endurance`), 0 tant qu'il n'a pas été réglé : celui de 15 minutes.
    rythme: f64,
    /// Dernier son rendu par `moteur_son` en mode sol plat (pour `rapport` et `voyants`).
    dernier_son: Option<rendu::Son>,
    base: Base<RefCounted>,
}

impl SimulationStrox {
    /// Remet la course au départ et vide l'enregistrement (le replay armé reste).
    fn remettre_au_depart(&mut self) {
        if let Some((jeu, fichier)) = self.course.as_mut() {
            jeu.recommencer(fichier);
            self.etat = jeu.etat().clone();
        } else if let Some(sim) = self.sim.as_mut() {
            sim.recommencer();
            self.etat = sim.etat();
        }
        self.enregistrement.clear();
        self.commandes = Commandes::default();
        self.boite.recommencer();
        self.dernier_son = None;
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
        self.dernier_son = None;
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
        let mut jeu = SimulationJeu::depuis_fichier(&fichier);
        jeu.definir_carrosserie(self.carrosserie);
        jeu.definir_en_marche(!self.moteur_arrete);
        self.etat = jeu.etat().clone();
        self.course = Some((jeu, fichier));
        self.empreinte = replay::empreinte(octets.as_slice());
        self.enregistrement.clear();
        self.lecture = None;
        self.sim = None;
        self.commandes = Commandes::default();
        self.boite.recommencer();
        self.dernier_son = None;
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
        if let Some((jeu, _)) = self.course.as_mut() {
            self.commandes = commandes;
            // les commandes brutes : sable et endurance les filtrent dans `SimulationJeu`, le replay garde les brutes
            self.etat = jeu.pas(commandes);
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
        let nom = nom.to_string();
        if !self.boite.definir_carrosserie(&nom) {
            godot_warn!("SimulationStrox.definir_carrosserie : carrosserie inconnue « {nom} », rien de changé");
            return;
        }
        self.carrosserie = rendu::table_de_rapports(&nom).map_or(0, |t| t as i32);
        if let Some((jeu, _)) = self.course.as_mut() {
            jeu.definir_carrosserie(self.carrosserie);
        }
    }

    /// Le moteur est-il en marche ? (le jeu ne donne le moteur qu'à une voiture partie et pas arrivée ; vrai par
    /// défaut). Hors marche, la boîte retombe au point mort sous 5 km/h.
    #[func]
    fn definir_moteur_en_marche(&mut self, en_marche: bool) {
        self.boite.definir_en_marche(en_marche);
        self.moteur_arrete = !en_marche;
        if let Some((jeu, _)) = self.course.as_mut() {
            jeu.definir_en_marche(en_marche);
        }
    }

    /// Le son du moteur, avancé au temps `numero_pas × 0,001 s` (à appeler une fois par image) : `hauteur` (facteur
    /// de pitch), `volume` (gain linéaire), `coupure` (allumage coupé), `rapport` (0 point mort, -1 marche arrière),
    /// `voyants` (compte-tours, sur 12). Sans voiture : moteur muet au ralenti.
    #[func]
    fn moteur_son(&mut self) -> VarDictionary {
        let son = if let Some((jeu, _)) = self.course.as_ref() {
            // mode piste : la boîte avance à chaque pas dans `SimulationJeu`, on lit son dernier état
            let s = jeu.son();
            rendu::Son { hauteur: s.hauteur as f32, volume: s.gain as f32, coupure: s.coupure, rapport: jeu.rapport(), voyants: jeu.voyants() }
        } else {
            match self.sim.as_ref() {
                Some(sim) => self.boite.son(sim, &self.etat, self.commandes),
                None => rendu::Son::AU_REPOS,
            }
        };
        self.dernier_son = Some(son);
        vdict! {
            "hauteur" => son.hauteur,
            "volume" => son.volume,
            "coupure" => son.coupure,
            "rapport" => i64::from(son.rapport),
            "voyants" => i64::from(son.voyants),
        }
    }

    /// Sur quoi roule la voiture au dernier pas : `"route"`, `"sable"` (bac à graviers) ou `"herbe"` (bord herbeux). Le
    /// sable vient des données de la piste (circuits du mod qui en ont, Forest Speedway) ; toujours `"route"` ailleurs et
    /// sur le sol plat. Sur le sable et l'herbe, l'accélérateur ne passe que sur une part des pas et les freins accrochent
    /// sur d'autres (filtre d'`apex-sand.js`) : le jeu l'applique tout seul, `pas` reçoit toujours les commandes brutes.
    #[func]
    fn surface(&self) -> GString {
        let surface = self.course.as_ref().map_or(Surface::Route, |(c, _)| c.surface());
        GString::from(match surface {
            Surface::Route => "route",
            Surface::Sable => "sable",
            Surface::Herbe => "herbe",
        })
    }

    /// Rapport engagé de la boîte au dernier pas : 0 point mort, -1 marche arrière, 1 et plus les rapports. Sur le sol plat,
    /// celui du dernier `moteur_son()` (0 avant).
    #[func]
    fn rapport(&self) -> i64 {
        match self.course.as_ref() {
            Some((c, _)) => i64::from(c.rapport()),
            None => self.dernier_son.map_or(0, |s| i64::from(s.rapport)),
        }
    }

    /// Voyants du compte-tours allumés au dernier pas, de 0 à 12 (sur le sol plat, ceux du dernier `moteur_son()`).
    #[func]
    fn voyants(&self) -> i64 {
        match self.course.as_ref() {
            Some((c, _)) => i64::from(c.voyants()),
            None => self.dernier_son.map_or(0, |s| i64::from(s.voyants)),
        }
    }

    /// Régime lissé de la boîte : 1 au point de passage du rapport supérieur (0 sur le sol plat).
    #[func]
    fn regime(&self) -> f64 {
        self.course.as_ref().map_or(0.0, |(c, _)| c.regime())
    }

    /// Règle la durée de la course d'endurance, en minutes, pour le prochain `activer_endurance` : le jeu règle sa
    /// consommation et son usure sur une course de 15 minutes, et brûle et use d'autant plus vite que la course est plus
    /// courte (`15 / minutes`). Hors de 0 à 15 minutes : rythme de 15 minutes (par défaut).
    #[func]
    fn definir_duree_endurance(&mut self, minutes: f64) {
        self.rythme = if minutes > 0.0 && minutes < 15.0 { 15.0 / minutes } else { 1.0 };
    }

    /// Active l'endurance (mode piste) : réservoir plein, pneus neufs, et le filtre des commandes du jeu (accélérateur,
    /// direction et freins retenus selon les réglages, l'usure et le réservoir). Les trois nombres sont les jauges du
    /// jeu (`apex-endurance.js`) : des points entiers de 0 à 10, 15 en tout, 5 chacune pour la voiture équilibrée ;
    /// d'autres valeurs sont ramenées à des jauges valides comme le fait le jeu. `reservoir` : plus d'essence,
    /// moins d'arrêts ; `moteur` : plus d'accélération mais plus de consommation ; `pneus` : usure plus lente, freins qui
    /// tiennent. Ça ne s'enregistre pas dans un replay : pour le rejouer, activer les mêmes réglages avant `jouer_replay`.
    #[func]
    fn activer_endurance(&mut self, reservoir: f64, moteur: f64, pneus: f64) {
        let rythme = self.rythme;
        let Some((jeu, _)) = self.course.as_mut() else {
            godot_warn!("SimulationStrox.activer_endurance : aucune piste chargée, rien de changé");
            return;
        };
        jeu.activer_endurance(reservoir, moteur, pneus, if rythme > 0.0 { rythme } else { 1.0 });
    }

    /// Désactive l'endurance : plus de filtre, la voiture est libre.
    #[func]
    fn desactiver_endurance(&mut self) {
        if let Some((jeu, _)) = self.course.as_mut() {
            jeu.desactiver_endurance();
        }
    }

    /// L'état de l'endurance : `{active: bool, carburant: float (litres), reservoir: float (litres), usure: float (0 neufs
    /// à 1 usés), a_sec: bool (réservoir vide, la voiture rampe), aux_stands: bool (dans la voie des stands),
    /// trop_vite_stands: bool (au-dessus de 100 km/h dans la voie), penalites: int (stop-and-go à purger)}`. Sans endurance
    /// activée : `active = false` et le reste à zéro.
    #[func]
    fn endurance_etat(&self) -> VarDictionary {
        let e = self.course.as_ref().and_then(|(c, _)| c.etat_endurance());
        vdict! {
            "active" => e.is_some(),
            "carburant" => e.map_or(0.0, |e| e.carburant),
            "reservoir" => e.map_or(0.0, |e| e.reservoir),
            "usure" => e.map_or(0.0, |e| e.usure),
            "a_sec" => e.is_some_and(|e| e.a_sec),
            "aux_stands" => e.is_some_and(|e| e.aux_stands),
            "trop_vite_stands" => e.is_some_and(|e| e.trop_vite_stands),
            "penalites" => e.map_or(0i64, |e| i64::from(e.penalites)),
        }
    }

    /// Donne les stands du circuit à l'endurance (plein et pneus neufs dans son box, limite de vitesse de la voie,
    /// stop-and-go). Ces données viennent du circuit (`pit` et `fine` de son JSON), pas du fichier `.piste` : sans elles la
    /// voiture n'est jamais aux stands. Clés du `Dictionary` : `fine` (PackedFloat64Array, 5 nombres par section de la
    /// ligne de référence : x, z, hauteur, demi-largeur gauche, droite), `voie` (Vector2i : première et dernière sections
    /// de la voie), `pleine` (PackedInt32Array : sections à pleine largeur), `cote` (-1 ou 1), `exterieur` (float),
    /// facultatifs `interieur` (float), `garage` (Vector2 : début et fin du box du pilote) et `origine` (Vector3, par défaut
    /// celle de la route à sable). `false` avec une erreur en console si une donnée manque ou est incohérente.
    #[func]
    fn definir_stands(&mut self, donnees: VarDictionary) -> bool {
        let Some((jeu, _)) = self.course.as_mut() else {
            godot_error!("SimulationStrox.definir_stands : aucune piste chargée");
            return false;
        };
        match lire_stands(&donnees).and_then(Stands::nouveaux) {
            Ok(s) => {
                jeu.definir_stands(Some(s));
                true
            }
            Err(e) => {
                godot_error!("SimulationStrox.definir_stands : {e}");
                false
            }
        }
    }

    /// Retire les stands : la voiture n'est plus jamais aux stands.
    #[func]
    fn retirer_stands(&mut self) {
        if let Some((jeu, _)) = self.course.as_mut() {
            jeu.definir_stands(None);
        }
    }

    /// Ajoute une autre voiture avec laquelle on peut se heurter (mode piste) ; rend son identifiant, -1 sans piste. Elle
    /// n'est solide qu'après sa première `mettre_a_jour_obstacle`. Ne pas en mettre pendant un replay : le jeu laisse
    /// les replays sans collisions, et un replay ne garde pas les autres voitures.
    #[func]
    fn ajouter_obstacle(&mut self) -> i64 {
        match self.course.as_mut() {
            Some((jeu, _)) => i64::from(jeu.ajouter_obstacle()),
            None => {
                godot_warn!("SimulationStrox.ajouter_obstacle : aucune piste chargée");
                -1
            }
        }
    }

    /// Dit où est l'autre voiture `id` : position (centre de masse), orientation, vitesse linéaire (m/s) et rotation autour
    /// de la verticale (rad/s). À appeler avant les pas, à chaque mise à jour de la voiture (réseau ou autre simulation) ;
    /// entre deux appels l'obstacle avance seul à sa dernière vitesse (120 pas au plus). Un saut de plus de 12 m
    /// entre deux appels est une réapparition : l'obstacle repart de zéro. Identifiant inconnu : sans effet.
    #[func]
    fn mettre_a_jour_obstacle(&mut self, id: i64, position: Vector3, rotation: Quaternion, vitesse: Vector3, rotation_y_par_s: f64) {
        let (Some((jeu, _)), Ok(id)) = (self.course.as_mut(), u32::try_from(id)) else { return };
        jeu.mettre_a_jour_obstacle(
            id,
            [f64::from(position.x), f64::from(position.y), f64::from(position.z)],
            [f64::from(rotation.x), f64::from(rotation.y), f64::from(rotation.z), f64::from(rotation.w)],
            [f64::from(vitesse.x), f64::from(vitesse.y), f64::from(vitesse.z)],
            rotation_y_par_s,
        );
    }

    /// Retire l'autre voiture `id`.
    #[func]
    fn retirer_obstacle(&mut self, id: i64) {
        if let (Some((jeu, _)), Ok(id)) = (self.course.as_mut(), u32::try_from(id)) {
            jeu.retirer_obstacle(id);
        }
    }

    /// Nombre de contacts solides avec les autres voitures au dernier pas.
    #[func]
    fn contacts(&self) -> i64 {
        self.course.as_ref().map_or(0, |(c, _)| i64::from(c.contacts()))
    }

    /// Volume (0 à 4000) du bruit du choc d'un contact qui a commencé au dernier pas, 0 sinon.
    #[func]
    fn choc(&self) -> f64 {
        self.course.as_ref().and_then(|(c, _)| c.choc()).unwrap_or(0.0)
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

/// Les données de stands d'un `Dictionary` de Godot (voir `SimulationStrox.definir_stands`).
fn lire_stands(d: &VarDictionary) -> Result<DonneesStands, String> {
    fn requis<T: FromGodot>(d: &VarDictionary, cle: &str) -> Result<T, String> {
        let v = d.get_or_nil(cle);
        if v.is_nil() {
            return Err(format!("la clé « {cle} » manque"));
        }
        v.try_to::<T>().map_err(|e| format!("la clé « {cle} » n'a pas le bon type ({e})"))
    }
    fn facultatif<T: FromGodot>(d: &VarDictionary, cle: &str) -> Result<Option<T>, String> {
        let v = d.get_or_nil(cle);
        if v.is_nil() {
            return Ok(None);
        }
        v.try_to::<T>().map(Some).map_err(|e| format!("la clé « {cle} » n'a pas le bon type ({e})"))
    }
    let brut: PackedFloat64Array = requis(d, "fine")?;
    if brut.len() % 5 != 0 {
        return Err("« fine » doit avoir 5 nombres par section".into());
    }
    let fine = brut.as_slice().chunks_exact(5).map(|c| [c[0], c[1], c[2], c[3], c[4]]).collect();
    let voie: Vector2i = requis(d, "voie")?;
    let indice = |v: i32| usize::try_from(v).map_err(|_| "un indice de section est négatif".to_string());
    let pleine: PackedInt32Array = requis(d, "pleine")?;
    Ok(DonneesStands {
        fine,
        voie: [indice(voie.x)?, indice(voie.y)?],
        pleine: pleine.as_slice().iter().map(|&i| indice(i)).collect::<Result<_, _>>()?,
        cote: requis(d, "cote")?,
        interieur: facultatif(d, "interieur")?,
        exterieur: requis(d, "exterieur")?,
        garage: facultatif::<Vector2>(d, "garage")?.map(|g| [f64::from(g.x), f64::from(g.y)]),
        origine: facultatif::<Vector3>(d, "origine")?.map(|o| [f64::from(o.x), f64::from(o.y), f64::from(o.z)]),
    })
}
