//! Les motifs de livrée du corps F1 (port de l'ancien `sources/build_patterns.js`) : les 16 du jeu, puis ceux du mod.
//!
//! Espace de texture (1024 x 1024) : X suit l'angle autour du corps (512 = axe central, les flancs plus loin),
//! Y va du nez (0) à la queue (1024). Rouge = couleur primaire, vert = couleur secondaire ; les icônes ont aussi
//! deux encres que nul sélecteur ne change : bleu et noir.
//!
//! Repères (Y) : aileron avant 12-90, essieu avant 175, cockpit 410-580, pontons 400-850, aileron arrière 885-1005.
//! Repères (|X-512|) : bord du cockpit 85, flanc de la baignoire 180, dessus du ponton 200, flanc du ponton 315,
//! bouts d'ailes 440.

use crate::js::{self, num};
use anyhow::{Context, Result};
use std::f64::consts::PI;
use std::path::Path;

/// L'icône GoofyTrack (`assets/images/goofytrack_icon.svg`), embarquée à la compilation.
const ICON: &str = include_str!("../../../assets/images/goofytrack_icon.svg");

const G: &str = "#0f0";
// les encres des icônes et la couleur primaire, pour une forme dessinée dans la secondaire (la peinture)
const INK: &str = "#00f";
const GOLD: &str = "#000";
const P: &str = "#f00";
// les mêmes deux encres sur la R26, où elles sont marine et blanc
const NAVY: &str = INK;
const WHITE: &str = GOLD;
const SERIF: &str = "Georgia, 'Times New Roman', serif";
const BLACK: &str = "'Arial Black', Arial, sans-serif";

/// Reproduit une forme des deux côtés de l'axe central.
fn sym(mut f: impl FnMut(f64) -> String) -> String {
    let a = f(1.0);
    a + &f(-1.0)
}
fn xs(s: f64, d: f64) -> f64 {
    512.0 + s * d
}
fn poly(pts: &[[f64; 2]]) -> String {
    let p: Vec<String> = pts.iter().map(|p| format!("{},{}", num(p[0]), num(p[1]))).collect();
    format!("<polygon points=\"{}\" fill=\"{}\"/>", p.join(" "), G)
}
fn rect(x: f64, y: f64, w: f64, h: f64) -> String {
    format!("<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\"/>", num(x), num(y), num(w), num(h), G)
}

/// Un générateur pseudo-aléatoire à graine (mulberry32) : les mêmes motifs à chaque build.
struct Rng(i32);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b79f5);
        let seed = self.0;
        let mut t = (seed ^ ((seed as u32 >> 15) as i32)).wrapping_mul(1 | seed);
        t = t.wrapping_add((t ^ ((t as u32 >> 7) as i32)).wrapping_mul(61 | t)) ^ t;
        ((t ^ ((t as u32 >> 14) as i32)) as u32) as f64 / 4294967296.0
    }
}

/// `round(n) = Math.round(n * 10) / 10`
fn round(n: f64) -> f64 {
    js::math_round(n * 10.0) / 10.0
}

fn paint(svg: &str, colour: &str) -> String {
    svg.replace("fill=\"#0f0\"", &format!("fill=\"{colour}\""))
}

/// Où un mot se pose : sur un flanc (côté s), sur le dessus (s = 0) ou sur le nez.
#[derive(Clone, Copy)]
enum Side {
    Nose,
    Num(f64),
}

/// Les options d'un mot.
#[derive(Clone, Copy)]
struct Wo {
    font: &'static str,
    colour: &'static str,
    weight: &'static str,
    italic: bool,
}
const D: Wo = Wo { font: "Arial, sans-serif", colour: INK, weight: "bold", italic: false };

/// Un mot centré en (x, y), w de long et h de haut en pixels de texture. Sur un flanc (côté s) il se lit le long du
/// corps, son haut vers l'épine ; sur le dessus (s = 0) il se lit en travers, à l'endroit depuis la caméra de
/// poursuite ; sur le nez (s = 'nose'), vu de devant la voiture, comme dans le garage.
fn word(text: &str, x: f64, y: f64, s: Side, w: f64, h: f64, o: Wo) -> String {
    let w0 = 60.0 * text.chars().count() as f64;
    let turn = match s {
        Side::Nose => "scale(1 -1)",
        Side::Num(s) if s > 0.0 => "matrix(0 1 1 0 0 0)",
        Side::Num(s) if s < 0.0 => "matrix(0 -1 -1 0 0 0)",
        Side::Num(_) => "scale(-1 1)",
    };
    format!(
        "<text transform=\"translate({} {}) {} scale({} {})\" font-family=\"{}\" font-size=\"100\" font-weight=\"{}\"{} text-anchor=\"middle\" dominant-baseline=\"central\" textLength=\"{}\" lengthAdjust=\"spacingAndGlyphs\" fill=\"{}\">{}</text>",
        num(x),
        num(y),
        turn,
        js::to_fixed(w / w0, 4),
        js::to_fixed(h / 72.0, 4),
        o.font,
        o.weight,
        if o.italic { " font-style=\"italic\"" } else { "" },
        num(w0),
        o.colour,
        text
    )
}
fn w(text: &str, x: f64, y: f64, s: f64, wd: f64, h: f64) -> String {
    word(text, x, y, Side::Num(s), wd, h, D)
}

/// La pelle de Pelle : une lame dorée cernée de rouge sur un manche rouge, le manche vers l'épine, comme word().
fn shovel(x: f64, y: f64, s: f64) -> String {
    let turn = if s > 0.0 { "matrix(0 1 1 0 0 0)" } else { "matrix(0 -1 -1 0 0 0)" };
    let blade = "M-34 -12H34V14Q34 46 0 50Q-34 46 -34 14Z";
    format!(
        "<g transform=\"translate({} {}) {} scale(0.5 0.7)\"><rect x=\"-6\" y=\"-50\" width=\"12\" height=\"42\" fill=\"{G}\"/><rect x=\"-20\" y=\"-50\" width=\"40\" height=\"9\" fill=\"{G}\"/><path d=\"{blade}\" transform=\"scale(1.14)\" fill=\"{G}\"/><path d=\"{blade}\" fill=\"{GOLD}\"/></g>",
        num(x),
        num(y),
        turn
    )
}

