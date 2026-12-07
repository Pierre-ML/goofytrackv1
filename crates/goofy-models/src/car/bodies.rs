//! Les carrosseries d'icône (Body1..), après la Body de la voiture, jamais réordonnées (l'indice est enregistré
//! dans le style). Mêmes UV de peinture et mêmes repères que Body (cockpit, pontons, boîte) : tous les motifs
//! leur vont ; le plancher, la suspension et les roues sont les mêmes.

use super::chassis::{cover, floor, monocoque, sidepods};
use super::glyphs::badge_glyph;
use super::model::{add_fitted, Model, CALIBRA_FIT, LAGUNA_FIT};
use super::{FRONT_AXLE_Z, REAR_AXLE_Z};
use crate::js;
use crate::mesh::*;
use anyhow::Result;

#[derive(Default)]
pub struct BodyParts {
    pub main: Part,
    pub black: Part,
    pub frame: Part,
    pub helmet: Part,
    pub visor: Part,
    pub chrome: Part,
    pub lamp: Part,
    pub badge: Part,
    pub red: Part,
    pub caliper: Part,
}

pub const BODY_COUNT: usize = 4;
/// Le casque de chaque carrosserie (Body1..), son matériau créé plus loin (la Laguna et la Calibra n'ont pas de
/// pilote à voir).
pub const HELMETS: [&str; BODY_COUNT] = ["Helmet92", "Helmet06", "Helmet", "Helmet"];

fn pair(x: f64, mut f: impl FnMut(f64)) {
    f(x);
    f(-x);
}
fn plate_t(part: &mut Part, pts: &[[f64; 2]], x: f64, t: f64) {
    extrude(part, pts, x - t, x + t, &|z, y, xx| [xx, y, z]);
}

const HC: V3 = [0.0, -0.045, -0.06];
const HR: V3 = [0.100, 0.110, 0.122];

/// Le casque et sa visière.
fn helmet_and_visor(p: &mut BodyParts) {
    ellipsoid(&mut p.helmet, HC, HR, EllOpts::default());
    ellipsoid(
        &mut p.visor,
        HC,
        [HR[0] * 1.025, HR[1] * 1.025, HR[2] * 1.025],
        EllOpts { az0: -1.15, az1: 1.15, el0: -0.12, el1: 0.42, n_az: 14, n_el: 5 },
    );
}

