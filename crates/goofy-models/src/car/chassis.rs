//! Les pièces de châssis communes à plusieurs carrosseries : monocoque, capot moteur, pontons, plancher.

use crate::js;
use crate::mesh::*;

pub const COCKPIT_FRONT: f64 = 0.40;
pub const COCKPIT_REAR: f64 = -0.265;
pub const COCKPIT_FLOOR: f64 = -0.31;
const N: usize = 36;
const RIM_K: usize = 3;

/// Les postes en z du monocoque.
fn tub_z() -> Vec<f64> {
    let mut v = Vec::new();
    let mut z = 1.97;
    while z > 0.44 {
        v.push(js::fix3(z));
        z -= 0.05;
    }
    v.extend_from_slice(&[
        0.425,
        COCKPIT_FRONT,
        0.355,
        0.30,
        0.24,
        0.18,
        0.12,
        0.06,
        0.0,
        -0.06,
        -0.12,
        -0.18,
        -0.235,
        COCKPIT_REAR,
        -0.285,
    ]);
    let mut z = -0.33;
    while z > -1.71 {
        v.push(js::fix3(z));
        z -= 0.055;
    }
    v.push(-1.72);
    v
}

/// Combien de points d'anneau de chaque côté de l'axe sont enfoncés dans l'ouverture du cockpit.
fn dip_at(z: f64) -> i32 {
    if z <= 0.355 && z >= -0.235 {
        2
    } else if z == COCKPIT_FRONT || z == COCKPIT_REAR {
        1
    } else {
        0
    }
}

/// Le monocoque à travers les postes de `tub_z`, son cockpit enfoncé (Body et les carrosseries d'icône, de leurs
/// propres clés).
pub fn monocoque(keys: &[[f64; 5]], main: &mut Part, black: &mut Part, frame: &mut Part) {
    let tz = tub_z();
    let tub_rings: Vec<Vec<Pt>> = tz
        .iter()
        .map(|&z| {
            let [_, w, top, bot, n] = sample_keys(keys, z);
            let mut r = ring(z, RingSpec { w, top, bot, n, np: N, ..Default::default() });
            let d = dip_at(z);
            if d > 0 {
                let rim_x = r[RIM_K].p[0] - 0.014;
                for k in -d..=d {
                    let idx = ((k + N as i32) % N as i32) as usize;
                    let p = &mut r[idx].p;
                    p[0] = if d == 2 { rim_x * k as f64 / 2.0 } else { p[0] };
                    p[1] = COCKPIT_FLOOR;
                }
            }
            r
        })
        .collect();
    loft_sel(&tub_rings, &mut [&mut *main, &mut *black], true, |i, k| {
        let d = dip_at(tz[i]).max(dip_at(tz[i + 1]));
        if d == 0 {
            return Some(0);
        }
        let kk = if k > N / 2 { k as i32 - N as i32 } else { k as i32 }; // indice signé, le quad va de kk à kk+1
        if kk >= -(d + 1) && kk + 1 <= d + 1 {
            Some(1)
        } else {
            Some(0)
        }
    });
    cap(main, &tub_rings[0], true);
    cap(frame, &tub_rings[tub_rings.len() - 1], false);
}

/// Les anneaux d'un capot moteur : de z0 vers l'arrière tous les 0,05 jusqu'à -1,705.
pub fn cover_rings(keys: &[[f64; 5]], z0: f64, taper: f64, np: usize) -> Vec<Vec<Pt>> {
    let mut rings = Vec::new();
    let mut z = z0;
    while z > -1.705 {
        let zf = js::fix3(z);
        let [_, w, top, bot, n] = sample_keys(keys, zf);
        rings.push(ring(zf, RingSpec { w, top, bot, n, taper, np, ..Default::default() }));
        z -= 0.05;
    }
    rings
}

/// Le capot moteur : lofté puis fermé aux deux bouts.
pub fn cover(main: &mut Part, keys: &[[f64; 5]], z0: f64, taper: f64, np: usize) {
    let rings = cover_rings(keys, z0, taper, np);
    loft(&rings, main, true);
    cap(main, &rings[0], true);
    cap(main, &rings[rings.len() - 1], false);
}

/// Les pontons des deux côtés, avec l'entrée d'air (lèvre peinte puis conduit sombre enfoncé).
pub fn sidepods(keys: &[[f64; 6]], main: &mut Part, black: &mut Part) {
    for side in [1.0, -1.0] {
        let mut rings: Vec<Vec<Pt>> = Vec::new();
        let mut z = keys[0][0];
        while z > -1.355 {
            let [zz, xc, w, top, bot, n] = sample_keys(keys, js::fix3(z));
            let r = ring(zz, RingSpec { w, top, bot, n, xc, np: 28, ..Default::default() });
            rings.push(if side == 1.0 { r } else { mirror_x(&r) });
            z -= 0.05;
        }
        loft(&rings, main, true);
        cap(main, &rings[rings.len() - 1], false);
        // Entrée : une lèvre peinte, puis un conduit sombre en retrait
        let [z0, xc, w, top, bot, n] = keys[0];
        let shrink = |s: f64, z: f64| {
            let r = ring(
                z,
                RingSpec {
                    w: w * s,
                    top: (top + bot) / 2.0 + (top - bot) / 2.0 * s,
                    bot: (top + bot) / 2.0 - (top - bot) / 2.0 * s,
                    n,
                    xc,
                    np: 28,
                    ..Default::default()
                },
            );
            if side == 1.0 {
                r
            } else {
                mirror_x(&r)
            }
        };
        let lip = shrink(0.80, z0);
        let deep = shrink(0.74, z0 - 0.07);
        loft(&[lip.clone(), rings[0].clone()], main, true);
        loft(&[deep.clone(), lip], black, true);
        cap(black, &deep, true);
    }
}

/// Plancher et diffuseur (communs à toutes les carrosseries).
pub fn floor(frame: &mut Part) {
    let floor_half: [[f64; 2]; 8] =
        [[0.10, 1.00], [0.26, 0.92], [0.56, 0.62], [0.62, 0.40], [0.62, -0.55], [0.53, -1.00], [0.50, -1.18], [0.50, -1.30]];
    let mut floor_poly: Vec<[f64; 2]> = floor_half.to_vec();
    floor_poly.extend(floor_half.iter().rev().map(|&[x, z]| [-x, z]));
    extrude(frame, &floor_poly, -0.650, -0.625, &|x, z, y| [x, y, z]);
    // Rampe du diffuseur avec ses cloisons
    extrude(frame, &[[-1.30, -0.650], [-1.30, -0.625], [-1.74, -0.475], [-1.74, -0.500]], -0.50, 0.50, &|z, y, x| [x, y, z]);
    for x in [-0.494, -0.25, 0.0, 0.25, 0.494] {
        extrude(frame, &[[-1.30, -0.650], [-1.74, -0.500], [-1.74, -0.650]], x - 0.006, x + 0.006, &|z, y, xx| [xx, y, z]);
    }
    // Structure d'absorption arrière
    let ws = [0.07, 0.055, 0.045];
    let tops = [-0.47, -0.475, -0.485];
    let bots = [-0.585, -0.57, -0.565];
    let rings: Vec<Vec<Pt>> = [-1.45, -1.70, -1.955]
        .iter()
        .enumerate()
        .map(|(i, &z)| ring(z, RingSpec { w: ws[i], top: tops[i], bot: bots[i], n: 3.0, np: 16, ..Default::default() }))
        .collect();
    loft(&rings, frame, true);
    cap(frame, &rings[2], false);
}
