//! Tests des systèmes du mod sur de vraies pistes (`godot/assets/pistes`) et sur une dalle fabriquée.

use super::*;
use goofy_logic::natif::endurance::ReglagesEndurance;
use strox_course::fichier::{self, PieceFichier, Sol, TypePiece};
use strox_course::replay::Replay;

fn piste(nom: &str) -> PisteFichier {
    let octets = std::fs::read(format!("{}/../../godot/assets/pistes/{nom}.piste", env!("CARGO_MANIFEST_DIR"))).unwrap();
    fichier::lire(&octets).unwrap()
}

/// Une grande dalle plate sans sable, départ au pied de la tuile `tuile_z` (5 m par tuile, la voiture roule vers -z).
fn dalle(tuile_z: i32) -> PisteFichier {
    let d = 2500.0;
    let triangles = vec![[[-d, 0.21, -d], [d, 0.21, d], [d, 0.21, -d]], [[-d, 0.21, -d], [-d, 0.21, d], [d, 0.21, d]]];
    PisteFichier {
        nom: "Dalle".into(),
        cle: "dalle".into(),
        auteur: String::new(),
        environnement: String::new(),
        types: vec![TypePiece { id: 233, triangles, frottement: 1.0, marge: 0.01, detecteur: None, depart: Some([0.0, 0.35, 0.0]), affichage: String::new(), sable: None }],
        pieces: vec![PieceFichier { id: 233, x: 0, y: 0, z: tuile_z, axe: 0, rotation: 0, ordre: Some(0) }],
        sol: Some(Sol { y: 0.0, frottement: 1.0, marge: 0.01 }),
    }
}

/// Tous les champs d'un état, en bits : l'égalité bit à bit se compare avec `==`.
fn bits(e: &Etat) -> Vec<u32> {
    let mut v = vec![e.pas];
    v.extend(e.position.iter().chain(&e.rotation).chain(&e.vitesse_lineaire).chain(&e.vitesse_angulaire).map(|x| x.to_bits()));
    v.push(e.vitesse_kmh.to_bits());
    v.extend(e.contacts.iter().map(|&c| u32::from(c)));
    v.extend(e.suspension.iter().map(|x| x.to_bits()));
    v.push(e.braquage.to_bits());
    v.push(u32::from(e.feu_stop));
    v
}

/// Des commandes qui changent toutes les 150 ms, déterministes : accélère presque toujours, tourne et freine parfois.
fn scenario(i: u32) -> Commandes {
    let bloc = u64::from(i / 150);
    let h = bloc.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 40;
    Commandes { haut: h % 7 != 0, droite: h % 5 == 1, bas: h % 11 == 3, gauche: h % 5 == 2, reset: false }
}

/// Droit devant, puis à gauche entre les pas 4 000 et 4 300 : sur Forest, la voiture quitte la route à gauche et finit dans le bac.
fn vers_le_bac(i: u32) -> Commandes {
    Commandes { haut: true, gauche: (4000..4300).contains(&i), ..Default::default() }
}

#[test]
fn piste_sans_sable_identique_a_la_course() {
    let f = piste("summer1");
    let mut jeu = SimulationJeu::depuis_fichier(&f);
    let mut course = SimulationCourse::depuis_fichier(&f);
    assert!(!jeu.a_du_sable());
    for i in 0..8000 {
        let c = scenario(i);
        assert_eq!(bits(&jeu.pas(c)), bits(&course.pas(c)), "pas {i}");
        assert_eq!(jeu.surface(), Surface::Route);
    }
    assert_eq!(jeu.passages(), course.passages());
    assert_eq!(jeu.pas_arrivee(), course.pas_arrivee());
    assert_eq!(jeu.prochain_point(), course.prochain_point());
}

