//! Les carrosseries Laguna et Calibra : `models/*.bin` (groupes de maillages dans l'espace du modèle),
//! ajustées sur le châssis.

use super::{FRONT_AXLE_Z, GROUND, REAR_AXLE_Z, TYRE_RADIUS};
use crate::mesh::{Part, V3};
use anyhow::{bail, Context, Result};
use std::path::Path;

pub struct Group {
    pub pos: Vec<f64>,
    pub idx: Vec<usize>,
}

/// Les groupes d'un modèle, dans l'ordre du fichier (un nom répété remplace le groupe, à sa place).
pub struct Model {
    pub groups: Vec<(String, Group)>,
}

impl Model {
    pub fn get(&self, name: &str) -> Option<&Group> {
        self.groups.iter().find(|(n, _)| n == name).map(|(_, g)| g)
    }
    pub fn tail(&self, file: &str) -> Result<&Group> {
        self.get("tail").with_context(|| format!("models/{file} : pas de groupe « tail »"))
    }
}

fn u32_at(b: &[u8], o: usize) -> Result<usize> {
    let s = b.get(o..o + 4).context("modèle tronqué")?;
    Ok(u32::from_le_bytes(s.try_into().unwrap()) as usize)
}

/// `loadModel(file, unit)`
pub fn load(dir: &Path, file: &str, unit: f64) -> Result<Model> {
    let path = dir.join("models").join(file);
    let buf = std::fs::read(&path).with_context(|| format!("lecture de {}", path.display()))?;
    if buf.get(0..4) != Some(b"LGN1") {
        bail!("models/{file}: not a model");
    }
    let mut groups: Vec<(String, Group)> = Vec::new();
    let mut o = 8;
    for _ in 0..u32_at(&buf, 4)? {
        let name_bytes = buf.get(o..o + 8).context("modèle tronqué")?;
        let name: String = name_bytes.iter().map(|&b| (b & 0x7f) as char).collect::<String>().trim().to_string();
        let nv = u32_at(&buf, o + 8)?;
        let ni = u32_at(&buf, o + 12)?;
        o += 16;
        let raw = buf.get(o..o + nv * 6).context("modèle tronqué")?;
        let pos: Vec<f64> = (0..nv * 3)
            .map(|i| i16::from_le_bytes([raw[i * 2], raw[i * 2 + 1]]) as f64 / 20000.0 * unit)
            .collect();
        o += nv * 6;
        let raw = buf.get(o..o + ni * 2).context("modèle tronqué")?;
        let idx: Vec<usize> = (0..ni).map(|i| u16::from_le_bytes([raw[i * 2], raw[i * 2 + 1]]) as usize).collect();
        o += ni * 2;
        let g = Group { pos, idx };
        if let Some(slot) = groups.iter_mut().find(|(n, _)| *n == name) {
            slot.1 = g;
        } else {
            groups.push((name, g));
        }
    }
    Ok(Model { groups })
}

/// Réglages d'ajustement d'un modèle sur le châssis.
pub struct Fit {
    pub front_axle: f64,
    pub rear_axle: f64,
    pub length: f64,
    pub wheel_y: f64,
    pub x: f64,
    pub nose: f64,
    pub tail: f64,
    pub belt: f64,
    pub ease: f64,
    pub chop: f64,
}

pub const LAGUNA_FIT: Fit = Fit {
    front_axle: 0.305,
    rear_axle: 1.19,
    length: 1.482,
    wheel_y: 0.105,
    x: 3.05,
    nose: 2.17,
    tail: -2.20,
    belt: 0.19,
    ease: 0.08,
    chop: 0.2,
};

pub const CALIBRA_FIT: Fit = Fit {
    front_axle: 0.931,
    rear_axle: 3.551,
    length: 4.49,
    wheel_y: 0.305,
    x: 1.09,
    nose: 2.20,
    tail: -2.32,
    belt: 9.0,
    ease: 1.0,
    chop: 0.0,
};

/// Un point du modèle sur le châssis : z par l'empattement tel quel, les porte-à-faux raccourcis le long d'une
/// parabole qui quitte l'essieu à la pente de l'empattement.
pub fn fit_model(f: &Fit, [x, y, z]: V3) -> V3 {
    let k = (FRONT_AXLE_Z - REAR_AXLE_Z) / (f.rear_axle - f.front_axle);
    let over = |d: f64, dd: f64, t: f64| k * d + (t - k * dd) / (dd * dd) * d * d;
    let zz = if z < f.front_axle {
        FRONT_AXLE_Z + over(f.front_axle - z, f.front_axle, f.nose - FRONT_AXLE_Z)
    } else if z > f.rear_axle {
        REAR_AXLE_Z - over(z - f.rear_axle, f.length - f.rear_axle, REAR_AXLE_Z - f.tail)
    } else {
        FRONT_AXLE_Z - (z - f.front_axle) * k
    };
    let a = f.belt;
    let b = f.belt + f.ease;
    let yy = if y < a {
        y
    } else if y < b {
        let d = y - a;
        y - f.chop * (d * d) / (2.0 * f.ease)
    } else {
        y - f.chop * (f.ease / 2.0 + y - b)
    };
    [-x * f.x, GROUND + yy * TYRE_RADIUS / f.wheel_y, zz]
}

/// Un groupe du modèle ajouté à un maillage, ajusté.
pub fn add_fitted(part: &mut Part, g: &Group, f: &Fit) {
    let base = part.count();
    for i in (0..g.pos.len()).step_by(3) {
        let p = fit_model(f, [g.pos[i], g.pos[i + 1], g.pos[i + 2]]);
        part.v3(p);
    }
    for i in (0..g.idx.len()).step_by(3) {
        part.tri(base + g.idx[i], base + g.idx[i + 1], base + g.idx[i + 2]);
    }
}
