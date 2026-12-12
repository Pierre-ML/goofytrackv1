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

// ---------------------------------------------------------------- replay

use crate::replay::{self, Replay};

/// Une suite de commandes déterministe : gaz, virages, frein et quelques reset.
fn commandes_de_test(k: u32) -> Commandes {
    Commandes { haut: k % 700 < 600, droite: k % 400 > 330, bas: k % 900 > 860, gauche: k % 550 > 500, reset: k % 1300 == 1299 }
}

/// Joue `n` pas de la suite de test, puis renvoie le replay de la course.
fn jouer_et_enregistrer(v: &mut SimulationCourse, n: u32) -> Replay {
    let mut commandes = Vec::new();
    for k in 0..n {
        let c = commandes_de_test(k);
        commandes.push(c);
        v.pas(c);
    }
    Replay { cle_piste: "essai".into(), empreinte_piste: 42, commandes, pas_arrivee: v.pas_arrivee(), passages: v.passages().to_vec() }
}

#[test]
fn replay_aller_retour_en_octets() {
    let r = Replay {
        cle_piste: "spa é".into(),
        empreinte_piste: 0x0123_4567_89ab_cdef,
        commandes: (0..3000).map(commandes_de_test).collect(),
        pas_arrivee: Some(2999),
        passages: vec![120, 800, 1500],
    };
    let o = r.en_octets();
    assert_eq!(&o[..4], b"GTRP");
    assert_eq!(u16::from_le_bytes([o[4], o[5]]), 1);
    assert!(o.len() < 3000, "les commandes sont compressées en plages ({} octets)", o.len());
    assert_eq!(Replay::depuis_octets(&o).unwrap(), r);
    // sans arrivée ni commandes
    let vide = Replay { cle_piste: String::new(), empreinte_piste: 0, commandes: vec![], pas_arrivee: None, passages: vec![] };
    assert_eq!(Replay::depuis_octets(&vide.en_octets()).unwrap(), vide);
    // octet de commandes
    let c = Commandes { haut: true, droite: false, bas: true, gauche: true, reset: true };
    assert_eq!(replay::commandes_en_octet(c), 1 + 4 + 8 + 16);
    assert_eq!(replay::octet_en_commandes(29), c);
}

#[test]
fn replay_refuse_les_fichiers_invalides() {
    let r = Replay { cle_piste: "spa".into(), empreinte_piste: 7, commandes: vec![Commandes::default(); 10], pas_arrivee: Some(5), passages: vec![3] };
    let o = r.en_octets();
    // tronqué à toutes les longueurs
    for n in 0..o.len() {
        assert!(Replay::depuis_octets(&o[..n]).is_err(), "accepté tronqué à {n} octets");
    }
    // autre version, mauvais en-tête, octets en trop, octet de commandes invalide
    let mut v = o.clone();
    v[4] = 2;
    assert!(Replay::depuis_octets(&v).unwrap_err().contains("version"));
    let mut v = o.clone();
    v[0] = b'X';
    assert!(Replay::depuis_octets(&v).is_err());
    let mut v = o.clone();
    v.push(0);
    assert!(Replay::depuis_octets(&v).is_err());
    let mut v = o.clone();
    *v.last_mut().unwrap() = 0xff;
    assert!(Replay::depuis_octets(&v).is_err());
    // une plage annonçant des milliards de pas est refusée sans allouer
    let mut v = o;
    let n = v.len();
    v[n - 5..n - 1].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(Replay::depuis_octets(&v).is_err());
}

#[test]
fn empreinte_fnv1a() {
    assert_eq!(replay::empreinte(b""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(replay::empreinte(b"a"), 0xaf63_dc4c_8601_ec8c);
    assert_ne!(replay::empreinte(b"spa"), replay::empreinte(b"spb"));
}

/// Rejoue `replay` sur `neuve` et vérifie le même résultat au bit près que la course `v`.
fn verifier_rejeu(v: &SimulationCourse, mut neuve: SimulationCourse, replay: &Replay) {
    for c in &replay.commandes {
        neuve.pas(*c);
    }
    assert_eq!(neuve.pas_arrivee(), replay.pas_arrivee);
    assert_eq!(neuve.passages(), replay.passages.as_slice());
    assert_eq!(neuve.frames(), v.frames());
    assert_eq!(format!("{:?}", neuve.etat()), format!("{:?}", v.etat()));
}

#[test]
fn replay_rejoue_la_meme_course_en_memoire() {
    let mut v = voiture_ligne();
    let mut replay = jouer_et_enregistrer(&mut v, 6000);
    assert!(!replay.passages.is_empty(), "la course d'essai franchit au moins un point de passage");
    assert_eq!(v.passages().len(), usize::from(v.prochain_point()));
    assert!(replay.passages.windows(2).all(|p| p[0] < p[1]) && replay.passages.iter().all(|&p| p >= 1 && p <= 6000));
    // passe par le fichier binaire
    replay = Replay::depuis_octets(&replay.en_octets()).unwrap();
    verifier_rejeu(&v, voiture_ligne(), &replay);
}

#[test]
fn replay_rejoue_la_meme_course_sur_spa() {
    let chemin = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../godot/assets/pistes/spa.piste");
    let Ok(octets) = std::fs::read(&chemin) else { return };
    let fichier = fichier::lire(&octets).expect("spa.piste valide");
    let mut v = SimulationCourse::depuis_fichier(&fichier);
    let mut replay = jouer_et_enregistrer(&mut v, 3000);
    replay.cle_piste = fichier.cle.clone();
    replay.empreinte_piste = replay::empreinte(&octets);
    let replay = Replay::depuis_octets(&replay.en_octets()).unwrap();
    verifier_rejeu(&v, SimulationCourse::depuis_fichier(&fichier), &replay);
}
