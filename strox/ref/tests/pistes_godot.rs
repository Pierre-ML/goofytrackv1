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

/// Pistes où l'écart à 3000 pas dépasse 5 cm sans collision fautive (amplification d'écarts de surface de moins
/// d'un millimètre). L'écart naît au micromètre sur la route plate : le dessus des pièces d'origine varie de
/// quelques micromètres autour de 0,21 m (sommets en f32), le nôtre y est exactement (desert1 : 1 µm au pas 1340 ;
/// summer1 : 1 µm au pas 1709 ; winter5 : 30 µm au pas 637, sur le départ). Il grossit quand la coque frotte le
/// bord d'un virage (37, desert1 : les anneaux d'origine sont rentrés de 0 à 1,1 mm d'un anneau à l'autre, sans loi
/// retrouvée, le bord refait est sur le cercle exact) ou d'une chicane (42, summer1 ; 41, winter5 : 0,2 mm), avec
/// les mêmes contacts des deux côtés (mêmes triangles, mêmes diagonales, distances à 0,9 mm près pour summer1,
/// 1,4 mm pour winter5, 3,4 mm pour desert1), et ne passe 1 cm qu'aux pas 2152, 2485 et 2099. Les premiers jeux de
/// contacts différents (pas 1815, 2368, 1861) n'apparaissent qu'à 0,7 mm d'écart ou plus : des points à 5 cm de la
/// coque, au seuil de prise en compte.
const CHAOTIQUES: [&str; 3] = ["summer1", "winter5", "desert1"];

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
        assert!(ecart600 < 0.05, "{cle} : écart à 600 pas {ecart600} m (>= 5 cm)");
        if !CHAOTIQUES.contains(&cle.as_str()) {
            assert!(final_ < 0.05, "{cle} : écart à {PAS} pas {final_} m (>= 5 cm)");
        }
        assert!(parcouru > 1.0, "{cle} : la voiture d'origine n'a pas bougé");
        comparees += 1;
    }
    println!("{comparees} pistes comparées ; non convertibles : {}", if refusees.is_empty() { "aucune".into() } else { refusees.join(", ") });
}

/// Les mêmes tableaux, bit à bit (`==` confond 0 et -0).
fn memes_bits(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
}

/// Le sable des fichiers de piste (écrits puis relus) est, bit à bit, celui de la fonction qui fabrique `apex-sand.js`
/// (`goofy_circuits::sand::sand_data`) : les tableaux que le jeu donne à `sand_add_part`.
#[test]
fn le_sable_des_pistes_est_celui_du_jeu() {
    let attendu = goofy_circuits::sand::sand_data(&racine().join("assets")).unwrap();
    assert!(!attendu.is_empty(), "aucune donnée de sable");
    let mut vues = Vec::new();
    for cle in pistes_mod::cles_des_pistes() {
        let relu = fichier::lire(&fichier::ecrire(&pistes_mod::convertir(&racine(), cle).unwrap())).unwrap();
        let mut avec_sable = 0;
        for t in &relu.types {
            match (attendu.get(&t.id), &t.sable) {
                (None, None) => {}
                (Some(a), Some(s)) => {
                    assert!(memes_bits(&a.fine, &s.fine), "{cle} {} : fine", t.id);
                    assert!(memes_bits(&a.sand, &s.sable), "{cle} {} : sable", t.id);
                    assert!(memes_bits(&a.half, &s.demi), "{cle} {} : demi", t.id);
                    match (&a.edge, &s.bord) {
                        (None, None) => {}
                        (Some(x), Some(y)) => assert!(memes_bits(x, y), "{cle} {} : bord", t.id),
                        _ => panic!("{cle} {} : présence du bord", t.id),
                    }
                    assert_eq!(s.fine.len() % 3, 0);
                    assert_eq!(s.demi.len(), 2 * s.fine.len() / 3);
                    assert_eq!(s.sable.len() % 3, 0);
                    avec_sable += 1;
                    vues.push(t.id);
                }
                (a, s) => panic!("{cle} {} : sable attendu {} et lu {}", t.id, a.is_some(), s.is_some()),
            }
        }
        println!("{cle} : {avec_sable} pièces avec sable");
    }
    // chaque donnée de sable a été retrouvée dans un fichier
    vues.sort_unstable();
    assert_eq!(vues, attendu.keys().copied().collect::<Vec<_>>());
    println!("{} pièces avec sable en tout", vues.len());
}
