//! Port de l'ancien `make_laguna.js` : la carrosserie de la Renault Laguna Coupé 2008 (un OBJ exporté de SketchUp, ses
//! textures à côté) devient `assets/models/laguna.bin` (format LGN1, voir `bin_format`).
//!
//! Seul l'extérieur est gardé. Chaque face de la carrosserie prend la classe de la couleur que sa texture montre
//! sous elle : peinture, noir, métal, chrome ; les feux arrière (leur place dans la texture) s'allument avec les
//! freins, les phares sont à part. Les vitres sont du verre.

use crate::bin_format::{self, Group};
use crate::js;
use anyhow::{bail, Context, Result};
use flate2::read::ZlibDecoder;
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
type V3 = [f64; 3];


struct Png {
    w: usize,
    h: usize,
    data: Vec<u8>,
}

/// La texture de la peinture (PNG, 8 bits, sans entrelacement).
fn read_png(buf: &[u8]) -> Result<Png> {
    let (mut o, mut w, mut h, mut ty) = (8usize, 0usize, 0usize, 0u8);
    let mut idat = Vec::new();
    while o + 8 <= buf.len() {
        let len = u32::from_be_bytes(buf[o..o + 4].try_into().unwrap()) as usize;
        let name = &buf[o + 4..o + 8];
        let d = buf.get(o + 8..o + 8 + len).context("PNG tronqué")?;
        if name == b"IHDR" {
            w = u32::from_be_bytes(d[0..4].try_into().unwrap()) as usize;
            h = u32::from_be_bytes(d[4..8].try_into().unwrap()) as usize;
            ty = d[9];
            if d[8] != 8 || d[12] != 0 {
                bail!("PNG not supported");
            }
        } else if name == b"IDAT" {
            idat.extend_from_slice(d);
        }
        o += 12 + len;
    }
    let bpp = match ty {
        0 => 1,
        2 => 3,
        4 => 2,
        6 => 4,
        _ => bail!("PNG not supported"),
    };
    let mut raw = Vec::new();
    ZlibDecoder::new(&idat[..]).read_to_end(&mut raw)?;
    let stride = w * bpp;
    let mut out = vec![0u8; w * h * 3];
    let mut prev = vec![0u8; stride];
    for y in 0..h {
        let f = raw[y * (stride + 1)];
        let mut line = raw[y * (stride + 1) + 1..(y + 1) * (stride + 1)].to_vec();
        for i in 0..stride {
            let a = if i >= bpp { line[i - bpp] as i32 } else { 0 };
            let b = prev[i] as i32;
            let c = if i >= bpp { prev[i - bpp] as i32 } else { 0 };
            let p = match f {
                1 => a,
                2 => b,
                3 => (a + b) >> 1,
                4 => {
                    let q = a + b - c;
                    let (pa, pb, pc) = ((q - a).abs(), (q - b).abs(), (q - c).abs());
                    if pa <= pb && pa <= pc {
                        a
                    } else if pb <= pc {
                        b
                    } else {
                        c
                    }
                }
                _ => 0,
            };
            line[i] = ((line[i] as i32 + p) & 255) as u8;
        }
        for x in 0..w {
            for k in 0..3 {
                out[(y * w + x) * 3 + k] = line[x * bpp + if bpp >= 3 { k } else { 0 }];
            }
        }
        prev = line;
    }
    Ok(Png { w, h, data: out })
}

const MODEL_CENTRE_X: f64 = -0.3231; // l'axe de la voiture dans le modèle
const PAINT_MTL: &str = "_auto_2"; // la caisse : peinture, garnitures, feux, badges, en une texture
const GLASS_MTL: [&str; 1] = ["_auto_4"]; // les vitres
const UNDER_MTL: &str = "_auto_3"; // sous la voiture
// où les feux sont dessinés dans la texture (pixels de l'image 512 x 512)
const TAIL_LIGHT: [f64; 4] = [88.0, 88.0, 280.0, 128.0];
const HEADLIGHT: [f64; 4] = [270.0, 0.0, 420.0, 122.0];

fn frac(u: f64) -> f64 {
    u - u.floor()
}

fn in_rect(tex: &Png, r: [f64; 4], u: f64, v: f64) -> bool {
    let (u, v) = (frac(u), frac(v));
    let (x, y) = (u * tex.w as f64, (1.0 - v) * tex.h as f64);
    x >= r[0] && x <= r[2] && y >= r[1] && y <= r[3]
}

fn texel(tex: &Png, u: f64, v: f64) -> [u8; 3] {
    let (u, v) = (frac(u), frac(v));
    let x = ((u * tex.w as f64).floor()).min(tex.w as f64 - 1.0).max(0.0) as usize;
    let y = (((1.0 - v) * tex.h as f64).floor()).min(tex.h as f64 - 1.0).max(0.0) as usize;
    let o = (y * tex.w + x) * 3;
    [tex.data[o], tex.data[o + 1], tex.data[o + 2]]
}