#[test]
fn le_sable_filtre_les_commandes_et_le_rejeu_est_identique() {
    let f = piste("forest");
    let mut jeu = SimulationJeu::depuis_fichier(&f);
    assert!(jeu.a_du_sable());
    let mut libre = SimulationCourse::depuis_fichier(&f);
    let (mut en_sable, mut gaz_passe_dans_le_sable, mut sur_herbe) = (0u32, 0u32, 0u32);
    let mut enregistrement = Vec::new();
    let mut etats = Vec::new();
    for i in 0..9000 {
        let c = vers_le_bac(i);
        let avant = jeu.surface();
        let e = jeu.pas(c);
        libre.pas(c);
        enregistrement.push(c);
        etats.push(bits(&e));
        if avant == Surface::Sable {
            en_sable += 1;
            if jeu.simulation().vehicule().roues.iter().any(|r| r.r.motrice && r.force_moteur != 0.0) {
                gaz_passe_dans_le_sable += 1;
            }
        }
        if avant == Surface::Herbe {
            sur_herbe += 1;
        }
    }
    println!("pas dans le sable {en_sable}, accélérateur passé {gaz_passe_dans_le_sable}, sur l'herbe {sur_herbe}");
    assert!(en_sable > 1500, "la voiture doit rouler dans le bac ({en_sable} pas)");
    // l'accélérateur tenu ne passe que sur 4 pas de 20 dans le sable
    let part = f64::from(gaz_passe_dans_le_sable) / f64::from(en_sable);
    assert!((0.1..0.3).contains(&part), "part des pas où le moteur tire : {part}");
    // la preuve que le filtre a agi : la même suite de commandes brutes, sans filtre, ne finit pas au même endroit
    assert_ne!(bits(&libre.etat()), *etats.last().unwrap());
    let (a, b) = (libre.etat().position, jeu.etat().position);
    assert!((a[0] - b[0]).hypot(a[2] - b[2]) > 5.0, "{a:?} contre {b:?}");

    // rejeu par le format de replay : les commandes brutes, repassées par les mêmes filtres
    let replay = Replay { cle_piste: f.cle.clone(), empreinte_piste: 0, commandes: enregistrement, pas_arrivee: jeu.pas_arrivee(), passages: jeu.passages().to_vec() };
    let relu = Replay::depuis_octets(&replay.en_octets()).unwrap();
    let mut rejeu = SimulationJeu::depuis_fichier(&f);
    for (i, c) in relu.commandes.iter().enumerate() {
        assert_eq!(bits(&rejeu.pas(*c)), etats[i], "pas {i}");
    }
}

/// Un état fabriqué pour essayer l'endurance sans physique.
fn etat_fabrique(pas: u32, position: [f32; 3], kmh: f32) -> Etat {
    Etat { pas, position, vitesse_kmh: kmh, ..Etat::default() }
}

#[test]
fn les_jauges_sont_rendues_valides_comme_le_jeu() {
    assert_eq!(endurance::jauges_valides(5.0, 5.0, 5.0), [5.0; 3]);
    assert_eq!(endurance::jauges_valides(10.0, 10.0, 10.0).iter().sum::<f64>(), 15.0);
    assert_eq!(endurance::jauges_valides(0.0, 0.0, 0.0).iter().sum::<f64>(), 15.0);
    // hors bornes et NaN
    let j = endurance::jauges_valides(99.0, f64::NAN, -4.0);
    assert!(j.iter().all(|v| (0.0..=10.0).contains(v)) && j.iter().sum::<f64>() == 15.0, "{j:?}");
    // 8 + 5 + 5 = 18 : trois points retirés à la jauge la plus pleine, puis à la suivante
    assert_eq!(endurance::jauges_valides(8.0, 5.0, 5.0), [5.0, 5.0, 5.0]);
}

