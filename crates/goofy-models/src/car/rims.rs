//! Les jantes d'icône (Wheel12..) et les échappements (Exhaust8..), à la suite de ceux du jeu, dans l'ordre exact
//! du JS (patch_bundle.js les liste, apex-rarity.js les nomme). Une jante est dessinée autour de l'axe x, sa face
//! vers +x, dans le pneu du jeu (celui de Wheel0, réutilisé tel quel).

use super::glyphs::glyph;
use crate::js;
use crate::mesh::*;
use std::f64::consts::PI;

#[derive(Default)]
pub struct RimParts {
    pub rim: Part,
    pub metal: Part,
    pub text: Part,
    pub chrome: Part,
    pub glow: Part,
}

#[derive(Default)]
pub struct ExhaustParts {
    pub metal: Part,
    pub black: Part,
    pub glow: Part,
}

pub const RIM_COUNT: usize = 10;
pub const EXHAUST_COUNT: usize = 7;

/// `Array.from({length: n}, k => [cx + r cos, cy + r sin])` autour de l'axe x : [x, r cos, r sin]
fn circle_x(x: f64, r: f64, n: usize) -> Vec<V3> {
    (0..n).map(|k| [x, r * js::cos(2.0 * PI * k as f64 / n as f64), r * js::sin(2.0 * PI * k as f64 / n as f64)]).collect()
}

/// Révolution autour de l'axe x d'un profil [x, r].
pub fn lathe(part: &mut Part, profile: &[[f64; 2]], n: usize) {
    let rings: Vec<Vec<Pt>> = profile.iter().map(|&[x, r]| pts(&circle_x(x, r, n))).collect();
    loft(&rings, part, true);
}

/// Révolution autour de l'axe z d'un profil [z, r] centré en (xc, yc).
pub fn lathe_z(part: &mut Part, profile: &[[f64; 2]], xc: f64, yc: f64, n: usize) {
    let rings: Vec<Vec<Pt>> = profile
        .iter()
        .map(|&[z, r]| {
            (0..n)
                .map(|k| {
                    Pt::new([xc + r * js::cos(2.0 * PI * k as f64 / n as f64), yc + r * js::sin(2.0 * PI * k as f64 / n as f64), z])
                })
                .collect()
        })
        .collect();
    loft(&rings, part, true);
}

/// Un bloc à partir de ses 8 coins : les 4 de sa face avant, puis les 4 de sa face arrière.
pub fn hexa(part: &mut Part, c: [V3; 8]) {
    let v: Vec<usize> = c.iter().map(|p| part.v3(*p)).collect();
    for [a, b, cc, d] in [[0, 1, 2, 3], [5, 4, 7, 6], [4, 0, 3, 7], [1, 5, 6, 2], [3, 2, 6, 7], [4, 5, 1, 0]] {
        part.quad(v[a], v[b], v[cc], v[d]);
    }
}

/// Un mot autour du flanc du pneu, centré à l'angle `at` (0 = en haut), lettres de hauteur h dès r0.
fn tyre_word(part: &mut Part, word: &str, at: f64) {
    let (x, r0, h, stroke, advance) = (0.1736, 0.274, 0.040, 0.15, 0.9);
    let rm = r0 + h / 2.0;
    let n = word.chars().count() as f64;
    let length = (n * advance - (advance - 0.6)) * h;
    let place = |s: f64, v: f64| -> V3 {
        let a = at + (s - length / 2.0) / rm;
        let r = r0 + v * h;
        [x, r * js::cos(a), -r * js::sin(a)]
    };
    strokes(part, word, h, stroke, advance, &place);
}

/// Un mot à plat sur la face d'une jante en x, centré, lettres de hauteur h.
fn face_word(part: &mut Part, word: &str, x: f64, h: f64) {
    let (stroke, advance) = (0.16, 0.9);
    let n = word.chars().count() as f64;
    let length = (n * advance - (advance - 0.6)) * h;
    let place = |s: f64, v: f64| -> V3 { [x, (v - 0.5) * h, -(s - length / 2.0)] };
    strokes(part, word, h, stroke, advance, &place);
}

