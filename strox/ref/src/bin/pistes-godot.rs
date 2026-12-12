//! Convertit les pistes en fichiers de piste de Godot : `godot/assets/pistes/<cle>.piste` (types de pièce avec leur
//! maillage de collision, pièces posées, sol, environnement du terrain ; pas de montagne). Pour les circuits du mod,
//! copie aussi le modèle d'affichage dans `godot/assets/circuits/<cle>/<cle>.glb`. Format : `strox_course::fichier`.
//!
//! Usage : `pistes-godot [--piste <cle>|officielles|tous] [--sortie <dossier godot/assets>]`.
//! Les pistes officielles de PolyTrack (`summer1` à `desert5`) ne gardent que le placement des pièces ; toutes leurs
//! pièces viennent de `goofy-pieces`. Une piste dont une pièce manque encore n'est pas écrite : les identifiants
//! manquants sont affichés (avec `officielles` ou `tous`, la conversion continue ; avec une clé, c'est une erreur).

use std::{
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

use anyhow::{Context, Result, bail};
use strox_ref::pistes::pistes_mod;
use strox_physics::fichier::{self, PisteFichier};

const AIDE: &str = "usage : pistes-godot [--piste <cle>|officielles|tous] [--sortie <dossier>]\n  cle : killer_loop, monaco, montbeliard, spa, forest, strasbourg, dijon, coaster, summer1 à summer7, winter1 à winter5, desert1 à desert5\n  officielles : les 17 pistes officielles ; tous : les circuits du mod puis les officielles\n  sortie : godot/assets par défaut";

/// Écrit `<sortie>/pistes/<cle>.piste`, le relit pour vérifier, et affiche une ligne de bilan.
fn ecrire(sortie: &Path, cle: &str, piste: &PisteFichier) -> Result<PathBuf> {
    let octets = fichier::ecrire(piste);
    let dossier = sortie.join("pistes");
    fs::create_dir_all(&dossier).with_context(|| format!("création de {}", dossier.display()))?;
    let chemin = dossier.join(format!("{cle}.piste"));
    fs::write(&chemin, &octets).with_context(|| format!("écriture de {}", chemin.display()))?;
    // relecture : ce qu'on vient d'écrire doit se relire à l'identique
    let relu = fichier::lire(&fs::read(&chemin)?).map_err(anyhow::Error::msg)?;
    if &relu != piste {
        bail!("{} : la relecture du fichier diffère de la piste écrite", chemin.display());
    }
    let triangles: usize = piste.types.iter().map(|t| t.triangles.len()).sum();
    let avec_sable = piste.types.iter().filter(|t| t.sable.is_some()).count();
    println!(
        "{cle} : {} types ({avec_sable} avec sable), {triangles} triangles, {} pièces, {:.2} Mo ({})",
        piste.types.len(),
        piste.pieces.len(),
        octets.len() as f64 / 1_048_576.0,
        chemin.display()
    );
    Ok(chemin)
}

fn convertir(racine: &Path, sortie: &Path, cle: &str) -> Result<()> {
    let piste = pistes_mod::convertir(racine, cle)?;
    ecrire(sortie, cle, &piste)?;
    // le modèle d'affichage du circuit
    let source = racine.join("assets/tracks").join(cle).join(format!("{cle}.glb"));
    let destination = sortie.join("circuits").join(cle).join(format!("{cle}.glb"));
    if source.is_file() {
        fs::create_dir_all(destination.parent().unwrap())?;
        fs::copy(&source, &destination).with_context(|| format!("copie de {}", source.display()))?;
    }
    Ok(())
}

/// Convertit une piste officielle. `Ok(false)` : refusée, des pièces manquent encore (affichées).
fn convertir_officielle(racine: &Path, sortie: &Path, cle: &str) -> Result<bool> {
    match pistes_mod::convertir_officielle(racine, cle)? {
        Ok(piste) => {
            ecrire(sortie, cle, &piste)?;
            Ok(true)
        }
        Err(manquantes) => {
            // un ancien fichier ne doit pas survivre à un refus
            let _ = fs::remove_file(sortie.join("pistes").join(format!("{cle}.piste")));
            let ids: Vec<String> = manquantes.iter().map(u32::to_string).collect();
            println!("{cle} : non écrite, pièces manquantes dans goofy-pieces : {}", ids.join(", "));
            Ok(false)
        }
    }
}

fn officielles(racine: &Path, sortie: &Path) -> Result<bool> {
    let (mut ecrites, mut total) = (0, 0);
    let mut tout_va_bien = true;
    for (cle, _, _) in pistes_mod::pistes_officielles() {
        total += 1;
        match convertir_officielle(racine, sortie, &cle) {
            Ok(true) => ecrites += 1,
            Ok(false) => {}
            Err(e) => {
                eprintln!("{cle} : {e:#}");
                tout_va_bien = false;
            }
        }
    }
    println!("pistes officielles : {ecrites} écrites sur {total}");
    Ok(tout_va_bien)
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
            // `pistes-godot officielles` : la clé sans l'option
            "officielles" | "tous" => piste = a.clone(),
            "-h" | "--help" => {
                println!("{AIDE}");
                return Ok(true);
            }
            _ => bail!("option inconnue : {a}\n{AIDE}"),
        }
    }

    if piste == "officielles" {
        return officielles(&racine, &sortie);
    }
    if piste != "tous" {
        if pistes_mod::pistes_officielles().iter().any(|(c, _, _)| *c == piste) {
            if !convertir_officielle(&racine, &sortie, &piste)? {
                bail!("{piste} : pièces manquantes");
            }
        } else {
            convertir(&racine, &sortie, &piste)?;
        }
        return Ok(true);
    }
    let mut tout_va_bien = true;
    for cle in pistes_mod::cles_des_pistes() {
        if let Err(e) = convertir(&racine, &sortie, cle) {
            let message = format!("{e:#}");
            if message.contains("pièce standard") {
                // refus attendu : une pièce standard n'est pas encore refaite
                println!("{cle} : sautée ({message})");
            } else {
                eprintln!("{cle} : {message}");
                tout_va_bien = false;
            }
        }
    }
    Ok(officielles(&racine, &sortie)? && tout_va_bien)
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
