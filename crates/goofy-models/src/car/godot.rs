//! La voiture pour Godot : un glb fait uniquement des maillages du mod (aucune lecture du car.glb d'origine de
//! PolyTrack), avec des pneus générés et des matériaux PBR définis ici.
//!
//! # Repère et contrat avec la scène
//!
//! Le repère est celui de la physique Strox : y vers le haut, x vers la gauche de la voiture (les roues 0 et 2 sont à
//! x > 0), z vers l'avant (essieu avant à z > 0), et l'origine du nœud racine est le CENTRE DE MASSE de Strox : la
//! scène place la racine à `position()` / `rotation()` de Strox.
//!
//! Relation entre l'espace du châssis du modèle (celui de `build_base`, `GROUND`, `FRONT_AXLE_Z`...) et le centre de
//! masse de Strox (`strox/moteur/src/reglages.rs`) :
//! - x et z sont les mêmes (les essieux : z = 1,3478 et -1,52686 dans les deux ; Strox : x = ±0,627909 devant et
//!   ±0,720832 derrière) ;
//! - en y, la roue au repos de Strox est à `attache.y - longueur_repos` = 0,27 - 0,12 = 0,15 au-dessus du centre de
//!   masse, alors que le modèle pose la sienne à `GROUND + TYRE_RADIUS` = -0,738 + 0,331 = -0,407. Le modèle est donc
//!   plus bas de [`DECALAGE_Y`] = 0,557 : y(Strox) = y(modèle) + 0,557. Le sol (pneu au repos) est ainsi à
//!   0,15 - 0,331 = -0,181 sous le centre de masse.
//!
//! Nœuds produits (enfants directs de la racine) : `Carrosserie` (tout sauf les roues, sommets déjà décalés de
//! [`DECALAGE_Y`], nœud sans transformation) et `Roue0`..`Roue3` (0 et 1 devant, 2 et 3 derrière, 0 et 2 à x > 0
//! comme les roues de Strox). Chaque `RoueN` a son origine au centre de la roue, à sa position de repos dans Strox
//! (`translation`), l'axe de rotation est son axe X local, et son maillage est pneu + jante. Les roues de x < 0 ont
//! la géométrie symétrisée (la face de la jante regarde toujours vers l'extérieur).

use super::rims::{self, lathe, RimParts, ExhaustParts};
use super::wings::{self, WingParts};
use super::{build_base, pbr, Builder, PrimOpts, FRONT_AXLE_Z, GROUND, REAR_AXLE_Z, TYRE_RADIUS};
use crate::glb::{self, Doc};
use crate::mesh::*;
use anyhow::{bail, Context, Result};
use serde_json::json;
use std::path::Path;

/// Hauteur du centre de la roue au repos dans Strox (`attache.y - longueur_repos`).
const ROUE_Y: f64 = 0.27 - 0.12;
/// y(Strox) = y(modèle) + DECALAGE_Y.
pub const DECALAGE_Y: f64 = ROUE_Y - (GROUND + TYRE_RADIUS);

/// Positions de repos des roues dans Strox (x, z), dans l'ordre 0, 1, 2, 3.
const ROUES: [(f64, f64); 4] = [(0.627909, FRONT_AXLE_Z), (-0.627909, FRONT_AXLE_Z), (0.720832, REAR_AXLE_Z), (-0.720832, REAR_AXLE_Z)];

/// Les choix par défaut : l'aileron « Standard », la jante MP4/7A, l'échappement MP4/7A.
const AILERON: usize = 0;
const JANTE: usize = 0;
const ECHAPPEMENT: usize = 0;