#[test]
fn l_endurance_use_le_carburant_et_filtre_a_sec() {
    let f = dalle(0);
    let jeu_reglage = ReglagesEndurance::depuis_jauges(0.0, 10.0, 5.0);
    println!("réglages (0, 10, 5) : {jeu_reglage:?}");
    let mut jeu = SimulationJeu::depuis_fichier(&f);
    assert!(jeu.etat_endurance().is_none());
    // une course de 1 minute : 15 fois plus de carburant brûlé
    jeu.activer_endurance(0.0, 10.0, 5.0, 15.0);
    let debut = jeu.etat_endurance().unwrap();
    assert_eq!((debut.carburant, debut.usure, debut.a_sec, debut.aux_stands), (debut.reservoir, 0.0, false, false));
    let mut libre = SimulationCourse::depuis_fichier(&f);
    let (mut precedent, mut a_sec_au_pas) = (debut.carburant, None);
    let mut vitesse_a_sec = 0.0f32;
    let mut enregistrement = Vec::new();
    let mut etats = Vec::new();
    for i in 0..40_000u32 {
        let c = Commandes { haut: true, ..Default::default() };
        let e = jeu.pas(c);
        libre.pas(c);
        enregistrement.push(c);
        etats.push(bits(&e));
        let s = jeu.etat_endurance().unwrap();
        assert!(s.carburant <= precedent, "le carburant ne remonte pas hors des stands");
        precedent = s.carburant;
        if s.a_sec && a_sec_au_pas.is_none() {
            a_sec_au_pas = Some(i);
        }
        if a_sec_au_pas.is_some() {
            vitesse_a_sec = e.vitesse_kmh;
        }
    }
    let fin = jeu.etat_endurance().unwrap();
    println!("réservoir {} L, à sec au pas {a_sec_au_pas:?}, usure {}, vitesse à sec {vitesse_a_sec} km/h", fin.reservoir, fin.usure);
    assert!(a_sec_au_pas.is_some(), "le réservoir doit se vider");
    assert_eq!(fin.carburant, 0.0);
    assert!(fin.usure > 0.0 && fin.usure <= 1.0);
    // à sec : la voiture rampe (limite de 60 km/h), alors qu'elle roulerait bien plus vite sans le filtre
    assert!(vitesse_a_sec < 70.0, "{vitesse_a_sec}");
    assert!(libre.etat().vitesse_kmh > 120.0, "{}", libre.etat().vitesse_kmh);
    // rejeu : mêmes commandes brutes, même endurance, même course
    let mut rejeu = SimulationJeu::depuis_fichier(&f);
    rejeu.activer_endurance(0.0, 10.0, 5.0, 15.0);
    for (i, c) in enregistrement.iter().enumerate() {
        assert_eq!(bits(&rejeu.pas(*c)), etats[i], "pas {i}");
    }
    assert_eq!(rejeu.etat_endurance(), jeu.etat_endurance());
    // désactivée, la voiture redevient libre
    rejeu.desactiver_endurance();
    assert!(rejeu.etat_endurance().is_none());
}

fn donnees_stands(garage: Option<[f64; 2]>) -> DonneesStands {
    // une route droite le long de -z, un point tous les 3 m ; les stands à droite (x > 0), voie des sections 10 à 60,
    // pleine largeur des sections 15 à 55, de 12 m à 20 m de l'axe
    let fine = (0..100).map(|i| [0.0, -3.0 * f64::from(i), 0.0, 9.0, 9.0]).collect();
    DonneesStands { fine, voie: [10, 60], pleine: (15..=55).collect(), cote: 1.0, interieur: Some(12.0), exterieur: 20.0, garage, origine: Some([0.0; 3]) }
}