fn class_of(rgb: [u8; 3]) -> &'static str {
    let (r, g, b) = (rgb[0] as f64, rgb[1] as f64, rgb[2] as f64);
    let hi = r.max(g).max(b);
    if r > 25.0 && r > 2.5 * g.max(b) {
        return if r > 110.0 { "light" } else { "paint" };
    }
    if hi < 42.0 {
        "black"
    } else if hi < 112.0 {
        "metal"
    } else {
        "chrome"
    }
}

#[derive(Default)]
struct Grp {
    pos: Vec<f64>,
    idx: Vec<u32>,
    keys: HashMap<(i64, i64), u32>,
}

/// Les matériaux (`map_Kd`) du fichier .mtl voisin de l'OBJ.
fn textures(lines: &[&str], dir: &Path) -> Result<HashMap<String, PathBuf>> {
    let mut mtl = HashMap::new();
    if let Some(file) = lines.iter().find(|l| l.starts_with("mtllib ")) {
        let path = dir.join(file[7..].trim());
        let text = std::fs::read_to_string(&path).with_context(|| format!("lecture de {}", path.display()))?;
        let mut name = String::new();
        for l in text.split('\n') {
            let p: Vec<&str> = l.split_whitespace().collect();
            match p.first() {
                Some(&"newmtl") => name = p.get(1).unwrap_or(&"").to_string(),
                Some(&"map_Kd") => {
                    mtl.insert(name.clone(), dir.join(p[1..].join(" ")));
                }
                _ => {}
            }
        }
    }
    Ok(mtl)
}