#[allow(clippy::approx_constant)] // 0.318 est une valeur de donnée, pas 1/π
pub fn build(i: usize, laguna: &Model, calibra: &Model) -> Result<BodyParts> {
    let mut p = BodyParts::default();
    match i {
        // 1 MP4/7A 1992
        0 => {
            monocoque(
                &[
                    [1.97, 0.050, -0.548, -0.602, 2.0],
                    [1.92, 0.080, -0.520, -0.606, 2.2],
                    [1.75, 0.112, -0.465, -0.604, 2.5],
                    [1.50, 0.138, -0.400, -0.594, 2.8],
                    [1.20, 0.160, -0.325, -0.585, 3.0],
                    [0.90, 0.192, -0.255, -0.590, 3.2],
                    [0.60, 0.232, -0.190, -0.608, 3.4],
                    [0.40, 0.250, -0.160, -0.620, 3.5],
                    [0.00, 0.262, -0.118, -0.620, 3.6],
                    [-0.30, 0.268, -0.100, -0.620, 3.6],
                    [-0.60, 0.262, -0.130, -0.620, 3.4],
                    [-0.95, 0.225, -0.200, -0.610, 3.0],
                    [-1.30, 0.165, -0.285, -0.570, 2.8],
                    [-1.55, 0.122, -0.310, -0.500, 2.5],
                    [-1.72, 0.098, -0.318, -0.445, 2.2], // valeur de donnée, pas 1/π
                ],
                &mut p.main,
                &mut p.black,
                &mut p.frame,
            );
            // Airbox et capot moteur : une bosse plus étroite en haut (taper)
            let cover_keys = [
                [-0.205, 0.095, 0.150, -0.130, 2.4],
                [-0.28, 0.120, 0.188, -0.150, 2.6],
                [-0.42, 0.150, 0.176, -0.185, 2.8],
                [-0.65, 0.230, 0.112, -0.230, 3.0],
                [-0.95, 0.262, 0.022, -0.280, 3.0],
                [-1.25, 0.200, -0.105, -0.330, 2.8],
                [-1.50, 0.120, -0.225, -0.360, 2.4],
                [-1.70, 0.080, -0.295, -0.380, 2.2],
            ];
            cover(&mut p.main, &cover_keys, -0.205, 0.5, 32);
            // la bouche de l'airbox
            cap(&mut p.black, &ring(-0.199, RingSpec { w: 0.06, top: 0.135, bot: 0.045, n: 2.4, np: 20, ..Default::default() }), true);
            sidepods(
                &[
                    [0.46, 0.430, 0.170, -0.235, -0.500, 4.0],
                    [0.30, 0.440, 0.190, -0.215, -0.550, 4.2],
                    [0.00, 0.445, 0.195, -0.210, -0.600, 4.4],
                    [-0.40, 0.440, 0.195, -0.215, -0.615, 4.4],
                    [-0.75, 0.400, 0.175, -0.250, -0.620, 4.0],
                    [-1.05, 0.310, 0.130, -0.330, -0.620, 3.4],
                    [-1.35, 0.205, 0.072, -0.450, -0.612, 2.8],
                ],
                &mut p.main,
                &mut p.black,
            );
            pair(0.628, |x| box_(&mut p.black, x, -0.33, -0.38, 0.012, 0.06, 0.22)); // les ouïes de flanc
            floor(&mut p.frame);
            // l'écran devant le pilote
            extrude(
                &mut p.visor,
                &[[0.455, -0.168], [0.47, -0.168], [0.392, -0.066], [0.378, -0.066]],
                -0.125,
                0.125,
                &|z, y, x| [x, y, z],
            );
            helmet_and_visor(&mut p);
            for side in [1.0, -1.0] {
                let x = side * 0.335;
                box_(&mut p.main, x, -0.095, 0.335, 0.105, 0.05, 0.035);
                box_(&mut p.black, x, -0.095, 0.3165, 0.09, 0.038, 0.004);
                tube(&mut p.frame, &[[side * 0.23, -0.17, 0.34], [side * 0.30, -0.11, 0.335]], 0.008, TubeOpts { sides: 6, ..Default::default() });
            }
        }
        // 2 R26 2006
        1 => {
            monocoque(
                &[
                    [1.97, 0.040, -0.392, -0.452, 2.0],
                    [1.92, 0.060, -0.370, -0.468, 2.2],
                    [1.75, 0.082, -0.336, -0.495, 2.5],
                    [1.50, 0.102, -0.298, -0.540, 2.8],
                    [1.20, 0.132, -0.258, -0.562, 3.0],
                    [0.90, 0.172, -0.218, -0.580, 3.2],
                    [0.60, 0.218, -0.176, -0.605, 3.4],
                    [0.40, 0.245, -0.145, -0.620, 3.5],
                    [0.00, 0.262, -0.112, -0.620, 3.5],
                    [-0.30, 0.268, -0.100, -0.620, 3.5],
                    [-0.60, 0.258, -0.130, -0.620, 3.2],
                    [-0.95, 0.215, -0.205, -0.610, 3.0],
                    [-1.30, 0.150, -0.285, -0.570, 2.8],
                    [-1.55, 0.115, -0.305, -0.500, 2.5],
                    [-1.72, 0.095, -0.315, -0.445, 2.2],
                ],
                &mut p.main,
                &mut p.black,
                &mut p.frame,
            );
            // les pylônes de l'aileron avant, de sous le nez jusqu'au plan principal
            pair(0.055, |x| plate_t(&mut p.black, &[[1.96, -0.44], [1.80, -0.47], [1.79, -0.615], [1.99, -0.615]], x, 0.006));
            // Airbox et capot moteur : étroit, haut au-dessus de la tête du pilote, retombant vers la boîte
            let cover_keys = [
                [-0.205, 0.082, 0.182, -0.130, 2.4],
                [-0.30, 0.100, 0.200, -0.150, 2.6],
                [-0.50, 0.125, 0.162, -0.190, 2.6],
                [-0.80, 0.145, 0.078, -0.240, 2.6],
                [-1.10, 0.118, -0.040, -0.290, 2.4],
                [-1.40, 0.075, -0.170, -0.330, 2.2],
                [-1.70, 0.045, -0.280, -0.360, 2.0],
            ];
            cover(&mut p.main, &cover_keys, -0.205, 0.55, 32);
            cap(&mut p.black, &ring(-0.199, RingSpec { w: 0.052, top: 0.168, bot: 0.06, n: 2.4, np: 20, ..Default::default() }), true);
            box_(&mut p.black, 0.0, 0.222, -0.30, 0.012, 0.03, 0.02); // la caméra T : son montant,
            box_(&mut p.black, 0.0, 0.240, -0.30, 0.17, 0.008, 0.035); // et sa barre
            pair(0.17, |x| box_(&mut p.main, x, 0.085, -0.43, 0.10, 0.008, 0.07)); // les ailerons de l'airbox
            sidepods(
                &[
                    [0.42, 0.420, 0.160, -0.215, -0.440, 3.2],
                    [0.25, 0.435, 0.185, -0.195, -0.500, 3.4],
                    [0.00, 0.440, 0.190, -0.200, -0.560, 3.4],
                    [-0.40, 0.410, 0.180, -0.235, -0.610, 3.2],
                    [-0.75, 0.330, 0.150, -0.300, -0.615, 3.0],
                    [-1.05, 0.240, 0.105, -0.380, -0.615, 2.8],
                    [-1.35, 0.170, 0.055, -0.460, -0.610, 2.4],
                ],
                &mut p.main,
                &mut p.black,
            );
            // les cheminées des pontons, qui laissent sortir l'air chaud
            pair(0.35, |x| {
                box_(&mut p.main, x, -0.24, -0.66, 0.05, 0.07, 0.10);
                box_(&mut p.black, x, -0.204, -0.66, 0.036, 0.004, 0.08);
            });
            // les déflecteurs, peints, entre les roues avant et les pontons
            pair(0.31, |x| plate_t(&mut p.main, &[[0.82, -0.625], [0.82, -0.53], [0.66, -0.40], [0.50, -0.40], [0.50, -0.625]], x, 0.006));
            floor(&mut p.frame);
            // l'écran devant le pilote
            extrude(
                &mut p.visor,
                &[[0.455, -0.158], [0.47, -0.158], [0.392, -0.056], [0.378, -0.056]],
                -0.125,
                0.125,
                &|z, y, x| [x, y, z],
            );
            helmet_and_visor(&mut p);
            for side in [1.0, -1.0] {
                let x = side * 0.335;
                box_(&mut p.main, x, -0.085, 0.335, 0.105, 0.05, 0.035);
                box_(&mut p.black, x, -0.085, 0.3165, 0.09, 0.038, 0.004);
                tube(&mut p.frame, &[[side * 0.23, -0.16, 0.34], [side * 0.30, -0.10, 0.335]], 0.008, TubeOpts { sides: 6, ..Default::default() });
            }
        }
        // 3 Laguna Coupé GT Monaco GP
        2 => {
            for (name, g) in &laguna.groups {
                let part = match name.as_str() {
                    "paint" => &mut p.main,
                    "black" => &mut p.black,
                    "metal" | "under" => &mut p.frame,
                    "chrome" | "light" => &mut p.chrome,
                    "glass" => &mut p.visor,
                    "head" => &mut p.lamp,
                    _ => continue,
                };
                add_fitted(part, g, &LAGUNA_FIT);
            }
            badge(&mut p);
            // les étriers de frein rouges derrière les rayons de chaque roue (sur la carrosserie : ils restent en
            // place pendant que les roues tournent)
            for (wx, wz) in [(0.627909, FRONT_AXLE_Z), (0.720832, REAR_AXLE_Z)] {
                for s in [1.0, -1.0] {
                    box_(&mut p.caliper, s * (wx + 0.045), -0.40, wz - 0.16, 0.05, 0.15, 0.07);
                }
            }
        }
        // 4 Opel Calibra 2.0 16V 1996
        3 => {
            for (name, g) in &calibra.groups {
                let part = match name.as_str() {
                    "paint" => &mut p.main,
                    "black" => &mut p.black,
                    "under" => &mut p.frame,
                    "chrome" => &mut p.chrome,
                    "glass" => &mut p.visor,
                    "head" => &mut p.lamp,
                    _ => continue,
                };
                add_fitted(part, g, &CALIBRA_FIT);
            }
        }
        _ => panic!("carrosserie inconnue : {i}"),
    }
    Ok(p)
}

