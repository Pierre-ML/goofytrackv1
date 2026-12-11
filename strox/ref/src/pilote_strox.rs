//! Pilote automatique sur STROX : la même conduite que `pilote.rs` (qui conduit le moteur d'origine), mais en boucle
//! fermée sur une simulation Strox native. Une simulation Strox qui diverge un peu de l'original doit quand même
//! finir le tour : le pilote ne regarde que l'état de la simulation qu'il conduit.
//!
//! - La ligne de course est celle de `pilote::ligne_de_course` (calculée sur la géométrie de la piste, donc
//!   indépendante du moteur) ; elle peut venir d'ailleurs (champs publics de [`Ligne`]).
//! - La logique de commande est une copie commentée de `pilote::conduire` (même principe : visée d'un point devant,
//!   braquage proportionnel rendu par un modulateur sigma-delta, haut / rien / bas selon la vitesse cible, marche
//!   arrière si bloqué), réglable ici sans toucher au pilote de l'original ([`Reglages`]).
//! - Pas de 1 ms, commandes tout-ou-rien, aucun aléa.
//! - L'API [`conduire_strox`] ne dépend que de `strox` et de [`SimulationPilotable`] : pour la brancher sur une
//!   piste au format Godot, il suffit d'implémenter ce trait (3 méthodes) pour la simulation de course.

use strox::{Commandes, Etat};

use crate::pilote::{Ligne, avant, norme_angle, PAS_LIGNE};

/// Ce que le pilote demande à une simulation de course Strox.
pub trait SimulationPilotable {
    /// Joue un pas de 1 ms avec ces commandes et renvoie l'état de la physique.
    fn pas(&mut self, commandes: Commandes) -> Etat;
    /// Index du prochain point de passage (= nombre de points franchis).
    fn prochain_point(&self) -> u16;
    /// Pas d'arrivée (`finishFrames`), une fois la ligne franchie.
    fn pas_arrivee(&self) -> Option<u32>;
}

/// `strox_physics::Voiture` (le module du jeu, en natif) : pose des pièces, détecteurs et arrivée de strox-course.
impl SimulationPilotable for strox_physics::Voiture {
    fn pas(&mut self, commandes: Commandes) -> Etat {
        strox_physics::Voiture::pas(self, commandes)
    }
    fn prochain_point(&self) -> u16 {
        self.course().prochain
    }
    fn pas_arrivee(&self) -> Option<u32> {
        self.course().arrivee
    }
}

/// Simulation de course au format Godot (`strox_course`, ré-exportée par `strox_physics`).
impl SimulationPilotable for strox_physics::SimulationCourse {
    fn pas(&mut self, commandes: Commandes) -> Etat {
        strox_physics::SimulationCourse::pas(self, commandes)
    }
    fn prochain_point(&self) -> u16 {
        strox_physics::SimulationCourse::prochain_point(self)
    }
    fn pas_arrivee(&self) -> Option<u32> {
        strox_physics::SimulationCourse::pas_arrivee(self)
    }
}

/// Réglages de la conduite (valeurs de départ = celles de `pilote.rs`).
#[derive(Clone, Copy, Debug)]
pub struct Reglages {
    /// Distance de visée : `base + facteur * |v|` (m, m/s).
    pub visee_base: f32,
    pub visee_facteur: f32,
    /// Gain du braquage sur l'angle vers la cible, et amortissement sur la vitesse de lacet.
    pub gain_cap: f32,
    pub gain_lacet: f32,
    /// Anticipation du profil de vitesse : on prend le minimum sur `anticipation_s` secondes de route devant.
    pub anticipation_s: f32,
    /// Accélère si `v < v_cible - marge_haut`, freine si `v > v_cible + marge_bas` (m/s).
    pub marge_haut: f32,
    pub marge_bas: f32,
    /// Facteur appliqué à la vitesse cible du profil (1 = profil de la ligne).
    pub facteur_vitesse: f32,
}

impl Default for Reglages {
    fn default() -> Self {
        Reglages {
            visee_base: 4.0,
            visee_facteur: 0.28,
            gain_cap: 1.2,
            gain_lacet: 0.12,
            anticipation_s: 0.4,
            marge_haut: 1.0,
            marge_bas: 2.0,
            facteur_vitesse: 1.0,
        }
    }
}

