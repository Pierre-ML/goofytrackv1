//! Tests du comportement d'ensemble (valeurs de référence : courses du moteur d'origine sur la
//! piste plate, `crates/goofy-physics-ref/courses/plate`).

use super::*;

/// Dalle plate de la piste d'essai (sommet à y = 0,21), départ comme dans le jeu.
fn simulation() -> Simulation {
    let mut piste = Piste::nouvelle();
    piste.ajouter_sol(0.0, 1.0);
    let y = 0.21;
    piste.ajouter_triangles(
        &[
            [[-1000.0, y, -1000.0], [-1000.0, y, 1000.0], [1000.0, y, 1000.0]],
            [[-1000.0, y, -1000.0], [1000.0, y, 1000.0], [1000.0, y, -1000.0]],
        ],
        1.0,
    );
    Simulation::nouvelle(piste, [3.3065464e-16, 0.35, 758.65], [0.0, 1.0, 0.0, 1.2246469e-16])
}

fn rien() -> Commandes {
    Commandes::default()
}

fn haut() -> Commandes {
    Commandes { haut: true, ..Default::default() }
}

#[test]
fn premier_pas_comme_l_original() {
    let mut s = simulation();
    let e = s.pas(rien());
    assert_eq!(e.pas, 1);
    // original : y = 0.34999016, suspensions 0.07899019 / 0.07899016, 4 roues au sol
    assert!((e.position[1] - 0.34999016).abs() < 1e-7, "{:?}", e.position);
    assert_eq!(e.contacts, [true; 4]);
    for l in e.suspension {
        assert!((l - 0.0789902).abs() < 1e-6, "{:?}", e.suspension);
    }
}

#[test]
fn hauteur_de_repos() {
    let mut s = simulation();
    let mut e = Etat::default();
    for _ in 0..5000 {
        e = s.pas(rien());
    }
    // original après 5 s : y = 0.34407827
    assert!((e.position[1] - 0.34407827).abs() < 1e-3, "{:?}", e.position);
}

#[test]
fn braquage_a_l_arret() {
    let mut s = simulation();
    let mut max = 0.0f32;
    for _ in 0..2000 {
        max = max.max(s.pas(Commandes { gauche: true, ..Default::default() }).braquage);
    }
    assert!((max - 0.41025807).abs() < 1e-3, "{max}");
}

#[test]
fn acceleration_et_freinage() {
    let mut s = simulation();
    let mut e = Etat::default();
    for _ in 0..1502 {
        e = s.pas(haut());
    }
    // original : 100 km/h en 1,502 s
    assert!((e.vitesse_kmh - 100.0).abs() < 2.0, "{}", e.vitesse_kmh);
    for _ in 0..3000 {
        e = s.pas(Commandes { bas: true, ..Default::default() });
    }
    assert!(e.vitesse_kmh < 0.0, "marche arrière attendue : {}", e.vitesse_kmh);
}

#[test]
fn deterministe() {
    let mut a = simulation();
    let mut b = simulation();
    for k in 0..3000u32 {
        let c = Commandes { haut: true, gauche: (k / 300) % 2 == 0, droite: (k / 300) % 2 == 1, ..Default::default() };
        let (ea, eb) = (a.pas(c), b.pas(c));
        assert_eq!(ea.position, eb.position);
        assert_eq!(ea.rotation, eb.rotation);
    }
}