#[test]
fn les_stands_reconnaissent_la_voie_et_le_box() {
    let s = Stands::nouveaux(donnees_stands(Some([20.0, 30.0]))).unwrap();
    // hors de la voie : sur la route, loin devant, trop haut
    assert_eq!(s.zone([0.0, 0.0, -90.0], [0.0; 3]), None);
    assert_eq!(s.zone([16.0, 0.0, -10.0], [0.0; 3]), None);
    assert_eq!(s.zone([16.0, 30.0, -90.0], [0.0; 3]), None);
    // dans la voie, avant le box : le chemin jusqu'au box est positif
    let z = s.zone([14.0, 0.0, -50.0], [0.0; 3]).unwrap();
    assert!(!z.dans_box && z.vers_box.unwrap() > 0.0, "{z:?}");
    // la section 15 est à 45 m ; le box de 20 à 30 m après la pleine largeur est vers z = -45 - 25 = -70
    let z = s.zone([18.0, 0.0, -70.0], [0.0; 3]).unwrap();
    assert!(z.dans_box && z.vers_box.unwrap().abs() < 1.0, "{z:?}");
    // trop près de la route pour le box (la voie de travail est entre 12,5 m et 20 m de l'axe)
    assert!(!s.zone([12.0, 0.0, -70.0], [0.0; 3]).unwrap().dans_box);
    // sans box à soi : au milieu des stands tout est box, aux bouts non
    let s = Stands::nouveaux(donnees_stands(None)).unwrap();
    assert!(s.zone([16.0, 0.0, -90.0], [0.0; 3]).unwrap().dans_box);
    assert!(!s.zone([16.0, 0.0, -48.0], [0.0; 3]).unwrap().dans_box);
    // des données absurdes sont refusées
    let mut mauvaises = donnees_stands(None);
    mauvaises.voie = [10, 500];
    assert!(Stands::nouveaux(mauvaises).is_err());
}

#[test]
fn aux_stands_plein_pneus_neufs_et_stop_and_go() {
    let mut e = endurance::EnduranceJeu::nouvelle(ReglagesEndurance::depuis_jauges(5.0, 5.0, 5.0), 1.0);
    // du carburant et de l'usure : 20 s au gaz, la position avance de 5 cm par pas pour que les pneus s'usent
    let mut pas = 0u32;
    let mut z = 0.0f32;
    for _ in 0..20_000 {
        pas += 1;
        z -= 0.05;
        e.apres_pas(Commandes { haut: true, bas: false, ..Default::default() }, &etat_fabrique(pas, [0.0, 0.0, z], 180.0), None);
    }
    let roulage = e.etat();
    assert!(roulage.carburant < roulage.reservoir && roulage.usure > 0.0, "{roulage:?}");
    // à l'arrêt dans son box : plein après 0,6 s, pneus neufs après 4 s
    let dans_box = Some(ZoneStands { dans_box: true, vers_box: Some(0.0) });
    for _ in 0..5000 {
        pas += 1;
        e.apres_pas(Commandes::default(), &etat_fabrique(pas, [0.0, 0.0, z], 0.0), dans_box);
    }
    let apres = e.etat();
    assert!(apres.aux_stands && !apres.trop_vite_stands);
    assert!((apres.reservoir - apres.carburant) < 0.01, "plein : {apres:?}");
    assert_eq!(apres.usure, 0.0, "pneus neufs : {apres:?}");
    // trop vite dans la voie (150 km/h) pendant 2,1 s : un stop-and-go est dû
    let voie = Some(ZoneStands { dans_box: false, vers_box: Some(10.0) });
    for _ in 0..2100 {
        pas += 1;
        e.apres_pas(Commandes::default(), &etat_fabrique(pas, [0.0, 0.0, z], 150.0), voie);
    }
    assert!(e.etat().trop_vite_stands);
    assert_eq!(e.etat().penalites, 1);
    // arrêté dans le box : tenu 5 s (limite de vitesse à 0,5 km/h), puis libéré
    let mut a_ete_tenue = false;
    for _ in 0..5100 {
        pas += 1;
        let avant = e.filtrer(Commandes { haut: true, ..Default::default() }, pas);
        a_ete_tenue |= !avant.haut || e.etat().penalites > 0;
        e.apres_pas(Commandes::default(), &etat_fabrique(pas, [0.0, 0.0, z], 0.0), dans_box);
    }
    assert!(a_ete_tenue);
    assert_eq!(e.etat().penalites, 0, "{:?}", e.etat());
}