/// Fabrique le contenu de `laguna.bin` à partir de l'OBJ (`obj_dir` : son dossier, pour le .mtl et la texture).
pub fn build(obj_text: &str, obj_dir: &Path, log: &mut dyn FnMut(String)) -> Result<(Vec<u8>, String)> {
    let lines: Vec<&str> = obj_text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).collect();
    let mtl = textures(&lines, obj_dir)?;
    let tex_path = mtl.get(PAINT_MTL).with_context(|| format!("pas de texture pour {PAINT_MTL}"))?;
    let tex = read_png(&std::fs::read(tex_path).with_context(|| format!("lecture de {}", tex_path.display()))?)?;

    let (mut v, mut vt, mut vn): (Vec<V3>, Vec<[f64; 2]>, Vec<V3>) = (vec![], vec![], vec![]);
    let mut groups: Vec<(String, Grp)> = Vec::new();
    let mut material = String::new();
    let (mut kept, mut dropped) = (0usize, 0usize);
    let idx_of = |s: Option<&str>| s.and_then(js::parse_int).map(|n| n - 1);
    for l in &lines {
        let p: Vec<&str> = l.split_whitespace().collect();
        let Some(&key) = p.first() else { continue };
        let arg = |i: usize| p.get(i).map_or(f64::NAN, |s| js::number(s));
        match key {
            "v" => v.push([arg(1), arg(2), arg(3)]),
            "vt" => vt.push([arg(1), arg(2)]),
            "vn" => vn.push([arg(1), arg(2), arg(3)]),
            "usemtl" => material = p.get(1).unwrap_or(&"").to_string(),
            "f" => {
                // (vi, ti, ni) de chaque coin
                let corners: Vec<[Option<i64>; 3]> = p[1..]
                    .iter()
                    .map(|q| {
                        let mut it = q.split('/');
                        [idx_of(it.next()), idx_of(it.next()), idx_of(it.next())]
                    })
                    .collect();
                let get = |a: &[[f64; 3]], i: Option<i64>| i.and_then(|i| usize::try_from(i).ok()).and_then(|i| a.get(i).copied());
                let vert = |c: &[Option<i64>; 3]| get(&v, c[0]).with_context(|| format!("sommet invalide dans « {l} »"));
                let nc = corners.len() as f64;
                let mut name: Option<&str> = None;
                if material == PAINT_MTL {
                    let mut c = [0.0f64; 3];
                    for (k, ck) in c.iter_mut().enumerate() {
                        let mut s = 0.0;
                        for co in &corners {
                            s += vert(co)?[k];
                        }
                        *ck = s / nc;
                    }
                    let mut uvs: Vec<[f64; 2]> = Vec::new();
                    for co in &corners {
                        let Some(t) = co[1].and_then(|i| usize::try_from(i).ok()).and_then(|i| vt.get(i)) else {
                            bail!("coordonnée de texture invalide dans « {l} »");
                        };
                        uvs.push(*t);
                    }
                    let cu = uvs.iter().fold(0.0, |s, t| s + t[0]) / uvs.len() as f64;
                    let cv = uvs.iter().fold(0.0, |s, t| s + t[1]) / uvs.len() as f64;
                    if c[2] > 1.25 && in_rect(&tex, TAIL_LIGHT, cu, cv) {
                        name = Some("tail");
                    } else if c[2] < 0.3 && in_rect(&tex, HEADLIGHT, cu, cv) {
                        name = Some("head");
                    } else {
                        // la couleur sous la face : son centre, et à mi-chemin de chaque coin ; la classe la plus fréquente gagne
                        let mut votes: Vec<(&str, usize)> = Vec::new();
                        let mut pts = vec![[cu, cv]];
                        pts.extend(uvs.iter().map(|t| [(t[0] + cu) / 2.0, (t[1] + cv) / 2.0]));
                        for [u, vv] in pts {
                            let k = class_of(texel(&tex, u, vv));
                            match votes.iter_mut().find(|(n, _)| *n == k) {
                                Some(e) => e.1 += 1,
                                None => votes.push((k, 1)),
                            }
                        }
                        // tri stable, décroissant : à égalité, le premier vu
                        let mut best = votes[0];
                        for e in &votes[1..] {
                            if e.1 > best.1 {
                                best = *e;
                            }
                        }
                        name = Some(best.0);
                        // les rétroviseurs, noirs sur la Monaco GP
                        if best.0 == "paint"
                            && (c[0] - MODEL_CENTRE_X).abs() > 0.276
                            && c[1] > 0.262
                            && c[1] < 0.40
                            && c[2] > 0.46
                            && c[2] < 0.64
                        {
                            name = Some("black");
                        }
                    }
                } else if GLASS_MTL.contains(&material.as_str()) {
                    name = Some("glass");
                } else if material == UNDER_MTL {
                    name = Some("under");
                }
                let Some(name) = name else {
                    dropped += 1;
                    continue;
                };
                kept += 1;
                let gi = match groups.iter().position(|(n, _)| n == name) {
                    Some(i) => i,
                    None => {
                        groups.push((name.to_string(), Grp::default()));
                        groups.len() - 1
                    }
                };
                let g = &mut groups[gi].1;
                // les sommets tels que le modèle les partage (son propre lissage), par position et normale
                let mut ids = Vec::new();
                for co in &corners {
                    let key = (co[0].unwrap_or(i64::MIN), co[2].unwrap_or(i64::MIN));
                    let id = match g.keys.get(&key) {
                        Some(&i) => i,
                        None => {
                            let i = (g.pos.len() / 3) as u32;
                            g.pos.extend_from_slice(&vert(co)?);
                            g.keys.insert(key, i);
                            i
                        }
                    };
                    ids.push(id);
                }
                // tourné vers où regardent les normales du modèle
                let pt = |i: u32| &g.pos[i as usize * 3..i as usize * 3 + 3];
                let (a, b, c) = (pt(ids[0]), pt(ids[1]), pt(ids[2]));
                let n = [
                    (b[1] - a[1]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[1] - a[1]),
                    (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]),
                    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]),
                ];
                let mut vsum = [0.0f64; 3];
                for co in &corners {
                    if let Some(nn) = get(&vn, co[2]) {
                        for k in 0..3 {
                            vsum[k] += nn[k];
                        }
                    }
                }
                let flip = n[0] * vsum[0] + n[1] * vsum[1] + n[2] * vsum[2] < 0.0;
                for k in 1..ids.len().saturating_sub(1) {
                    if flip {
                        g.idx.extend_from_slice(&[ids[0], ids[k + 1], ids[k]]);
                    } else {
                        g.idx.extend_from_slice(&[ids[0], ids[k], ids[k + 1]]);
                    }
                }
            }
            _ => {}
        }
    }

    // centré sur l'axe de la voiture, écrit
    let Some((_, paint)) = groups.iter().find(|(n, _)| n == "paint") else { bail!("pas de groupe paint") };
    let (mut x_min, mut x_max) = (f64::INFINITY, f64::NEG_INFINITY);
    for x in paint.pos.iter().step_by(3) {
        x_min = x_min.min(*x);
        x_max = x_max.max(*x);
    }
    let cx = (x_min + x_max) / 2.0;
    const Q: f64 = 20000.0;
    let mut out = Vec::new();
    for (name, g) in &groups {
        if g.pos.len() / 3 > 65535 {
            bail!("{name}: too many vertices");
        }
        let pos = g
            .pos
            .iter()
            .enumerate()
            .map(|(i, &x)| js::math_round((if i % 3 == 0 { x - cx } else { x }) * Q) as i64 as i16)
            .collect();
        out.push(Group { name: name.clone(), pos, idx: g.idx.iter().map(|&i| i as u16).collect() });
        log(format!("{:<7} {:>6} vertices {:>6} triangles", name, g.pos.len() / 3, g.idx.len() / 3));
    }
    let summary = format!("{kept} faces kept, {dropped} left out, centreline x = {}", js::to_fixed(cx, 4));
    Ok((bin_format::write(&out), summary))
}

/// `laguna <obj> [laguna.bin]`
pub fn run(obj: &Path, out: &Path) -> Result<()> {
    let text = std::fs::read_to_string(obj).with_context(|| format!("lecture de {}", obj.display()))?;
    let dir = obj.parent().unwrap_or(Path::new("."));
    let (bytes, summary) = build(&text, dir, &mut |s| println!("{s}"))?;
    if let Some(d) = out.parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(out, &bytes)?;
    println!("Wrote {} ({} KB): {summary}", out.display(), js::to_fixed(bytes.len() as f64 / 1024.0, 0));
    Ok(())
}
