//! Parité natif / wasm : les fonctions de goofy-logic appelées en natif (comme le fera la GDExtension de Godot) doivent
//! rendre, au bit près, ce que le wasm du jeu rend avec les `Math.*` de V8.
//!
//! Les références viennent de `parity/reference.mjs`, qui joue des scénarios sur `goofy_logic.wasm` et écrit les entrées et
//! les sorties dans `target/goofy-logic-parite/*.f64`. Ce test relit ces fichiers, rappelle les mêmes fonctions (l'API
//! `goofy_logic::natif` pour le sable, l'endurance, la boîte de vitesses et les collisions ; `goofy_logic::js` pour les
//! fonctions mathématiques) et compare avec `f64::to_bits` (deux NaN sont égaux : JavaScript n'en a qu'un).
//!
//! Pour fabriquer les références :
//!   cargo build -p goofy-logic --release --target wasm32-unknown-unknown
//!   node crates/goofy-logic/parity/reference.mjs

#![allow(clippy::chunks_exact_to_as_chunks)]

use goofy_logic::js;
use goofy_logic::natif::{self, endurance, BoiteDeVitesses, Obstacle, Pose, Sable, Sonde, Surface};
use std::path::PathBuf;

// ------------------------------------------------------------------ lecture des références
fn lire(nom: &str) -> Vec<f64> {
    let chemin = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/goofy-logic-parite")
        .join(nom);
    let octets = std::fs::read(&chemin).unwrap_or_else(|_| {
        panic!(
            "la référence {} manque : lancez d'abord\n  cargo build -p goofy-logic --release --target wasm32-unknown-unknown\n  node crates/goofy-logic/parity/reference.mjs",
            chemin.display()
        )
    });
    octets.chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect()
}

/// Égalité des bits (deux NaN sont égaux).
fn egaux(a: f64, b: f64) -> bool {
    (a.is_nan() && b.is_nan()) || a.to_bits() == b.to_bits()
}

/// Compte les écarts et garde les premiers pour le message d'échec.
#[derive(Default)]
struct Ecarts {
    nom: &'static str,
    comparaisons: usize,
    ecarts: usize,
    exemples: Vec<String>,
}

impl Ecarts {
    fn nouveau(nom: &'static str) -> Ecarts {
        Ecarts { nom, ..Default::default() }
    }

    fn comparer(&mut self, attendu: f64, obtenu: f64, contexte: impl FnOnce() -> String) {
        self.comparaisons += 1;
        if !egaux(attendu, obtenu) {
            self.ecarts += 1;
            if self.exemples.len() < 6 {
                self.exemples.push(format!(
                    "{} : wasm {:e} ({:016x}), natif {:e} ({:016x})",
                    contexte(),
                    attendu,
                    attendu.to_bits(),
                    obtenu,
                    obtenu.to_bits()
                ));
            }
        }
    }

    fn fin(self) {
        println!("{} : {} comparaisons, {} écarts", self.nom, self.comparaisons, self.ecarts);
        assert!(
            self.ecarts == 0,
            "{} : {} écarts sur {} comparaisons, par exemple\n  {}",
            self.nom,
            self.ecarts,
            self.comparaisons,
            self.exemples.join("\n  ")
        );
    }
}

// ------------------------------------------------------------------ le générateur de parity/outils.mjs
struct Alea(u32);

impl Alea {
    fn u32(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(0x9e3779b9);
        let mut z = self.0;
        z = (z ^ (z >> 16)).wrapping_mul(0x85ebca6b);
        z = (z ^ (z >> 13)).wrapping_mul(0xc2b2ae35);
        z ^ (z >> 16)
    }
    fn unite(&mut self) -> f64 {
        let a = (self.u32() >> 5) as f64;
        let b = (self.u32() >> 6) as f64;
        (a * 67108864.0 + b) / 9007199254740992.0
    }
    fn bits(&mut self) -> f64 {
        let haut = self.u32() as u64;
        let bas = self.u32() as u64;
        f64::from_bits((haut << 32) | bas)
    }
    fn entre(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unite()
    }
    fn entier(&mut self, n: u32) -> usize {
        (self.u32() % n) as usize
    }
}

