//! Tests de l'interface du module (la logique de course est testée dans `strox-course` ; les comparaisons avec le moteur d'origine sont dans `strox-ref`).

use super::*;

/// Une dalle plate de 20 m (dessus à y = 0,21), comme la pièce 25 du jeu.
fn dalle() -> Vec<f32> {
    let (a, h) = (10.0f32, 0.21f32);
    vec![-a, h, -a, a, h, a, a, h, -a, -a, h, -a, -a, h, a, a, h, a]
}

fn piece(id: u8, tuile: [i32; 3], ordre: i32) -> Vec<u8> {
    let mut o = vec![id];
    for t in tuile {
        o.extend_from_slice(&t.to_le_bytes());
    }
    o.extend_from_slice(&[0, 0]);
    o.extend_from_slice(&ordre.to_le_bytes());
    o
}

/// Une ligne droite de dalles vers −z, un point de passage à z = −40 et une arrivée à z = −80.
fn moteur_ligne() -> Moteur {
    let mut m = Moteur::nouveau();
    m.ajouter_configuration(25, &dalle(), None, None);
    m.ajouter_configuration(52, &dalle(), Some(Detecteur { genre: 0, centre: [0.0, 2.2, 0.0], taille: [10.5, 3.8, 1.0] }), None);
    m.ajouter_configuration(76, &dalle(), Some(Detecteur { genre: 1, centre: [0.0, 2.2, 0.0], taille: [10.5, 3.8, 2.0] }), None);
    let mut pieces = Vec::new();
    for k in 0..40 {
        let z = -4 * k;
        let id = match k {
            2 => 52,
            4 => 76,
            _ => 25,
        };
        pieces.extend(piece(id, [0, 0, z], if id == 52 { 0 } else { -1 }));
    }
    // le départ regarde vers −z (demi-tour autour de y, comme `getStartTransform`)
    m.creer_voiture(7, &[], [0.0; 3], &pieces, [0.0, 0.35, 0.0], [0.0, 1.0, 0.0, 0.0]);
    m
}

#[test]
fn pieces_lues_comme_le_worker() {
    let o = [piece(52, [-3, 2, 7], 4), piece(25, [1, 0, -1], -1)].concat();
    let p = lire_pieces(&o);
    assert_eq!(p.len(), 2);
    assert_eq!(p[0], PiecePosee { id: 52, tuile: [-3, 2, 7], rotation: 0, axe: 0, ordre: 4 });
    assert_eq!(p[0].position(), [-15.0, 10.0, 35.0]);
    assert_eq!(p[1].ordre, -1);
}

#[test]
fn course_points_de_passage_puis_arrivee() {
    let mut m = moteur_ligne();
    let mut tampon = [0u8; etat::TAILLE_ETAT];
    let mut passage = None;
    let mut arrivee = None;
    for k in 0..8000 {
        let n = m.mettre_a_jour(7, Commandes { haut: true, ..Default::default() }, &mut tampon);
        assert!(n <= etat::TAILLE_ETAT);
        assert_eq!(u32::from_le_bytes(tampon[..4].try_into().unwrap()), 7);
        let frames = u32::from_le_bytes([tampon[4], tampon[5], tampon[6], 0]);
        assert_eq!(frames, k + 1);
        let c = m.voiture(7).unwrap().course();
        if passage.is_none() && c.prochain == 1 {
            passage = Some(k);
            assert!(c.reapparition.is_some());
            assert_eq!(tampon[11] & 4, 4);
        }
        if let Some(f) = c.arrivee {
            arrivee = Some(f);
            assert_eq!(tampon[11] & 2, 2);
            assert_eq!(u32::from_le_bytes([tampon[12], tampon[13], tampon[14], 0]), f);
            break;
        }
    }
    let (p, f) = (passage.expect("point de passage franchi"), arrivee.expect("arrivée franchie"));
    assert!(p > 0 && f > p + 1, "passage au pas {p}, arrivée au pas {f}");
}

#[test]
fn coque_depuis_le_maillage() {
    let mut m = Moteur::nouveau();
    let sommets: Vec<f32> = strox::coque::POINTS_COQUE.iter().flat_map(|p| [p[0], p[1] - 0.6, p[2]]).collect();
    m.initialiser_coque(0.6, &sommets);
    for (a, b) in m.reglages.points_coque.iter().zip(strox::coque::POINTS_COQUE.iter()) {
        for i in 0..3 {
            assert!((a[i] - b[i]).abs() < 1e-6);
        }
    }
    // un maillage d'une autre taille est ignoré
    m.initialiser_coque(0.6, &[0.0; 9]);
    assert_eq!(m.reglages.points_coque.len(), 48);
}

#[test]
fn miroir_du_chassis() {
    let mut m = moteur_ligne();
    let mut tampon = [0u8; etat::TAILLE_ETAT];
    for _ in 0..300 {
        m.mettre_a_jour(7, Commandes { haut: true, ..Default::default() }, &mut tampon);
    }
    let v = m.voiture_mut(7).unwrap();
    let miroir = *v.miroir();
    assert!(miroir[2] < -1.0, "la voiture roule vers −z : {miroir:?}");
    assert_eq!(miroir[6], 1.0 / 400.0);
    // une poussée écrite dans le miroir est reprise au pas suivant
    v.miroir_mut()[0] += 5.0;
    m.mettre_a_jour(7, Commandes::default(), &mut tampon);
    assert!(m.voiture(7).unwrap().miroir()[0] > 4.0);
}

#[test]
fn determinisme() {
    assert!(Moteur::nouveau().tester_determinisme());
}
