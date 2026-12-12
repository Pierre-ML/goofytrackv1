//! Les fichiers de piste de Godot (`strox_course::fichier`) : la piste construite depuis le fichier est celle du
//! chemin actuel (tampon des pièces du jeu + catalogue de toutes les pièces), montagne exceptée.
//!
//! Fichier à part : les pièces du mod doivent être enregistrées dans polysim avant tout autre usage de ses assets,
//! ce que les tests de la bibliothèque (qui chargent la piste plate) ne garantissent pas.

use std::path::{Path, PathBuf};

use strox::{Commandes, Reglages};
use strox_physics::{Catalogue, Detecteur, SimulationCourse, appliquer_coque, fichier, lire_pieces};
use strox_ref::{geometrie, pistes, pistes::pistes_mod};

fn racine() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// La voiture telle que le chemin actuel la construit (`createCarModel` sans montagne) : tampon de 19 octets par
/// pièce, toutes les pièces connues de polysim dans le catalogue, coque de la voiture du jeu.
fn chemin_actuel(cle: &str) -> SimulationCourse {
    let piste = pistes::depuis_fichier(&racine(), cle).unwrap();
    let d = geometrie::donnees_creation(&piste.code).unwrap();
    let a = strox_ref::data_reader::assets();
    let mut catalogue = Catalogue::nouveau();
    for p in &a.track_parts {
        let detecteur = p.detector.as_ref().map(|d| Detecteur { genre: d.detector_type, centre: d.center, taille: d.size });
        catalogue.ajouter(p.id, &p.vertices, detecteur);
    }
    let mut reglages = Reglages::default();
    appliquer_coque(&mut reglages, a.car_mass_offset, &a.car_collision_vertices);
    let pieces = lire_pieces(&d.pieces);
    SimulationCourse::nouvelle(&mut catalogue, reglages, &pieces, &[], [0.0; 3], d.depart_position, d.depart_rotation)
}

/// La voiture construite depuis le fichier de piste (écrit puis relu).
fn depuis_le_fichier(cle: &str) -> SimulationCourse {
    let octets = fichier::ecrire(&pistes_mod::convertir(&racine(), cle).unwrap());
    SimulationCourse::depuis_fichier(&fichier::lire(&octets).unwrap())
}

/// Accélère, tourne à gauche puis à droite, freine un moment : de quoi toucher les bords et les détecteurs.
fn commandes(k: u32) -> Commandes {
    Commandes {
        haut: !(6000..6400).contains(&k),
        bas: (6000..6400).contains(&k),
        gauche: (k / 500) % 4 == 1,
        droite: (k / 500) % 4 == 3,
        reset: false,
    }
}

fn comparer(cle: &str, pas: u32) {
    let mut a = depuis_le_fichier(cle);
    let mut b = chemin_actuel(cle);
    let (e0a, e0b) = (a.pas(commandes(0)), b.pas(commandes(0)));
    assert_eq!(format!("{e0a:?}"), format!("{e0b:?}"), "{cle} : états différents au pas 0");
    let depart = e0a.position;
    for k in 1..pas {
        let (ea, eb) = (a.pas(commandes(k)), b.pas(commandes(k)));
        if k + 1 == pas {
            // la voiture a roulé (le test ne compare pas deux voitures immobiles)
            let d: f32 = (0..3).map(|i| (ea.position[i] - depart[i]).powi(2)).sum::<f32>().sqrt();
            assert!(d > 1.0, "{cle} : la voiture n'a pas bougé ({d} m)");
        }
        // `Debug` d'un flottant : la plus courte écriture qui se relit au bit près
        assert_eq!(format!("{ea:?}"), format!("{eb:?}"), "{cle} : états différents au pas {k}");
    }
    assert_eq!(a.prochain_point(), b.prochain_point(), "{cle} : points de passage");
    assert_eq!(a.pas_arrivee(), b.pas_arrivee(), "{cle} : arrivée");
    assert_eq!(a.course().detecteurs.len(), b.course().detecteurs.len(), "{cle} : détecteurs");
}

#[test]
fn spa_au_bit_pres_sur_20000_pas() {
    comparer("spa", 20_000);
}

#[test]
fn les_autres_circuits_au_bit_pres_au_depart() {
    for cle in ["monaco", "montbeliard", "forest", "strasbourg", "dijon", "coaster"] {
        comparer(cle, 600);
    }
}

