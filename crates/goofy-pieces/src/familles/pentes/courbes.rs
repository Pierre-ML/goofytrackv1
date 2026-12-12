//! Profils courbes des pentes raides, mesurés au rayon sur les pièces d'origine.
//!
//! - 88 : quart de cercle de rayon 20 m centré en (z = 10 ; h = 20), 31 segments d'angle égal.
//! - 98 : coque de quart de cercle (rayons 19,79 et 20,00067 m), 32 facettes d'angle égal.
//! - 142, 143, 144, 156 : quart de cercle cisaillé (pente de -0,5 en bas, vertical en haut), voir `coque_cisaillee`.

use super::coque::Coque;
use super::dalle::{BORD, EP};
use crate::geometrie::{BAS, DESSUS};

/// Quart de cercle de 88 : 31 segments, de (-10 ; 20) à (10 ; 0).
pub fn quart_de_cercle(segments: usize) -> Vec<[f64; 2]> {
    // cercle mesuré : centre (9,99994 ; 19,99996), rayon 19,99974 (le sommet de départ reste à (-10 ; 20))
    let mut v: Vec<[f64; 2]> = (0..=segments)
        .map(|j| {
            let phi = std::f64::consts::FRAC_PI_2 * j as f64 / segments as f64;
            [9.999_94 - 19.999_74 * phi.cos(), 19.999_96 - 19.999_74 * phi.sin()]
        })
        .collect();
    v[0] = [-10.0, 20.0];
    // premier segment mesuré à la pente -38,967 (il compte beaucoup : la pente est raide)
    v[1][0] = -10.0 + (20.0 - v[1][1]) / 38.967;
    v[segments] = [10.0, 0.0];
    v
}

/// 98 : pente raide en coque de quart de cercle. Le dessus de la route est le cercle de rayon 19,79 m centré en
/// (z = 10 ; h = 20), le dessous celui de 20,00067 m (même centre), en 32 facettes d'angle égal. Les murs
/// s'écartent radialement (profil de bord de `dalle`), d'où leur hauteur qui grandit avec la pente.
pub fn coque_98() -> Coque {
    const N: usize = 32;
    let (mut sommets, mut normales, mut dessous) = (Vec::new(), Vec::new(), Vec::new());
    let e = 20.000_67 - 19.79;
    for k in 0..=N {
        let a = std::f64::consts::FRAC_PI_2 * k as f64 / N as f64;
        let (s, n) = ([10.0 - 19.79 * a.sin(), 20.0 - 19.79 * a.cos()], [a.sin(), a.cos()]);
        sommets.push(s);
        normales.push(n);
        dessous.push([s[0] - e * n[0], s[1] - e * n[1]]);
    }
    Coque { x0: -BORD, x1: BORD, mur_g: true, mur_d: true, murs: normales.clone(), sommets, normales, dessous, plein: false, bandes: 0.0 }
}

