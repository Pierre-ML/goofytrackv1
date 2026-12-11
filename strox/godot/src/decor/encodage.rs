//! Le JSON d'un circuit mis à plat en un tableau de nombres, comme le font `pack` de `apex-monaco.js` et `encode` de
//! `apex-town.js` avant d'appeler goofy-logic. Sans dépendance à Godot.
//!
//! Les conversions suivent celles de JavaScript : un nombre absent donne NaN (Monaco) ; un champ à « `|| 0` » vaut 0
//! s'il est absent ou nul ; une liste ou un objet est « vrai » dès qu'il existe. Les clés d'un objet gardent l'ordre du
//! fichier (`preserve_order`), comme `Object.entries` : l'ordre des décors à main levée en dépend.

use serde_json::Value;

/// Un nombre du JSON (`num` de apex-monaco.js) : NaN si ce n'est pas un nombre.
fn num(v: Option<&Value>) -> f64 {
    v.and_then(Value::as_f64).unwrap_or(f64::NAN)
}

/// Un nombre poussé dans un `Float64Array` (apex-town.js) : `null` donne 0, absent NaN, booléen 0 ou 1.
fn nombre(v: Option<&Value>) -> f64 {
    match v {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::String(s)) => s.trim().parse().unwrap_or(f64::NAN),
        _ => f64::NAN,
    }
}

/// `x || 0`.
fn ou_zero(v: Option<&Value>) -> f64 {
    match v {
        Some(Value::Number(n)) => {
            let x = n.as_f64().unwrap_or(0.0);
            if x.is_nan() { 0.0 } else { x }
        }
        Some(Value::Bool(true)) => 1.0,
        _ => 0.0,
    }
}

fn liste<'a>(v: Option<&'a Value>) -> &'a [Value] {
    v.and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

fn obligatoire<'a>(donnees: &'a Value, cle: &str) -> Result<&'a Value, String> {
    donnees.get(cle).ok_or_else(|| format!("le champ « {cle} » manque dans les données du circuit"))
}

// ---------------------------------------------------------------------------------------------------------------------
// Monaco
// ---------------------------------------------------------------------------------------------------------------------

const LIEUX: [&str; 9] = ["sainteDevote", "casino", "tabac", "piscine", "piscineOut", "rascasse", "chicane", "tunnelIn", "tunnelOut"];

/// Le circuit de Monaco (`tracks/monaco.json`), dans la disposition de `monaco/input.rs`.
pub fn monaco(d: &Value) -> Vec<f64> {
    let mut v: Vec<f64> = Vec::new();
    // `rows(list, size, get)` : le nombre de lignes, puis `size` nombres par ligne
    fn lignes(v: &mut Vec<f64>, liste: &[Value], taille: usize, lire: impl Fn(&Value) -> Vec<f64>) {
        v.push(liste.len() as f64);
        for ligne in liste {
            let r = lire(ligne);
            v.extend((0..taille).map(|k| r.get(k).copied().unwrap_or(f64::NAN)));
        }
    }
    let brut = |ligne: &Value| -> Vec<f64> { liste(Some(ligne)).iter().map(|x| num(Some(x))).collect() };
    let lieux = d.get("places");
    let rocher = d.get("rock");
    v.extend([num(d.get("roadHalfWidth")), num(d.get("fineStep")), num(d.get("level")), num(rocher.and_then(|r| r.get("height")))]);
    for nom in LIEUX {
        v.push(num(lieux.and_then(|p| p.get(nom))));
    }
    lignes(&mut v, liste(d.get("waypoints")), 5, brut);
    lignes(&mut v, liste(d.get("fine")), 5, brut);
    lignes(&mut v, liste(d.get("water")), 2, brut);
    lignes(&mut v, liste(rocher.and_then(|r| r.get("outline"))), 2, brut);
    lignes(&mut v, liste(d.get("jetties")), 5, |j| {
        let point = |cle: &str, k: usize| num(j.get(cle).and_then(|p| p.get(k)));
        vec![point("from", 0), point("from", 1), point("to", 0), point("to", 1), num(j.get("half"))]
    });
    lignes(&mut v, liste(d.get("quays")), 2, brut);
    lignes(&mut v, liste(d.get("checkpoints")), 3, |c| vec![num(c.get("gx")), num(c.get("gz")), num(c.get("gy"))]);
    match d.get("finish").filter(|f| f.is_object()) {
        Some(f) => v.extend([1.0, num(f.get("gx")), num(f.get("gz")), num(f.get("gy"))]),
        None => v.push(0.0),
    }
    match d.get("grid").filter(|g| g.is_object()) {
        Some(g) => {
            v.push(1.0);
            lignes(&mut v, liste(g.get("slots")), 5, brut);
        }
        None => v.push(0.0),
    }
    match d.get("pit").filter(|p| p.is_object()) {
        Some(p) => {
            let (lane, plein) = (liste(p.get("lane")), liste(p.get("full")));
            v.extend([1.0, num(p.get("side")), num(p.get("outer")), num(lane.first()), num(lane.get(1)), num(plein.first()), num(plein.last())]);
            lignes(&mut v, liste(p.get("teams")), 3, |t| liste(t.get("rgb")).iter().map(|x| num(Some(x))).collect());
            lignes(&mut v, liste(p.get("garages")), 3, brut);
        }
        None => v.push(0.0),
    }
    v
}