/// Le pneu : révolution autour de l'axe x d'un profil [x, r], rayon extérieur = `TYRE_RADIUS` (rayon de roue de
/// Strox), largeur 0,342 m, flancs arrondis. Le flanc extérieur (x = 0,171) laisse le lettrage de la jante (x = 0,1736)
/// à peine au-dessus.
fn pneu(part: &mut Part) {
    let r = TYRE_RADIUS;
    lathe(
        part,
        &[
            [-0.168, 0.240],
            [-0.172, 0.255],
            [-0.171, 0.300],
            [-0.160, r - 0.009],
            [-0.130, r],
            [0.130, r],
            [0.160, r - 0.009],
            [0.171, 0.300],
            [0.171, 0.255],
            [0.168, 0.240],
            [-0.168, 0.240],
        ],
        40,
    );
}

/// Symétrie en x (roues de gauche) : x -> -x et sens des triangles inversé.
fn miroir_x(part: &Part) -> Part {
    let mut p = part.clone();
    for i in (0..p.pos.len()).step_by(3) {
        p.pos[i] = -p.pos[i];
    }
    for t in p.idx.chunks_exact_mut(3) {
        t.swap(1, 2);
    }
    p
}

fn decale_y(part: &Part, dy: f64) -> Part {
    let mut p = part.clone();
    for i in (1..p.pos.len()).step_by(3) {
        p.pos[i] += dy;
    }
    p
}

/// Le squelette glTF vide.
fn document() -> Doc {
    Doc {
        json: json!({
            "asset": { "version": "2.0", "generator": "goofy-models (voiture GoofyTrack pour Godot)" },
            "scene": 0,
            "scenes": [{ "nodes": [] }],
            "nodes": [],
            "meshes": [],
            "materials": [],
            "accessors": [],
            "bufferViews": [],
            "buffers": [{ "byteLength": 0 }]
        }),
        bin: Vec::new(),
    }
}