// ------------------------------------------------------------------ fonctions mathématiques (parity/maths.mjs)
const SPECIALES: [f64; 30] = [
    0.0,
    -0.0,
    1.0,
    -1.0,
    0.5,
    -0.5,
    2.0,
    std::f64::consts::PI,
    -std::f64::consts::PI,
    std::f64::consts::FRAC_PI_2,
    std::f64::consts::FRAC_PI_4,
    2.0 * std::f64::consts::PI,
    1e22,
    -1e22,
    1e-300,
    5e-324,
    1.7976931348623157e308,
    f64::INFINITY,
    f64::NEG_INFINITY,
    f64::NAN,
    0.1,
    1.0 / 3.0,
    2.2,
    709.78,
    -745.13,
    710.0,
    1e300,
    1e-5,
    8.5e-9,
    3.2e-9,
];
const EXPOSANTS: [f64; 15] = [
    2.2,
    0.8,
    1.3,
    0.5,
    2.0,
    3.0,
    -1.0,
    1.0 / 3.0,
    -0.5,
    10.0,
    0.4545,
    1.0,
    0.0,
    -2.2,
    7.5,
];

fn valeur(a: &mut Alea, mode: usize) -> f64 {
    match mode {
        0 => a.entre(-1.0, 1.0),
        1 => a.entre(-10.0, 10.0),
        2 => a.entre(-100.0, 100.0),
        3 => a.entre(-1e4, 1e4),
        4 => a.entre(-1e-3, 1e-3),
        5 => {
            let signe = if a.u32() & 1 != 0 { -1.0 } else { 1.0 };
            let e = a.entier(80) as i32;
            // 2^(e - 40), exact
            signe * a.unite() * f64::from_bits(((1023 + e - 40) as u64) << 52)
        }
        6 => a.bits(),
        7 => SPECIALES[a.entier(30)],
        8 => (a.entier(4001) as f64 - 2000.0) * std::f64::consts::FRAC_PI_2 + a.entre(-1.0, 1.0) * 1e-9,
        _ => a.entre(-7.0, 7.0),
    }
}

/// Compare une fonction d'un argument.
fn maths_un(nom: &'static str, graine: u32, f: fn(f64) -> f64, special_exp: bool) {
    let sorties = lire(&format!("maths_{nom}.f64"));
    let mut a = Alea(graine);
    let mut e = Ecarts::nouveau(nom);
    for (i, &attendu) in sorties.iter().enumerate() {
        let x = if special_exp && i % 10 == 9 {
            a.entre(-750.0, 710.0)
        } else {
            valeur(&mut a, i % 10)
        };
        e.comparer(attendu, f(x), || format!("{nom}({x:e})"));
    }
    e.fin();
}

#[test]
fn maths_sin() {
    maths_un("sin", 0x51ab0001, js::sin, false);
}

#[test]
fn maths_cos() {
    maths_un("cos", 0x51ab0002, js::cos, false);
}

#[test]
fn maths_exp() {
    maths_un("exp", 0x51ab0003, js::exp, true);
}

#[test]
fn maths_atan2() {
    let sorties = lire("maths_atan2.f64");
    let mut a = Alea(0x51ab0004);
    let mut e = Ecarts::nouveau("atan2");
    for (i, &attendu) in sorties.iter().enumerate() {
        let y = valeur(&mut a, i % 10);
        let x = valeur(&mut a, (i / 10) % 10);
        e.comparer(attendu, js::atan2(y, x), || format!("atan2({y:e}, {x:e})"));
    }
    e.fin();
}

#[test]
fn maths_hypot() {
    for (nom, k, graine) in [
        ("hypot2", 2usize, 0x51ab0012u32),
        ("hypot3", 3, 0x51ab0013),
        ("hypot4", 4, 0x51ab0014),
    ] {
        let sorties = lire(&format!("maths_{nom}.f64"));
        let mut a = Alea(graine);
        let mut e = Ecarts::nouveau(nom);
        for (i, &attendu) in sorties.iter().enumerate() {
            let mut reste = i;
            let mut v = [0.0f64; 4];
            for x in v.iter_mut().take(k) {
                *x = valeur(&mut a, reste % 10);
                reste /= 10;
            }
            let obtenu = match k {
                2 => js::hypot(v[0], v[1]),
                3 => js::hypot3(v[0], v[1], v[2]).unwrap(),
                _ => js::hypot4(v[0], v[1], v[2], v[3]).unwrap(),
            };
            e.comparer(attendu, obtenu, || format!("{nom}({:?})", &v[..k]));
        }
        e.fin();
    }
}