/// Les traits des lettres d'un mot : des quads, dans le repère donné par `place(s, v)`.
fn strokes(part: &mut Part, word: &str, h: f64, stroke: f64, advance: f64, place: &dyn Fn(f64, f64) -> V3) {
    for (i, ch) in word.chars().enumerate() {
        for line in glyph(ch) {
            for k in 0..line.len() - 1 {
                let [u1, v1] = line[k];
                let [u2, v2] = line[k + 1];
                let l = js::hypot(&[u2 - u1, v2 - v1]);
                let du = (u2 - u1) / l;
                let dv = (v2 - v1) / l;
                let hw = stroke / 2.0;
                let at_ = |u: f64, v: f64, e: f64, n: f64| place((i as f64 * advance + u + du * e - dv * n) * h, v + dv * e + du * n);
                let a = part.v3(at_(u1, v1, -hw, -hw));
                let b = part.v3(at_(u2, v2, hw, -hw));
                let c = part.v3(at_(u2, v2, hw, hw));
                let d = part.v3(at_(u1, v1, -hw, hw));
                part.quad(a, b, c, d);
            }
        }
    }
}

/// Un anneau de tube autour de l'axe x, à x.
fn torus(part: &mut Part, x: f64, big_r: f64, r: f64, n: usize) {
    let ps: Vec<V3> = (0..=n)
        .map(|k| [x, big_r * js::cos(2.0 * PI * k as f64 / n as f64), big_r * js::sin(2.0 * PI * k as f64 / n as f64)])
        .collect();
    tube(part, &ps, r, TubeOpts { sides: 8, caps: false, flatten: 1.0 });
}

/// Un anneau de tube autour de l'axe z, en (cx, cy, z).
fn torus3(part: &mut Part, cx: f64, cy: f64, z: f64, big_r: f64, r: f64, n: usize) {
    let ps: Vec<V3> = (0..=n)
        .map(|k| [cx + big_r * js::cos(2.0 * PI * k as f64 / n as f64), cy + big_r * js::sin(2.0 * PI * k as f64 / n as f64), z])
        .collect();
    tube(part, &ps, r, TubeOpts { sides: 8, caps: false, flatten: 1.0 });
}

