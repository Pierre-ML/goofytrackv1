//! Port de l'ancien `make_calibra.js` : la carrosserie de l'Opel Calibra 1990 (un OBJ exporté de 3ds Max, en centimètres,
//! z en haut, l'avant vers -y) devient `assets/models/calibra.bin` (format LGN1, voir `bin_format`).
//!
//! Seul l'extérieur est gardé (ni roues, ni freins, ni intérieur). Chaque face prend la classe de sa matière (et de
//! son objet, pour les feux). Les groupes, trop lourds (400 000 faces), sont simplifiés (`simplify`) jusqu'à TARGET
//! triangles, leurs plis (CREASE) restant vifs.

use crate::bin_format::{self, Group};
use crate::js;
use crate::simplify::simplify;
use anyhow::{bail, Context, Result};
use std::collections::{HashMap, HashSet};
use std::path::Path;

type Corner = [f64; 6];
type Tri = [Corner; 3];
type V3 = [f64; 3];

const DROP_OBJ: [&str; 8] = ["Wheel_", "Interior", "Chairs", "Sthreet_wheel", "Dvornik", "omivateli", "Logo_dark", "Logo_glass"];

/// Un matériau (ou un objet) vers son groupe.
fn group_of(obj: &str, mtl: Option<&str>) -> Option<&'static str> {
    if DROP_OBJ.iter().any(|p| obj.starts_with(p)) {
        return None;
    }
    if obj == "Stop_red" || obj == "Stop_crome" || obj == "Object002" || obj == "Stop_lights" {
        return Some("tail");
    }
    if obj == "Stop_lights_orange" {
        return Some("tail");
    }
    if obj == "Stop_lights_black" {
        return Some("black");
    }
    if obj == "Headlight_glass" || obj == "Headlight_lens" || obj == "Headlight_lamps" {
        return Some("head");
    }
    if obj == "Headlight_lamps_orange" {
        return Some("head");
    }
    match mtl? {
        "carpaint" => Some("paint"),
        "black" | "interior" => Some("black"),
        "chrome" | "mirror" => Some("chrome"),
        "mattemetal" => Some("chrome"),
        "windowglass" => Some("glass"),
        "clearglass" => Some("head"),
        "orangeglass" => Some("head"),
        "redglass" | "red" => Some("tail"),
        _ => None,
    }
}

/// Où va l'écusson : le devant de la calandre est à z -213,3, de y 54,2 à 62,3.
const LOGO_AT: [f64; 3] = [0.0, 58.3, -214.3];
const LOGO_SCALE: f64 = 0.95;

fn target(name: &str) -> usize {
    match name {
        "paint" => 22000,
        "black" => 9000,
        "tail" => 5000,
        "chrome" => 4500,
        "glass" => 1200,
        "head" => 3000,
        _ => panic!("groupe inconnu {name}"),
    }
}