/// Un damier sur un cadre : une case sur deux, depuis son coin supérieur gauche.
fn checker(x0: f64, x1: f64, y0: f64, y1: f64, size: f64) -> String {
    let mut s = String::new();
    let mut r = 0;
    let mut y = y0;
    while y < y1 {
        let mut c = 0;
        let mut x = x0;
        while x < x1 {
            if (r + c) % 2 == 0 {
                s += &rect(x, y, size.min(x1 - x), size.min(y1 - y));
            }
            c += 1;
            x += size;
        }
        r += 1;
        y += size;
    }
    s
}

/// Une tache irrégulière autour d'un point.
fn blob(cx: f64, cy: f64, r: f64, rng: &mut Rng) -> String {
    let pts: Vec<[f64; 2]> = (0..9)
        .map(|i| {
            let a = i as f64 / 9.0 * PI * 2.0;
            let d = r * (0.65 + 0.5 * rng.next());
            [round(cx + js::cos(a) * d), round(cy + js::sin(a) * d)]
        })
        .collect();
    poly(&pts)
}

/// Une bande de demi-largeur w suivant x = fx(y), de y0 à y1.
fn ribbon(fx: &dyn Fn(f64) -> f64, wd: f64, y0: f64, y1: f64) -> String {
    let mut left = Vec::new();
    let mut right = Vec::new();
    let mut y = y0;
    while y <= y1 {
        left.push([round(fx(y) - wd), y]);
        right.insert(0, [round(fx(y) + wd), y]);
        y += 16.0;
    }
    left.extend(right);
    poly(&left)
}

/// Un trait droit de largeur w.
fn line(x1: f64, y1: f64, x2: f64, y2: f64, wd: f64) -> String {
    let mut len = js::hypot(&[x2 - x1, y2 - y1]);
    if len == 0.0 || len.is_nan() {
        len = 1.0;
    }
    let nx = -(y2 - y1) / len * wd / 2.0;
    let ny = (x2 - x1) / len * wd / 2.0;
    let pts = [[x1 + nx, y1 + ny], [x2 + nx, y2 + ny], [x2 - nx, y2 - ny], [x1 - nx, y1 - ny]];
    poly(&pts.map(|p| [round(p[0]), round(p[1])]))
}

/// Un zigzag par n points (x(i), y(i)), d'épaisseur w.
fn zigzag(x: &dyn Fn(usize) -> f64, y: &dyn Fn(usize) -> f64, n: usize, wd: f64) -> String {
    let mut out = String::new();
    for i in 0..n - 1 {
        out += &line(x(i), y(i), x(i + 1), y(i + 1), wd);
        out += &format!("<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{}\"/>", num(x(i + 1)), num(y(i + 1)), num(wd / 2.0), G);
    }
    out
}

/// Un numéro de course 8 : deux anneaux, k fois la taille des pontons.
fn eight(cx: f64, cy: f64, k: f64) -> String {
    let ring = |y: f64, rx: f64, ry: f64, t: f64| {
        format!(
            "M{} {}a{} {} 0 1 0 {} 0a{} {} 0 1 0 {} 0Z M{} {}a{} {} 0 1 0 {} 0a{} {} 0 1 0 {} 0Z",
            num(cx - rx),
            num(y),
            num(rx),
            num(ry),
            num(2.0 * rx),
            num(rx),
            num(ry),
            num(-2.0 * rx),
            num(cx - rx + t),
            num(y),
            num(rx - t),
            num(ry - t),
            num(2.0 * (rx - t)),
            num(rx - t),
            num(ry - t),
            num(-2.0 * (rx - t))
        )
    };
    format!(
        "<path d=\"{} {}\" fill=\"{}\" fill-rule=\"evenodd\"/>",
        ring(cy - 30.0 * k, 30.0 * k, 26.0 * k, 11.0 * k),
        ring(cy + 22.0 * k, 34.0 * k, 30.0 * k, 11.0 * k),
        G
    )
}

/// Les tracés de l'icône : `[...icon.matchAll(/<path\b[^>]*\sd="([^"]+)"/g)]`, à la main.
fn icon_paths() -> String {
    let mut out = String::new();
    let mut pos = 0;
    while let Some(i) = ICON[pos..].find("<path") {
        let start = pos + i + 5;
        pos = start;
        if ICON[start..].chars().next().map_or(false, |c| c.is_alphanumeric() || c == '_') {
            continue; // \b
        }
        let end = ICON[start..].find('>').map_or(ICON.len(), |e| start + e);
        // `[^>]*` est gourmand : la dernière position de « \sd=" » dans la balise qui convient
        let mut found = None;
        let bytes = ICON.as_bytes();
        for j in (start..end).rev() {
            if bytes[j].is_ascii_whitespace() && ICON[j + 1..].starts_with("d=\"") {
                let v0 = j + 4;
                if let Some(q) = ICON[v0..].find('"') {
                    if q > 0 {
                        found = Some((v0, v0 + q));
                        break;
                    }
                }
            }
        }
        if let Some((a, b)) = found {
            out += &format!("<path d=\"{}\" fill=\"{}\"/>", &ICON[a..b], G);
            pos = b + 1;
        }
    }
    out
}

/// L'icône GoofyTrack (dessinée dans 3..197 x 50..152) en une couleur, k fois sa taille. Sur un flanc (côté s) elle se
/// lit le long du corps, son haut vers l'épine : la texture y est en miroir, d'où une réflexion ; sur le dessus
/// (s = 0) elle se lit en travers du corps vu de devant, son haut vers le cockpit.
fn logo(cx: f64, cy: f64, s: f64, k: f64) -> String {
    let turn = if s > 0.0 {
        "matrix(0 1 1 0 0 0)"
    } else if s < 0.0 {
        "matrix(0 -1 -1 0 0 0)"
    } else {
        "scale(1 -1)"
    };
    format!(
        "<g transform=\"translate({} {}) {} scale({}) translate(-100 -101)\">{}</g>",
        num(cx),
        num(cy),
        turn,
        num(k),
        icon_paths()
    )
}