#[test]
fn chute_sur_le_sol_sans_traverser() {
    // voiture lâchée à l'envers au-dessus du sol : la coque doit s'y poser
    let mut piste = Piste::nouvelle();
    piste.ajouter_sol(0.0, 1.0);
    let mut s = Simulation::nouvelle(piste, [0.0, 3.0, 0.0], [0.0, 0.0, 1.0, 0.0]);
    let mut e = Etat::default();
    for _ in 0..4000 {
        e = s.pas(rien());
    }
    assert!(e.position[1] > 0.1 && e.position[1] < 1.5, "{:?}", e.position);
    let v = e.vitesse_lineaire;
    assert!((v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt() < 0.1, "{v:?}");
}

#[test]
fn mur_de_triangles_arrete_la_voiture() {
    let mut piste = Piste::nouvelle();
    piste.ajouter_sol(0.0, 1.0);
    // mur vertical en z = −20, face à la voiture qui roule vers −z
    piste.ajouter_triangles(
        &[[[-10.0, 0.0, -20.0], [10.0, 0.0, -20.0], [10.0, 3.0, -20.0]], [[-10.0, 0.0, -20.0], [10.0, 3.0, -20.0], [-10.0, 3.0, -20.0]]],
        1.0,
    );
    let mut s = Simulation::nouvelle(piste, [0.0, 0.14, 0.0], [0.0, 1.0, 0.0, 0.0]);
    let mut e = Etat::default();
    for _ in 0..5000 {
        e = s.pas(haut());
    }
    assert!(e.position[2] > -20.0, "la voiture a traversé le mur : {:?}", e.position);
}

#[test]
fn coupure_du_moteur_en_l_air() {
    // voiture lâchée de 3 m, accélérateur enfoncé : la poussée est coupée après 0,2 s en l'air
    // et revient 0,2 s après le retour des roues au sol
    let mut piste = Piste::nouvelle();
    piste.ajouter_sol(0.0, 1.0);
    let mut s = Simulation::nouvelle(piste, [0.0, 3.0, 0.0], [0.0, 1.0, 0.0, 0.0]);
    let poussee = |s: &Simulation| s.vehicule().roues[2].force_moteur;
    s.pas(haut());
    assert!(poussee(&s) != 0.0, "poussée absente au premier pas");
    for _ in 0..149 {
        s.pas(haut());
    }
    assert!(poussee(&s) != 0.0, "poussée coupée avant 0,15 s");
    for _ in 0..60 {
        s.pas(haut());
    }
    assert_eq!(poussee(&s), 0.0, "poussée encore présente après 0,21 s en l'air");
    let mut au_sol = None;
    for k in 0..3000 {
        let e = s.pas(haut());
        if au_sol.is_none() && e.contacts.iter().all(|c| *c) {
            au_sol = Some(k);
        }
        if let Some(k0) = au_sol {
            if k - k0 < 150 {
                assert_eq!(poussee(&s), 0.0, "poussée revenue trop tôt (pas {k})");
            }
        }
    }
    assert!(au_sol.is_some(), "la voiture n'a pas atterri");
    assert!(poussee(&s) != 0.0, "poussée jamais revenue");
}

#[test]
fn fonctions_musl_au_bit_pres() {
    use maths::musl;
    // Valeurs de référence : powf de musl compilé (C d'Emscripten), sinf, cosf et atan2f du
    // portage de musl de la crate `libm` (même algorithme, comparés sur 20 millions de tirages).
    assert_eq!(musl::powf(232.3249, 1.55), 4649.9507);
    assert_eq!(musl::powf(46.0, 1.55), 377.81097);
    assert_eq!(musl::powf(1.5, -2.25), 0.4016009);
    assert_eq!(musl::sinf(0.25), 0.24740396);
    assert_eq!(musl::cosf(0.25), 0.9689124);
    assert_eq!(musl::sinf(123456.79), -0.99866086);
    assert_eq!(musl::cosf(123456.79), 0.05173495);
    // grands arguments : réduction de Payne et Hanek (`__rem_pio2_large`)
    assert_eq!(musl::sinf(1.0e10), -0.48750603);
    assert_eq!(musl::cosf(1.0e10), 0.87311965);
    assert_eq!(musl::sinf(3.0e38), 0.8749049);
    assert_eq!(musl::cosf(3.0e38), -0.48429477);
    assert_eq!(musl::atan2f(14.297366, -0.6265001), 1.6145875);
}

#[test]
fn premier_pas_de_braquage_au_bit_pres() {
    // `courses/plate/braquage_arret.csv`, pas 0 : braquage 0,0041025807 = (10 × 0,001) · 155 / 46^1,55.
    let mut sim = simulation();
    let e = sim.pas(Commandes { gauche: true, ..Default::default() });
    assert_eq!(e.braquage.to_bits(), 0.0041025807f32.to_bits());
}

#[test]
fn plafond_de_l_aide_egal_a_l_angle_max_a_basse_vitesse() {
    // Le plafond mesuré (au bit près) est l'angle maximal de braquage à la vitesse minimale.
    let r = Reglages::default();
    let angle_max = r.braquage_a / maths::musl::powf(r.braquage_vitesse_min, -r.braquage_exposant);
    assert_eq!(r.aide_max.to_bits(), angle_max.to_bits());
}
