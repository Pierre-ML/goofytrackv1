//! Outils de fabrication des assets du mod GoofyTrack (ports en Rust des outils Node `make_*.js`).

pub mod bin_format;
pub mod calibra;
pub mod engine_sound;
pub mod icns;
pub mod js;
pub mod laguna;
pub mod livery_map;
pub mod simplify;

use anyhow::{bail, Result};
use std::path::{Path, PathBuf};

/// La racine du dépôt : le premier dossier au-dessus (ou égal) au dossier courant dont le Cargo.toml est celui du
/// workspace ; à défaut, deux niveaux au-dessus de ce crate.
pub fn repo_root() -> PathBuf {
    let mut dir = std::env::current_dir().ok();
    while let Some(d) = dir {
        if let Ok(t) = std::fs::read_to_string(d.join("Cargo.toml")) {
            if t.contains("[workspace]") {
                return d;
            }
        }
        dir = d.parent().map(Path::to_path_buf);
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

const USAGE: &str = "Usage: goofy-assets <commande> [--out <dossier>]
  calibra <modèle.obj> [calibra.bin]   l'OBJ de la Calibra -> assets/models/calibra.bin
  laguna <modèle.obj> [laguna.bin]     l'OBJ de la Laguna -> assets/models/laguna.bin
  engine-sound [nom...]                les sons de moteur -> assets/audio/engine_<nom>.wav (mp4_7a r26 laguna calibra)
  livery-map [dossier]                 les cartes de livrée -> docs/images/livery_map_*.svg
  icns                                 assets/images/goofytrack_icon.ico -> .icns
  godot-car                            la voiture pour Godot -> godot/assets/voiture/voiture.glb";

pub fn run(args: Vec<String>) -> Result<()> {
    let mut pos = Vec::new();
    let mut out: Option<PathBuf> = None;
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        if a == "--out" {
            match it.next() {
                Some(d) => out = Some(PathBuf::from(d)),
                None => bail!("--out demande un dossier\n{USAGE}"),
            }
        } else {
            pos.push(a);
        }
    }
    if pos.is_empty() {
        bail!("{USAGE}");
    }
    let root = repo_root();
    let cmd = pos.remove(0);
    match cmd.as_str() {
        "calibra" | "laguna" => {
            let Some(obj) = pos.first() else {
                eprintln!("Usage: goofy-assets {cmd} <model.obj> [{cmd}.bin]");
                std::process::exit(1);
            };
            let dest = match pos.get(1) {
                Some(p) => PathBuf::from(p),
                None => out.unwrap_or_else(|| root.join("assets/models")).join(format!("{cmd}.bin")),
            };
            if cmd == "calibra" {
                calibra::run(Path::new(obj), &dest)
            } else {
                laguna::run(Path::new(obj), &dest)
            }
        }
        "engine-sound" => engine_sound::run(&pos, &out.unwrap_or_else(|| root.join("assets/audio"))),
        "livery-map" => {
            let dir = pos.first().map(PathBuf::from).or(out).unwrap_or_else(|| root.join("docs/images"));
            livery_map::run(&root, &dir)
        }
        "icns" => {
            let dir = out.unwrap_or_else(|| root.join("assets/images"));
            icns::make(&root.join("assets/images/goofytrack_icon.ico"), &dir.join("goofytrack_icon.icns"))
        }
        "godot-car" => {
            let dir = out.unwrap_or_else(|| root.join("godot/assets/voiture"));
            goofy_models::build_car_godot(&root.join("assets"), &dir.join("voiture.glb"))
        }
        _ => bail!("commande inconnue : {cmd}\n{USAGE}"),
    }
}