fn norm3(v: V3) -> V3 {
    let l = js::hypot(&v);
    [v[0] / l, v[1] / l, v[2] / l]
}

/// L'insigne Monaco GP sur la calandre basse, à gauche de la plaque vu de face (+x) : une plaque argentée bordée
/// de chrome, « monaco » en rouge et « gP » en gris foncé. Le devant de la calandre va de z 2,10 (x 0,3) à 2,05
/// (x 0,5).
fn badge(p: &mut BodyParts) {
    let c = [0.40, -0.392, 2.087];
    let t = norm3([1.0, 0.0, -0.25]);
    let up = [0.0, 1.0, 0.0];
    let n = norm3([0.25, 0.0, 1.0]);
    let at = |u: f64, v: f64, w: f64| -> V3 {
        let mut o = [0.0; 3];
        for k in 0..3 {
            o[k] = c[k] + t[k] * u + up[k] * v + n[k] * w;
        }
        o
    };
    let quad = |part: &mut Part, u0: f64, v0: f64, u1: f64, v1: f64, w: f64| {
        let a = part.v3(at(u0, v0, w));
        let b = part.v3(at(u1, v0, w));
        let cc = part.v3(at(u1, v1, w));
        let d = part.v3(at(u0, v1, w));
        part.quad(a, b, cc, d);
    };
    quad(&mut p.chrome, -0.092, -0.027, 0.092, 0.027, 0.006);
    quad(&mut p.badge, -0.086, -0.021, 0.086, 0.021, 0.008);
    let h = 0.022;
    let gap = 0.25;
    let words: [(&str, bool); 2] = [("monaco", true), ("gP", false)]; // (mot, rouge ?)
    let width = |w: &str| w.chars().fold(-gap, |s, ch| s + badge_glyph(ch).0 + gap);
    let total = words.iter().fold(0.0, |s, (w, _)| s + width(w));
    let mut u = -(total + 0.55) * h / 2.0;
    for (word, red) in words {
        let part = if red { &mut p.red } else { &mut p.black };
        for ch in word.chars() {
            let (gw, lines) = badge_glyph(ch);
            let place = |gu: f64, gv: f64| at(u + gu * h, (gv - 0.32) * h, 0.010);
            stroke_glyph(part, lines, &place, 0.085);
            u += (gw + gap) * h;
        }
        u += (0.55 - gap) * h;
    }
}

/// Les traits d'un glyphe en barres plates de demi-largeur h (en unités du glyphe), `place(u, v)` donnant le
/// point du glyphe.
fn stroke_glyph(part: &mut Part, lines: &[&[[f64; 2]]], place: &dyn Fn(f64, f64) -> V3, h: f64) {
    for line in lines {
        for k in 0..line.len() - 1 {
            let [u1, v1] = line[k];
            let [u2, v2] = line[k + 1];
            let l = js::hypot(&[u2 - u1, v2 - v1]);
            let du = (u2 - u1) / l * h;
            let dv = (v2 - v1) / l * h;
            let a = part.v3(place(u1 - du + dv, v1 - dv - du));
            let b = part.v3(place(u2 + du + dv, v2 + dv - du));
            let c = part.v3(place(u2 + du - dv, v2 + dv + du));
            let d = part.v3(place(u1 - du - dv, v1 - dv + du));
            part.quad(a, b, c, d);
        }
    }
}
