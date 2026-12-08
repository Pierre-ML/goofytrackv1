//! Produit les courses de référence du moteur physique d'origine (voir README.md du crate).

use std::{
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

use anyhow::{Context, Result, bail};
use goofy_physics_ref::{Banc, analyse::Course, pistes, scenarios};

fn racine() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

const AIDE: &str = "Usage : goofy-physics-ref [--scenario <nom|tous>] [--piste <plate|nom|fichier.track>]
                         [--wasm <chemin>] [--sortie <dossier>] [--taille <dalles>]
  --scenario  un scénario ou « tous » (défaut : tous)
  --piste     « plate » (défaut), un nom de assets/tracks ou game/base/tracks/official, ou un .track
  --wasm      défaut : game/base/goofytrack_physics.wasm (racine du dépôt)
  --sortie    défaut : crates/goofy-physics-ref/courses
  --taille    côté de la piste plate en dalles de 20 m (défaut 100 = 2 km)";

fn main() -> ExitCode {
    match executer() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erreur : {e:#}");
            ExitCode::FAILURE
        }
    }
}

fn executer() -> Result<()> {
    let racine = racine();
    let (mut scenario, mut piste, mut taille) = ("tous".to_string(), "plate".to_string(), 100u32);
    let mut wasm = racine.join("game/base/goofytrack_physics.wasm");
    let mut sortie = Path::new(env!("CARGO_MANIFEST_DIR")).join("courses");
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut valeur = || args.next().with_context(|| format!("{a} attend une valeur"));
        match a.as_str() {
            "--scenario" => scenario = valeur()?,
            "--piste" => piste = valeur()?,
            "--wasm" => wasm = PathBuf::from(valeur()?),
            "--sortie" => sortie = PathBuf::from(valeur()?),
            "--taille" => taille = valeur()?.parse().context("--taille : entier attendu")?,
            "-h" | "--help" => {
                println!("{AIDE}");
                return Ok(());
            }
            _ => bail!("option inconnue : {a}\n{AIDE}"),
        }
    }

    let piste = if piste == "plate" { pistes::plate(taille)? } else { pistes::depuis_fichier(&racine, &piste)? };
    let tous = scenarios::tous();
    let choisis: Vec<_> = if scenario == "tous" {
        tous.iter().collect()
    } else {
        let s: Vec<_> = tous.iter().filter(|s| s.nom == scenario).collect();
        if s.is_empty() {
            bail!("scénario inconnu : {scenario} (disponibles : {})", scenarios::noms().join(", "));
        }
        s
    };

    let dossier = sortie.join(&piste.nom);
    fs::create_dir_all(&dossier)?;
    let mut resume = format!("Piste : {} ; wasm : {}\n\n", piste.nom, wasm.display());
    for sc in choisis {
        // une instance neuve du wasm par scénario : chaque course repart du même état initial
        let mut banc = Banc::nouveau(&wasm, &piste.code)?;
        let mut course = Course::nouvelle(sc.nom);
        for k in 0..sc.duree {
            let cmd = sc.commandes_au_pas(k);
            let etat = banc.pas(cmd)?;
            course.ajouter(k, cmd, etat);
        }
        fs::write(dossier.join(format!("{}.csv", sc.nom)), course.csv())?;
        let r = course.resume();
        print!("{r}");
        resume.push_str(&r);
    }
    // un résumé partiel (un seul scénario) ne remplace pas le résumé complet
    let nom_resume = if scenario == "tous" { "resume.txt".to_string() } else { format!("resume_{scenario}.txt") };
    fs::write(dossier.join(nom_resume), resume)?;
    println!("\nCourses écrites dans {}", dossier.display());
    Ok(())
}