/// Le fût commun des jantes 2.28 (celui de la Laguna).
fn barrel(rim: &mut Part) {
    lathe(
        rim,
        &[[-0.143, 0.252], [0.150, 0.252], [0.170, 0.258], [0.172, 0.250], [0.164, 0.243], [0.14, 0.238], [-0.12, 0.238]],
        36,
    );
}
/// Le disque de frein.
fn disc(metal: &mut Part) {
    lathe(metal, &[[0.05, 0.215], [0.05, 0.10]], 30);
    lathe(metal, &[[0.03, 0.215], [0.03, 0.10]], 30);
}
/// Un moyeu avec son écrou central.
fn hub(rim: &mut Part, metal: &mut Part, r: f64, x: f64) {
    lathe(rim, &[[x - 0.05, r], [x + 0.006, r], [x + 0.014, r - 0.012]], 30);
    cap3(rim, &circle_x(x + 0.014, r - 0.012, 30), true);
    let nut: Vec<Vec<Pt>> = [[x + 0.014, 0.034], [x + 0.036, 0.034]].iter().map(|&[xx, rr]| pts(&hex_ring(xx, rr))).collect();
    loft(&nut, metal, true);
    cap(metal, &nut[1], true);
}
/// Un hexagone autour de l'axe x.
fn hex_ring(x: f64, r: f64) -> Vec<V3> {
    (0..6).map(|k| [x, r * js::cos(PI * k as f64 / 3.0), r * js::sin(PI * k as f64 / 3.0)]).collect()
}
/// Un hexagone de rayon r centré sur (0.050 cos a, 0.050 sin a)-like : décalé de `off` dans la direction a.
fn hex_ring_off(x: f64, r: f64, off: f64, a: f64) -> Vec<V3> {
    (0..6)
        .map(|j| {
            [x, off * js::cos(a) + r * js::cos(PI * j as f64 / 3.0), off * js::sin(a) + r * js::sin(PI * j as f64 / 3.0)]
        })
        .collect()
}
/// Un rayon plat de r1 (à l'angle a, face en x1) à r2 (à a + twist, face en x2), w1 à w2 de large, d de profondeur.
#[allow(clippy::too_many_arguments)]
fn bar(part: &mut Part, a: f64, r1: f64, r2: f64, w1: f64, w2: f64, x1: f64, x2: f64, d: f64, twist: f64) {
    let b = a + twist;
    let at = |r: f64, t: f64, x: f64, aa: f64| -> V3 { [x, r * js::cos(aa) - t * js::sin(aa), r * js::sin(aa) + t * js::cos(aa)] };
    hexa(
        part,
        [
            at(r1, -w1 / 2.0, x1, a),
            at(r2, -w2 / 2.0, x2, b),
            at(r2, w2 / 2.0, x2, b),
            at(r1, w1 / 2.0, x1, a),
            at(r1, -w1 / 2.0, x1 - d, a),
            at(r2, -w2 / 2.0, x2 - d, b),
            at(r2, w2 / 2.0, x2 - d, b),
            at(r1, w1 / 2.0, x1 - d, a),
        ],
    );
}
/// Un tuyau d'échappement rond de z0 à z1, noir à l'intérieur.
fn pipe(metal: &mut Part, b: &mut Part, x: f64, y: f64, z0: f64, z1: f64, r: f64) {
    tube(metal, &[[x, y, z0], [x, y, z1]], r, TubeOpts { sides: 16, caps: false, flatten: 1.0 });
    let ps: Vec<V3> = (0..16)
        .map(|k| {
            [
                x + r * 0.85 * js::cos(2.0 * PI * k as f64 / 16.0),
                y + r * 0.85 * js::sin(2.0 * PI * k as f64 / 16.0),
                z1 + 0.006,
            ]
        })
        .collect();
    cap3(b, &ps, false);
}