/// Construit la voiture pour Godot dans `out_glb` (son dossier est créé au besoin).
///
/// `assets` est le dossier `assets/` du dépôt ; cette voiture est entièrement procédurale (F1 du mod) et n'y lit
/// rien pour l'instant. Rien n'est lu hors de `assets/`, et en particulier rien de `game/base/`.
pub fn build_car_godot(assets: &Path, out_glb: &Path) -> Result<()> {
    let _ = assets;
    let base = build_base();
    let mut b = Builder { doc: document() };

    // Matériaux (PBR simples ; les couleurs sont linéaires, la peinture est #e00a14 en sRGB)
    let materiaux = [
        ("Peinture", pbr([0.745, 0.003, 0.007, 1.0], 0.1, 0.28)),
        ("Noir", pbr([0.012, 0.012, 0.012, 1.0], 0.0, 0.6)),
        ("Carbone", pbr([0.03, 0.03, 0.035, 1.0], 0.3, 0.45)),
        ("Casque", pbr([0.85, 0.85, 0.85, 1.0], 0.0, 0.25)),
        ("Visiere", pbr([0.01, 0.01, 0.015, 1.0], 0.0, 0.08)),
        ("Pneu", pbr([0.02, 0.02, 0.02, 1.0], 0.0, 0.92)),
        ("Jante", pbr([0.55, 0.56, 0.58, 1.0], 0.9, 0.3)),
        ("Acier", pbr([0.6, 0.6, 0.62, 1.0], 0.8, 0.35)),
        ("Lettrage", pbr([0.8, 0.52, 0.06, 1.0], 0.0, 0.6)),
        ("Chrome", pbr([0.78, 0.79, 0.81, 1.0], 0.55, 0.22)),
    ];
    for (nom, mat) in materiaux {
        b.add_material(json!({ "name": nom, "pbrMetallicRoughness": mat }));
    }
    b.add_material(json!({
        "name": "Neon",
        "emissiveFactor": [0.15, 0.95, 1.0],
        "pbrMetallicRoughness": pbr([0.3, 1.0, 1.0, 1.0], 0.0, 0.4)
    }));
    b.add_material(json!({
        "name": "Jet",
        "emissiveFactor": [0.2, 0.55, 1.0],
        "pbrMetallicRoughness": pbr([0.35, 0.65, 1.0, 1.0], 0.0, 0.4)
    }));
    b.add_material(json!({
        "name": "FeuStop",
        "emissiveFactor": [0.9, 0.02, 0.02],
        "pbrMetallicRoughness": pbr([0.5, 0.0, 0.0, 1.0], 0.0, 0.3)
    }));

    // Carrosserie : corps, suspension (fixe), aileron, échappement, décalés dans le repère du centre de masse.
    let mut aileron = WingParts::default();
    wings::build(AILERON, &mut aileron);
    let mut echappement = ExhaustParts::default();
    rims::build_exhaust(ECHAPPEMENT, &mut echappement);
    let dy = DECALAGE_Y;
    let avec_uv = PrimOpts { with_uv: true, uv_dy: dy, ..Default::default() };
    let sans_uv = PrimOpts::default();
    let mut prims = Vec::new();
    let peintes = [(&base.main, "Peinture"), (&aileron.w, "Peinture")];
    for (part, m) in peintes {
        let mi = b.mat(m)?;
        prims.push(b.primitive(&decale_y(part, dy), mi, avec_uv));
    }
    let autres = [
        (&base.black, "Noir"),
        (&base.frame, "Carbone"),
        (&base.helmet, "Casque"),
        (&base.visor, "Visiere"),
        (&base.susp, "Carbone"),
        (&aileron.f, "Carbone"),
        (&aileron.light, "FeuStop"),
        (&echappement.metal, "Acier"),
        (&echappement.black, "Noir"),
        (&echappement.glow, "Jet"),
    ];
    for (part, m) in autres {
        if part.count() > 0 {
            let mi = b.mat(m)?;
            prims.push(b.primitive(&decale_y(part, dy), mi, sans_uv));
        }
    }
    b.add_mesh("Carrosserie", prims);

    // Roues : pneu + jante, autour de l'origine (centre de la roue), axe de rotation x
    let mut jante = RimParts::default();
    rims::build_rim(JANTE, &mut jante);
    let mut pneu_part = Part::new();
    pneu(&mut pneu_part);
    for (i, (x, z)) in ROUES.into_iter().enumerate() {
        let gauche = x < 0.0;
        let m = |p: &Part| if gauche { miroir_x(p) } else { p.clone() };
        let liste = [
            (m(&pneu_part), "Pneu"),
            (m(&jante.rim), "Jante"),
            (m(&jante.metal), "Acier"),
            (m(&jante.text), "Lettrage"),
            (m(&jante.chrome), "Chrome"),
            (m(&jante.glow), "Neon"),
        ];
        let mut prims = Vec::new();
        for (part, mat) in &liste {
            if part.count() > 0 {
                let mi = b.mat(mat)?;
                prims.push(b.primitive(part, mi, sans_uv));
            }
        }
        b.add_mesh(&format!("Roue{i}"), prims);
        let nodes = b.arr("nodes");
        let dernier = nodes.last_mut().context("nœud de roue")?;
        dernier["translation"] = json!([x as f32, ROUE_Y as f32, z as f32]);
    }

    // Finitions : taille du buffer, fichier
    if b.arr("nodes").len() != 5 {
        bail!("la voiture Godot doit avoir 5 nœuds");
    }
    let taille = b.doc.bin.len();
    b.doc.json["buffers"][0]["byteLength"] = json!(taille);
    let octets = glb::write(&b.doc.json, &b.doc.bin);
    if let Some(dir) = out_glb.parent() {
        std::fs::create_dir_all(dir).with_context(|| format!("création de {}", dir.display()))?;
    }
    std::fs::write(out_glb, octets).with_context(|| format!("écriture de {}", out_glb.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use std::path::PathBuf;

    fn tmp(nom: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("goofy-models-godot-{nom}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    fn noeud<'a>(j: &'a Value, nom: &str) -> &'a Value {
        j["nodes"].as_array().unwrap().iter().find(|n| n["name"] == nom).unwrap_or_else(|| panic!("nœud {nom} absent"))
    }

    #[test]
    fn glb_relisible_avec_les_cinq_noeuds() {
        let dir = tmp("noeuds");
        // un dossier assets vide : rien n'est lu dans assets/ (et encore moins hors de assets/)
        let assets = dir.join("assets-vide");
        std::fs::create_dir_all(&assets).unwrap();
        let sortie = dir.join("voiture.glb");
        build_car_godot(&assets, &sortie).unwrap();
        let g = glb::read(&std::fs::read(&sortie).unwrap()).unwrap();

        let scene: Vec<&str> =
            g.json["scenes"][0]["nodes"].as_array().unwrap().iter().map(|i| g.json["nodes"][i.as_u64().unwrap() as usize]["name"].as_str().unwrap()).collect();
        assert_eq!(scene, ["Carrosserie", "Roue0", "Roue1", "Roue2", "Roue3"]);
        assert!(noeud(&g.json, "Carrosserie").get("translation").is_none());
        let attendu = [[0.627909, 1.3478], [-0.627909, 1.3478], [0.720832, -1.52686], [-0.720832, -1.52686]];
        for (i, [x, z]) in attendu.iter().enumerate() {
            let t = noeud(&g.json, &format!("Roue{i}"))["translation"].as_array().unwrap().clone();
            assert!((t[0].as_f64().unwrap() - x).abs() < 1e-5);
            assert!((t[1].as_f64().unwrap() - 0.15).abs() < 1e-5);
            assert!((t[2].as_f64().unwrap() - z).abs() < 1e-5);
            // le pneu : rayon = rayon de roue de Strox, centré sur l'origine du nœud
            let mesh = &g.json["meshes"][noeud(&g.json, &format!("Roue{i}"))["mesh"].as_u64().unwrap() as usize];
            let acc = mesh["primitives"][0]["attributes"]["POSITION"].as_u64().unwrap() as usize;
            let a = &g.json["accessors"][acc];
            let (mn, mx) = (a["min"].as_array().unwrap(), a["max"].as_array().unwrap());
            assert!((mx[1].as_f64().unwrap() - 0.331).abs() < 1e-4 && (mn[1].as_f64().unwrap() + 0.331).abs() < 1e-4);
            assert!(mx[0].as_f64().unwrap().abs() < 0.1725 && mn[0].as_f64().unwrap().abs() < 0.1725 && mx[0].as_f64().unwrap() > 0.17);
        }
        // la voiture n'a aucune donnée du jeu : pas de Draco, pas de morph targets, uniquement des matériaux à nous
        let texte = g.json.to_string();
        assert!(!texte.contains("Draco") && !texte.contains("targets") && !texte.contains("Wheel0"));

        // la sortie ne dépend pas du dossier assets
        let sortie2 = dir.join("voiture2.glb");
        build_car_godot(&dir.join("inexistant"), &sortie2).unwrap();
        assert!(std::fs::read(&sortie).unwrap() == std::fs::read(&sortie2).unwrap());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Le pneu est fermé et ses triangles regardent vers l'extérieur (volume signé positif).
    #[test]
    fn pneu_oriente_vers_l_exterieur() {
        let mut p = Part::new();
        pneu(&mut p);
        let mut volume = 0.0;
        for t in p.idx.chunks_exact(3) {
            let s = |i: usize| [p.pos[i * 3], p.pos[i * 3 + 1], p.pos[i * 3 + 2]];
            volume += dot(s(t[0]), cross(s(t[1]), s(t[2]))) / 6.0;
        }
        assert!(volume > 0.0, "volume signé {volume}");
        let m = miroir_x(&p);
        let mut vm = 0.0;
        for t in m.idx.chunks_exact(3) {
            let s = |i: usize| [m.pos[i * 3], m.pos[i * 3 + 1], m.pos[i * 3 + 2]];
            vm += dot(s(t[0]), cross(s(t[1]), s(t[2]))) / 6.0;
        }
        assert!(vm > 0.0, "volume signé du miroir {vm}");
    }
}