/// `pow` : V8 appelle la bibliothèque C de la machine où il tourne, dont la version change le dernier bit de quelques appels
/// sur dix mille (voir `v8::pow`). Ni le sable, ni l'endurance, ni la boîte, ni les collisions ne s'en servent (seulement les
/// décors) : ici on exige au plus un ulp d'écart et moins de 0,1 % d'appels différents.
#[test]
fn maths_pow() {
    let sorties = lire("maths_pow.f64");
    let mut a = Alea(0x51ab0005);
    let mut differents = 0usize;
    let mut pire = 0u64;
    let mut exemples = vec![];
    for (i, &attendu) in sorties.iter().enumerate() {
        let base = if i % 11 == 0 { a.unite() } else { valeur(&mut a, i % 10) };
        let e = if a.u32() & 1 != 0 {
            EXPOSANTS[a.entier(15)]
        } else {
            valeur(&mut a, (i / 10) % 10)
        };
        let obtenu = js::pow(base, e);
        if !egaux(attendu, obtenu) {
            differents += 1;
            let ulps = if attendu.is_finite() && obtenu.is_finite() && attendu.is_sign_negative() == obtenu.is_sign_negative() {
                attendu.to_bits().abs_diff(obtenu.to_bits())
            } else {
                u64::MAX
            };
            pire = pire.max(ulps);
            if exemples.len() < 5 {
                exemples.push(format!("pow({base:e}, {e:e}) : wasm {attendu:e}, natif {obtenu:e}"));
            }
        }
    }
    println!(
        "pow : {} appels, {} différents d'un dernier bit, écart maximal {} ulp",
        sorties.len(),
        differents,
        pire
    );
    assert!(pire <= 1, "pow : écart de plus d'un ulp : {}", exemples.join(" ; "));
    assert!(
        differents * 1000 < sorties.len(),
        "pow : {differents} appels différents sur {} : {}",
        sorties.len(),
        exemples.join(" ; ")
    );
}

// ------------------------------------------------------------------ sable
fn surface_depuis_code(code: f64) -> Surface {
    match code as i32 {
        1 => Surface::Sable,
        2 => Surface::Herbe,
        _ => Surface::Route,
    }
}

#[test]
fn sable() {
    let pieces = lire("sable_pieces.f64");
    let mut sable = Sable::nouveau();
    let nombre = pieces[0] as usize;
    let mut i = 1;
    for _ in 0..nombre {
        let (n, n_sable, avec_bord) = (pieces[i] as usize, pieces[i + 1] as usize, pieces[i + 2] != 0.0);
        i += 3;
        let fine = &pieces[i..i + 3 * n];
        i += 3 * n;
        let s = &pieces[i..i + 3 * n_sable];
        i += 3 * n_sable;
        let demi = &pieces[i..i + 2 * n];
        i += 2 * n;
        let bord = if avec_bord {
            let b = &pieces[i..i + 2 * n];
            i += 2 * n;
            Some(b)
        } else {
            None
        };
        sable.ajouter_piece(fine, s, demi, bord);
    }
    assert_eq!(i, pieces.len());
    assert_eq!(sable.nombre_de_pieces(), nombre);

    let mut e = Ecarts::nouveau("sable : surface");
    let mut vus = [0usize; 3];
    for r in lire("sable_surface.f64").chunks_exact(5) {
        let piece = if r[0] < 0.0 { usize::MAX } else { r[0] as usize };
        let obtenu = sable.surface(piece, r[1], r[2], r[3]);
        let attendu = surface_depuis_code(r[4]);
        vus[r[4] as usize] += 1;
        e.comparer(r[4], if obtenu == attendu { r[4] } else { -1.0 }, || {
            format!("surface(piece {}, {:e}, {:e}, {:e}) natif {:?}", r[0], r[1], r[2], r[3], obtenu)
        });
    }
    assert!(
        vus.iter().all(|&v| v > 100),
        "le scénario doit rencontrer les trois surfaces : {vus:?}"
    );
    e.fin();

    let mut e = Ecarts::nouveau("sable : commandes");
    for r in lire("sable_controles.f64").chunks_exact(4) {
        let surface = surface_depuis_code(r[0]);
        let bits = natif::controles_sable(surface, r[1], r[2]);
        e.comparer(r[3], bits as f64, || {
            format!("controles_sable({surface:?}, {:e}, {:e})", r[1], r[2])
        });
        // la composition avec les touches du pilote, comme apex-sand.js
        for (haut, bas) in [(false, false), (true, false), (false, true), (true, true)] {
            let (h, b) = natif::filtrer_commandes_sable(surface, r[1], r[2], haut, bas);
            let attendu_bits = r[3] as u8;
            assert_eq!((h, b), (haut && attendu_bits & 1 != 0, bas || attendu_bits & 2 != 0));
        }
    }
    e.fin();
}