pub fn build_rim(i: usize, p: &mut RimParts) {
    let RimParts { rim, metal, text, chrome, glow } = p;
    match i {
        // 12 MP4/7A 1992
        0 => {
            lathe(
                rim,
                &[[-0.143, 0.252], [0.150, 0.252], [0.170, 0.258], [0.172, 0.249], [0.160, 0.239], [0.12, 0.232], [-0.12, 0.232]],
                36,
            );
            lathe(metal, &[[0.06, 0.205], [0.06, 0.10]], 24);
            for k in 0..6 {
                let a = 2.0 * PI * k as f64 / 6.0;
                let (ca, sa) = (js::cos(a), js::sin(a));
                let at = |r: f64, t: f64, x: f64| -> V3 { [x, r * ca - t * sa, r * sa + t * ca] };
                hexa(
                    rim,
                    [
                        at(0.072, -0.025, 0.160),
                        at(0.236, -0.015, 0.142),
                        at(0.236, 0.015, 0.142),
                        at(0.072, 0.025, 0.160),
                        at(0.072, -0.025, 0.136),
                        at(0.236, -0.015, 0.118),
                        at(0.236, 0.015, 0.118),
                        at(0.072, 0.025, 0.136),
                    ],
                );
            }
            lathe(rim, &[[0.10, 0.08], [0.16, 0.08], [0.166, 0.066]], 24);
            cap3(rim, &circle_x(0.166, 0.066, 24), true);
            let nut: Vec<Vec<Pt>> = [[0.166, 0.036], [0.19, 0.036]].iter().map(|&[x, r]| pts(&hex_ring(x, r))).collect();
            loft(&nut, metal, true);
            cap(metal, &nut[1], true);
            tyre_word(text, "GOOFYEAR", 0.0);
            tyre_word(text, "BEAGLE", PI);
        }
        // 13 R26 2006
        1 => {
            lathe(
                rim,
                &[[-0.143, 0.252], [0.150, 0.252], [0.170, 0.258], [0.172, 0.250], [0.164, 0.243], [0.14, 0.238], [-0.12, 0.238]],
                36,
            );
            lathe(metal, &[[0.05, 0.215], [0.05, 0.11]], 30);
            lathe(metal, &[[0.03, 0.215], [0.03, 0.11]], 30);
            for k in 0..10 {
                let a = 2.0 * PI * k as f64 / 10.0;
                let (ca, sa) = (js::cos(a), js::sin(a));
                let at = |r: f64, t: f64, x: f64| -> V3 { [x, r * ca - t * sa, r * sa + t * ca] };
                hexa(
                    rim,
                    [
                        at(0.07, -0.016, 0.130),
                        at(0.240, -0.004, 0.158),
                        at(0.240, 0.010, 0.158),
                        at(0.07, 0.016, 0.130),
                        at(0.07, -0.016, 0.112),
                        at(0.240, -0.004, 0.142),
                        at(0.240, 0.010, 0.142),
                        at(0.07, 0.016, 0.112),
                    ],
                );
            }
            lathe(rim, &[[0.08, 0.085], [0.135, 0.085], [0.142, 0.07]], 30);
            cap3(rim, &circle_x(0.142, 0.07, 30), true);
            let nut: Vec<Vec<Pt>> = [[0.142, 0.04], [0.172, 0.04]].iter().map(|&[x, r]| pts(&hex_ring(x, r))).collect();
            loft(&nut, metal, true);
            cap(metal, &nut[1], true);
            tyre_word(text, "MICHOULIN", 0.0);
            tyre_word(text, "MICHOULIN", PI);
        }
        // 14 Laguna GT Monaco GP
        2 => {
            lathe(
                rim,
                &[[-0.143, 0.252], [0.150, 0.252], [0.170, 0.258], [0.172, 0.250], [0.164, 0.243], [0.14, 0.238], [-0.12, 0.238]],
                36,
            );
            lathe(metal, &[[0.05, 0.215], [0.05, 0.10]], 30);
            lathe(metal, &[[0.03, 0.215], [0.03, 0.10]], 30);
            for k in 0..5 {
                let a = 2.0 * PI * k as f64 / 5.0;
                let (ca, sa) = (js::cos(a), js::sin(a));
                let at = |r: f64, t: f64, x: f64| -> V3 { [x, r * ca - t * sa, r * sa + t * ca] };
                for s in [1.0, -1.0] {
                    let ti = s * 0.016;
                    let to = s * 0.064;
                    hexa(
                        rim,
                        [
                            at(0.068, ti - 0.014, 0.128),
                            at(0.240, to - 0.021, 0.158),
                            at(0.240, to + 0.021, 0.158),
                            at(0.068, ti + 0.014, 0.128),
                            at(0.068, ti - 0.014, 0.108),
                            at(0.240, to - 0.021, 0.140),
                            at(0.240, to + 0.021, 0.140),
                            at(0.068, ti + 0.014, 0.108),
                        ],
                    );
                }
            }
            lathe(rim, &[[0.08, 0.078], [0.132, 0.078], [0.140, 0.066]], 30);
            cap3(rim, &circle_x(0.140, 0.066, 30), true);
            // les écrous de roue
            for k in 0..5 {
                let a = 2.0 * PI * (k as f64 + 0.5) / 5.0;
                let nut: Vec<Vec<Pt>> =
                    [[0.140, 0.010], [0.152, 0.010]].iter().map(|&[x, r]| pts(&hex_ring_off(x, r, 0.050, a))).collect();
                loft(&nut, metal, true);
                cap(metal, &nut[1], true);
            }
            // le cache central et son losange
            lathe(rim, &[[0.140, 0.032], [0.146, 0.032], [0.148, 0.026]], 24);
            cap3(rim, &circle_x(0.148, 0.026, 24), true);
            let lozenge = [[0.0, 0.022], [0.014, 0.0], [0.0, -0.022], [-0.014, 0.0], [0.0, 0.022]];
            for k in 0..4 {
                let [t1, r1] = lozenge[k];
                let [t2, r2] = lozenge[k + 1];
                let l = js::hypot(&[t2 - t1, r2 - r1]);
                let w = 0.0028;
                let nt = (r2 - r1) / l * w;
                let nr = -(t2 - t1) / l * w;
                let pp = |t: f64, r: f64, x: f64| -> V3 { [x, r, t] };
                hexa(
                    chrome,
                    [
                        pp(t1 - nt, r1 - nr, 0.152),
                        pp(t2 - nt, r2 - nr, 0.152),
                        pp(t2 + nt, r2 + nr, 0.152),
                        pp(t1 + nt, r1 + nr, 0.152),
                        pp(t1 - nt, r1 - nr, 0.147),
                        pp(t2 - nt, r2 - nr, 0.147),
                        pp(t2 + nt, r2 + nr, 0.147),
                        pp(t1 + nt, r1 + nr, 0.147),
                    ],
                );
            }
        }
        // 15 Five spoke
        3 => {
            barrel(rim);
            disc(metal);
            for k in 0..5 {
                bar(rim, 2.0 * PI * k as f64 / 5.0, 0.07, 0.236, 0.038, 0.030, 0.150, 0.150, 0.026, 0.0);
            }
            hub(rim, metal, 0.075, 0.150);
        }
        // 16 Turbine
        4 => {
            barrel(rim);
            disc(metal);
            for k in 0..18 {
                let a = 2.0 * PI * k as f64 / 18.0;
                let at = |r: f64, t: f64, x: f64| -> V3 { [x, r * js::cos(a) - t * js::sin(a), r * js::sin(a) + t * js::cos(a)] };
                hexa(
                    rim,
                    [
                        at(0.07, 0.022, 0.158),
                        at(0.236, 0.032, 0.158),
                        at(0.236, -0.032, 0.112),
                        at(0.07, -0.022, 0.112),
                        at(0.07, 0.016, 0.162),
                        at(0.236, 0.026, 0.162),
                        at(0.236, -0.038, 0.116),
                        at(0.07, -0.028, 0.116),
                    ],
                );
            }
            lathe(rim, &[[0.10, 0.075], [0.155, 0.075], [0.175, 0.045], [0.19, 0.0]], 30);
        }
        // 17 Mesh
        5 => {
            barrel(rim);
            disc(metal);
            for k in 0..10 {
                let a = 2.0 * PI * k as f64 / 10.0;
                bar(rim, a, 0.07, 0.236, 0.014, 0.012, 0.150, 0.146, 0.016, 0.42);
                bar(rim, a, 0.07, 0.236, 0.014, 0.012, 0.136, 0.132, 0.016, -0.42);
            }
            lathe(rim, &[[0.14, 0.236], [0.156, 0.236], [0.156, 0.218], [0.14, 0.218]], 40);
            hub(rim, metal, 0.075, 0.150);
        }
        // 18 Smooth hubcap
        6 => {
            barrel(rim);
            lathe(rim, &[[0.15, 0.240], [0.158, 0.205], [0.166, 0.13], [0.170, 0.06], [0.171, 0.0]], 40);
            torus(chrome, 0.163, 0.205, 0.006, 48);
            face_word(text, "GT", 0.1735, 0.07);
        }
        // 19 Wire
        7 => {
            barrel(rim);
            disc(metal);
            for k in 0..40 {
                let a = 2.0 * PI * k as f64 / 40.0;
                let outer = k % 2 == 0;
                let s = if k % 4 < 2 { 1.0 } else { -1.0 };
                let hub_x = if outer { 0.135 } else { 0.02 };
                let rim_x = if outer { 0.05 } else { 0.13 };
                let b = a + s * 0.30;
                tube(
                    rim,
                    &[[hub_x, 0.055 * js::cos(a), 0.055 * js::sin(a)], [rim_x, 0.236 * js::cos(b), 0.236 * js::sin(b)]],
                    0.0035,
                    TubeOpts { sides: 4, caps: true, flatten: 1.0 },
                );
            }
            lathe(chrome, &[[0.0, 0.06], [0.14, 0.06], [0.15, 0.05], [0.15, 0.035]], 24);
            lathe(chrome, &[[0.15, 0.035], [0.175, 0.035], [0.18, 0.0]], 24);
            for s in [1.0, -1.0] {
                hexa(
                    chrome,
                    [
                        [0.178, s * 0.02, -0.012],
                        [0.178, s * 0.10, -0.008],
                        [0.178, s * 0.10, 0.008],
                        [0.178, s * 0.02, 0.012],
                        [0.160, s * 0.02, -0.012],
                        [0.160, s * 0.10, -0.008],
                        [0.160, s * 0.10, 0.008],
                        [0.160, s * 0.02, 0.012],
                    ],
                );
            }
        }
        // 20 Neon
        8 => {
            barrel(rim);
            disc(metal);
            for k in 0..6 {
                bar(rim, 2.0 * PI * k as f64 / 6.0 + 0.26, 0.07, 0.236, 0.010, 0.008, 0.150, 0.146, 0.018, 0.0);
            }
            torus(glow, 0.158, 0.226, 0.008, 48);
            torus(glow, 0.160, 0.078, 0.007, 48);
            hub(rim, metal, 0.07, 0.150);
        }
        // 21 Calibra
        9 => {
            barrel(rim);
            disc(metal);
            for k in 0..5 {
                let a = 2.0 * PI * k as f64 / 5.0;
                bar(rim, a, 0.068, 0.150, 0.070, 0.086, 0.126, 0.141, 0.022, 0.0);
                bar(rim, a, 0.150, 0.240, 0.086, 0.118, 0.141, 0.157, 0.022, 0.0);
            }
            lathe(rim, &[[0.10, 0.082], [0.128, 0.082], [0.134, 0.074], [0.134, 0.0]], 30);
            lathe(chrome, &[[0.140, 0.256], [0.168, 0.256], [0.172, 0.250], [0.168, 0.240], [0.150, 0.236]], 48);
            for k in 0..5 {
                let a = 2.0 * PI * (k as f64 + 0.5) / 5.0;
                let nut: Vec<Vec<Pt>> =
                    [[0.134, 0.010], [0.146, 0.010]].iter().map(|&[x, r]| pts(&hex_ring_off(x, r, 0.054, a))).collect();
                loft(&nut, metal, true);
                cap(metal, &nut[1], true);
            }
            lathe(rim, &[[0.134, 0.030], [0.142, 0.030], [0.145, 0.024]], 24);
            cap3(rim, &circle_x(0.145, 0.024, 24), true);
            torus(chrome, 0.146, 0.017, 0.003, 24);
        }
        _ => panic!("jante inconnue : {i}"),
    }
}

