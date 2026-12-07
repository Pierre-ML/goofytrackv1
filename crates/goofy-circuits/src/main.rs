//! `goofy-circuits <command> ...` : les outils de circuits (port des scripts Node de l'ancien `sources/tools/`).

use anyhow::{bail, Result};
use goofy_circuits::{circuit, circuits, forest, heights, monaco, osm, paths::Dirs, stunt};
use std::path::PathBuf;

const USAGE: &str = "Usage : goofy-circuits <commande> [options]

Commandes :
  circuit <circuit> [--points]     construit la piste (modele, donnees) ; --points n'ecrit que les points du tour
  monaco                           construit Monaco
  stunt [--check]                  construit le circuit de cascades ; --check verifie sans ecrire
  forest [--svg <fichier>] [--pieces]   dessin de la foret (cartes et pieces)
  osm <circuit> [map.json] [--save <fichier>]   reduit une extraction OpenStreetMap (telechargee sans map.json)
  heights <circuit> [marge] [pas]  telecharge les hauteurs (EU-DEM) du tour et du terrain autour

Option commune : --out <dossier>  racine des sorties (maps/, tracks/<circuit>/) ; par defaut assets/.";

fn main() {
    if let Err(e) = run() {
        eprintln!("{e:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut out: Option<PathBuf> = None;
    if let Some(i) = args.iter().position(|a| a == "--out") {
        if i + 1 >= args.len() {
            bail!("--out demande un dossier\n\n{USAGE}");
        }
        out = Some(PathBuf::from(args.remove(i + 1)));
        args.remove(i);
    }
    let dirs = match out {
        Some(o) => Dirs::with_out(o),
        None => Dirs::repo(),
    };
    let take_flag = |args: &mut Vec<String>, flag: &str| -> bool {
        match args.iter().position(|a| a == flag) {
            Some(i) => {
                args.remove(i);
                true
            }
            None => false,
        }
    };
    let take_value = |args: &mut Vec<String>, flag: &str| -> Result<Option<String>> {
        match args.iter().position(|a| a == flag) {
            Some(i) if i + 1 < args.len() => {
                let v = args.remove(i + 1);
                args.remove(i);
                Ok(Some(v))
            }
            Some(_) => bail!("{flag} demande une valeur"),
            None => Ok(None),
        }
    };
    if args.is_empty() {
        bail!("{USAGE}");
    }
    let command = args.remove(0);
    match command.as_str() {
        "circuit" => {
            let points = take_flag(&mut args, "--points");
            match args.first() {
                Some(key) => circuit::run(key, &dirs, points),
                None => bail!("circuit : quel circuit ? ({})\n\n{USAGE}", circuits::keys().join(", ")),
            }
        }
        "monaco" => monaco::run(&dirs),
        "stunt" => stunt::run(&dirs, take_flag(&mut args, "--check")),
        "forest" => {
            let pieces = take_flag(&mut args, "--pieces");
            let svg = take_value(&mut args, "--svg")?;
            forest::run(&dirs, &forest::Options { svg, pieces })
        }
        "osm" => {
            let save = take_value(&mut args, "--save")?.map(PathBuf::from);
            match args.first() {
                Some(key) => osm::run(key, args.get(1).map(std::path::Path::new), save.as_deref(), &dirs),
                None => bail!("{USAGE}"),
            }
        }
        "heights" => match args.first() {
            Some(key) => heights::run(key, args.get(1).and_then(|v| v.parse().ok()), args.get(2).and_then(|v| v.parse().ok()), &dirs),
            None => bail!("{USAGE}"),
        },
        "-h" | "--help" | "help" => {
            println!("{USAGE}");
            Ok(())
        }
        other => bail!("Commande inconnue : {other}\n\n{USAGE}"),
    }
}
