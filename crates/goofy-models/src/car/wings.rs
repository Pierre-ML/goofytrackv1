//! Les ailerons (avant et arrière), un maillage par style : Wing0.., dans l'ordre exact du JS (l'indice est
//! enregistré dans le style de la voiture : ne jamais réordonner).
//! Chaque style remplit trois maillages : `w` (matériau « Wing »), `f` (« Metal ») et `light` (« BrakeLight »).

use super::rims::{hexa, lathe_z};
use crate::js;
use crate::mesh::*;
use std::f64::consts::PI;

#[derive(Default)]
pub struct WingParts {
    pub w: Part,
    pub f: Part,
    pub light: Part,
}

pub const WING_COUNT: usize = 15;

const FRONT_SPAN: [f64; 10] = [-0.78, -0.6, -0.4, -0.2, -0.08, 0.08, 0.2, 0.4, 0.6, 0.78];
const REAR_SPAN: [f64; 5] = [-0.47, -0.235, 0.0, 0.235, 0.47];

fn plate_t(part: &mut Part, pts: &[[f64; 2]], x: f64, t: f64) {
    extrude(part, pts, x - t, x + t, &|z, y, xx| [xx, y, z]);
}
fn plate(part: &mut Part, pts: &[[f64; 2]], x: f64) {
    plate_t(part, pts, x, 0.006)
}
fn pair(x: f64, mut f: impl FnMut(f64)) {
    f(x);
    f(-x);
}
/// Les éléments sur les postes xs : f(x) donne (z, y) du bord d'attaque.
fn span(xs: &[f64], f: impl Fn(f64) -> (f64, f64)) -> Vec<Station> {
    xs.iter()
        .map(|&x| {
            let (z, y) = f(x);
            Station { x, z, y, scale: 1.0 }
        })
        .collect()
}
fn span_s(xs: &[f64], f: impl Fn(f64) -> (f64, f64, f64)) -> Vec<Station> {
    xs.iter()
        .map(|&x| {
            let (z, y, scale) = f(x);
            Station { x, z, y, scale }
        })
        .collect()
}
/// Un élément d'aile : profil (corde, épaisseur, cambrure, incidence) sur les postes.
fn wg(part: &mut Part, chord: f64, thickness: f64, camber: f64, aoa: f64, stations: &[Station]) {
    wing(part, &airfoil(chord, thickness, camber, aoa), stations)
}
fn lights(light: &mut Part, x: f64, y: f64, z: f64, h: f64) {
    pair(x, |xx| box_(light, xx, y, z, 0.014, h, 0.008));
    box_(light, 0.0, -0.525, -1.962, 0.07, 0.07, 0.014);
}
fn rain_light(light: &mut Part) {
    box_(light, 0.0, -0.525, -1.962, 0.07, 0.07, 0.014);
}

fn standard_front(w: &mut Part) {
    for (e, &(z, y, chord, aoa)) in [(1.99, -0.625, 0.125, 3.0), (1.89, -0.606, 0.105, 13.0), (1.805, -0.578, 0.095, 24.0)]
        .iter()
        .enumerate()
    {
        let st = span(&FRONT_SPAN, |x| (z, y - e as f64 * 0.012 * js::pow(x / 0.78, 2.0)));
        wg(w, chord, 0.11, 0.05, aoa, &st);
    }
    pair(0.786, |x| plate(w, &[[2.00, -0.655], [2.00, -0.605], [1.90, -0.505], [1.70, -0.470], [1.70, -0.655]], x));
}
fn standard_endplates(w: &mut Part, top: f64) {
    pair(0.476, |x| {
        plate(w, &[[-1.50, -0.40], [-1.50, top - 0.09], [-1.58, top], [-1.97, top], [-1.97, -0.12], [-1.84, -0.40]], x)
    });
}
fn beam_wing(f: &mut Part) {
    let st = span(&REAR_SPAN, |_| (-1.66, -0.29));
    wg(f, 0.13, 0.11, 0.05, 15.0, &st);
}
fn swan_neck(f: &mut Part) {
    plate_t(f, &[[-1.42, -0.26], [-1.63, 0.045], [-1.76, 0.062], [-1.60, -0.30]], 0.0, 0.009);
}
/// Les deux éléments arrière du style Standard.
fn standard_rear(w: &mut Part) {
    wg(w, 0.24, 0.12, 0.07, 12.0, &span(&REAR_SPAN, |_| (-1.60, 0.035)));
}

