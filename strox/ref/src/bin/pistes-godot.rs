//! Convertit les pistes du mod en fichiers de piste de Godot : `godot/assets/pistes/<cle>.piste` (types de pièce
//! avec leur maillage de collision, pièces posées, sol ; pas de montagne) et copie le modèle d'affichage du
//! circuit dans `godot/assets/circuits/<cle>/<cle>.glb`. Format : `strox_course::fichier`.
//!
//! Usage : `pistes-godot [--piste <cle>|tous] [--sortie <dossier godot/assets>]`.
//! Les pistes qui posent des pièces standard de PolyTrack (Killer Loop) sont refusées tant que `goofy-pieces`
//! n'est pas branchée dans `pistes_mod::type_standard` ; avec `tous`, elles sont signalées et sautées.

use std::{
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

use anyhow::{Context, Result, bail};
use strox_ref::pistes::pistes_mod;
use strox_physics::fichier;

const AIDE: &str = "usage : pistes-godot [--piste <cle>|tous] [--sortie <dossier>]\n  cle : killer_loop, monaco, montbeliard, spa, forest, strasbourg, dijon, coaster\n  sortie : godot/assets par défaut";

fn convertir(racine: &Path, sortie: &Path, cle: &str) -> Result<()> {
    let piste = pistes_mod::convertir(racine, cle)?;
    let octets = fichier::ecrire(&piste);

    let dossier = sortie.join("pistes");
    fs::create_dir_all(&dossier).with_context(|| format!("création de {}", dossier.display()))?;
    let chemin = dossier.join(format!("{cle}.piste"));
    fs::write(&chemin, &octets).with_context(|| format!("écriture de {}", chemin.display()))?;
    // relecture : ce qu'on vient d'écrire doit se relire à l'identique
    let relu = fichier::lire(&fs::read(&chemin)?).map_err(anyhow::Error::msg)?;
    if relu != piste {
        bail!("{} : la relecture du fichier diffère de la piste écrite", chemin.display());
    }

    // le modèle d'affichage du circuit
    let source = racine.join("assets/tracks").join(cle).join(format!("{cle}.glb"));
    let destination = sortie.join("circuits").join(cle).join(format!("{cle}.glb"));
    if source.is_file() {
        fs::create_dir_all(destination.parent().unwrap())?;
        fs::copy(&source, &destination).with_context(|| format!("copie de {}", source.display()))?;
    }

    let triangles: usize = piste.types.iter().map(|t| t.triangles.len()).sum();
    println!(
        "{cle} : {} types, {triangles} triangles, {} pièces, {:.2} Mo ({})",
        piste.types.len(),
        piste.pieces.len(),
        octets.len() as f64 / 1_048_576.0,
        chemin.display()
    );
    Ok(())
}

fn executer() -> Result<bool> {
    let racine = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut sortie = racine.join("godot/assets");
    let mut piste = "tous".to_string();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut valeur = || args.next().with_context(|| format!("{a} attend une valeur"));
        match a.as_str() {
            "--piste" => piste = valeur()?,
            "--sortie" => sortie = PathBuf::from(valeur()?),
            "-h" | "--help" => {
                println!("{AIDE}");
                return Ok(true);
            }
            _ => bail!("option inconnue : {a}\n{AIDE}"),
        }
    }

    if piste != "tous" {
        convertir(&racine, &sortie, &piste)?;
        return Ok(true);
    }
    let mut tout_va_bien = true;
    for cle in pistes_mod::cles_des_pistes() {
        if let Err(e) = convertir(&racine, &sortie, cle) {
            let message = format!("{e:#}");
            if message.contains("pièce standard") {
                // refus attendu : les pièces standard ne sont pas encore refaites
                println!("{cle} : sautée ({message})");
            } else {
                eprintln!("{cle} : {message}");
                tout_va_bien = false;
            }
        }
    }
    Ok(tout_va_bien)
}

fn main() -> ExitCode {
    match executer() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("erreur : {e:#}");
            ExitCode::FAILURE
        }
    }
}