// ---------------------------------------------------------------------------------------------------------------------
// Les villes (Spa, Montbéliard, Strasbourg, Dijon, Forest Speedway)
// ---------------------------------------------------------------------------------------------------------------------

struct Flux(Vec<f64>);

impl Flux {
    fn texte(&mut self, s: &str) {
        let unites: Vec<u16> = s.encode_utf16().collect();
        self.0.push(unites.len() as f64);
        self.0.extend(unites.iter().map(|u| f64::from(*u)));
    }

    fn polygone(&mut self, p: &[Value]) {
        self.0.push(p.len() as f64);
        for q in p {
            self.0.extend([nombre(q.get(0)), nombre(q.get(1))]);
        }
    }

    fn polygones(&mut self, l: &[Value]) {
        self.0.push(l.len() as f64);
        for p in l {
            self.polygone(liste(Some(p)));
        }
    }

    fn nombres(&mut self, l: &[Value]) {
        self.0.push(l.len() as f64);
        self.0.extend(l.iter().map(|x| nombre(Some(x))));
    }

    /// `optional(P)` : un polygone s'il existe.
    fn facultatif(&mut self, p: Option<&Value>) {
        match p.and_then(Value::as_array) {
            Some(p) => {
                self.0.push(1.0);
                self.polygone(p);
            }
            None => self.0.push(0.0),
        }
    }
}

