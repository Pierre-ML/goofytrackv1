//! Lecture et écriture de GLB (un chunk JSON, un chunk binaire), avec la même mise en forme que le
//! `JSON.stringify` de Node : nombres écrits comme `Number.prototype.toString`, ordre des clés conservé.

use crate::js;
use anyhow::{bail, Context, Result};
use serde_json::{json, Map, Value};

/// Un GLB lu : le JSON et le contenu du chunk binaire (sans son rembourrage éventuel de fin de fichier).
pub struct Glb {
    pub json: Value,
    pub bin: Vec<u8>,
}

fn u32_at(b: &[u8], o: usize) -> Result<u32> {
    let s = b.get(o..o + 4).context("GLB tronqué")?;
    Ok(u32::from_le_bytes(s.try_into().unwrap()))
}

pub fn read(bytes: &[u8]) -> Result<Glb> {
    if bytes.len() < 28 || &bytes[0..4] != b"glTF" {
        bail!("pas un fichier GLB");
    }
    let json_len = u32_at(bytes, 12)? as usize;
    let json_bytes = bytes.get(20..20 + json_len).context("chunk JSON tronqué")?;
    let json: Value = serde_json::from_slice(json_bytes).context("JSON du GLB")?;
    let bin_len = u32_at(bytes, 20 + json_len)? as usize;
    let start = 20 + json_len + 8;
    let bin = bytes.get(start..start + bin_len).context("chunk binaire tronqué")?.to_vec();
    Ok(Glb { json, bin })
}

/// `JSON.stringify(value)`
pub fn stringify(v: &Value) -> String {
    let mut out = String::new();
    write_value(v, &mut out);
    out
}

fn write_value(v: &Value, out: &mut String) {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => {
            let x = n.as_f64().unwrap_or(f64::NAN);
            if x.is_finite() {
                out.push_str(&js::num(x));
            } else {
                out.push_str("null");
            }
        }
        Value::String(s) => write_str(s, out),
        Value::Array(a) => {
            out.push('[');
            for (i, e) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_value(e, out);
            }
            out.push(']');
        }
        Value::Object(m) => {
            out.push('{');
            for (i, (k, e)) in m.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_str(k, out);
                out.push(':');
                write_value(e, out);
            }
            out.push('}');
        }
    }
}

fn write_str(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Assemble le fichier : en-tête, chunk JSON (rembourré d'espaces), chunk binaire (rembourré de zéros).
pub fn write(json: &Value, bin: &[u8]) -> Vec<u8> {
    let mut jb = stringify(json).into_bytes();
    jb.resize(jb.len() + (4 - jb.len() % 4) % 4, 0x20);
    let mut bb = bin.to_vec();
    bb.resize(bb.len() + (4 - bb.len() % 4) % 4, 0);
    let mut out = Vec::with_capacity(12 + 8 + jb.len() + 8 + bb.len());
    out.extend_from_slice(&0x46546C67u32.to_le_bytes());
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&((12 + 8 + jb.len() + 8 + bb.len()) as u32).to_le_bytes());
    out.extend_from_slice(&(jb.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x4E4F534Au32.to_le_bytes());
    out.extend_from_slice(&jb);
    out.extend_from_slice(&(bb.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x004E4942u32.to_le_bytes());
    out.extend_from_slice(&bb);
    out
}

#[derive(Clone, Copy)]
/// Données d'un accesseur.
pub enum Data<'a> {
    F32(&'a [f32]),
    U16(&'a [u16]),
    U32(&'a [u32]),
}

/// Un document en construction : le JSON glTF et son buffer binaire.
pub struct Doc {
    pub json: Value,
    pub bin: Vec<u8>,
}

impl Doc {
    pub fn arr(&mut self, key: &str) -> &mut Vec<Value> {
        self.json[key].as_array_mut().unwrap_or_else(|| panic!("glTF : « {key} » n'est pas un tableau"))
    }

    /// Ajoute une vue (alignée sur 4 octets) ; renvoie son indice.
    fn add_view(&mut self, bytes: &[u8], target: Option<u32>) -> usize {
        let pad = (4 - self.bin.len() % 4) % 4;
        self.bin.resize(self.bin.len() + pad, 0);
        let mut v = Map::new();
        v.insert("buffer".into(), json!(0));
        v.insert("byteOffset".into(), json!(self.bin.len()));
        v.insert("byteLength".into(), json!(bytes.len()));
        if let Some(t) = target {
            v.insert("target".into(), json!(t));
        }
        self.bin.extend_from_slice(bytes);
        let views = self.arr("bufferViews");
        views.push(Value::Object(v));
        views.len() - 1
    }

    /// Ajoute un accesseur (indices : cible 34963, sinon 34962) ; `bounds` ajoute min et max.
    pub fn add_accessor(&mut self, data: Data, ty: &str, bounds: bool) -> usize {
        let comps = match ty {
            "SCALAR" => 1,
            "VEC2" => 2,
            "VEC3" => 3,
            _ => panic!("type d'accesseur inconnu"),
        };
        let (bytes, component_type, count, is_index): (Vec<u8>, u32, usize, bool) = match data {
            Data::F32(a) => (a.iter().flat_map(|x| x.to_le_bytes()).collect(), 5126, a.len(), false),
            Data::U16(a) => (a.iter().flat_map(|x| x.to_le_bytes()).collect(), 5123, a.len(), true),
            Data::U32(a) => (a.iter().flat_map(|x| x.to_le_bytes()).collect(), 5125, a.len(), true),
        };
        let view = self.add_view(&bytes, Some(if is_index { 34963 } else { 34962 }));
        let mut acc = Map::new();
        acc.insert("bufferView".into(), json!(view));
        acc.insert("componentType".into(), json!(component_type));
        acc.insert("count".into(), json!(count / comps));
        acc.insert("type".into(), json!(ty));
        if bounds {
            let Data::F32(a) = data else { panic!("bornes : flottants seulement") };
            let mut min = vec![f64::INFINITY; comps];
            let mut max = vec![f64::NEG_INFINITY; comps];
            for (i, &x) in a.iter().enumerate() {
                let x = x as f64;
                let c = i % comps;
                min[c] = min[c].min(x);
                max[c] = max[c].max(x);
            }
            acc.insert("min".into(), num_array(&min));
            acc.insert("max".into(), num_array(&max));
        }
        let accs = self.arr("accessors");
        accs.push(Value::Object(acc));
        accs.len() - 1
    }
}

/// Un tableau JSON de nombres (les infinis, comme en JS, deviennent `null`).
pub fn num_array(v: &[f64]) -> Value {
    Value::Array(v.iter().map(|&x| num(x)).collect())
}

pub fn num(x: f64) -> Value {
    serde_json::Number::from_f64(x).map(Value::Number).unwrap_or(Value::Null)
}
