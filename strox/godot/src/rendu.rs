//! Ce que la scène Godot lit en plus de l'état de la caisse : le transform des roues et le son du moteur.
//!
//! Sans dépendance à Godot (testé en natif ; `extension.rs` ne fait que l'emballer).
//!
//! - Roues : le transform monde d'une roue, tel que le véhicule de Strox le calcule (`updateWheelTransform` de
//!   Bullet) : centre = point d'attache de la suspension + direction de suspension × longueur de suspension,
//!   orientation = braquage (autour du haut de la caisse) puis rotation de la roue (autour de son axe), le tout posé
//!   sur l'orientation de la caisse. Convention : la roue du modèle est dans le repère de la caisse (x, y, z du
//!   modèle = x, y, z de la caisse) avec son axe le long de x local ; la rotation de la roue qui roule vers l'avant
//!   est donc positive autour de x local.
//! - Son : la boîte de vitesses du mod (`goofy-logic`, port de `apex-gearbox.js`), appelée directement avec les
//!   mêmes entrées que le jeu. Elle n'agit pas sur la physique.

use goofy_logic::gearbox;
use strox::maths::Mat3;
use strox::{Commandes, Etat, Simulation};

/// Pas de la simulation, en secondes : le temps de la boîte vaut `numero_pas × PAS_S`, jamais l'horloge réelle.
pub const PAS_S: f64 = 0.001;

/// Nombre de roues du véhicule.
pub const NOMBRE_ROUES: usize = 4;

/// Position monde du centre de la roue `i` après le dernier pas (`None` hors de 0..4).
pub fn roue_position(sim: &Simulation, i: usize) -> Option<[f32; 3]> {
    let r = sim.vehicule().roues.get(i)?;
    Some((r.point_dur + r.direction_monde * r.longueur_suspension).tab())
}

/// Orientation monde de la roue `i` après le dernier pas, braquage et rotation compris (quaternion x, y, z, w).
pub fn roue_rotation(sim: &Simulation, i: usize) -> Option<[f32; 4]> {
    let r = sim.vehicule().roues.get(i)?;
    // `base_monde` = braquage · rotation · (colonnes : axe, avant, haut de la roue). Le dernier facteur est la
    // caisse composée avec ce repère propre à Bullet : on le retire pour retrouver le repère de la caisse.
    let haut = -r.direction;
    let axe = r.essieu;
    let avant = haut.cross(axe).normalise();
    let repere = Mat3::new(axe, avant, haut);
    Some(r.base_monde.mul_m(&repere).rotation().tab())
}

/// Les carrosseries connues et la table de rapports de la boîte qui va avec (comme `BODY_GEARS` du jeu : les
/// F1 ont les sept rapports de la table 0, la Laguna GT sa table 3, la Calibra sa table 4).
pub fn table_de_rapports(nom: &str) -> Option<f64> {
    match nom {
        "r26" | "mp4_7a" => Some(0.0),
        "laguna" => Some(3.0),
        "calibra" => Some(4.0),
        _ => None,
    }
}

/// Le son à jouer, comme `ApexGearbox.engine()` le rend au jeu, plus les voyants du compte-tours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Son {
    /// Facteur de hauteur (`playbackRate` du jeu, `pitch_scale` de Godot).
    pub hauteur: f32,
    /// Gain linéaire (au plus 0,285 comme dans le jeu).
    pub volume: f32,
    /// Coupure d'allumage en cours (le jeu coupe alors le gain plus vite).
    pub coupure: bool,
    /// Rapport engagé : 0 point mort, -1 marche arrière.
    pub rapport: i32,
    /// Voyants du compte-tours allumés, sur 12.
    pub voyants: i32,
}

impl Son {
    /// Avant toute voiture : moteur au ralenti, muet.
    pub const AU_REPOS: Son = Son { hauteur: 0.7, volume: 0.0, coupure: false, rapport: 0, voyants: 0 };
}

/// La boîte de vitesses d'une voiture. Avancée seulement quand on lui demande le son (une fois par image, comme le
/// jeu), à l'instant `numero_pas × 0,001 s` ; redemandée au même pas, elle rend le même son.
pub struct BoiteSon {
    bloc: [f64; gearbox::STATE_LEN],
    table: f64,
    /// Le jeu ne donne le moteur qu'à une voiture partie et pas arrivée : ici toujours vrai sauf ordre contraire.
    en_marche: bool,
    dernier_pas: Option<u32>,
    dernier: Son,
}

impl Default for BoiteSon {
    fn default() -> Self {
        BoiteSon { bloc: gearbox::new_block(), table: 0.0, en_marche: true, dernier_pas: None, dernier: Son::AU_REPOS }
    }
}