pub fn build(i: usize, p: &mut WingParts) {
    let WingParts { w, f, light } = p;
    match i {
        // 0 Standard
        0 => {
            standard_front(w);
            standard_rear(w);
            wg(w, 0.13, 0.11, 0.06, 32.0, &span(&REAR_SPAN, |_| (-1.835, 0.108)));
            standard_endplates(w, 0.19);
            beam_wing(f);
            swan_neck(f);
            lights(light, 0.476, 0.02, -1.972, 0.16);
        }
        // 1 Low drag
        1 => {
            for &(z, y, chord, aoa) in &[(1.99, -0.628, 0.14, 2.0), (1.875, -0.612, 0.10, 8.0)] {
                let xs: Vec<f64> = FRONT_SPAN.iter().map(|x| x * 0.975).collect();
                wg(w, chord, 0.09, 0.03, aoa, &span(&xs, |_| (z, y)));
            }
            pair(0.766, |x| plate(w, &[[2.00, -0.655], [2.00, -0.615], [1.86, -0.565], [1.74, -0.56], [1.74, -0.655]], x));
            wg(w, 0.28, 0.09, 0.03, 3.0, &span(&REAR_SPAN, |_| (-1.62, 0.02)));
            wg(w, 0.07, 0.10, 0.04, 10.0, &span(&REAR_SPAN, |_| (-1.905, 0.055)));
            pair(0.476, |x| {
                plate(w, &[[-1.52, -0.36], [-1.52, 0.06], [-1.60, 0.10], [-1.97, 0.10], [-1.97, -0.10], [-1.84, -0.36]], x)
            });
            beam_wing(f);
            swan_neck(f);
            lights(light, 0.476, 0.0, -1.972, 0.12);
        }
        // 2 DRS open
        2 => {
            standard_front(w);
            standard_rear(w);
            wg(w, 0.13, 0.11, 0.06, 1.0, &span(&REAR_SPAN, |_| (-1.80, 0.165)));
            box_(f, 0.0, 0.115, -1.83, 0.03, 0.10, 0.035);
            standard_endplates(w, 0.19);
            beam_wing(f);
            swan_neck(f);
            lights(light, 0.476, 0.02, -1.972, 0.16);
        }
        // 3 High downforce
        3 => {
            for (e, &(z, y, chord, aoa)) in
                [(1.99, -0.628, 0.12, 3.0), (1.895, -0.61, 0.095, 14.0), (1.82, -0.585, 0.085, 26.0), (1.755, -0.552, 0.075, 38.0)]
                    .iter()
                    .enumerate()
            {
                let st = span(&FRONT_SPAN, |x| (z, y - e as f64 * 0.01 * js::pow(x / 0.78, 2.0)));
                wg(w, chord, 0.11, 0.06, aoa, &st);
            }
            pair(0.786, |x| plate(w, &[[2.00, -0.655], [2.00, -0.595], [1.88, -0.47], [1.66, -0.43], [1.66, -0.655]], x));
            wg(w, 0.25, 0.12, 0.08, 14.0, &span(&REAR_SPAN, |_| (-1.58, 0.05)));
            wg(w, 0.15, 0.11, 0.07, 30.0, &span(&REAR_SPAN, |_| (-1.80, 0.125)));
            wg(w, 0.10, 0.11, 0.06, 48.0, &span(&REAR_SPAN, |_| (-1.915, 0.215)));
            pair(0.476, |x| {
                plate(w, &[[-1.48, -0.40], [-1.48, 0.14], [-1.56, 0.29], [-1.99, 0.29], [-1.99, -0.12], [-1.84, -0.40]], x)
            });
            beam_wing(f);
            wg(f, 0.09, 0.11, 0.05, 30.0, &span(&REAR_SPAN, |_| (-1.79, -0.255)));
            swan_neck(f);
            lights(light, 0.476, 0.06, -1.992, 0.2);
        }
        // 4 Spoon
        4 => {
            for &(z, y, chord, aoa) in &[(1.99, -0.625, 0.11, 3.0), (1.89, -0.606, 0.09, 13.0), (1.805, -0.578, 0.08, 24.0)] {
                let st = span_s(&FRONT_SPAN, |x| {
                    (z, y + 0.035 * js::pow(x / 0.78, 2.0), 1.0 + 0.4 * (1.0 - js::pow(x / 0.78, 2.0)))
                });
                wg(w, chord, 0.11, 0.05, aoa, &st);
            }
            pair(0.786, |x| plate(w, &[[2.00, -0.655], [2.00, -0.57], [1.90, -0.48], [1.70, -0.45], [1.70, -0.655]], x));
            let xs = [-0.47, -0.35, -0.235, -0.12, 0.0, 0.12, 0.235, 0.35, 0.47];
            wg(w, 0.24, 0.12, 0.07, 12.0, &span(&xs, |x| (-1.60, 0.0 + 0.09 * js::pow(x / 0.47, 2.0))));
            wg(w, 0.13, 0.11, 0.06, 30.0, &span(&xs, |x| (-1.835, 0.075 + 0.09 * js::pow(x / 0.47, 2.0))));
            standard_endplates(w, 0.25);
            beam_wing(f);
            swan_neck(f);
            lights(light, 0.476, 0.05, -1.972, 0.2);
        }
        // 5 Seventies
        5 => {
            wg(w, 0.26, 0.08, 0.02, 5.0, &span(&[-0.80, -0.5, -0.2, 0.2, 0.5, 0.80], |_| (2.00, -0.625)));
            pair(0.808, |x| plate_t(w, &[[2.03, -0.665], [2.03, -0.56], [1.72, -0.56], [1.72, -0.665]], x, 0.008));
            wg(w, 0.40, 0.07, 0.02, 6.0, &span(&[-0.56, -0.28, 0.0, 0.28, 0.56], |_| (-1.62, 0.30)));
            pair(0.568, |x| plate_t(w, &[[-1.58, 0.21], [-1.58, 0.38], [-2.06, 0.38], [-2.06, 0.21]], x, 0.008));
            pair(0.13, |x| plate_t(f, &[[-1.52, -0.22], [-1.66, 0.31], [-1.80, 0.31], [-1.72, -0.30]], x, 0.01));
            lights(light, 0.568, 0.29, -2.066, 0.12);
        }
        // 6 Biplane
        6 => {
            standard_front(w);
            wg(w, 0.12, 0.11, 0.05, 6.0, &span(&[-0.30, -0.15, 0.0, 0.15, 0.30], |_| (1.93, -0.47)));
            pair(0.306, |x| plate(w, &[[1.95, -0.60], [1.95, -0.455], [1.80, -0.455], [1.78, -0.58]], x));
            for y in [-0.02, 0.25] {
                wg(w, 0.22, 0.12, 0.07, 10.0, &span(&REAR_SPAN, |_| (-1.60, y)));
                wg(w, 0.11, 0.11, 0.06, 26.0, &span(&REAR_SPAN, |_| (-1.82, y + 0.06)));
            }
            standard_endplates(w, 0.37);
            pair(0.2, |x| plate_t(f, &[[-1.62, 0.0], [-1.62, 0.26], [-1.78, 0.30], [-1.78, 0.04]], x, 0.008));
            beam_wing(f);
            swan_neck(f);
            lights(light, 0.476, 0.12, -1.972, 0.26);
        }
        // 7 Gull
        7 => {
            let t = |x: f64| x.abs() / 0.78;
            for &(z, y, chord, aoa) in &[(1.99, -0.625, 0.125, 3.0), (1.89, -0.606, 0.105, 15.0)] {
                let st = span(&FRONT_SPAN, |x| (z - 0.16 * js::pow(t(x), 1.5), y + 0.03 * js::pow(t(x), 2.0)));
                wg(w, chord, 0.11, 0.05, aoa, &st);
            }
            pair(0.786, |x| plate(w, &[[1.86, -0.655], [1.86, -0.58], [1.74, -0.49], [1.58, -0.47], [1.58, -0.655]], x));
            let xs = [-0.52, -0.39, -0.26, -0.13, 0.0, 0.13, 0.26, 0.39, 0.52];
            let g = |x: f64| x.abs() / 0.52;
            wg(w, 0.24, 0.12, 0.07, 12.0, &span(&xs, |x| (-1.58 - 0.12 * g(x), 0.0 + 0.15 * g(x))));
            wg(w, 0.13, 0.11, 0.06, 30.0, &span(&xs, |x| (-1.815 - 0.12 * g(x), 0.075 + 0.15 * g(x))));
            pair(0.526, |x| {
                plate(w, &[[-1.62, -0.30], [-1.56, 0.12], [-1.66, 0.33], [-2.08, 0.33], [-2.02, 0.02], [-1.86, -0.30]], x)
            });
            pair(0.1, |x| plate_t(f, &[[-1.42, -0.26], [-1.60, 0.02], [-1.72, 0.03], [-1.58, -0.30]], x, 0.009));
            lights(light, 0.526, 0.1, -2.05, 0.18);
        }
        // 8 MP4/7A 1992 (icon)
        8 => {
            for &(z, y, chord, aoa) in &[(2.01, -0.632, 0.17, 3.0), (1.85, -0.612, 0.105, 17.0)] {
                wg(w, chord, 0.10, 0.05, aoa, &span(&FRONT_SPAN, |_| (z, y)));
            }
            pair(0.786, |x| plate_t(w, &[[2.04, -0.668], [2.04, -0.548], [1.71, -0.548], [1.67, -0.668]], x, 0.008));
            for &(z, y, chord, aoa) in &[(-1.57, 0.085, 0.20, 9.0), (-1.755, 0.15, 0.13, 25.0), (-1.875, 0.225, 0.095, 42.0)] {
                wg(w, chord, 0.11, 0.07, aoa, &span(&REAR_SPAN, |_| (z, y)));
            }
            pair(0.476, |x| {
                plate_t(
                    w,
                    &[[-1.50, -0.44], [-1.50, 0.10], [-1.54, 0.31], [-1.99, 0.31], [-1.99, -0.24], [-1.78, -0.44]],
                    x,
                    0.008,
                )
            });
            wg(f, 0.15, 0.11, 0.05, 12.0, &span(&REAR_SPAN, |_| (-1.66, -0.31)));
            plate_t(f, &[[-1.62, -0.46], [-1.70, 0.09], [-1.80, 0.09], [-1.80, -0.48]], 0.0, 0.01);
            rain_light(light);
        }
        // 9 R26 2006 (icon)
        9 => {
            wg(w, 0.15, 0.10, 0.05, 2.0, &span(&FRONT_SPAN, |x| (2.00, -0.632 + 0.018 * (1.0 - js::pow(x / 0.78, 2.0)))));
            for s in [1.0, -1.0] {
                let outer: Vec<f64> = [0.27, 0.4, 0.6, 0.78].iter().map(|x| s * x).collect();
                let outer: Vec<f64> = if s > 0.0 { outer } else { outer.into_iter().rev().collect() };
                wg(w, 0.11, 0.11, 0.06, 16.0, &span(&outer, |_| (1.86, -0.605)));
                let top: Vec<f64> = [0.45, 0.6, 0.78].iter().map(|x| s * x).collect();
                let top: Vec<f64> = if s > 0.0 { top } else { top.into_iter().rev().collect() };
                wg(w, 0.08, 0.11, 0.06, 32.0, &span(&top, |_| (1.775, -0.572)));
            }
            pair(0.786, |x| {
                plate_t(
                    w,
                    &[[2.04, -0.668], [2.04, -0.56], [1.95, -0.48], [1.72, -0.465], [1.66, -0.52], [1.66, -0.668]],
                    x,
                    0.007,
                )
            });
            wg(w, 0.23, 0.12, 0.07, 10.0, &span(&REAR_SPAN, |_| (-1.58, 0.02)));
            wg(w, 0.14, 0.11, 0.06, 30.0, &span(&REAR_SPAN, |_| (-1.80, 0.105)));
            pair(0.476, |x| {
                plate_t(
                    w,
                    &[[-1.50, -0.30], [-1.50, 0.12], [-1.57, 0.22], [-1.98, 0.22], [-1.98, -0.10], [-1.80, -0.30]],
                    x,
                    0.007,
                )
            });
            beam_wing(f);
            plate_t(f, &[[-1.45, -0.30], [-1.62, 0.04], [-1.74, 0.05], [-1.62, -0.33]], 0.0, 0.01);
            rain_light(light);
        }
        // 10 Double deck
        10 => {
            standard_front(w);
            wg(w, 0.10, 0.11, 0.05, 8.0, &span(&FRONT_SPAN, |_| (1.96, -0.47)));
            pair(0.786, |x| plate(w, &[[2.00, -0.655], [2.00, -0.44], [1.86, -0.44], [1.70, -0.470], [1.70, -0.655]], x));
            standard_rear(w);
            wg(w, 0.13, 0.11, 0.06, 32.0, &span(&REAR_SPAN, |_| (-1.835, 0.108)));
            let up = [-0.58, -0.29, 0.0, 0.29, 0.58];
            wg(w, 0.22, 0.11, 0.07, 10.0, &span(&up, |_| (-1.62, 0.30)));
            wg(w, 0.11, 0.11, 0.06, 28.0, &span(&up, |_| (-1.835, 0.36)));
            standard_endplates(w, 0.33);
            pair(0.586, |x| plate(w, &[[-1.56, 0.24], [-1.56, 0.42], [-1.98, 0.42], [-1.98, 0.24]], x));
            beam_wing(f);
            swan_neck(f);
            lights(light, 0.586, 0.30, -1.982, 0.14);
        }
        // 11 Swan neck
        11 => {
            standard_front(w);
            wg(w, 0.25, 0.12, 0.07, 11.0, &span(&REAR_SPAN, |_| (-1.60, 0.11)));
            wg(w, 0.13, 0.11, 0.06, 30.0, &span(&REAR_SPAN, |_| (-1.845, 0.185)));
            pair(0.476, |x| {
                plate(w, &[[-1.52, -0.30], [-1.52, 0.20], [-1.60, 0.28], [-1.97, 0.28], [-1.97, -0.05], [-1.84, -0.30]], x)
            });
            pair(0.13, |x| {
                plate_t(
                    f,
                    &[
                        [-1.22, -0.06],
                        [-1.34, 0.12],
                        [-1.50, 0.25],
                        [-1.66, 0.30],
                        [-1.78, 0.28],
                        [-1.80, 0.235],
                        [-1.70, 0.205],
                        [-1.62, 0.215],
                        [-1.50, 0.20],
                        [-1.38, 0.08],
                        [-1.30, -0.09],
                    ],
                    x,
                    0.009,
                )
            });
            beam_wing(f);
            lights(light, 0.476, 0.11, -1.972, 0.16);
        }
        // 12 Shark
        12 => {
            for (e, &(z, y, chord, aoa)) in
                [(1.99, -0.625, 0.125, 3.0), (1.89, -0.606, 0.105, 13.0), (1.805, -0.578, 0.095, 24.0)].iter().enumerate()
            {
                let st = span(&FRONT_SPAN, |x| (z, y - e as f64 * 0.012 * js::pow(x / 0.78, 2.0)));
                wg(w, chord, 0.11, 0.05, aoa, &st);
            }
            pair(0.786, |x| {
                plate(w, &[[2.02, -0.655], [1.98, -0.60], [1.80, -0.40], [1.70, -0.40], [1.74, -0.50], [1.68, -0.655]], x)
            });
            standard_rear(w);
            wg(w, 0.13, 0.11, 0.06, 32.0, &span(&REAR_SPAN, |_| (-1.835, 0.108)));
            let mut teeth: Vec<[f64; 2]> = Vec::new();
            for k in 0..5 {
                let y = 0.19 - k as f64 * 0.11;
                teeth.push([-1.97, y]);
                teeth.push([-2.03, y - 0.03]);
                teeth.push([-1.97, y - 0.055]);
            }
            let mut poly: Vec<[f64; 2]> = vec![[-1.50, -0.40], [-1.50, 0.10], [-1.58, 0.19]];
            poly.extend(teeth);
            poly.push([-1.92, -0.40]);
            pair(0.476, |x| plate(w, &poly, x));
            plate(
                w,
                &[[-0.62, 0.15], [-0.78, 0.25], [-1.10, 0.27], [-1.60, 0.10], [-1.60, -0.13], [-1.25, -0.03], [-0.90, 0.09]],
                0.0,
            );
            beam_wing(f);
            swan_neck(f);
            lights(light, 0.476, 0.02, -1.972, 0.16);
        }
        // 13 Fan
        13 => {
            standard_front(w);
            let cy = 0.05;
            for s in [1.0, -1.0] {
                let xs: Vec<f64> = if s > 0.0 { vec![0.17, 0.32, 0.47] } else { vec![-0.47, -0.32, -0.17] };
                wg(w, 0.24, 0.12, 0.07, 12.0, &span(&xs, |_| (-1.60, 0.035)));
                wg(w, 0.13, 0.11, 0.06, 32.0, &span(&xs, |_| (-1.835, 0.108)));
            }
            lathe_z(
                w,
                &[[-1.58, 0.170], [-1.60, 0.180], [-1.84, 0.180], [-1.86, 0.170], [-1.84, 0.160], [-1.60, 0.160], [-1.58, 0.170]],
                0.0,
                cy,
                40,
            );
            lathe_z(f, &[[-1.66, 0.0], [-1.66, 0.035], [-1.74, 0.045], [-1.82, 0.03], [-1.84, 0.0]], 0.0, cy, 20);
            for k in 0..7 {
                let a = 2.0 * PI * k as f64 / 7.0;
                let pp = |r: f64, t: f64, z: f64| -> V3 {
                    [r * js::cos(a) - t * js::sin(a), cy + r * js::sin(a) + t * js::cos(a), z]
                };
                hexa(
                    f,
                    [
                        pp(0.04, 0.03, -1.70),
                        pp(0.158, 0.05, -1.70),
                        pp(0.158, -0.05, -1.76),
                        pp(0.04, -0.03, -1.76),
                        pp(0.04, 0.036, -1.706),
                        pp(0.158, 0.056, -1.706),
                        pp(0.158, -0.044, -1.766),
                        pp(0.04, -0.024, -1.766),
                    ],
                );
            }
            standard_endplates(w, 0.19);
            beam_wing(f);
            plate_t(f, &[[-1.45, -0.28], [-1.62, -0.11], [-1.78, -0.11], [-1.62, -0.31]], 0.0, 0.012);
            lights(light, 0.476, 0.02, -1.972, 0.16);
        }
        // 14 Angel wings
        14 => {
            let t = |x: f64| x.abs() / 0.78;
            for &(z, y, chord, aoa) in &[(1.99, -0.625, 0.125, 3.0), (1.89, -0.606, 0.105, 15.0)] {
                let st = span(&FRONT_SPAN, |x| (z - 0.10 * js::pow(t(x), 2.0), y + 0.16 * js::pow(t(x), 3.0)));
                wg(w, chord, 0.11, 0.05, aoa, &st);
            }
            pair(0.786, |x| plate(w, &[[1.90, -0.50], [1.86, -0.40], [1.72, -0.34], [1.62, -0.36], [1.76, -0.46]], x));
            for s in [1.0f64, -1.0] {
                let feathers = [(6.0, 0.78, 0.095), (20.0, 0.72, 0.092), (34.0, 0.65, 0.088), (48.0, 0.56, 0.082), (62.0, 0.47, 0.074), (76.0, 0.37, 0.064)];
                for (k, &(deg, l, wd)) in feathers.iter().enumerate() {
                    let a = deg * PI / 180.0;
                    let dx = s * js::cos(a);
                    let dy = js::sin(a);
                    let nx = -dy;
                    let ny = s * js::cos(a) * s;
                    let mut pts: Vec<[f64; 2]> = Vec::new();
                    let n = 10usize;
                    let hh = |i: usize, u: f64| wd * js::sin(PI * 1.0f64.min(u * 0.62 + 0.06)) * (if i == n { 0.15 } else { 1.0 });
                    for i in 0..=n {
                        let u = i as f64 / n as f64;
                        let h = hh(i, u);
                        pts.push([s * 0.05 + dx * l * u + s * nx * h * 0.3, -0.02 + dy * l * u + ny * h * 0.3]);
                    }
                    for i in (0..=n).rev() {
                        let u = i as f64 / n as f64;
                        let h = hh(i, u);
                        pts.push([s * 0.05 + dx * l * u - s * nx * h, -0.02 + dy * l * u - ny * h]);
                    }
                    let z = -1.62 - k as f64 * 0.045;
                    let poly: Vec<[f64; 2]> = if s > 0.0 { pts } else { pts.into_iter().rev().collect() };
                    extrude(w, &poly, z - 0.008, z + 0.008, &|x, y, zz| [x, y, zz]);
                }
            }
            plate_t(f, &[[-1.45, -0.28], [-1.58, 0.0], [-1.90, 0.0], [-1.78, -0.31]], 0.0, 0.02);
            rain_light(light);
        }
        _ => panic!("style d'aileron inconnu : {i}"),
    }
}
