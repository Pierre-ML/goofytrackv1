//! Tests de la logique de course (les comparaisons avec le moteur d'origine sont dans `strox-ref`).

use super::*;
use crate::passage::{Boite, boite_voiture};

/// Une dalle plate de 20 m (dessus à y = 0,21), comme la pièce 25 du jeu.
fn dalle() -> Vec<f32> {
    let (a, h) = (10.0f32, 0.21f32);
    vec![-a, h, -a, a, h, a, a, h, -a, -a, h, -a, -a, h, a, a, h, a]
}

fn piece(id: u8, tuile: [i32; 3], ordre: i32) -> PiecePosee {
    PiecePosee { id, tuile, rotation: 0, axe: 0, ordre }
}

/// Une ligne droite de dalles vers −z, un point de passage à z = −40 et une arrivée à z = −80.
fn voiture_ligne() -> SimulationCourse {
    let mut c = Catalogue::nouveau();
    c.ajouter(25, &dalle(), None);
    c.ajouter(52, &dalle(), Some(Detecteur { genre: 0, centre: [0.0, 2.2, 0.0], taille: [10.5, 3.8, 1.0] }));
    c.ajouter(76, &dalle(), Some(Detecteur { genre: 1, centre: [0.0, 2.2, 0.0], taille: [10.5, 3.8, 2.0] }));
    let pieces: Vec<PiecePosee> = (0..40)
        .map(|k| {
            let id = match k {
                2 => 52,
                4 => 76,
                _ => 25,
            };
            piece(id, [0, 0, -4 * k], if id == 52 { 0 } else { -1 })
        })
        .collect();
    // le départ regarde vers −z (demi-tour autour de y, comme `getStartTransform`)
    SimulationCourse::nouvelle(&mut c, Reglages::default(), &pieces, &[], [0.0; 3], [0.0, 0.35, 0.0], [0.0, 1.0, 0.0, 0.0])
}

#[test]
fn pose_des_pieces() {
    let p = PiecePosee { id: 52, tuile: [-3, 2, 7], rotation: 0, axe: 0, ordre: 4 };
    assert_eq!(p.position(), [-15.0, 10.0, 35.0]);
    assert_eq!(p.orientation(), [0.0, 0.0, 0.0, 1.0]);
    // axe 0, rotation 2 : demi-tour autour de y ; hors table : identité
    assert_eq!(orientation(0, 2), [0.0, 1.0, 0.0, 0.0]);
    assert_eq!(orientation(9, 0), [0.0, 0.0, 0.0, 1.0]);
}

#[test]
fn boites_orientees() {
    let a = Boite { centre: [0.0; 3], axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], demi: [1.0; 3] };
    let mut b = a;
    b.centre = [1.9, 0.0, 0.0];
    assert!(a.recoupe(&b));
    b.centre = [2.1, 0.0, 0.0];
    assert!(!a.recoupe(&b));
    // tournée de 45° autour de y : son coin dépasse
    let s = std::f32::consts::FRAC_1_SQRT_2;
    b.axes = [[s, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, s]];
    b.centre = [2.3, 0.0, 0.0];
    assert!(a.recoupe(&b));
    // boîte de la voiture : décalée vers l'avant du châssis (−z local), au-dessus du centre de masse
    let v = boite_voiture([0.0; 3], [0.0, 0.0, 0.0, 1.0]);
    assert_eq!(v.centre, [0.0, 0.48, -0.15]);
}

#[test]
fn points_de_passage_puis_arrivee() {
    let mut v = voiture_ligne();
    let haut = Commandes { haut: true, ..Default::default() };
    let (mut passage, mut arrivee) = (None, None);
    for k in 0..8000 {
        v.pas(haut);
        assert_eq!(v.frames(), k + 1);
        if passage.is_none() && v.prochain_point() == 1 {
            passage = Some(k);
            assert!(v.course().reapparition.is_some());
        }
        if let Some(f) = v.pas_arrivee() {
            arrivee = Some(f);
            break;
        }
    }
    let (p, f) = (passage.expect("point de passage franchi"), arrivee.expect("arrivée franchie"));
    assert!(p > 0 && f > p + 1, "passage au pas {p}, arrivée au pas {f}");
}

#[test]
fn reapparition_au_point_de_passage_sur_le_front_montant() {
    let mut v = voiture_ligne();
    let haut = Commandes { haut: true, ..Default::default() };
    // sans point de passage franchi, reset ne replace pas la voiture
    for _ in 0..200 {
        v.pas(haut);
    }
    let avant = v.etat().vitesse_kmh;
    v.pas(Commandes { haut: true, reset: true, ..Default::default() });
    assert!(v.etat().vitesse_kmh > avant);
    v.pas(haut);
    while v.prochain_point() == 0 {
        v.pas(haut);
    }
    for _ in 0..500 {
        v.pas(haut);
    }
    let reset = Commandes { reset: true, ..Default::default() };
    v.pas(reset);
    let (p, q) = v.course().reapparition.unwrap();
    // pièce en (0, 0, −40) : réapparition 1,35 m en arrière dans son repère, 0,35 m au-dessus
    assert_eq!(p, [0.0, 0.35, -41.35]);
    assert_eq!(q, [0.0, 0.0, 0.0, 1.0]);
    let e = v.etat();
    assert!((e.position[2] - p[2]).abs() < 1e-4 && e.vitesse_kmh.abs() < 0.1, "{:?}", e.position);
    // reset tenu : pas de nouvelle réapparition, la voiture continue (ici, elle tombe et se pose)
    let avant = e.position;
    v.pas(reset);
    assert_ne!(avant, v.etat().position);
}

#[test]
fn coque_depuis_le_maillage() {
    let mut r = Reglages::default();
    let sommets: Vec<f32> = strox::coque::POINTS_COQUE.iter().flat_map(|p| [p[0], p[1] - 0.6, p[2]]).collect();
    appliquer_coque(&mut r, 0.6, &sommets);
    for (a, b) in r.points_coque.iter().zip(strox::coque::POINTS_COQUE.iter()) {
        for i in 0..3 {
            assert!((a[i] - b[i]).abs() < 1e-6);
        }
    }
    // un maillage d'une autre taille est ignoré
    appliquer_coque(&mut r, 0.6, &[0.0; 9]);
    assert_eq!(r.points_coque.len(), 48);
}