#[test]
fn contenu_des_fichiers() {
    for cle in ["monaco", "montbeliard", "forest", "strasbourg", "dijon", "coaster", "spa"] {
        let p = pistes_mod::convertir(&racine(), cle).unwrap();
        assert_eq!(p.cle, cle);
        assert!(p.types.iter().all(|t| t.affichage.starts_with(&format!("circuits/{cle}/{cle}.glb#"))), "{cle}");
        assert_eq!(p.types.iter().filter(|t| t.detecteur.is_some()).count(), 2);
        assert_eq!(p.types.iter().filter(|t| t.depart.is_some()).count(), 1);
        assert!(p.sol.is_some());
    }
    let forest = pistes_mod::convertir(&racine(), "forest").unwrap();
    assert!(forest.types.iter().any(|t| t.id == 227), "route ouverte de Forest");
    // l'affichage de la route n'a pas les murs invisibles
    let route = forest.types.iter().find(|t| t.id == 228).unwrap();
    assert!(route.affichage.ends_with("#ForestRoad"));
}

#[test]
fn les_pieces_standard_sont_refusees_proprement() {
    match pistes_mod::convertir(&racine(), "killer_loop") {
        // goofy-pieces pas encore branchée
        Err(e) => assert!(format!("{e:#}").contains("pièce standard"), "{e:#}"),
        Ok(p) => assert!(p.pieces.len() > 80),
    }
}

/// Tout droit à pleine accélération, puis un léger braquage à gauche (30 pas) : de quoi rouler sur la piste.
fn commandes_simples(k: u32) -> Commandes {
    Commandes { haut: true, gauche: (300..330).contains(&k), ..Commandes::default() }
}

#[test]
fn pistes_officielles_fidelite_physique() {
    const PAS: u32 = 3000;
    // les pièces du mod d'abord : polysim ne doit rien charger avant
    pistes_mod::enregistrer(&racine()).unwrap();
    println!("{:<9} {:>9} {:>10} {:>10} {:>10}", "piste", "600 (cm)", "3000 (cm)", "max (cm)", "distance (m)");
    let (mut comparees, mut refusees) = (0, Vec::new());
    for (cle, _, environnement) in pistes_mod::pistes_officielles() {
        let piste = match pistes_mod::convertir_officielle(&racine(), &cle).unwrap() {
            Ok(p) => p,
            Err(manquantes) => {
                refusees.push(format!("{cle} (pièces {manquantes:?})"));
                continue;
            }
        };
        assert_eq!(piste.environnement, environnement);
        let relu = fichier::lire(&fichier::ecrire(&piste)).unwrap();
        assert_eq!(relu, piste, "{cle} : relecture");
        let mut a = SimulationCourse::depuis_fichier(&relu);
        let mut b = chemin_actuel(&cle);
        // pose de départ : celle de polysim (pièces d'origine), à 1 mm et 1e-4 près
        let (pa, pb) = (a.etat(), b.etat());
        let dp = (0..3).map(|i| (pa.position[i] - pb.position[i]).abs()).fold(0.0f32, f32::max);
        let dq = (0..4).map(|i| (pa.rotation[i] - pb.rotation[i]).abs()).fold(0.0f32, f32::max);
        println!("{cle}: départ position {:?} rotation {:?} ; écart {dp:.5} m, {dq:.6}", pb.position, pb.rotation);
        assert!(dp < 0.001 && dq < 1e-4, "{cle} : pose de départ différente : {:?} {:?} contre {:?} {:?}", pa.position, pa.rotation, pb.position, pb.rotation);
        let depart = b.pas(commandes_simples(0)).position;
        a.pas(commandes_simples(0));
        let (mut final_, mut max, mut parcouru, mut ecart600) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        let mut premier = None;
        for k in 1..PAS {
            let (ea, eb) = (a.pas(commandes_simples(k)), b.pas(commandes_simples(k)));
            final_ = (0..3).map(|i| (ea.position[i] - eb.position[i]).powi(2)).sum::<f32>().sqrt();
            max = max.max(final_);
            if k == 599 {
                ecart600 = final_;
            }
            if final_ > 0.01 && premier.is_none() {
                premier = Some((k, eb.position, final_));
            }
            parcouru = (0..3).map(|i| (eb.position[i] - depart[i]).powi(2)).sum::<f32>().sqrt();
        }
        println!("{cle:<9} {:>9.3} {:>10.3} {:>10.3} {:>10.1}  premier écart > 1 cm : {premier:?}", ecart600 * 100.0, final_ * 100.0, max * 100.0, parcouru);
        // au-delà, une chute de dizaines de mètres amplifie les écarts de quelques millimètres des pièces : informatif
        assert!(ecart600 < 0.05, "{cle} : écart à 600 pas {ecart600} m (>= 5 cm)");
        assert!(parcouru > 1.0, "{cle} : la voiture d'origine n'a pas bougé");
        comparees += 1;
    }
    println!("{comparees} pistes comparées ; non convertibles : {}", if refusees.is_empty() { "aucune".into() } else { refusees.join(", ") });
}