// ------------------------------------------------------------------ endurance
fn bit(x: f64) -> bool {
    x != 0.0
}

#[test]
fn endurance() {
    let mut e = Ecarts::nouveau("endurance : réglages");
    for r in lire("endurance_reglages.f64").chunks_exact(8) {
        let g = endurance::ReglagesEndurance::depuis_jauges(r[0], r[1], r[2]);
        for (k, v) in [g.reservoir, g.gaz, g.consommation, g.usure, g.fatigue_freins]
            .into_iter()
            .enumerate()
        {
            e.comparer(r[3 + k], v, || format!("reglages({:e}, {:e}, {:e})[{k}]", r[0], r[1], r[2]));
        }
    }
    e.fin();

    let mut e = Ecarts::nouveau("endurance : commandes");
    for r in lire("endurance_controles.f64").chunks_exact(11) {
        let commandes = endurance::Commandes {
            haut: bit(r[0]),
            droite: bit(r[1]),
            bas: bit(r[2]),
            gauche: bit(r[3]),
        };
        let limites = endurance::LimitesEndurance {
            gaz: r[6],
            direction: r[7],
            frein: r[8],
            vmax: r[9],
        };
        let c = endurance::controles(commandes, r[4], r[5], &limites);
        let bits = (c.haut as i32) | ((c.droite as i32) << 1) | ((c.bas as i32) << 2) | ((c.gauche as i32) << 3);
        e.comparer(r[10], bits as f64, || {
            format!("controles({:?}, {:e}, {:e}, {:?})", commandes, r[4], r[5], limites)
        });
    }
    e.fin();

    let mut e = Ecarts::nouveau("endurance : vitesse, carburant, usure, plein, limite, limites");
    for r in lire("endurance_vitesse.f64").chunks_exact(2) {
        e.comparer(r[1], endurance::vitesse(r[0]), || format!("vitesse({:e})", r[0]));
    }
    for r in lire("endurance_carburant.f64").chunks_exact(5) {
        e.comparer(r[4], endurance::carburant(r[0], bit(r[1]), r[2], r[3]), || {
            format!("carburant({:?})", r)
        });
    }
    for r in lire("endurance_usure.f64").chunks_exact(9) {
        e.comparer(
            r[8],
            endurance::usure_pneus(r[0], r[1], r[2], bit(r[3]), bit(r[4]), bit(r[5]), r[6], r[7]),
            || format!("usure_pneus({:?})", r),
        );
    }
    for r in lire("endurance_plein.f64").chunks_exact(4) {
        e.comparer(r[3], endurance::plein(r[0], r[1], r[2]), || format!("plein({:?})", r));
    }
    for r in lire("endurance_limite.f64").chunks_exact(2) {
        e.comparer(r[1], endurance::trop_vite(r[0]) as i32 as f64, || format!("trop_vite({:e})", r[0]));
    }
    for r in lire("endurance_limites.f64").chunks_exact(9) {
        let l = endurance::limites(bit(r[0]), bit(r[1]), r[2], r[3], r[4]);
        for (k, v) in [l.gaz, l.direction, l.frein, l.vmax].into_iter().enumerate() {
            e.comparer(r[5 + k], v, || format!("limites({:?})[{k}]", r));
        }
    }
    e.fin();
}