fn sub(a: &[f64], b: &[f64]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: &[f64], b: &[f64]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn unit(v: [f64; 3]) -> [f64; 3] {
    let mut l = js::hypot(&v);
    if l == 0.0 || l.is_nan() {
        l = 1.0;
    }
    [v[0] / l, v[1] / l, v[2] / l]
}

/// Fabrique le contenu de `calibra.bin` à partir du texte de l'OBJ. Les lignes de compte rendu vont à `log`.
pub fn build(obj_text: &str, log: &mut dyn FnMut(String)) -> Result<(Vec<u8>, String)> {
    let crease = libm::cos(50.0 * std::f64::consts::PI / 180.0);
    let mut v: Vec<[f64; 3]> = Vec::new();
    let mut vn: Vec<[f64; 3]> = Vec::new();
    let mut raw: Vec<(String, Vec<Tri>)> = Vec::new();
    let mut logo: Vec<Tri> = Vec::new();
    let (mut obj, mut mtl) = (String::new(), None::<String>);
    let (mut dropped, mut kept) = (0usize, 0usize);
    for l in obj_text.split('\n') {
        let p: Vec<&str> = l.split_whitespace().collect();
        let Some(&key) = p.first() else { continue };
        let arg = |i: usize| p.get(i).map_or(f64::NAN, |s| js::number(s));
        match key {
            "v" => v.push([arg(1), arg(2), arg(3)]),
            "vn" => vn.push([arg(1), arg(2), arg(3)]),
            "o" | "g" => obj = p[1..].join(" "),
            "usemtl" => mtl = p.get(1).map(|s| s.to_string()),
            "f" => {
                let Some(g) = group_of(&obj, mtl.as_deref()) else {
                    dropped += 1;
                    continue;
                };
                kept += 1;
                let mut corners: Vec<Corner> = Vec::new();
                for q in &p[1..] {
                    let mut it = q.split('/');
                    let vi = it.next().and_then(js::parse_int).map(|n| n - 1);
                    let _ = it.next();
                    let ni = it.next().and_then(js::parse_int).map(|n| n - 1);
                    let Some([x, y, z]) = vi.and_then(|i| usize::try_from(i).ok()).and_then(|i| v.get(i).copied()) else {
                        bail!("indice de sommet invalide dans « {l} »");
                    };
                    let n = ni.and_then(|i| usize::try_from(i).ok()).and_then(|i| vn.get(i).copied()).unwrap_or([0.0; 3]);
                    // modèle (x, y, z) cm, avant vers -y, z en haut, +x sa gauche -> voiture (x sa droite, y en haut, z en arrière)
                    corners.push([-x, z, y, -n[0], n[2], n[1]]);
                }
                let dest: &mut Vec<Tri> = if obj == "Logo_Opel" {
                    &mut logo
                } else {
                    let pos = match raw.iter().position(|(n, _)| n == g) {
                        Some(i) => i,
                        None => {
                            raw.push((g.to_string(), Vec::new()));
                            raw.len() - 1
                        }
                    };
                    &mut raw[pos].1
                };
                for k in 1..corners.len().saturating_sub(1) {
                    dest.push([corners[0], corners[k], corners[k + 1]]);
                }
            }
            _ => {}
        }
    }
    // L'écusson Opel : redressé, tourné vers l'avant, LOGO_SCALE fois sa taille, son centre en LOGO_AT.
    {
        let mut n = [0.0f64; 3];
        let mut c = [0.0f64; 3];
        let mut k = 0.0f64;
        for t in &logo {
            for p in t {
                for i in 0..3 {
                    n[i] += p[3 + i];
                    c[i] += p[i];
                }
                k += 1.0;
            }
        }
        let c = [c[0] / k, c[1] / k, c[2] / k];
        let a = -std::f64::consts::FRAC_PI_2 - libm::atan2(n[2], n[1]);
        let (cos, sin) = (libm::cos(a), libm::sin(a));
        let turn = |y: f64, z: f64| [y * cos - z * sin, y * sin + z * cos];
        if !logo.is_empty() {
            let Some(chrome) = raw.iter_mut().find(|(n, _)| n == "chrome") else { bail!("pas de groupe chrome") };
            for t in &logo {
                let mut out: Tri = [[0.0; 6]; 3];
                for (i, p) in t.iter().enumerate() {
                    let [y, z] = turn(p[1] - c[1], p[2] - c[2]);
                    let [ny, nz] = turn(p[4], p[5]);
                    out[i] = [
                        LOGO_AT[0] + (p[0] - c[0]) * LOGO_SCALE,
                        LOGO_AT[1] + y * LOGO_SCALE,
                        LOGO_AT[2] + z * LOGO_SCALE,
                        p[3],
                        ny,
                        nz,
                    ];
                }
                chrome.1.push(out);
            }
        }
    }
    // les bouts des pare-chocs : la longueur de la voiture ; le sol : le bas des pneus (0)
    let Some((_, paint)) = raw.iter().find(|(n, _)| n == "paint") else { bail!("pas de groupe paint") };
    let (mut z_min, mut x_min, mut x_max) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for t in paint {
        for c in t {
            z_min = z_min.min(c[2]);
            x_min = x_min.min(c[0]);
            x_max = x_max.max(c[0]);
        }
    }
    let cx = (x_min + x_max) / 2.0;

    // simplifié, écrit
    const UNIT: f64 = 400.0;
    const Q: f64 = 20000.0;
    let mut groups = Vec::new();
    for (name, tris) in &raw {
        // les coins soudés là où le modèle les partage : un lieu, des normales à moins de CREASE l'une de l'autre
        let mut at: HashMap<(i64, i64, i64), Vec<(V3, u32)>> = HashMap::new();
        let (mut pos, mut idx): (Vec<f64>, Vec<u32>) = (Vec::new(), Vec::new());
        let mut id = |c: &Corner| -> u32 {
            let key = (js::math_round(c[0] * 100.0) as i64, js::math_round(c[1] * 100.0) as i64, js::math_round(c[2] * 100.0) as i64);
            let n = unit([c[3], c[4], c[5]]);
            let list = at.entry(key).or_default();
            for (m, i) in list.iter() {
                if dot(m, &n) > crease {
                    return *i;
                }
            }
            let i = (pos.len() / 3) as u32;
            pos.extend_from_slice(&[c[0], c[1], c[2]]);
            list.push((n, i));
            i
        };
        let mut seen: HashSet<[u32; 3]> = HashSet::new();
        for t in tris {
            let ids = [id(&t[0]), id(&t[1]), id(&t[2])];
            if ids[0] == ids[1] || ids[1] == ids[2] || ids[0] == ids[2] {
                continue;
            }
            // tourné vers où regardent les normales du modèle
            let fnorm = cross(sub(&t[1], &t[0]), sub(&t[2], &t[0]));
            let vsum = t.iter().fold([0.0f64; 3], |a, c| [a[0] + c[3], a[1] + c[4], a[2] + c[5]]);
            let f = if dot(&fnorm, &vsum) < 0.0 { [ids[0], ids[2], ids[1]] } else { ids };
            let mut k = f;
            k.sort();
            if !seen.insert(k) {
                continue;
            }
            idx.extend_from_slice(&f);
        }
        let (mpos, midx) = simplify(&pos, &idx, target(name));
        let mut out: Vec<f64> = Vec::new();
        for i in (0..mpos.len()).step_by(3) {
            out.extend_from_slice(&[(mpos[i] - cx) / UNIT, mpos[i + 1] / UNIT, (mpos[i + 2] - z_min) / UNIT]);
        }
        if out.len() / 3 > 65535 {
            bail!("{name}: too many vertices ({})", out.len() / 3);
        }
        log(format!(
            "{:<7} {:>7} -> {:>6} triangles, {:>6} vertices",
            name,
            tris.len(),
            midx.len() / 3,
            out.len() / 3
        ));
        groups.push(Group {
            name: name.clone(),
            pos: out.iter().map(|v| js::math_round(v * Q) as i64 as i16).collect(),
            idx: midx.iter().map(|&i| i as u16).collect(),
        });
    }
    let summary = format!(
        "{kept} faces kept, {dropped} left out; front bumper at {} cm, centreline x = {} cm",
        js::to_fixed(z_min, 1),
        js::to_fixed(cx, 2)
    );
    Ok((bin_format::write(&groups), summary))
}

/// `calibra <obj> [calibra.bin]`
pub fn run(obj: &Path, out: &Path) -> Result<()> {
    let text = std::fs::read_to_string(obj).with_context(|| format!("lecture de {}", obj.display()))?;
    let (bytes, summary) = build(&text, &mut |s| println!("{s}"))?;
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(out, &bytes)?;
    println!("Wrote {} ({} KB): {summary}", out.display(), js::to_fixed(bytes.len() as f64 / 1024.0, 0));
    Ok(())
}
