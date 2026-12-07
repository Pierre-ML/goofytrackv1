//! Port de l'ancien `make_livery_map.js` : les cartes de livrée, une image simple de l'endroit où chaque partie de la voiture
//! tombe sur l'image 1024 x 1024 d'un motif (une par carrosserie), lue dans le `car.glb` construit. Chaque zone a sa
//! couleur plate et son nom, sur une grille tous les 128 px.
//!
//! Chaque pixel prend la zone du point de la voiture qu'il peint (le plus haut s'il y en a plusieurs) : les ailerons ;
//! puis sur la caisse le nez, le milieu (cockpit, puis capot moteur), les deux flancs des pontons et l'arrière. La
//! moitié droite de l'image (x > 512) est le côté gauche de la voiture (celui du pilote).
//!
//! Le `car.glb` est fabriqué par `goofy_models::build_car` dans un dossier temporaire (au lieu d'être lu dans
//! `public/game`).

use crate::js;
use anyhow::{bail, Context, Result};
use serde_json::Value;
use std::path::Path;

/// A triangle's corners in texture space (px) and on the car.
type Tri = ([[f64; 2]; 3], [[f64; 3]; 3]);

const SIZE: usize = 1024;

struct Glb {
    json: Value,
    bin: Vec<u8>,
}

impl Glb {
    fn parse(glb: &[u8]) -> Result<Glb> {
        let len = u32::from_le_bytes(glb.get(12..16).context("GLB trop court")?.try_into().unwrap()) as usize;
        let json = serde_json::from_slice(glb.get(20..20 + len).context("GLB tronqué")?)?;
        Ok(Glb { json, bin: glb.get(28 + len..).context("GLB tronqué")?.to_vec() })
    }

    fn material(&self, name: &str) -> i64 {
        let ms = self.json["materials"].as_array().cloned().unwrap_or_default();
        ms.iter().position(|m| m["name"] == name).map_or(-1, |i| i as i64)
    }

    /// Les valeurs d'un accesseur, en tableaux de leurs composantes.
    fn read(&self, index: usize) -> Result<Vec<Vec<f64>>> {
        let a = &self.json["accessors"][index];
        let view = &self.json["bufferViews"][a["bufferView"].as_u64().context("bufferView")? as usize];
        let size = match a["type"].as_str() {
            Some("SCALAR") => 1,
            Some("VEC2") => 2,
            Some("VEC3") => 3,
            t => bail!("type d'accesseur non géré : {t:?}"),
        };
        let count = a["count"].as_u64().context("count")? as usize;
        let off = view["byteOffset"].as_u64().unwrap_or(0) as usize + a["byteOffset"].as_u64().unwrap_or(0) as usize;
        let ty = a["componentType"].as_u64().unwrap_or(0);
        let width = match ty {
            5126 | 5125 => 4,
            5123 => 2,
            _ => bail!("componentType non géré : {ty}"),
        };
        let b = self.bin.get(off..off + count * size * width).context("accesseur hors du tampon")?;
        let val = |i: usize| -> f64 {
            let c = &b[i * width..(i + 1) * width];
            match ty {
                5126 => f32::from_le_bytes(c.try_into().unwrap()) as f64,
                5125 => u32::from_le_bytes(c.try_into().unwrap()) as f64,
                _ => u16::from_le_bytes(c.try_into().unwrap()) as f64,
            }
        };
        Ok((0..count).map(|i| (0..size).map(|k| val(i * size + k)).collect()).collect())
    }

    /// Les triangles d'un maillage dans la matière : leurs coins dans l'espace de texture (px) et sur la voiture.
    fn triangles(&self, mesh_name: &str, mat: i64) -> Result<Vec<Tri>> {
        let meshes = self.json["meshes"].as_array().context("meshes")?;
        let mesh = meshes.iter().find(|m| m["name"] == mesh_name).with_context(|| format!("maillage {mesh_name} absent"))?;
        let mut out = Vec::new();
        for p in mesh["primitives"].as_array().context("primitives")? {
            if p["material"].as_i64() != Some(mat) {
                continue;
            }
            let pos = self.read(p["attributes"]["POSITION"].as_u64().context("POSITION")? as usize)?;
            let uv = self.read(p["attributes"]["TEXCOORD_0"].as_u64().context("TEXCOORD_0")? as usize)?;
            let idx: Vec<usize> = match p["indices"].as_u64() {
                Some(i) => self.read(i as usize)?.iter().map(|v| v[0] as usize).collect(),
                None => (0..uv.len()).collect(),
            };
            for i in (0..idx.len().saturating_sub(2)).step_by(3) {
                let k = [idx[i], idx[i + 1], idx[i + 2]];
                let u = |j: usize| [uv[k[j]][0] * 1024.0, uv[k[j]][1] * 1024.0];
                let q = |j: usize| [pos[k[j]][0], pos[k[j]][1], pos[k[j]][2]];
                out.push(([u(0), u(1), u(2)], [q(0), q(1), q(2)]));
            }
        }
        Ok(out)
    }
}