impl Reglages {
    /// Réglages propres à un circuit (les autres : valeurs par défaut). Forest : ses virages relevés
    /// (murs en bord de virage) ne passent pas à pleine vitesse, 0,8 du profil suffit.
    pub fn pour_piste(nom: &str) -> Reglages {
        let mut r = Reglages::default();
        if nom == "forest" {
            r.facteur_vitesse = 0.8;
        }
        r
    }
}

/// Copie de la ligne adaptée à Strox : sur une montée raide (rampe, boucle), la vitesse cible ne descend pas sous
/// `V_MONTEE` (m/s), sinon le profil de virage (calculé sur le plan horizontal) ralentit la voiture au pied de la
/// rampe et elle n'arrive pas à monter. Le plancher commence `AVANT_MONTEE` points avant la pente.
pub fn adapter_ligne(l: &Ligne) -> Ligne {
    const PENTE: f32 = 0.25;
    const V_MONTEE: f32 = 20.0;
    const AVANT_MONTEE: usize = 4;
    let n = l.points.len();
    let mut vitesse = l.vitesse.clone();
    for i in 1..n {
        let d = (l.points[i][0] - l.points[i - 1][0]).hypot(l.points[i][2] - l.points[i - 1][2]).max(0.01);
        if (l.points[i][1] - l.points[i - 1][1]) / d > PENTE {
            for j in i.saturating_sub(AVANT_MONTEE)..=i {
                vitesse[j] = vitesse[j].max(V_MONTEE);
            }
        }
    }
    Ligne { points: l.points.clone(), vitesse, jalons: l.jalons.clone() }
}

/// Pourquoi la conduite s'est arrêtée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fin {
    /// Ligne d'arrivée franchie.
    Arrivee,
    /// Durée maximale atteinte.
    DureeMax,
    /// Voiture bloquée (après plusieurs manœuvres de marche arrière).
    Bloque,
}

impl Fin {
    pub fn texte(self) -> &'static str {
        match self {
            Fin::Arrivee => "arrivée",
            Fin::DureeMax => "durée maximale atteinte",
            Fin::Bloque => "bloqué",
        }
    }
}

/// Résultat d'une conduite sur Strox.
#[derive(Clone, Debug)]
pub struct ResultatStrox {
    /// Commandes de chaque pas (le pas `k` est joué avec `commandes[k]`).
    pub commandes: Vec<Commandes>,
    pub fin: Fin,
    /// `finishFrames` de l'arrivée (pas, temps en ms), s'il y en a une.
    pub arrivee_pas: Option<u32>,
    /// Points de passage franchis, sur `points_total` (l'arrivée n'est pas comptée).
    pub points_franchis: u16,
    pub points_total: u16,
    /// Dernière position (centre de masse) et dernier indice atteint sur la ligne de course.
    pub position: [f32; 3],
    pub indice_ligne: usize,
}

/// Conduit avec les réglages par défaut.
pub fn conduire_strox<S: SimulationPilotable>(sim: &mut S, ligne: &Ligne, duree_max_s: f64) -> ResultatStrox {
    conduire_strox_avec(sim, ligne, duree_max_s, &Reglages::default())
}