/// Une couronne de laurier : des feuilles le long de deux arcs, ouverte en haut.
fn laurels(cx: f64, cy: f64, r: f64) -> String {
    let mut out = String::new();
    for side in [1.0, -1.0] {
        for i in 0..9 {
            let a = (100.0 + i as f64 * 18.0) * PI / 180.0;
            let x = round(cx + side * js::cos(a) * r);
            let y = round(cy + js::sin(a) * r * 1.1);
            out += &format!(
                "<ellipse cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\" transform=\"rotate({} {} {})\" fill=\"{}\"/>",
                num(x),
                num(y),
                num(round(r / 3.6)),
                num(round(r / 9.0)),
                num(side * (i as f64 * 18.0 + 10.0)),
                num(x),
                num(y),
                G
            );
        }
    }
    out + &rect(cx - 6.0, round(cy + r * 1.1 - 10.0), 12.0, 34.0)
}

fn ellipse(cx: f64, cy: f64, rx: f64, ry: f64, fill: &str) -> String {
    format!("<ellipse cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\" fill=\"{}\"/>", num(cx), num(cy), num(rx), num(ry), fill)
}
fn circle(cx: f64, cy: f64, r: f64, fill: &str) -> String {
    format!("<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{}\"/>", num(cx), num(cy), num(r), fill)
}