type Point = Option<[f64; 3]>;

/// Le point de la voiture de chaque pixel (le plus haut des triangles dessus), ou aucun.
fn raster(tris: &[Tri]) -> Vec<Point> {
    let mut points: Vec<Point> = vec![None; SIZE * SIZE];
    for (uv, pos) in tris {
        let [a, b, c] = *uv;
        let d = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
        if d.abs() < 1e-9 {
            continue;
        }
        let x0 = a[0].min(b[0]).min(c[0]).floor().max(0.0) as usize;
        let x1 = a[0].max(b[0]).max(c[0]).ceil().min(1023.0) as usize;
        let y0 = a[1].min(b[1]).min(c[1]).floor().max(0.0) as usize;
        let y1 = a[1].max(b[1]).max(c[1]).ceil().min(1023.0) as usize;
        for py in y0..=y1 {
            for px in x0..=x1 {
                let (u, v) = (px as f64 + 0.5, py as f64 + 0.5);
                let l0 = ((b[1] - c[1]) * (u - c[0]) + (c[0] - b[0]) * (v - c[1])) / d;
                let l1 = ((c[1] - a[1]) * (u - c[0]) + (a[0] - c[0]) * (v - c[1])) / d;
                let l2 = 1.0 - l0 - l1;
                if l0 < -1e-4 || l1 < -1e-4 || l2 < -1e-4 {
                    continue;
                }
                let p = [0, 1, 2].map(|j| l0 * pos[0][j] + l1 * pos[1][j] + l2 * pos[2][j]);
                let old = &mut points[py * SIZE + px];
                if old.is_none_or(|o| p[1] > o[1]) {
                    *old = Some(p);
                }
            }
        }
    }
    points
}

/// Les zones, dans l'ordre où elles sont dessinées : nom (français / anglais), couleur.
const ZONES: [(&str, &str); 8] = [
    ("Aileron avant / Front wing", "#8ecae6"),
    ("Aileron arrière / Rear wing", "#8ecae6"),
    ("Nez / Nose", "#ffd166"),
    ("Cockpit", "#f4a261"),
    ("Capot moteur / Engine cover", "#e76f51"),
    ("Flanc et ponton gauche / Left side", "#b5e48c"),
    ("Flanc et ponton droit / Right side", "#76c893"),
    ("Arrière / Tail", "#bdb2ff"),
];
const FRONT_WING: usize = 0;
const REAR_WING: usize = 1;

/// La zone de la caisse d'un point de la voiture (z : le nez +2, l'arrière -2 ; x > 0 le côté gauche).
fn zone([x, _, z]: [f64; 3]) -> usize {
    if z > 0.75 {
        return 2;
    }
    if z < -1.45 {
        return 7;
    }
    if x.abs() < 0.2 {
        return if z > -0.15 { 3 } else { 4 };
    }
    if x > 0.0 {
        5
    } else {
        6
    }
}

fn label(x: f64, y: f64, text: &str) -> String {
    let w = text.chars().count() as f64 * 7.6 + 14.0;
    format!(
        "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"22\" rx=\"11\" fill=\"#fff\" opacity=\"0.9\"/><text x=\"{}\" y=\"{}\" text-anchor=\"middle\">{}</text>",
        js::to_fixed(x - w / 2.0, 0),
        js::to_fixed(y - 11.0, 0),
        js::to_fixed(w, 0),
        js::to_fixed(x, 0),
        js::to_fixed(y + 5.0, 0),
        text
    )
}

