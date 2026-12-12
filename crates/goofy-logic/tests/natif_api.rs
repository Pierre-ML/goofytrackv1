//! L'API sûre `goofy_logic::natif` sur des cas simples et lisibles (la parité bit à bit avec le jeu est dans
//! `parite_native.rs`).

use goofy_logic::natif::{self, endurance, BoiteDeVitesses, Obstacle, Sable, Sonde, Surface, SABLE_FREIN, SABLE_GAZ};

/// Une route droite le long de z (x = 0), un point tous les 3 m, demi-largeur 5, un bac de 10 m à droite, des bords à 30 m.
fn route() -> Sable {
    let n = 40;
    let (mut fine, mut sable, mut demi, mut bord) = (vec![], vec![], vec![], vec![]);
    for i in 0..n {
        fine.extend_from_slice(&[0.0, -3.0 * i as f64, 0.0]);
        sable.extend_from_slice(&[i as f64, 0.0, 10.0]);
        demi.extend_from_slice(&[5.0, 5.0]);
        bord.extend_from_slice(&[30.0, 30.0]);
    }
    let mut s = Sable::nouveau();
    assert_eq!(s.ajouter_piece(&fine, &sable, &demi, Some(&bord)), 0);
    assert_eq!(s.ajouter_piece(&fine, &sable, &demi, None), 1);
    s
}

#[test]
fn le_sable_situe_la_voiture() {
    let s = route();
    let (x_sable, x_herbe) = if s.surface(0, 8.0, 0.0, -60.0) == Surface::Sable { (8.0, -8.0) } else { (-8.0, 8.0) };
    assert_eq!(s.surface(0, x_sable, 0.0, -60.0), Surface::Sable);
    assert_eq!(s.surface(0, x_herbe, 0.0, -60.0), Surface::Herbe);
    assert_eq!(s.surface(1, x_herbe, 0.0, -60.0), Surface::Route); // sans bords : pas d'herbe
    assert_eq!(s.surface(0, 0.0, 0.0, -60.0), Surface::Route);
    assert_eq!(s.surface(0, x_sable, 2.0, -60.0), Surface::Route); // en vol
    assert_eq!(s.surface(7, x_sable, 0.0, -60.0), Surface::Route); // pièce inconnue
    assert_eq!(s.surface(0, f64::NAN, 0.0, -60.0), Surface::Route);
}

#[test]
fn le_filtre_du_sable() {
    assert_eq!(natif::controles_sable(Surface::Route, 3.0, 50.0), SABLE_GAZ);
    assert_eq!(natif::controles_sable(Surface::Sable, 3.0, 50.0), SABLE_GAZ);
    assert_eq!(natif::controles_sable(Surface::Sable, 4.0, 50.0), 0);
    assert_eq!(natif::controles_sable(Surface::Sable, 14.0, 50.0), SABLE_FREIN);
    assert_eq!(natif::controles_sable(Surface::Herbe, 8.0, 50.0), 0);
    // l'accélérateur coupé, le frein pris tout seul
    assert_eq!(natif::filtrer_commandes_sable(Surface::Sable, 14.0, 50.0, true, false), (false, true));
    assert_eq!(natif::filtrer_commandes_sable(Surface::Route, 14.0, 50.0, true, false), (true, false));
}

#[test]
fn la_boite_demarre_en_premiere_et_monte_les_rapports() {
    let mut b = BoiteDeVitesses::nouvelle(0);
    let son = b.moteur(0.0, true, false, false, true, true, 1.0);
    assert_eq!(b.rapport(), 1.0);
    assert_eq!(son.hauteur, 0.7 + (2.0 - 0.7) * (0.55 - 0.3) / (1.0 - 0.3));
    let son = b.moteur(99.0, true, false, false, true, true, 1.5);
    assert_eq!(b.rapport(), 2.0);
    assert!(son.coupure && son.gain < 0.1);
    assert!(b.voyants() >= 0.0 && b.voyants() <= 12.0);
    // le compteur n'avance pas quand le son joue
    assert!(!b.hud(99.0, true, false, true, 1.6));
    assert!(b.hud(99.0, true, false, true, 1.8));
    // la Laguna GT : six rapports
    let mut l = BoiteDeVitesses::nouvelle(3);
    l.moteur(0.0, true, false, false, true, true, 1.0);
    l.moteur(70.0, true, false, false, true, true, 1.5);
    assert_eq!(l.rapport(), 2.0);
}

#[test]
fn l_endurance() {
    let g = endurance::ReglagesEndurance::depuis_jauges(5.0, 5.0, 5.0);
    assert_eq!(g.reservoir, 80.0);
    let vide = endurance::limites(true, false, 0.5, g.gaz, g.fatigue_freins);
    assert_eq!((vide.gaz, vide.vmax), (0.3, 60.0 / 3.6));
    let l = endurance::limites(false, false, 0.0, 0.9, 0.3);
    let c = endurance::Commandes { haut: true, droite: true, bas: false, gauche: false };
    // au pas 3 du cycle de 20 tout passe ; au pas 13 l'accélérateur à 0,5 ne passe plus
    let demi = endurance::LimitesEndurance { gaz: 0.5, ..l };
    assert!(endurance::controles(c, 3.0, 10.0, &demi).haut);
    assert!(!endurance::controles(c, 13.0, 10.0, &demi).haut);
    assert_eq!(endurance::vitesse(0.01), 10.0);
    assert_eq!(endurance::vitesse(5.0), 0.0);
    assert_eq!(endurance::carburant(1.0, false, 1.0, 1000.0), 1.0 - 0.02);
    assert_eq!(endurance::plein(10.0, 11.0, 1000.0), 11.0);
    assert!(endurance::trop_vite(100.6) && !endurance::trop_vite(100.5));
    // une réapparition ne use pas les pneus
    assert_eq!(endurance::usure_pneus(0.2, 500.0, 100.0, false, false, false, 100.0, 1.0), 0.2);
}

#[test]
fn un_choc_de_face() {
    let mut o = Obstacle::nouveau(0.0, 0.0);
    o.mettre_a_jour(0.0, 0.0, 3.0, 0.0, 1.0, 0.0, 0.0, 0.0);
    let propre = [0.0, 0.0, 0.0, 0.0, 1.0];
    // apparue dans la voiture : pas solide
    assert_eq!(o.sonder(&propre), Sonde::NonArme);
    // loin : armée
    o.bloc_mut()[2] = 20.0;
    assert_eq!(o.sonder(&propre), Sonde::Loin);
    o.bloc_mut()[2] = 3.5;
    o.bloc_mut()[12] = 120.0; // âge : n'avance plus seule
    assert_eq!(o.sonder(&propre), Sonde::Contact);
    let r = o.reponse(&propre, 0.0, 10.0, 0.0, 1.0 / 1000.0, 1.0 / 500.0);
    assert!(r.pousse && r.dvz < 0.0 && r.bruit.is_some());
    assert!(o.bloc()[9] > 0.0, "l'autre voiture doit rouler plus loin");
    // la direction et la distance
    assert_eq!(natif::direction_voiture([0.0, 0.0, 0.0, 1.0], [0.0, 1.0]), [0.0, 1.0]);
    assert_eq!(natif::distance3([0.0, 0.0, 0.0], [3.0, 4.0, 0.0]), 5.0);
    assert_eq!(natif::avance(1000.0, 600.0, 400.0), 0.05);
}