/// Conduit la simulation `sim` (qui doit être neuve : au départ, aucun pas joué) le long de `ligne` jusqu'à
/// l'arrivée, la durée maximale ou le blocage.
pub fn conduire_strox_avec<S: SimulationPilotable>(sim: &mut S, ligne: &Ligne, duree_max_s: f64, r: &Reglages) -> ResultatStrox {
    let ligne = &adapter_ligne(ligne);
    let max_pas = (duree_max_s * 1000.0) as u32;
    let trace = std::env::var_os("GOOFY_PILOTE_TRACE").is_some();
    let points_total = (ligne.jalons.len() as u16).saturating_sub(1);
    let dernier = ligne.points.len() - 1;

    let mut commandes = Vec::new();
    let mut cmd = Commandes::default();
    let mut idx = 0usize;
    let mut acc = 0.0f32; // modulateur sigma-delta du braquage
    let mut cap_prec: Option<f32> = None;
    let mut lent = 0u32; // pas consécutifs presque à l'arrêt
    let mut recul = 0u32; // pas restants de marche arrière
    let mut manoeuvres = 0u32;
    let (mut points_franchis, mut position) = (0u16, [0.0f32; 3]);
    let mut fin = Fin::DureeMax;
    let mut arrivee_pas = None;

    for k in 0..max_pas {
        commandes.push(cmd);
        let e = sim.pas(cmd);
        points_franchis = sim.prochain_point().min(points_total);
        position = e.position;
        if let Some(f) = sim.pas_arrivee() {
            arrivee_pas = Some(f);
            fin = Fin::Arrivee;
            break;
        }

        let (px, pz) = (e.position[0], e.position[2]);
        let v = e.vitesse_kmh / 3.6;
        // progression : le point le plus proche en avant (fenêtre), sur la même couche de hauteur
        let fin_fenetre = (idx + 80).min(dernier);
        let mut meilleur = (f32::MAX, idx);
        for i in idx..=fin_fenetre {
            let p = ligne.points[i];
            let d = (p[0] - px).powi(2) + (p[2] - pz).powi(2) + 4.0 * (p[1] - e.position[1]).abs().powi(2);
            if d < meilleur.0 {
                meilleur = (d, i);
            }
        }
        idx = meilleur.1;

        // direction de la voiture et vitesse de lacet (rad/s)
        let (fx, fz) = avant(e.rotation);
        let cap = fx.atan2(fz);
        let lacet = cap_prec.map_or(0.0, |c| norme_angle(cap - c)) * 1000.0;
        cap_prec = Some(cap);

        // cible : point de la ligne à une distance qui croît avec la vitesse
        let dist = r.visee_base + r.visee_facteur * v.abs();
        let mut j = idx;
        while j < dernier && (ligne.points[j][0] - px).hypot(ligne.points[j][2] - pz) < dist {
            j += 1;
        }
        let cible = ligne.points[j];
        let (dx, dz) = (cible[0] - px, cible[2] - pz);
        // angle signé de l'avant vers la cible : > 0 = la cible est à droite
        let vers_cible = (fx * dz - fz * dx).atan2(fx * dx + fz * dz);
        let demande = (r.gain_cap * vers_cible - r.gain_lacet * lacet).clamp(-1.0, 1.0);

        // vitesse cible : minimum du profil entre le point courant et quelques points devant
        let ahead = (idx + (v.abs() * r.anticipation_s / PAS_LIGNE) as usize + 1).min(dernier);
        let v_cible = ligne.vitesse[idx..=ahead].iter().copied().fold(f32::MAX, f32::min) * r.facteur_vitesse;

        if trace && k % 1000 == 0 {
            eprintln!("t={:.1}s pos=({:.0},{:.1},{:.0}) v={:.0}km/h v_cible={:.0} idx={}/{} cible=({:.0},{:.0}) braq={:.2}", k as f32 / 1000.0, px, e.position[1], pz, e.vitesse_kmh, v_cible * 3.6, idx, ligne.points.len(), cible[0], cible[2], e.braquage);
        }
        let (mut up, mut down) = (false, false);
        if recul > 0 {
            recul -= 1;
            down = true;
        } else if v < v_cible - r.marge_haut {
            up = true;
        } else if v > v_cible + r.marge_bas {
            down = true;
        }

        // blocage : à l'arrêt alors que la course est lancée
        if v.abs() < 1.0 && k > 3000 && recul == 0 {
            lent += 1;
        } else if v.abs() > 3.0 {
            lent = 0;
        }
        if lent > 1500 {
            lent = 0;
            manoeuvres += 1;
            if manoeuvres > 4 {
                fin = Fin::Bloque;
                break;
            }
            recul = 1500;
        }

        acc += if recul > 0 { -demande } else { demande };
        let (mut droite, mut gauche) = (false, false);
        if acc > 0.5 {
            droite = true;
            acc -= 1.0;
        } else if acc < -0.5 {
            gauche = true;
            acc += 1.0;
        }
        acc = acc.clamp(-2.0, 2.0);
        cmd = Commandes { haut: up && !down, droite, bas: down, gauche, reset: false };
    }
    ResultatStrox { commandes, fin, arrivee_pas, points_franchis, points_total, position, indice_ligne: idx }
}

/// Construit la voiture Strox d'une piste de strox-ref (code d'export), comme le fait le worker du jeu : coque
/// et configurations des pièces, puis `createCarModel`. À utiliser avec [`conduire_strox`] :
/// `conduire_strox(moteur.voiture_mut(0).unwrap(), &ligne, 600.0)`.
pub fn moteur_pour_piste(code_piste: &str) -> anyhow::Result<strox_physics::Moteur> {
    let mut m = crate::octets::moteur_initialise();
    let d = crate::geometrie::donnees_creation(code_piste)?;
    m.creer_voiture(0, &d.montagne, d.montagne_decalage, &d.pieces, d.depart_position, d.depart_rotation);
    Ok(m)
}
