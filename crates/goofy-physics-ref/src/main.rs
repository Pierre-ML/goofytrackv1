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
                         [--regenerer-pilote] [--duree-pilote <s>]
  --scenario  un scénario, « pilote » (tour conduit par le pilote automatique) ou « tous » (défaut : tous)
  --regenerer-pilote  refait courses/<piste>/pilote.cmd même s'il existe
  --duree-pilote      durée maximale du tour du pilote, en secondes (défaut 400)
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
    let (mut regenerer, mut duree_pilote) = (false, scenarios::DUREE_PILOTE_DEFAUT);
    let mut wasm = racine.join("game/base/goofytrack_physics.wasm");
    let mut sortie = Path::new(env!("CARGO_MANIFEST_DIR")).join("courses");
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut valeur = || args.next().with_context(|| format!("{a} attend une valeur"));
        match a.as_str() {
            "--scenario" => scenario = valeur()?,
            "--piste" => piste = valeur()?,
            "--regenerer-pilote" => regenerer = true,
            "--duree-pilote" => duree_pilote = valeur()?.parse().context("--duree-pilote : nombre attendu")?,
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
    let choisis = scenarios::selection(&scenario, &piste, &wasm, &sortie, regenerer, duree_pilote)?;

    let dossier = sortie.join(&piste.nom);
    fs::create_dir_all(&dossier)?;
    let mut resume = format!("Piste : {} ; wasm : {}\n\n", piste.nom, wasm.display());
    for sc in &choisis {
        // une instance neuve du wasm par scénario : chaque course repart du même état initial
        let mut banc = Banc::nouveau(&wasm, &piste.code)?;
        let mut course = Course::nouvelle(sc.nom);
        let (mut franchis, mut arrivee_ms) = (0u16, None);
        for k in 0..sc.duree {
            let cmd = sc.commandes_au_pas(k);
            let etat = banc.pas(cmd)?;
            franchis = etat.next_checkpoint_index;
            arrivee_ms = arrivee_ms.or(etat.finish_frames);
            course.ajouter(k, cmd, etat);
        }
        fs::write(dossier.join(format!("{}.csv", sc.nom)), course.csv())?;
        let mut r = course.resume();
        if sc.nom == "pilote" {
            let fin = arrivee_ms.map_or("pas d'arrivée".to_string(), |ms| format!("arrivée en {:.3} s", ms as f64 / 1000.0));
            r.push_str(&format!("  tour : {franchis} points de passage franchis, {fin}
"));
        }
        print!("{r}");
        resume.push_str(&r);
    }
    // un résumé partiel (un seul scénario) ne remplace pas le résumé complet
    let nom_resume = if scenario == "tous" { "resume.txt".to_string() } else { format!("resume_{scenario}.txt") };
    fs::write(dossier.join(nom_resume), resume)?;
    println!("\nCourses écrites dans {}", dossier.display());
    Ok(())
}