/// Les trois cartes `(nom de fichier, svg)` d'après le contenu d'un `car.glb`.
pub fn render(glb: &[u8]) -> Result<Vec<(String, String)>> {
    let g = Glb::parse(glb)?;
    let mut grid = String::new();
    for i in 1..=7 {
        let v = i * 128;
        grid += &format!(
            "<line x1=\"{v}\" y1=\"0\" x2=\"{v}\" y2=\"1024\"/><line x1=\"0\" y1=\"{v}\" x2=\"1024\" y2=\"{v}\"/><text x=\"{}\" y=\"14\">{v}</text><text x=\"3\" y=\"{}\">{v}</text>",
            v + 3,
            v - 4
        );
    }
    let mut wing_tris = Vec::new();
    let wing_mat = g.material("Wing");
    for m in g.json["meshes"].as_array().context("meshes")? {
        let name = m["name"].as_str().unwrap_or("");
        if name.starts_with("Wing") && name[4..].chars().next().is_some_and(|c| c.is_ascii_digit()) {
            wing_tris.extend(g.triangles(name, wing_mat)?);
        }
    }
    let wings = raster(&wing_tris);
    let main = g.material("Main");
    let mut out = Vec::new();
    for (body, file, title) in [("Body", "standard", "Standard"), ("Body1", "mp4_7a", "McLaren MP4/7A 1992"), ("Body2", "r26", "Renault R26 2006")] {
        let points = raster(&g.triangles(body, main)?);
        // la zone de chaque pixel : celle de la caisse avant celle des ailerons
        let zones: Vec<Option<usize>> = points
            .iter()
            .enumerate()
            .map(|(i, p)| match (p, wings[i]) {
                (Some(p), _) => Some(zone(*p)),
                (None, Some(w)) => Some(if w[2] > 0.0 { FRONT_WING } else { REAR_WING }),
                _ => None,
            })
            .collect();
        let (mut shapes, mut labels) = (String::new(), String::new());
        for (key, (name, colour)) in ZONES.iter().enumerate() {
            // les pixels de la zone, rangée par rangée en plages, et leur milieu
            let mut d = String::new();
            let (mut n, mut sx, mut sy) = (0.0f64, 0.0f64, 0.0f64);
            for y in 0..SIZE {
                let mut x = 0;
                while x < SIZE {
                    if zones[y * SIZE + x] != Some(key) {
                        x += 1;
                        continue;
                    }
                    let mut end = x;
                    while end + 1 < SIZE && zones[y * SIZE + end + 1] == Some(key) {
                        end += 1;
                    }
                    let len = end - x + 1;
                    d += &format!("M{x} {y}h{len}v1h-{len}z");
                    n += len as f64;
                    sx += (x + end + 1) as f64 / 2.0 * len as f64;
                    sy += (y as f64 + 0.5) * len as f64;
                    x = end + 1;
                }
            }
            if n == 0.0 {
                continue;
            }
            shapes += &format!("<path d=\"{d}\" fill=\"{colour}\" shape-rendering=\"crispEdges\"/>");
            labels += &label(sx / n, sy / n, name);
        }
        let svg = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<svg width=\"1024\" height=\"1024\" viewBox=\"0 0 1024 1024\" xmlns=\"http://www.w3.org/2000/svg\">\n\
<rect width=\"1024\" height=\"1024\" fill=\"#f7f7f5\"/>\n\
{shapes}\n\
<g stroke=\"#000\" stroke-opacity=\"0.12\" fill=\"#000\" fill-opacity=\"0.45\" font-family=\"Arial\" font-size=\"11\">{grid}</g>\n\
<line x1=\"512\" y1=\"0\" x2=\"512\" y2=\"1024\" stroke=\"#000\" stroke-opacity=\"0.35\" stroke-dasharray=\"8 6\"/>\n\
<g font-family=\"Arial\" font-size=\"13\" font-weight=\"bold\" fill=\"#222\">{labels}</g>\n\
<g font-family=\"Arial\" font-size=\"15\" font-weight=\"bold\" fill=\"#222\" text-anchor=\"middle\">\n\
<text x=\"512\" y=\"1016\">{title} : avant en haut, arrière en bas · axe central x = 512</text>\n\
<text x=\"256\" y=\"545\" fill-opacity=\"0.35\" font-size=\"22\">← côté DROIT de la voiture</text>\n\
<text x=\"768\" y=\"545\" fill-opacity=\"0.35\" font-size=\"22\">côté GAUCHE de la voiture →</text>\n\
</g>\n\
</svg>\n"
        );
        out.push((format!("livery_map_{file}.svg"), svg));
    }
    Ok(out)
}

/// `livery-map [dir]` : fabrique le car.glb (avec `assets/` et `game/base/models/car.glb` de `root`) puis écrit les
/// trois cartes dans `out_dir`.
pub fn run(root: &Path, out_dir: &Path) -> Result<()> {
    let tmp = std::env::temp_dir().join(format!("goofy-assets-livery-{}", std::process::id()));
    std::fs::create_dir_all(&tmp)?;
    let glb_path = tmp.join("car.glb");
    let built = goofy_models::build_car(&root.join("assets"), &root.join("game/base/models/car.glb"), &glb_path)
        .and_then(|()| Ok(std::fs::read(&glb_path)?));
    let _ = std::fs::remove_dir_all(&tmp);
    let maps = render(&built?)?;
    std::fs::create_dir_all(out_dir)?;
    for (file, svg) in &maps {
        std::fs::write(out_dir.join(file), svg)?;
    }
    println!("Wrote 3 livery maps to {}", out_dir.display());
    Ok(())
}