fn patterns() -> Vec<(&'static str, String)> {
    let mut v: Vec<(&'static str, String)> = Vec::new();
    // Bande centrale classique, du nez à la queue
    v.push(("stripe", rect(484.0, 0.0, 56.0, 1024.0)));
    // Doubles bandes de course
    v.push(("stripe2", sym(|s| rect(xs(s, 44.0) - 17.0, 0.0, 34.0, 1024.0))));
    // Bandes de flanc le long des pontons et des bouts d'ailes
    v.push((
        "stripe3",
        sym(|s| poly(&[[xs(s, 215.0), 0.0], [xs(s, 290.0), 0.0], [xs(s, 290.0), 1024.0], [xs(s, 215.0), 1024.0]])),
    ));
    // Large bande centrale avec filets
    v.push(("double_stripe", rect(470.0, 0.0, 84.0, 1024.0) + &sym(|s| rect(xs(s, 66.0) - 6.0, 0.0, 12.0, 1024.0))));
    // Bas de caisse, bord du plancher et dérives d'ailerons
    v.push((
        "edge",
        sym(|s| poly(&[[xs(s, 300.0), 0.0], [xs(s, 512.0), 0.0], [xs(s, 512.0), 1024.0], [xs(s, 300.0), 1024.0]])),
    ));
    // Livrée partagée
    v.push(("half", rect(512.0, 0.0, 512.0, 1024.0)));
    // Flèche qui part du nez et passe sur les pontons
    v.push((
        "arrow",
        poly(&[
            [512.0, 0.0],
            [640.0, 330.0],
            [900.0, 700.0],
            [900.0, 860.0],
            [560.0, 520.0],
            [512.0, 470.0],
            [464.0, 520.0],
            [124.0, 860.0],
            [124.0, 700.0],
            [384.0, 330.0],
        ]),
    ));
    // Ronds de numéro sur le nez et les deux pontons
    v.push((
        "circle",
        ellipse(512.0, 250.0, 62.0, 50.0, G) + &sym(|s| ellipse(xs(s, 285.0), 600.0, 78.0, 62.0, G)),
    ));
    // Capot moteur et entourage du cockpit
    v.push((
        "horseshoe",
        poly(&[[512.0, 395.0], [650.0, 430.0], [690.0, 560.0], [640.0, 1024.0], [384.0, 1024.0], [334.0, 560.0], [374.0, 430.0]]),
    ));
    // Lance effilée du nez à l'airbox
    v.push(("needle", poly(&[[500.0, 0.0], [524.0, 0.0], [600.0, 420.0], [512.0, 640.0], [424.0, 420.0]])));
    // Moitié arrière qui apparaît en coin
    v.push(("triangle", poly(&[[0.0, 1024.0], [0.0, 620.0], [512.0, 330.0], [1024.0, 620.0], [1024.0, 1024.0]])));
    // Losanges d'arlequin
    v.push(("diamonds", {
        let mut s = String::new();
        for r in 0..9 {
            for c in 0..9 {
                let cx = c as f64 * 128.0 + if r % 2 != 0 { 64.0 } else { 0.0 };
                let cy = r as f64 * 128.0;
                s += &poly(&[[cx, cy - 64.0], [cx + 64.0, cy], [cx, cy + 64.0], [cx - 64.0, cy]]);
            }
        }
        s
    }));
    // Chevrons en travers du corps
    v.push((
        "zigzag",
        [150.0, 420.0, 690.0]
            .iter()
            .map(|&y| {
                poly(&[[0.0, y + 150.0], [512.0, y], [1024.0, y + 150.0], [1024.0, y + 250.0], [512.0, y + 100.0], [0.0, y + 250.0]])
            })
            .collect::<String>(),
    ));
    // Pois
    v.push(("circles", {
        let mut s = String::new();
        for r in 0..12 {
            for c in 0..9 {
                s += &ellipse(c as f64 * 128.0 + if r % 2 != 0 { 64.0 } else { 0.0 }, r as f64 * 92.0 + 30.0, 34.0, 27.0, G);
            }
        }
        s
    }));
    // Fondu doux du nez à la queue
    v.push(("gradient", "<defs><linearGradient id=\"g\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0.1\" stop-color=\"#f00\"/><stop offset=\"0.9\" stop-color=\"#0f0\"/></linearGradient></defs><rect width=\"1024\" height=\"1024\" fill=\"url(#g)\"/>".to_string()));
    // Ailerons contrastés avec un mince liseré de corps
    v.push((
        "outline",
        rect(0.0, 0.0, 1024.0, 92.0) + &rect(0.0, 884.0, 1024.0, 140.0) + &sym(|s| rect(xs(s, 196.0) - 7.0, 92.0, 14.0, 792.0)),
    ));
    // Monaco GP Edition (GoofyTrack, légendaire) : la coupure du drapeau, la primaire au-dessus et la secondaire sur
    // le bas des flancs sous un filet, des ailerons à damier et une bande à damier derrière le cockpit, les
    // losanges des Grimaldi sur le nez
    v.push((
        "monaco",
        sym(|s| rect(if s > 0.0 { 767.0 } else { 0.0 }, 0.0, 257.0, 1024.0) + &rect(xs(s, 236.0) - 5.0, 0.0, 10.0, 1024.0))
            + &checker(0.0, 1024.0, 12.0, 92.0, 27.0)
            + &checker(257.0, 767.0, 612.0, 676.0, 32.0)
            + &checker(0.0, 1024.0, 885.0, 1005.0, 40.0)
            + &[215.0, 285.0, 355.0]
                .iter()
                .map(|&y| poly(&[[512.0, y - 30.0], [536.0, y], [512.0, y + 30.0], [488.0, y]]))
                .collect::<String>(),
    ));

    // ---- commun et rare
    // Un grand numéro 8 de course sur le nez, de plus petits sur les pontons
    v.push(("bignumber", eight(512.0, 270.0, 1.6) + &sym(|s| eight(xs(s, 290.0), 640.0, 1.0))));
    // Une large bande en travers de la voiture, nez à gauche, queue à droite
    v.push(("diagonal", poly(&[[0.0, 250.0], [0.0, 390.0], [1024.0, 870.0], [1024.0, 730.0]])));
    // Seulement les bouts d'ailes : bouts de l'aileron avant et dérives de l'aileron arrière
    v.push((
        "wingtips",
        sym(|s| {
            rect(if s > 0.0 { xs(s, 330.0) } else { 0.0 }, 12.0, 182.0, 80.0)
                + &rect(if s > 0.0 { xs(s, 300.0) } else { 0.0 }, 885.0, 212.0, 120.0)
        }),
    ));
    // Une ligne pointillée au centre, du nez à la queue
    v.push(("dotted", (0..16).map(|i| rect(499.0, 18.0 + i as f64 * 63.0, 26.0, 34.0)).collect::<String>()));

    // ---- très rare et épique
    // Camouflage : des taches partout
    v.push(("camo", {
        let mut r = Rng(7);
        let mut out = String::new();
        for _ in 0..80 {
            let cx = r.next() * 1024.0;
            let cy = r.next() * 1024.0;
            let rad = 42.0 + r.next() * 45.0;
            out += &blob(cx, cy, rad, &mut r);
        }
        out
    }));
    // Un éclair le long de chaque flanc
    v.push((
        "lightning",
        sym(|s| {
            zigzag(&|i| xs(s, if i % 2 != 0 { 300.0 } else { 205.0 }), &|i| 50.0 + i as f64 * 92.0, 10, 15.0)
        }),
    ));
    // Flammes de hot-rod qui lèchent le nez vers l'arrière
    v.push((
        "flames",
        rect(0.0, 0.0, 1024.0, 140.0)
            + &sym(|s| {
                [[0.0, 620.0], [95.0, 470.0], [185.0, 560.0], [270.0, 420.0], [355.0, 500.0], [440.0, 360.0]]
                    .iter()
                    .map(|&[d, tip]| {
                        poly(&[
                            [xs(s, d - 48.0), 138.0],
                            [xs(s, d - 30.0), tip - 150.0],
                            [xs(s, d - 6.0), tip],
                            [xs(s, d + 12.0), tip - 170.0],
                            [xs(s, d + 46.0), 138.0],
                        ])
                    })
                    .collect::<String>()
            }),
    ));
    // Rayures de tigre depuis les flancs, s'effilant vers l'épine
    v.push((
        "tiger",
        [130.0, 240.0, 350.0, 460.0, 570.0, 680.0, 790.0, 900.0]
            .iter()
            .enumerate()
            .map(|(i, &y)| {
                sym(|s| {
                    poly(&[
                        [xs(s, 512.0), y - 26.0],
                        [xs(s, 330.0), y - 8.0],
                        [xs(s, 110.0 + (i % 3) as f64 * 55.0), y + 24.0],
                        [xs(s, 320.0), y + 14.0],
                        [xs(s, 512.0), y + 24.0],
                    ])
                })
            })
            .collect::<String>(),
    ));
    // Un code-barres en travers du capot moteur
    v.push(("barcode", {
        let mut r = Rng(3);
        let mut out = String::new();
        let mut y = 560.0;
        while y < 790.0 {
            let h = 4.0 + (r.next() * 4.0).floor() * 4.0;
            out += &rect(0.0, y, 1024.0, h);
            y += h + 4.0 + (r.next() * 3.0).floor() * 4.0;
        }
        out
    }));
    // Tissage de carbone : un fin treillis de petits losanges
    v.push(("carbon", {
        let mut out = String::new();
        for r in 0..33 {
            for c in 0..33 {
                let cx = c as f64 * 32.0 + if r % 2 != 0 { 16.0 } else { 0.0 };
                let cy = r as f64 * 32.0;
                out += &poly(&[[cx, cy - 11.0], [cx + 11.0, cy], [cx, cy + 11.0], [cx - 11.0, cy]]);
            }
        }
        out
    }));

    // ---- légendaire : une édition par circuit du mod
    // Spa : la montée de l'Eau Rouge en vague le long de chaque flanc, des gouttes de pluie dessus (la météo des
    // Ardennes)
    v.push((
        "spa",
        sym(|s| ribbon(&|y| xs(s, 330.0 + 85.0 * js::sin(y / 1024.0 * PI * 3.0)), 42.0, 0.0, 1024.0))
            + &{
                let mut r = Rng(11);
                let mut out = String::new();
                for _ in 0..34 {
                    let x = round(512.0 + (r.next() * 2.0 - 1.0) * 170.0);
                    let y = round(30.0 + r.next() * 960.0);
                    out += &ellipse(x, y, 9.0, 11.0, G);
                    out += &poly(&[[x - 8.0, y - 3.0], [x, y - 24.0], [x + 8.0, y - 3.0]]);
                }
                out
            },
    ));
    // Strasbourg : le colombage alsacien sur les flancs, la flèche de la cathédrale le long du nez
    v.push((
        "strasbourg",
        sym(|s| {
            let x0 = xs(s, 262.0).min(xs(s, 512.0));
            let mut out = rect(x0, 886.0, 250.0, 14.0);
            let mut y = 300.0;
            let mut k = 0;
            while y < 880.0 {
                out += &(rect(x0, y, 250.0, 12.0) + &line(xs(s, 262.0), y, xs(s, 262.0), y + 117.0, 14.0));
                out += &if k % 2 != 0 {
                    line(xs(s, 262.0), y, xs(s, 512.0), y + 117.0, 12.0) + &line(xs(s, 512.0), y, xs(s, 262.0), y + 117.0, 12.0)
                } else {
                    line(xs(s, 387.0), y, xs(s, 387.0), y + 117.0, 12.0)
                };
                y += 117.0;
                k += 1;
            }
            out
        }) + &poly(&[[512.0, 30.0], [548.0, 330.0], [476.0, 330.0]])
            + &rect(470.0, 330.0, 84.0, 26.0)
            + &rect(505.0, 360.0, 14.0, 40.0),
    ));
    // Dijon : une bande moutarde le long du nez, les losanges de tuiles vernissées de Bourgogne sur les flancs
    v.push((
        "dijon",
        rect(456.0, 0.0, 112.0, 560.0)
            + &sym(|s| {
                let mut out = String::new();
                for r in 0..11 {
                    for c in 0..6 {
                        if (r + c) % 2 == 0 {
                            let cx = xs(s, 250.0 + c as f64 * 48.0 + if r % 2 != 0 { 24.0 } else { 0.0 });
                            let cy = 390.0 + r as f64 * 46.0;
                            out += &poly(&[[cx, cy - 24.0], [cx + 24.0, cy], [cx, cy + 24.0], [cx - 24.0, cy]]);
                        }
                    }
                }
                out
            }),
    ));
    // Montbéliard : les bandes de danger des usines automobiles en travers du capot moteur, un écu sur le nez,
    // des rouleaux de convoyeur le long des flancs
    v.push((
        "montbeliard",
        (0..18)
            .map(|i| {
                let i = i as f64;
                poly(&[[i * 64.0 - 60.0, 600.0], [i * 64.0 - 26.0, 600.0], [i * 64.0 + 34.0, 720.0], [i * 64.0, 720.0]])
            })
            .collect::<String>()
            + &format!("<path d=\"M452 165 H572 V255 L512 335 L452 255 Z M472 185 V248 L512 302 L552 248 V185 Z\" fill=\"{G}\" fill-rule=\"evenodd\"/>")
            + &rect(504.0, 200.0, 16.0, 84.0)
            + &sym(|s| {
                (0..12).map(|i| circle(xs(s, 300.0), 120.0 + i as f64 * 70.0, 22.0, G)).collect::<String>()
                    + &rect(xs(s, 268.0).min(xs(s, 332.0)), 100.0, 64.0, 8.0)
                    + &rect(xs(s, 268.0).min(xs(s, 332.0)), 900.0, 64.0, 8.0)
            }),
    ));
    // Goofy Coaster : deux rails et leurs traverses qui serpentent sur toute la voiture
    v.push(("coaster", {
        let fx = |y: f64| 512.0 + 300.0 * js::sin(y / 1024.0 * PI * 4.0);
        let mut out = ribbon(&|y| fx(y) - 46.0, 11.0, 0.0, 1024.0) + &ribbon(&|y| fx(y) + 46.0, 11.0, 0.0, 1024.0);
        let mut y = 10.0;
        while y < 1024.0 {
            out += &line(fx(y) - 52.0, y, fx(y) + 52.0, y, 14.0);
            y += 40.0;
        }
        out
    }));
    // Killer Loop : des bandes en spirale autour du corps, comme le looping
    v.push((
        "killer_loop",
        [-3.0, -2.0, -1.0, 0.0, 1.0]
            .iter()
            .map(|&k| poly(&[[k * 256.0, 0.0], [k * 256.0 + 96.0, 0.0], [k * 256.0 + 1120.0, 1024.0], [k * 256.0 + 1024.0, 1024.0]]))
            .collect::<String>(),
    ));

    // ---- mythique
    // Goofy Signature : le logo GoofyTrack en grand sur les deux pontons et sur le nez, les ailerons, une bande centrale
    v.push((
        "goofy",
        sym(|s| logo(xs(s, 300.0), 640.0, s, 2.0))
            + &logo(512.0, 250.0, 0.0, 0.75)
            + &rect(0.0, 12.0, 1024.0, 80.0)
            + &rect(0.0, 885.0, 1024.0, 120.0)
            + &rect(490.0, 390.0, 44.0, 495.0),
    ));
    // Champion : des couronnes de laurier sur le nez et les deux pontons, une bande centrale, des ailerons à damier
    v.push((
        "champion",
        laurels(512.0, 250.0, 120.0)
            + &sym(|s| laurels(xs(s, 300.0), 640.0, 105.0))
            + &rect(484.0, 0.0, 56.0, 1024.0)
            + &checker(0.0, 1024.0, 12.0, 92.0, 27.0)
            + &checker(0.0, 1024.0, 885.0, 1005.0, 40.0),
    ));

    // ---- icônes : les livrées de vraies voitures, qui gardent leur blanc (la couleur primaire est verrouillée), leurs
    // sponsors inventés
    // McLaren MP4/7A 1992 : les chevrons rouges, l'un de derrière le lettrage du nez jusqu'au cockpit, l'autre qui
    // monte du plancher à la boîte ; Malbarré sur les pontons, le nez et l'aileron arrière, Pelle et sa pelle dorée
    // bas sur les flancs, POWERED by HONTA, COURT-JUS, BOSSE sur l'airbox, GOOFYEAR sur l'aileron avant, un 1 rouge
    // sur le nez
    v.push((
        "mp4_7a",
        sym(|s| {
            poly(&[
                [xs(s, 0.0), 255.0],
                [xs(s, 90.0), 228.0],
                [xs(s, 175.0), 190.0],
                [xs(s, 210.0), 182.0],
                [xs(s, 210.0), 392.0],
                [xs(s, 160.0), 412.0],
                [xs(s, 0.0), 470.0],
            ]) + &poly(&[
                [xs(s, 0.0), 885.0],
                [xs(s, 120.0), 852.0],
                [xs(s, 230.0), 752.0],
                [xs(s, 330.0), 645.0],
                [xs(s, 420.0), 588.0],
                [xs(s, 512.0), 565.0],
                [xs(s, 512.0), 1024.0],
                [xs(s, 0.0), 1024.0],
            ]) + &word("Malbarré", xs(s, 190.0), 612.0, Side::Num(s), 250.0, 60.0, Wo { font: SERIF, ..D })
                + &w("POWERED by", xs(s, 236.0), 548.0, s, 62.0, 11.0)
                + &word("HONTA", xs(s, 250.0), 642.0, Side::Num(s), 115.0, 24.0, Wo { weight: "900", ..D })
                + &w("COURT-JUS", xs(s, 288.0), 448.0, s, 95.0, 17.0)
                + &shovel(xs(s, 322.0), 520.0, s)
                + &word("Pelle", xs(s, 368.0), 520.0, Side::Num(s), 130.0, 30.0, Wo { font: BLACK, ..D })
                + &word("Malbarré", xs(s, 118.0), 115.0, Side::Num(s), 150.0, 24.0, Wo { font: SERIF, ..D })
                + &word("GOOFYEAR", xs(s, 435.0), 49.0, Side::Num(s), 78.0, 30.0, Wo { font: BLACK, italic: true, ..D })
                + &w("BOSSE", xs(s, 46.0), 586.0, s, 36.0, 12.0)
                // le carré blanc des dérives arrière, l'éclair d'un circuit court dedans
                + &paint(&rect(xs(s, 140.0).min(xs(s, 174.0)), 950.0, 34.0, 34.0), P)
                + &paint(
                    &poly(
                        &[[0.62, 0.0], [0.22, 0.55], [0.47, 0.55], [0.36, 1.0], [0.8, 0.4], [0.55, 0.4], [0.72, 0.0]]
                            .map(|[u, v]| [xs(s, 145.0 + u * 24.0), 953.0 + v * 28.0]),
                    ),
                    INK,
                )
        }) + &format!("<path d=\"M0 0h3v20h-3v-15l-3 2v-3z\" transform=\"translate(512 104) scale(11 -3)\" fill=\"{G}\"/>")
            + &word("HONTA", 512.0, 140.0, Side::Nose, 70.0, 16.0, Wo { weight: "900", ..D })
            + &paint(&rect(362.0, 912.0, 300.0, 50.0), P)
            + &word("Malbarré", 512.0, 937.0, Side::Num(0.0), 250.0, 34.0, Wo { font: SERIF, ..D }),
    ));
    // Renault R26 2006 : bleue (la couleur primaire), l'avant jaune avec une bande bleue le long du nez cernée de
    // blanc, marine bas sur le nez et les déflecteurs, une bande jaune le long des pontons, des plumes blanches sur
    // le capot moteur, des ailerons marine ; TEAM SPIROU sur l'aileron avant, les pontons et le capot moteur, elfe
    // et HANJINX sur les flancs de la baignoire, RENAUD le long des pontons, Telefolica sur les ailerons, i-moche
    // bas sur les pontons et les dérives arrière, MARELLE et un 1 marine sur le nez
    v.push((
        "r26",
        sym(|s| {
            poly(&[
                [xs(s, 0.0), 0.0],
                [xs(s, 512.0), 0.0],
                [xs(s, 512.0), 470.0],
                [xs(s, 250.0), 445.0],
                [xs(s, 205.0), 432.0],
                [xs(s, 0.0), 432.0],
            ]) + &paint(
                &poly(&[[xs(s, 0.0), 140.0], [xs(s, 20.0), 140.0], [xs(s, 40.0), 230.0], [xs(s, 66.0), 330.0], [xs(s, 80.0), 432.0], [xs(s, 0.0), 432.0]]),
                P,
            ) + &paint(
                &(line(xs(s, 21.0), 140.0, xs(s, 41.0), 230.0, 7.0)
                    + &line(xs(s, 41.0), 230.0, xs(s, 67.0), 330.0, 7.0)
                    + &line(xs(s, 67.0), 330.0, xs(s, 81.0), 432.0, 7.0)),
                WHITE,
            ) + &paint(
                &poly(&[
                    [xs(s, 70.0), 95.0],
                    [xs(s, 82.0), 175.0],
                    [xs(s, 160.0), 300.0],
                    [xs(s, 210.0), 420.0],
                    [xs(s, 255.0), 470.0],
                    [xs(s, 512.0), 500.0],
                    [xs(s, 512.0), 95.0],
                ]),
                NAVY,
            )
                // l'aileron avant : bleu, ses dérives marine
                + &paint(&rect(xs(s, 138.0).min(xs(s, 400.0)), 0.0, 262.0, 95.0), P)
                + &paint(&rect(xs(s, 400.0).min(xs(s, 512.0)), 0.0, 112.0, 95.0), NAVY)
                // la bande jaune le long des pontons, RENAUD dedans
                + &poly(&[
                    [xs(s, 150.0), 430.0],
                    [xs(s, 252.0), 430.0],
                    [xs(s, 238.0), 600.0],
                    [xs(s, 205.0), 760.0],
                    [xs(s, 176.0), 862.0],
                    [xs(s, 154.0), 862.0],
                    [xs(s, 166.0), 760.0],
                    [xs(s, 178.0), 600.0],
                ])
                + &word("RENAUD", xs(s, 208.0), 560.0, Side::Num(s), 150.0, 30.0, Wo { font: BLACK, colour: NAVY, ..D })
                // les plumes blanches sur le capot moteur et les pontons
                + &[[0.0, 0.0], [26.0, 42.0], [52.0, 84.0]]
                    .iter()
                    .map(|&[dd, dy]| {
                        format!(
                            "<path d=\"M{} {}Q{} {} {} {}L{} {}Q{} {} {} {}Z\" fill=\"{}\"/>",
                            num(xs(s, 38.0 + dd)),
                            num(600.0 + dy),
                            num(xs(s, 70.0 + dd)),
                            num(700.0 + dy),
                            num(xs(s, 140.0 + dd)),
                            num(770.0 + dy * 0.6),
                            num(xs(s, 128.0 + dd)),
                            num(786.0 + dy * 0.6),
                            num(xs(s, 60.0 + dd)),
                            num(716.0 + dy),
                            num(xs(s, 30.0 + dd)),
                            num(606.0 + dy),
                            WHITE
                        )
                    })
                    .collect::<String>()
                + &word("TEAM SPIROU", xs(s, 322.0), 655.0, Side::Num(s), 300.0, 52.0, Wo { font: BLACK, colour: WHITE, ..D })
                + &word("TEAM SPIROU", xs(s, 48.0), 860.0, Side::Num(s), 120.0, 18.0, Wo { font: BLACK, colour: WHITE, ..D })
                + &word("TEAM SPIROU", xs(s, 270.0), 52.0, Side::Num(0.0), 190.0, 30.0, Wo { font: BLACK, colour: WHITE, ..D })
                + &word("Telefolica", xs(s, 428.0), 50.0, Side::Num(s), 74.0, 26.0, Wo { italic: true, colour: G, ..D })
                + &word("elfe", xs(s, 118.0), 245.0, Side::Num(s), 74.0, 38.0, Wo { font: BLACK, colour: NAVY, ..D })
                + &circle(xs(s, 118.0), 291.0, 8.0, P)
                + &word("HANJINX", xs(s, 150.0), 368.0, Side::Num(s), 118.0, 26.0, Wo { font: BLACK, colour: NAVY, ..D })
                + &word("i-moche", xs(s, 300.0), 470.0, Side::Num(s), 62.0, 20.0, Wo { colour: G, ..D })
                + &word("i-moche", xs(s, 212.0), 945.0, Side::Num(s), 90.0, 26.0, Wo { colour: G, ..D })
        })
            // l'aileron arrière et la boîte dessous, marine, Telefolica en travers
            + &paint(&rect(212.0, 885.0, 600.0, 139.0), NAVY)
            + &word("Telefolica", 512.0, 925.0, Side::Num(0.0), 270.0, 44.0, Wo { italic: true, colour: G, ..D })
            + &paint(
                &format!("<path d=\"M0 0h3v20h-3v-15l-3 2v-3z\" transform=\"translate(512 108) scale(9 -2.6)\" fill=\"{G}\"/>"),
                NAVY,
            )
            + &word("MARELLE", 512.0, 128.0, Side::Nose, 56.0, 11.0, Wo { colour: NAVY, ..D }),
    ));

    // ---- celles de la Laguna (build_car.js, Body3), mythique
    // Laguna GT Monaco GP : le blanc nacré de la vraie voiture partout, verrouillé comme celui des icônes
    // (patch_bundle.js, ICONS) ; son badge Monaco GP est sur la carrosserie, sur la calandre
    v.push(("dash", String::new()));
    // ---- celles de la Calibra (build_car.js, Body4), mythique
    // Calibra Ceramic Blue : le bleu de la voiture de Coyotte partout, verrouillé comme le blanc de la Laguna
    v.push(("calibra", String::new()));

    // ---- 2.28 : les skins de la galerie de la boutique. En plus des deux couleurs choisies, ils utilisent les deux
    // encres du jeu : noir (INK, bleu sur l'image) et or (GOLD, noir sur l'image)
    // Drapeau à damier (rare) : la moitié arrière et l'aileron avant à damier, comme à l'arrivée
    v.push(("checkered", checker(0.0, 1024.0, 600.0, 1024.0, 48.0) + &checker(0.0, 1024.0, 12.0, 92.0, 27.0)));
    // Circuit imprimé (épique) : des pistes dans la couleur secondaire, des coudes carrés, des pastilles dorées à
    // leurs bouts, une puce sur le nez
    v.push(("circuit", {
        let mut r = Rng(23);
        let mut out = String::new();
        for _ in 0..26 {
            out += &sym(|s| {
                let mut d = 40.0 + r.next() * 400.0;
                let mut y = r.next() * 960.0;
                let mut t = String::new();
                let mut pts = vec![[d, y]];
                for k in 0..4 {
                    if k % 2 == 0 {
                        y = 1010.0f64.min(y + 40.0 + r.next() * 140.0);
                    } else {
                        let sign = if r.next() < 0.5 { -1.0 } else { 1.0 };
                        let m = 30.0 + r.next() * 110.0;
                        d = 20.0f64.max(470.0f64.min(d + sign * m));
                    }
                    pts.push([d, y]);
                }
                for k in 0..pts.len() - 1 {
                    t += &line(xs(s, pts[k][0]), pts[k][1], xs(s, pts[k + 1][0]), pts[k + 1][1], 9.0);
                }
                let (a, b) = (pts[0], pts[pts.len() - 1]);
                t + &[a, b]
                    .iter()
                    .map(|&[pd, py]| {
                        format!(
                            "<circle cx=\"{}\" cy=\"{}\" r=\"15\" fill=\"{}\"/><circle cx=\"{}\" cy=\"{}\" r=\"6\" fill=\"{}\"/>",
                            num(round(xs(s, pd))),
                            num(round(py)),
                            GOLD,
                            num(round(xs(s, pd))),
                            num(round(py)),
                            G
                        )
                    })
                    .collect::<String>()
            });
        }
        // la puce, ses pattes dorées
        out += &paint(&rect(452.0, 200.0, 120.0, 120.0), INK);
        for k in 0..6 {
            out += &paint(&(rect(430.0, 212.0 + k as f64 * 19.0, 22.0, 8.0) + &rect(572.0, 212.0 + k as f64 * 19.0, 22.0, 8.0)), GOLD);
        }
        out
    }));
    // Vague de Monaco (légendaire) : la Méditerranée qui arrive de la queue, vague après vague dans la couleur
    // secondaire sur la primaire, de l'écume dorée sur leurs crêtes et des reflets dorés sur l'eau
    v.push(("wave", {
        let mut out = "<defs><linearGradient id=\"sea\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"#f00\"/><stop offset=\"0.45\" stop-color=\"#0f0\"/></linearGradient></defs>".to_string();
        for (k, y0) in [380.0, 520.0, 660.0, 800.0].iter().enumerate() {
            let k = k as f64;
            let crest = |x: f64| y0 + 34.0 * js::sin(x / 1024.0 * PI * (6.0 + k) + k);
            let mut d = "M0 1024".to_string();
            let mut x = 0.0;
            while x <= 1024.0 {
                d += &format!("L{} {}", num(x), num(round(crest(x))));
                x += 16.0;
            }
            out += &format!("<path d=\"{}L1024 1024Z\" fill=\"url(#sea)\" opacity=\"{}\"/>", d, num(0.55 + k * 0.15));
            let mut foam = String::new();
            let mut x = 0.0;
            while x <= 1024.0 {
                foam += &format!("{},{} ", num(x), num(round(crest(x))));
                x += 16.0;
            }
            out += &format!("<polyline points=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"7\"/>", foam, GOLD);
        }
        let mut r = Rng(41);
        for _ in 0..40 {
            let x = round(r.next() * 1024.0);
            let y = round(420.0 + r.next() * 580.0);
            let wd = round(6.0 + r.next() * 10.0);
            out += &format!(
                "<polygon points=\"{},{} {},{} {},{} {},{}\" fill=\"{}\"/>",
                num(x),
                num(y - wd),
                num(x + wd / 3.0),
                num(y),
                num(x),
                num(y + wd),
                num(x - wd / 3.0),
                num(y),
                GOLD
            );
        }
        out
    }));
    // Nuit étoilée (légendaire) : un ciel noir qui se fond dans la couleur primaire sur le bas des flancs, des étoiles
    // dorées, et une comète le long de l'épine, sa tête sur le nez dans la couleur secondaire, sa queue qui s'efface
    // vers l'aileron arrière
    v.push(("stars", {
        let mut out = String::new();
        out += "<defs><linearGradient id=\"sky\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"0\"><stop offset=\"0\" stop-color=\"#f00\"/><stop offset=\"0.22\" stop-color=\"#00f\"/>";
        out += "<stop offset=\"0.78\" stop-color=\"#00f\"/><stop offset=\"1\" stop-color=\"#f00\"/></linearGradient>";
        out += "<linearGradient id=\"tail\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"#0f0\"/><stop offset=\"1\" stop-color=\"#0f0\" stop-opacity=\"0\"/></linearGradient></defs>";
        out += "<rect width=\"1024\" height=\"1024\" fill=\"url(#sky)\"/>";
        let mut r = Rng(5);
        for _ in 0..90 {
            let x = round(r.next() * 1024.0);
            let y = round(r.next() * 1024.0);
            let a = r.next();
            let b = r.next();
            let wd = round(9.0 + a * b * 28.0);
            out += &format!(
                "<polygon points=\"{},{} {},{} {},{} {},{} {},{} {},{} {},{} {},{}\" fill=\"{}\"/>",
                num(x),
                num(y - wd),
                num(round(x + wd / 4.0)),
                num(round(y - wd / 4.0)),
                num(x + wd),
                num(y),
                num(round(x + wd / 4.0)),
                num(round(y + wd / 4.0)),
                num(x),
                num(y + wd),
                num(round(x - wd / 4.0)),
                num(round(y + wd / 4.0)),
                num(x - wd),
                num(y),
                num(round(x - wd / 4.0)),
                num(round(y - wd / 4.0)),
                GOLD
            );
        }
        out += "<polygon points=\"452,250 572,250 530,900 494,900\" fill=\"url(#tail)\"/>";
        out += &format!("<circle cx=\"512\" cy=\"250\" r=\"66\" fill=\"{G}\"/><circle cx=\"512\" cy=\"250\" r=\"30\" fill=\"{GOLD}\"/>");
        out
    }));
    // Holographique (mythique) : des bandes irisées qui balaient en diagonale, la couleur secondaire virant à l'or,
    // puis la primaire, et retour, avec de fins reflets dorés
    v.push((
        "holo",
        "<defs><linearGradient id=\"holo\" x1=\"0\" y1=\"0\" x2=\"0.35\" y2=\"0.35\" spreadMethod=\"repeat\"><stop offset=\"0\" stop-color=\"#0f0\"/><stop offset=\"0.3\" stop-color=\"#000\"/><stop offset=\"0.6\" stop-color=\"#f00\"/><stop offset=\"1\" stop-color=\"#0f0\"/></linearGradient></defs><rect width=\"1024\" height=\"1024\" fill=\"url(#holo)\"/>".to_string()
            + &[-2.0, -1.0, 0.0, 1.0, 2.0, 3.0]
                .iter()
                .map(|&k| paint(&line(k * 360.0 - 200.0, 0.0, k * 360.0 + 824.0, 1024.0, 6.0), GOLD))
                .collect::<String>(),
    ));
    // Lave (mythique) : une roche noire refroidie, fissurée partout, les fissures rougeoyant dans la couleur primaire
    // avec un cœur doré
    v.push(("lava", {
        let mut r = Rng(17);
        let pts: Vec<[f64; 2]> = (0..60)
            .map(|_| {
                let a = r.next() * 1024.0;
                let b = r.next() * 1024.0;
                [a, b]
            })
            .collect();
        let mut cracks: Vec<([f64; 2], [f64; 2])> = Vec::new();
        for (i, p) in pts.iter().enumerate() {
            let mut near: Vec<(f64, usize)> =
                pts.iter().enumerate().map(|(j, q)| (js::hypot(&[q[0] - p[0], q[1] - p[1]]), j)).filter(|&(_, j)| j > i).collect();
            near.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
            for &(_, j) in near.iter().take(2) {
                cracks.push((*p, pts[j]));
            }
        }
        let mut out = format!("<rect width=\"1024\" height=\"1024\" fill=\"{INK}\"/>");
        for (a, b) in &cracks {
            out += &paint(&line(round(a[0]), round(a[1]), round(b[0]), round(b[1]), 22.0), P);
        }
        for (a, b) in &cracks {
            out += &paint(&line(round(a[0]), round(a[1]), round(b[0]), round(b[1]), 7.0), GOLD);
        }
        for [x, y] in &pts {
            out += &format!(
                "<circle cx=\"{}\" cy=\"{}\" r=\"14\" fill=\"{}\"/><circle cx=\"{}\" cy=\"{}\" r=\"6\" fill=\"{}\"/>",
                num(round(*x)),
                num(round(*y)),
                P,
                num(round(*x)),
                num(round(*y)),
                GOLD
            );
        }
        out
    }));
    v
}

/// Écrit les motifs `pattern_<nom>.svg` dans `out_dir`.
pub fn build_patterns(out_dir: &Path) -> Result<()> {
    std::fs::create_dir_all(out_dir).with_context(|| format!("création de {}", out_dir.display()))?;
    for (name, shapes) in patterns() {
        let svg = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg width=\"1024\" height=\"1024\" version=\"1.1\" viewBox=\"0 0 1024 1024\" xmlns=\"http://www.w3.org/2000/svg\">\n <rect width=\"1024\" height=\"1024\" fill=\"#f00\"/>\n {shapes}\n</svg>\n"
        );
        let path = out_dir.join(format!("pattern_{name}.svg"));
        std::fs::write(&path, svg).with_context(|| format!("écriture de {}", path.display()))?;
    }
    Ok(())
}