pub fn build_exhaust(i: usize, p: &mut ExhaustParts) {
    let ExhaustParts { metal, black: b, glow } = p;
    match i {
        // 8 MP4/7A 1992 : deux tuyaux ovales de part et d'autre de la boîte
        0 => {
            for s in [1.0, -1.0] {
                tube(
                    metal,
                    &smooth_path(&[[s * 0.15, -0.50, -1.30], [s * 0.165, -0.46, -1.60], [s * 0.17, -0.43, -1.82], [s * 0.17, -0.425, -1.90]], 3),
                    0.034,
                    TubeOpts { sides: 12, caps: false, flatten: 0.75 },
                );
                cap(
                    b,
                    &ring(
                        -1.902,
                        RingSpec { w: 0.029, top: -0.425 + 0.021, bot: -0.425 - 0.021, n: 2.0, xc: s * 0.17, np: 12, ..Default::default() },
                    ),
                    false,
                );
            }
        }
        // 9 R26 2006 : deux cheminées ovales
        1 => {
            for s in [1.0, -1.0] {
                tube(
                    metal,
                    &smooth_path(&[[s * 0.15, -0.42, -0.90], [s * 0.158, -0.33, -1.02], [s * 0.165, -0.27, -1.12], [s * 0.17, -0.235, -1.19]], 3),
                    0.042,
                    TubeOpts { sides: 16, caps: false, flatten: 0.7 },
                );
                tube(
                    b,
                    &[[s * 0.165, -0.27, -1.12], [s * 0.1695, -0.238, -1.185]],
                    0.035,
                    TubeOpts { sides: 16, caps: true, flatten: 0.7 },
                );
                tube(
                    b,
                    &smooth_path(&[[s * 0.152, -0.36, -0.99], [s * 0.158, -0.31, -1.06], [s * 0.163, -0.285, -1.11]], 2),
                    0.062,
                    TubeOpts { sides: 16, caps: false, flatten: 0.5 },
                );
            }
        }
        // 10 Twin
        2 => {
            for s in [1.0, -1.0] {
                pipe(metal, b, s * 0.055, -0.42, -1.55, -1.93, 0.030);
            }
        }
        // 11 Quad
        3 => {
            for s in [1.0, -1.0] {
                for y in [-0.385, -0.455] {
                    pipe(metal, b, s * 0.045, y, -1.55, -1.93, 0.026);
                }
            }
        }
        // 12 Trumpet
        4 => {
            lathe_z(
                metal,
                &[[-1.55, 0.034], [-1.80, 0.034], [-1.88, 0.045], [-1.93, 0.065], [-1.965, 0.088], [-1.97, 0.084], [-1.93, 0.058], [-1.88, 0.038], [-1.84, 0.028]],
                0.0,
                -0.40,
                28,
            );
            let ps: Vec<V3> = (0..28)
                .map(|k| [0.028 * js::cos(2.0 * PI * k as f64 / 28.0), -0.40 + 0.028 * js::sin(2.0 * PI * k as f64 / 28.0), -1.84])
                .collect();
            cap3(b, &ps, false);
        }
        // 13 Organ
        5 => {
            tube(metal, &[[-0.17, -0.45, -1.88], [0.17, -0.45, -1.88]], 0.026, TubeOpts { sides: 12, caps: true, flatten: 1.0 });
            for x in [-0.15, -0.10, -0.05, 0.0, 0.05, 0.10, 0.15f64] {
                let top = -0.12 - 0.18 * js::pow(x.abs() / 0.15, 1.3);
                tube(
                    metal,
                    &smooth_path(&[[x, -0.45, -1.88], [x, top - 0.03, -1.88], [x, top, -1.895], [x, top + 0.005, -1.92]], 3),
                    0.019,
                    TubeOpts { sides: 12, caps: false, flatten: 1.0 },
                );
                let ps: Vec<V3> = (0..12)
                    .map(|k| [x + 0.016 * js::cos(2.0 * PI * k as f64 / 12.0), top + 0.005 + 0.016 * js::sin(2.0 * PI * k as f64 / 12.0), -1.921])
                    .collect();
                cap3(b, &ps, false);
            }
        }
        // 14 Jet
        6 => {
            let y = -0.40;
            lathe_z(
                metal,
                &[[-1.55, 0.05], [-1.62, 0.075], [-1.78, 0.085], [-1.95, 0.068], [-1.955, 0.062], [-1.80, 0.074], [-1.70, 0.07]],
                0.0,
                y,
                32,
            );
            for k in 0..12 {
                let a = 2.0 * PI * (k as f64 + 0.5) / 12.0;
                let pp = |r: f64, z: f64| -> V3 { [r * js::cos(a), y + r * js::sin(a), z] };
                tube(metal, &[pp(0.086, -1.80), pp(0.069, -1.952)], 0.005, TubeOpts { sides: 4, caps: true, flatten: 1.0 });
            }
            let ps: Vec<V3> =
                (0..32).map(|k| [0.07 * js::cos(2.0 * PI * k as f64 / 32.0), y + 0.07 * js::sin(2.0 * PI * k as f64 / 32.0), -1.70]).collect();
            cap3(b, &ps, false);
            let ps: Vec<V3> =
                (0..32).map(|k| [0.064 * js::cos(2.0 * PI * k as f64 / 32.0), y + 0.064 * js::sin(2.0 * PI * k as f64 / 32.0), -1.86]).collect();
            cap3(glow, &ps, false);
            lathe_z(metal, &[[-1.80, 0.03], [-1.86, 0.026], [-1.92, 0.0]], 0.0, y, 20);
            torus3(glow, 0.0, y, -1.945, 0.064, 0.006, 40);
        }
        _ => panic!("échappement inconnu : {i}"),
    }
}