/// Une ville (`tracks/<circuit>.json`), dans la disposition de `town/data.rs`. `Err` si un champ obligatoire manque
/// (le JavaScript lèverait une exception).
pub fn ville(d: &Value) -> Result<Vec<f64>, String> {
    let mut a = Flux(Vec::new());
    a.texte(d.get("town").and_then(Value::as_str).unwrap_or(""));
    let fine = liste(Some(obligatoire(d, "fine")?));
    a.0.push(fine.len() as f64);
    for ligne in fine {
        a.nombres(liste(Some(ligne)));
    }
    match d.get("north").and_then(Value::as_array) {
        Some(n) => a.0.extend([1.0, nombre(n.first()), nombre(n.get(1))]),
        None => a.0.push(0.0),
    }
    let batiments = liste(Some(obligatoire(d, "buildings")?));
    a.0.push(batiments.len() as f64);
    for b in batiments {
        let genre = match b.get("kind").and_then(Value::as_str) {
            None | Some("") => 0.0,
            Some("stand") => 1.0,
            Some("worship") => 2.0,
            Some("station") => 3.0,
            Some(_) => 4.0,
        };
        a.0.extend([genre, ou_zero(b.get("levels")), ou_zero(b.get("height"))]);
        a.polygone(liste(b.get("p")));
    }
    let rues = liste(Some(obligatoire(d, "streets")?));
    a.0.push(rues.len() as f64);
    for s in rues {
        a.facultatif(s.get("line"));
        a.facultatif(s.get("area"));
        a.0.push(ou_zero(s.get("width")));
    }
    let eaux = liste(Some(obligatoire(d, "water")?));
    a.0.push(eaux.len() as f64);
    for w in eaux {
        a.facultatif(w.get("line"));
        a.facultatif(w.get("area"));
        a.0.push(ou_zero(w.get("width")));
        match w.get("y").filter(|y| !y.is_null()) {
            Some(y) => a.0.extend([1.0, nombre(Some(y))]),
            None => a.0.push(0.0),
        }
    }
    a.polygones(liste(Some(obligatoire(d, "rails")?)));
    a.polygones(liste(Some(obligatoire(d, "parks")?)));
    a.polygones(liste(d.get("woods")));
    // les décors à main levée : un polygone, ou un objet avec « at » (l'ordre du fichier compte)
    let reperes: Vec<(&String, &Value)> = d
        .get("landmarks")
        .and_then(Value::as_object)
        .map(|o| o.iter().filter(|(_, v)| v.is_array() || v.get("at").is_some_and(|at| !at.is_null())).collect())
        .unwrap_or_default();
    a.0.push(reperes.len() as f64);
    for (nom, v) in reperes {
        a.texte(nom);
        match v.as_array() {
            Some(p) => {
                a.0.push(0.0);
                a.polygone(p);
            }
            None => a.0.extend([1.0, nombre(v["at"].get(0)), nombre(v["at"].get(1))]),
        }
    }
    match d.get("relief").filter(|r| r.is_object()) {
        Some(r) => {
            let cadre = r.get("frame");
            let origine = cadre.and_then(|c| c.get("origin"));
            a.0.extend([
                1.0,
                nombre(r.get("x0")),
                nombre(r.get("z0")),
                nombre(r.get("step")),
                nombre(r.get("cols")),
                nombre(r.get("rows")),
                ou_zero(r.get("scale")),
                ou_zero(r.get("startHeight")),
                nombre(origine.and_then(|o| o.get(0))),
                nombre(origine.and_then(|o| o.get(1))),
                nombre(cadre.and_then(|c| c.get("cos"))),
                nombre(cadre.and_then(|c| c.get("sin"))),
            ]);
            a.nombres(liste(r.get("h")));
        }
        None => a.0.push(0.0),
    }
    match d.get("terrain").filter(|t| t.is_object()) {
        Some(t) => {
            a.0.extend([1.0, nombre(t.get("x0")), nombre(t.get("z0")), nombre(t.get("step")), nombre(t.get("cols")), nombre(t.get("rows")), nombre(t.get("border"))]);
            a.nombres(liste(t.get("h")));
        }
        None => a.0.push(0.0),
    }
    let zones: Vec<Value> = liste(d.get("spins")).iter().map(|s| s.get("area").cloned().unwrap_or(Value::Null)).collect();
    a.polygones(&zones);
    let sable = liste(d.get("sand"));
    a.0.push(sable.len() as f64);
    for t in sable {
        a.0.extend([nombre(t.get(0)), nombre(t.get(1)), nombre(t.get(2))]);
    }
    let points = liste(Some(obligatoire(d, "checkpoints")?));
    a.0.push(points.len() as f64);
    for g in points {
        a.0.extend([nombre(g.get("gx")), nombre(g.get("gz"))]);
    }
    let arrivee = obligatoire(d, "finish")?;
    a.0.extend([nombre(arrivee.get("gx")), nombre(arrivee.get("gz"))]);
    match d.get("grid").filter(|g| g.is_object()) {
        Some(g) => a.0.extend([1.0, nombre(g.get("first")), nombre(g.get("gap")), nombre(g.get("side")), nombre(g.get("slots"))]),
        None => a.0.push(0.0),
    }
    match d.get("pit").filter(|p| p.is_object()) {
        Some(p) => {
            a.0.extend([1.0, nombre(p.get("side")), nombre(p.get("inner")), nombre(p.get("outer")), nombre(p.get("front"))]);
            a.nombres(liste(p.get("full")));
            match p.get("garages").and_then(Value::as_array) {
                Some(l) => {
                    a.0.extend([1.0, l.len() as f64]);
                    for g in l {
                        a.0.extend([nombre(g.get(0)), nombre(g.get(1)), nombre(g.get(2))]);
                    }
                }
                None => a.0.push(0.0),
            }
            match p.get("teams").and_then(Value::as_array) {
                Some(l) => {
                    a.0.extend([1.0, l.len() as f64]);
                    for t in l {
                        let rgb = t.get("rgb");
                        a.0.extend([nombre(rgb.and_then(|c| c.get(0))), nombre(rgb.and_then(|c| c.get(1))), nombre(rgb.and_then(|c| c.get(2)))]);
                    }
                }
                None => a.0.push(0.0),
            }
        }
        None => a.0.push(0.0),
    }
    Ok(a.0)
}