// ------------------------------------------------------------------ boîte de vitesses
#[test]
fn boite_de_vitesses() {
    let mut e = Ecarts::nouveau("boîte de vitesses");
    let mut boite: Option<(f64, BoiteDeVitesses)> = None;
    let (mut sons, mut huds, mut avances) = (0usize, 0usize, 0usize);
    for (n, r) in lire("boite.f64").chunks_exact(23).enumerate() {
        let (numero, operation) = (r[0], r[1] as i32);
        match operation {
            0 => boite = Some((numero, BoiteDeVitesses::nouvelle(r[2] as i32))),
            _ => {
                let b = match boite.as_mut() {
                    Some((num, b)) if *num == numero => b,
                    _ => panic!("enregistrement {n} : la boîte {numero} n'est pas créée"),
                };
                // [boîte, opération, rapports, kmh, gaz, freine, recule, sol, course, maintenant, retour, état (11), voyants]
                if operation == 1 {
                    let son = b.moteur(r[3], bit(r[4]), bit(r[5]), bit(r[6]), bit(r[7]), bit(r[8]), r[9]);
                    sons += 1;
                    e.comparer(r[11 + 8], son.hauteur, || format!("enregistrement {n} : hauteur"));
                    e.comparer(r[11 + 9], son.gain, || format!("enregistrement {n} : gain"));
                    e.comparer(r[11 + 10], son.coupure as i32 as f64, || format!("enregistrement {n} : coupure"));
                } else {
                    let a = b.hud(r[3], bit(r[4]), bit(r[5]), bit(r[8]), r[9]);
                    huds += 1;
                    avances += a as usize;
                    e.comparer(r[10], a as i32 as f64, || format!("enregistrement {n} : le compteur a avancé"));
                }
            }
        }
        let (_, b) = boite.as_ref().unwrap();
        for (k, &v) in b.etat().iter().enumerate() {
            e.comparer(r[11 + k], v, || format!("enregistrement {n} (opération {operation}) : état[{k}]"));
        }
        e.comparer(r[22], b.voyants(), || format!("enregistrement {n} : voyants"));
    }
    assert!(
        sons > 1000 && huds > 1000 && avances > 100,
        "scénarios trop pauvres : {sons} sons, {huds} compteurs, {avances} avancées"
    );
    e.fin();
}

// ------------------------------------------------------------------ collisions
#[test]
fn collisions_obstacles() {
    let mut e = Ecarts::nouveau("collisions : obstacles");
    let mut obstacle: Option<(f64, Obstacle)> = None;
    let mut vus = [0usize; 4];
    let mut poussees = 0usize;
    for (n, r) in lire("collisions_obstacles.f64").chunks_exact(33).enumerate() {
        let (scenario, evenement) = (r[0], r[1] as i32);
        let a = &r[2..12];
        if evenement == 0 {
            obstacle = Some((scenario, Obstacle::nouveau(a[0], a[1])));
        } else {
            let o = match obstacle.as_mut() {
                Some((num, o)) if *num == scenario => o,
                _ => panic!("enregistrement {n} : l'obstacle du scénario {scenario} n'est pas créé"),
            };
            let propre = [a[0], a[1], a[2], a[3], a[4]];
            match evenement {
                1 => o.mettre_a_jour(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]),
                2 => o.desarmer(),
                3 => {
                    let code = match o.sonder(&propre) {
                        Sonde::Loin => 0,
                        Sonde::Proche => 1,
                        Sonde::NonArme => 2,
                        Sonde::Contact => 3,
                    };
                    vus[code] += 1;
                    e.comparer(r[12], code as f64, || format!("enregistrement {n} : sonde"));
                }
                4 => {
                    let rep = o.reponse(&propre, a[5], a[6], a[7], a[8], a[9]);
                    poussees += rep.pousse as usize;
                    e.comparer(r[12], rep.pousse as i32 as f64, || format!("enregistrement {n} : poussée"));
                    if rep.pousse {
                        e.comparer(r[13], rep.dvx, || format!("enregistrement {n} : dvx"));
                        e.comparer(r[14], rep.dvz, || format!("enregistrement {n} : dvz"));
                        e.comparer(r[15], rep.rotation, || format!("enregistrement {n} : rotation"));
                    }
                    e.comparer(r[16], rep.bruit.unwrap_or(-1.0), || format!("enregistrement {n} : bruit"));
                }
                5 => o.bloc_mut()[a[0] as usize] = a[1],
                _ => panic!("événement inconnu {evenement}"),
            }
        }
        let (_, o) = obstacle.as_ref().unwrap();
        for (k, &v) in o.bloc().iter().enumerate() {
            e.comparer(r[17 + k], v, || format!("enregistrement {n} (événement {evenement}) : bloc[{k}]"));
        }
    }
    assert!(
        vus.iter().all(|&v| v > 500) && poussees > 500,
        "scénarios trop pauvres : sondes {vus:?}, {poussees} poussées"
    );
    e.fin();
}