/// Pentes 142, 143, 144 et 156 : de z = 10 (hauteur 0,21) à z = 1, droite de pente -0,5, puis courbe jusqu'au
/// bout vertical (z = -10, hauteur 20). Mesures sur l'origine :
///
/// - la courbe du dessous est un quart de cercle dans le repère (z ; u = h + 0,5 z) : centre (-0,000126 ; 14,99991),
///   rayon 10,00051 (écart des sommets d'origine au cercle sous 0,1 mm), soit une ellipse cisaillée en (z ; h) ;
/// - ses sommets sont à pas d'arc égal (sur la courbe cisaillée) depuis le bout vertical (hauteur 20) : 19 pas,
///   le dernier finit sur la droite du dessous, sous le sommet du dessus à z = 1 ;
/// - le dessus est le dessous décalé le long de la normale de la courbe, d'une épaisseur qui croît linéairement
///   avec le rang du sommet (EP x g, g de 0,8916 à 1 ; sur la droite g = cos de la pente), et les murs de 156
///   s'écartent du dessus le long de la même normale, multipliés par le même g.
///
/// 144 : la courbe du dessous de 143 sert de dessus, sur un dessous plein à la hauteur 0.
/// 142 : 143 avec des bandes de bord de 1 m le long des côtés. 156 : 143 sur 13,13 m de large, avec murs de bord.
pub fn coque_cisaillee(id: u32) -> Coque {
    // cercle du dessous dans le repère (z ; u = h + PENTE z)
    const PENTE: f64 = 0.5;
    const CZ: f64 = -0.000_126;
    const CU: f64 = 14.999_91;
    const R: f64 = 10.000_51;
    const PAS: usize = 19;
    const ETAPES: usize = 20_000;
    let point = |t: f64| -> [f64; 2] {
        let z = CZ - R * t.sin();
        [z, CU - R * t.cos() - PENTE * z]
    };
    let normale = |t: f64| -> [f64; 2] {
        let (a, b) = (t.sin() + PENTE * t.cos(), t.cos());
        let l = (a * a + b * b).sqrt();
        [a / l, b / l]
    };
    // angle du bout vertical : le cercle cisaillé y passe à la hauteur 20
    let (rac, phi) = ((1.0 + PENTE * PENTE).sqrt(), 1.0f64.atan2(PENTE));
    let t_haut = phi + ((20.0 - CU + PENTE * CZ) / (R * rac)).asin();
    // abscisse curviligne depuis le bout vertical, par petits pas d'angle
    let mut table = vec![(t_haut, 0.0f64)];
    for i in 1..=ETAPES {
        let t = t_haut * (1.0 - i as f64 / ETAPES as f64);
        let (p, q) = (point(table[i - 1].0), point(t));
        table.push((t, table[i - 1].1 + (q[0] - p[0]).hypot(q[1] - p[1])));
    }
    let l_courbe = table[ETAPES].1;
    // droite du dessous depuis le pied de la courbe, jusqu'au sommet sous le dessus à z = 1
    let cos = 1.0 / rac;
    let n_droite = [PENTE * cos, cos];
    let pied = point(0.0);
    let z_fin = 1.0 - EP * cos * n_droite[0];
    let pas = (l_courbe + (z_fin - pied[0]) * rac) / PAS as f64;
    // g : rapport de l'épaisseur (et des murs) à celle du bout vertical
    let g0 = cos * DESSUS / EP;
    let mut dessous_c = Vec::new();
    let mut normales = Vec::new();
    let mut g = Vec::new();
    // bout plat (z = 10) : dessous et murs à la verticale du dessus
    dessous_c.push([10.0, BAS]);
    normales.push(n_droite);
    g.push(1.0);
    for k in 0..=PAS {
        let sigma = (PAS - k) as f64 * pas;
        if sigma > l_courbe {
            let d = sigma - l_courbe;
            dessous_c.push([pied[0] + d * cos, pied[1] - d * PENTE * cos]);
            normales.push(n_droite);
            g.push(cos);
        } else {
            let i = table.partition_point(|e| e.1 < sigma).clamp(1, ETAPES);
            let ((ta, sa), (tb, sb)) = (table[i - 1], table[i]);
            let t = ta + (tb - ta) * (sigma - sa) / (sb - sa).max(1e-12);
            dessous_c.push(point(t));
            normales.push(normale(t));
            g.push(g0 + (1.0 - g0) * k as f64 / PAS as f64);
        }
    }
    let mut sommets: Vec<[f64; 2]> = (0..dessous_c.len()).map(|k| [dessous_c[k][0] + EP * g[k] * normales[k][0], dessous_c[k][1] + EP * g[k] * normales[k][1]]).collect();
    sommets[0] = [10.0, DESSUS];
    let mut murs: Vec<[f64; 2]> = (0..normales.len()).map(|k| [g[k] * normales[k][0], g[k] * normales[k][1]]).collect();
    murs[0] = [0.0, 1.0];
    match id {
        144 => {
            let mut dessus = dessous_c;
            dessus[0] = [10.0, 0.0];
            let plat = dessus.iter().map(|p| [p[0], 0.0]).collect();
            Coque { x0: -10.0, x1: 10.0, mur_g: false, mur_d: false, sommets: dessus, normales, murs, dessous: plat, plein: true, bandes: 0.0 }
        }
        156 => Coque { x0: -BORD, x1: BORD, mur_g: true, mur_d: true, sommets, normales, murs, dessous: dessous_c, plein: false, bandes: 0.0 },
        _ => Coque { x0: -10.0, x1: 10.0, mur_g: false, mur_d: false, sommets, normales, murs, dessous: dessous_c, plein: false, bandes: if id == 142 { 1.0 } else { 0.0 } },
    }
}