impl BoiteSon {
    /// Règle les rapports de la carrosserie. `false` (rien de changé) si le nom est inconnu.
    pub fn definir_carrosserie(&mut self, nom: &str) -> bool {
        match table_de_rapports(nom) {
            Some(t) => {
                self.table = t;
                self.dernier_pas = None;
                true
            }
            None => false,
        }
    }

    pub fn definir_en_marche(&mut self, en_marche: bool) {
        self.en_marche = en_marche;
        self.dernier_pas = None;
    }

    /// Remet la boîte au point mort, au ralenti (la table de rapports reste).
    pub fn recommencer(&mut self) {
        self.bloc = gearbox::new_block();
        self.dernier_pas = None;
        self.dernier = Son::AU_REPOS;
    }

    /// Le son après le dernier pas de `sim`, avec les dernières commandes. Les entrées sont celles du jeu :
    /// vitesse en km/h, gaz (la force du moteur n'est pas nulle : « haut », ou « bas » en marche arrière), frein
    /// (« bas » avec les feux stop), marche arrière (« bas » sans feux stop, avec des gaz), au sol (une roue au sol).
    pub fn son(&mut self, sim: &Simulation, etat: &Etat, commandes: Commandes) -> Son {
        if self.dernier_pas == Some(etat.pas) {
            return self.dernier;
        }
        let gaz = sim.vehicule().roues.iter().any(|r| r.r.motrice && r.force_moteur != 0.0);
        let frein = commandes.bas && etat.feu_stop;
        let marche_arriere = commandes.bas && !etat.feu_stop && gaz;
        let au_sol = etat.contacts.iter().any(|c| *c);
        let maintenant = f64::from(etat.pas) * PAS_S;
        gearbox::engine(
            &mut self.bloc,
            self.table,
            f64::from(etat.vitesse_kmh),
            gaz,
            frein,
            marche_arriere,
            au_sol,
            self.en_marche,
            maintenant,
        );
        let son = Son {
            hauteur: self.bloc[gearbox::OUT_PITCH] as f32,
            volume: self.bloc[gearbox::OUT_GAIN] as f32,
            coupure: self.bloc[gearbox::OUT_CUTTING] != 0.0,
            rapport: self.bloc[gearbox::GEAR] as i32,
            voyants: gearbox::revs_lit(&self.bloc) as i32,
        };
        self.dernier_pas = Some(etat.pas);
        self.dernier = son;
        son
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sol_plat::{commandes_du_scenario, simulation_sol_plat};

    fn haut() -> Commandes {
        Commandes { haut: true, ..Default::default() }
    }

    #[test]
    fn roues_au_repos_sous_la_caisse() {
        let mut sim = simulation_sol_plat();
        let etat = sim.pas(Commandes::default());
        for i in 0..NOMBRE_ROUES {
            let p = roue_position(&sim, i).unwrap();
            // Le centre de chaque roue est près du centre de masse (moins de 2 m) et au-dessus du sol.
            let d = ((p[0] - etat.position[0]).powi(2) + (p[1] - etat.position[1]).powi(2) + (p[2] - etat.position[2]).powi(2)).sqrt();
            assert!(d < 2.0 && p[1] > 0.0, "roue {i} en {p:?}");
            let q = roue_rotation(&sim, i).unwrap();
            let n = q.iter().map(|x| x * x).sum::<f32>().sqrt();
            assert!((n - 1.0).abs() < 1e-3, "quaternion non unitaire : {q:?}");
        }
        assert!(roue_position(&sim, 4).is_none() && roue_rotation(&sim, 4).is_none());
    }

    /// Au repos, la roue a l'orientation de la caisse (sans braquage ni rotation) : repère du modèle = repère de la caisse.
    #[test]
    fn roue_sans_braquage_ni_rotation_suit_la_caisse() {
        let sim = simulation_sol_plat();
        let corps = sim.corps().transform.rotation().tab();
        for i in 0..NOMBRE_ROUES {
            let q = roue_rotation(&sim, i).unwrap();
            let p: f32 = q.iter().zip(corps).map(|(a, b)| a * b).sum();
            assert!(p.abs() > 0.9999, "roue {i} : {q:?} contre {corps:?}");
        }
    }

    #[test]
    fn les_roues_tournent_et_braquent() {
        let mut sim = simulation_sol_plat();
        let mut avant = roue_rotation(&sim, 2).unwrap();
        let mut a_change = false;
        let mut etat = sim.etat();
        for _ in 0..1500 {
            etat = sim.pas(Commandes { haut: true, gauche: true, ..Default::default() });
            let q = roue_rotation(&sim, 2).unwrap();
            a_change |= q != avant;
            avant = q;
        }
        assert!(a_change);
        assert!(etat.braquage.abs() > 0.0);
        // La roue avant braquée n'a plus l'orientation de la roue arrière à la même rotation près : on vérifie
        // surtout que les deux axes x locaux des roues avant et arrière diffèrent.
        let axe = |q: [f32; 4]| Mat3::depuis_quaternion(strox::maths::Quaternion::new(q[0], q[1], q[2], q[3])).colonne(0);
        let devant = axe(roue_rotation(&sim, 0).unwrap());
        let derriere = axe(roue_rotation(&sim, 2).unwrap());
        assert!(devant.dot(derriere) < 0.9999);
    }

    #[test]
    fn carrosseries_connues() {
        assert_eq!(table_de_rapports("r26"), Some(0.0));
        assert_eq!(table_de_rapports("mp4_7a"), Some(0.0));
        assert_eq!(table_de_rapports("laguna"), Some(3.0));
        assert_eq!(table_de_rapports("calibra"), Some(4.0));
        assert_eq!(table_de_rapports("inconnue"), None);
        let mut b = BoiteSon::default();
        assert!(!b.definir_carrosserie("inconnue"));
        assert!(b.definir_carrosserie("calibra"));
    }

    #[test]
    fn son_deterministe_et_qui_monte_les_rapports() {
        let jouer = |nom: &str| {
            let mut sim = simulation_sol_plat();
            let mut boite = BoiteSon::default();
            assert!(boite.definir_carrosserie(nom));
            let mut sons = Vec::new();
            let mut etat = sim.etat();
            for i in 0..12000 {
                etat = sim.pas(haut());
                // une demande toutes les 16 ms, comme une image
                if i % 16 == 0 {
                    sons.push(boite.son(&sim, &etat, haut()));
                }
            }
            let _ = etat;
            sons
        };
        let a = jouer("r26");
        assert_eq!(a, jouer("r26"));
        let max = a.iter().map(|s| s.rapport).max().unwrap();
        assert!(max >= 3, "rapport max {max}");
        assert!(a.iter().any(|s| s.coupure), "aucune coupure d'allumage");
        assert!(a.iter().all(|s| s.hauteur >= 0.7 && s.volume >= 0.0 && (0..=12).contains(&s.voyants)));
        // La Calibra n'a que cinq rapports.
        let c = jouer("calibra");
        assert!(c.iter().map(|s| s.rapport).max().unwrap() <= 5);
    }

    #[test]
    fn meme_pas_meme_son() {
        let mut sim = simulation_sol_plat();
        let mut boite = BoiteSon::default();
        let mut etat = sim.etat();
        for _ in 0..300 {
            etat = sim.pas(haut());
        }
        let a = boite.son(&sim, &etat, haut());
        assert_eq!(a, boite.son(&sim, &etat, haut()));
    }

    #[test]
    fn recommencer_rejoue_le_meme_scenario_au_bit_pres() {
        let rejouer = |sim: &mut Simulation| -> Vec<u8> {
            let mut octets = Vec::new();
            for i in 0..2000 {
                let e = sim.pas(commandes_du_scenario(i));
                octets.extend(crate::sol_plat::etat_en_octets(&e));
            }
            octets
        };
        let mut sim = simulation_sol_plat();
        let premiere = rejouer(&mut sim);
        sim.recommencer();
        assert_eq!(sim.etat().pas, 0);
        assert_eq!(premiere, rejouer(&mut sim));
    }
}

#[cfg(test)]
mod vitesse {
    use super::*;
    use crate::sol_plat::{commandes_du_scenario, simulation_sol_plat};

    /// 10 000 pas (10 s de jeu) avec le son une fois par image doivent tenir en moins de 10 s réelles, même en
    /// build debug (l'éditeur Godot charge la version debug) : 1 000 pas/s en temps réel. Le temps est affiché
    /// (`cargo test -p strox-godot vitesse -- --nocapture`).
    #[test]
    fn dix_mille_pas_en_temps_reel() {
        let mut sim = simulation_sol_plat();
        let mut boite = BoiteSon::default();
        let debut = std::time::Instant::now();
        let mut c = Commandes::default();
        let mut etat = sim.etat();
        for i in 0..10_000 {
            c = commandes_du_scenario(i % 6000);
            etat = sim.pas(c);
            if i % 16 == 0 {
                boite.son(&sim, &etat, c);
                for r in 0..NOMBRE_ROUES {
                    roue_position(&sim, r);
                    roue_rotation(&sim, r);
                }
            }
        }
        let _ = (c, etat);
        let duree = debut.elapsed().as_secs_f64();
        println!("10 000 pas en {duree:.3} s ({:.0} pas/s)", 10_000.0 / duree);
        assert!(duree < 10.0, "trop lent : {duree:.2} s pour 10 000 pas");
    }
}