#[test]
fn collisions_pose_des_voitures_distantes() {
    let mut e = Ecarts::nouveau("collisions : pose des voitures distantes");
    for r in lire("collisions_direction.f64").chunks_exact(8) {
        let d = natif::direction_voiture([r[0], r[1], r[2], r[3]], [r[4], r[5]]);
        e.comparer(r[6], d[0], || format!("direction_voiture({:?}).fx", r));
        e.comparer(r[7], d[1], || format!("direction_voiture({:?}).fz", r));
    }
    for r in lire("collisions_distance.f64").chunks_exact(7) {
        e.comparer(r[6], natif::distance3([r[0], r[1], r[2]], [r[3], r[4], r[5]]), || {
            format!("distance3({:?})", r)
        });
    }
    for r in lire("collisions_vitesse.f64").chunks_exact(21) {
        let avant = Pose {
            position: [r[0], r[1], r[2]],
            orientation: [r[3], r[4], r[5], r[6]],
        };
        let apres = Pose {
            position: [r[7], r[8], r[9]],
            orientation: [r[10], r[11], r[12], r[13]],
        };
        let (v, w) = natif::vitesse_et_rotation(&avant, &apres, r[14]);
        for (k, x) in [v[0], v[1], v[2], w[0], w[1], w[2]].into_iter().enumerate() {
            e.comparer(r[15 + k], x, || format!("vitesse_et_rotation({:?})[{k}]", &r[..15]));
        }
    }
    for r in lire("collisions_horloge.f64").chunks_exact(7) {
        e.comparer(r[3], natif::decalage_horloge(r[0], r[1], r[2]), || {
            format!("decalage_horloge({:?})", &r[..3])
        });
        e.comparer(r[4], natif::avance(r[1], r[0], r[2]), || format!("avance({:?})", &r[..3]));
        e.comparer(r[6], natif::avance(r[1], r[5], r[2]), || format!("avance 2({:?})", r));
    }
    for r in lire("collisions_pose.f64").chunks_exact(30) {
        let dernier = Pose {
            position: [r[0], r[1], r[2]],
            orientation: [r[3], r[4], r[5], r[6]],
        };
        let affichee = Pose {
            position: [r[13], r[14], r[15]],
            orientation: [r[16], r[17], r[18], r[19]],
        };
        let p = natif::placer(
            &dernier,
            [r[7], r[8], r[9]],
            [r[10], r[11], r[12]],
            &affichee,
            r[20],
            r[21],
            r[22] != 0.0,
        );
        for (k, x) in [
            p.position[0],
            p.position[1],
            p.position[2],
            p.orientation[0],
            p.orientation[1],
            p.orientation[2],
            p.orientation[3],
        ]
        .into_iter()
        .enumerate()
        {
            e.comparer(r[23 + k], x, || format!("placer({:?})[{k}]", &r[..23]));
        }
    }
    e.fin();
}