/// Les états d'une voiture A qui fonce sur B, arrêtée 20 m devant, tous deux suivis par l'autre.
fn choc_a_contre_b() -> (Vec<Vec<u32>>, Vec<Vec<u32>>, u32, bool, f32) {
    let mut a = SimulationJeu::depuis_fichier(&dalle(0));
    let mut b = SimulationJeu::depuis_fichier(&dalle(-4));
    let (vu_par_a, vu_par_b) = (a.ajouter_obstacle(), b.ajouter_obstacle());
    let (mut etats_a, mut etats_b, mut contacts, mut bruit) = (Vec::new(), Vec::new(), 0, false);
    let mut vitesse_max_b = 0.0f32;
    for _ in 0..6000 {
        // la page remet les voitures distantes à jour avant chaque pas
        let (ea, eb) = (a.etat().clone(), b.etat().clone());
        let pose = |e: &Etat| (e.position.map(f64::from), e.rotation.map(f64::from), e.vitesse_lineaire.map(f64::from), f64::from(e.vitesse_angulaire[1]));
        let (p, q, v, w) = pose(&eb);
        a.mettre_a_jour_obstacle(vu_par_a, p, q, v, w);
        let (p, q, v, w) = pose(&ea);
        b.mettre_a_jour_obstacle(vu_par_b, p, q, v, w);
        let e = a.pas(Commandes { haut: true, ..Default::default() });
        let f = b.pas(Commandes::default());
        contacts += a.contacts() + b.contacts();
        bruit |= a.choc().is_some() || b.choc().is_some();
        vitesse_max_b = vitesse_max_b.max(f.vitesse_lineaire[2].abs());
        etats_a.push(bits(&e));
        etats_b.push(bits(&f));
    }
    (etats_a, etats_b, contacts, bruit, vitesse_max_b)
}

#[test]
fn deux_voitures_qui_se_rentrent_dedans() {
    let (a, b, contacts, bruit, vitesse_b) = choc_a_contre_b();
    println!("contacts {contacts}, bruit {bruit}, vitesse max de B {vitesse_b} m/s");
    assert!(contacts > 0, "aucun contact");
    assert!(bruit, "le choc doit faire du bruit");
    // la réponse a été appliquée : B, arrêtée, a été poussée ; sans obstacle elle ne bougerait jamais
    assert!(vitesse_b > 0.5, "B n'a pas bougé : {vitesse_b}");
    // déterministe
    let (a2, b2, contacts2, _, _) = choc_a_contre_b();
    assert_eq!((a, b, contacts), (a2, b2, contacts2));
    // sans obstacle, A traverse B sans rien sentir : la fin de course n'est pas la même
    let mut libre = SimulationJeu::depuis_fichier(&dalle(0));
    let mut fin = None;
    for _ in 0..6000 {
        fin = Some(libre.pas(Commandes { haut: true, ..Default::default() }));
    }
    assert_ne!(bits(&fin.unwrap()), choc_a_contre_b().0.pop().unwrap());
}

#[test]
fn un_obstacle_jamais_mis_a_jour_n_existe_pas() {
    let mut a = SimulationJeu::depuis_fichier(&dalle(0));
    let mut libre = SimulationJeu::depuis_fichier(&dalle(0));
    let id = a.ajouter_obstacle();
    for _ in 0..2000 {
        let c = Commandes { haut: true, ..Default::default() };
        assert_eq!(bits(&a.pas(c)), bits(&libre.pas(c)));
        assert_eq!(a.contacts(), 0);
    }
    a.retirer_obstacle(id);
    a.mettre_a_jour_obstacle(id, [0.0; 3], [0.0, 0.0, 0.0, 1.0], [0.0; 3], 0.0); // identifiant retiré : sans effet
}

#[test]
fn la_boite_suit_la_course_sans_toucher_a_la_physique() {
    let mut jeu = SimulationJeu::depuis_fichier(&dalle(0));
    jeu.definir_carrosserie(CARROSSERIE_CALIBRA);
    let mut rapport_max = 0;
    for _ in 0..12_000 {
        jeu.pas(Commandes { haut: true, ..Default::default() });
        rapport_max = rapport_max.max(jeu.rapport());
        assert!((0..=12).contains(&jeu.voyants()) && jeu.regime().is_finite());
    }
    assert!((3..=5).contains(&rapport_max), "rapport max {rapport_max}");
    // à l'arrêt après l'arrivée du moteur : point mort
    jeu.definir_en_marche(false);
    for _ in 0..3000 {
        jeu.pas(Commandes::default());
    }
}
