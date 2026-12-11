//! Pilote automatique sur Strox : conduit Strox (natif) en boucle fermée sur chaque circuit du mod.
//! Voir « Pilote sur Strox » dans le README du crate.

use std::{path::Path, process::ExitCode};

use anyhow::{Context, Result, bail};
use strox_ref::{
    Commandes, pilote::ligne_de_course, pilote_strox::{Fin, Reglages, conduire_strox_avec, moteur_pour_piste}, pistes,
    scenarios::{self, Scenario},
};

/// Les circuits du mod. Killer Loop (pièces d'origine) est le dernier : les pièces du mod doivent être enregistrées
/// dans polysim avant tout autre usage de ses assets.
const CIRCUITS: [&str; 8] = ["coaster", "dijon", "forest", "monaco", "montbeliard", "spa", "strasbourg", "killer_loop"];

const AIDE: &str = "Usage : pilote-strox --piste <nom|tous> [--duree <s>] [--sortie <dossier>]
  --piste   un circuit (killer_loop, coaster, dijon, forest, monaco, montbeliard, spa, strasbourg) ou « tous »
  --duree   durée maximale par circuit, en secondes (défaut 600)
  --sortie  dossier des fichiers .cmd (défaut target/pilote-strox)";

fn main() -> ExitCode {
    match executer() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(2),
        Err(e) => {
            eprintln!("erreur : {e:#}");
            ExitCode::FAILURE
        }
    }
}

fn executer() -> Result<bool> {
    let racine = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).context("racine du dépôt")?.to_path_buf();
    let (mut piste, mut duree) = ("tous".to_string(), 600.0f64);
    let mut sortie = racine.join("target/pilote-strox");
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut valeur = || args.next().with_context(|| format!("{a} attend une valeur"));
        match a.as_str() {
            "--piste" => piste = valeur()?,
            "--duree" => duree = valeur()?.parse().context("--duree : nombre attendu")?,
            "--sortie" => sortie = valeur()?.into(),
            "-h" | "--help" => {
                println!("{AIDE}");
                return Ok(true);
            }
            _ => bail!("option inconnue : {a}\n{AIDE}"),
        }
    }
    let noms: Vec<&str> = if piste == "tous" {
        CIRCUITS.to_vec()
    } else {
        vec![CIRCUITS.iter().copied().find(|c| *c == piste).with_context(|| format!("circuit inconnu : {piste}\n{AIDE}"))?]
    };
    std::fs::create_dir_all(&sortie)?;
    println!("{:<12} {:>8} {:<34} {}", "circuit", "points", "résultat", "commandes");
    let mut tous_finis = true;
    for nom in noms {
        let p = pistes::depuis_fichier(&racine, nom)?;
        let ligne = ligne_de_course(&p.code).with_context(|| format!("ligne de course de {nom}"))?;
        if std::env::var_os("GOOFY_PILOTE_TRACE").is_some() {
            for (n, &j) in ligne.jalons.iter().enumerate() {
                eprintln!("jalon {n} : indice {j} point {:?}", ligne.points[j]);
            }
            if let Ok(plage) = std::env::var("GOOFY_LIGNE") {
                if let Some((a, b)) = plage.split_once('-') {
                    let (a, b): (usize, usize) = (a.parse().unwrap_or(0), b.parse().unwrap_or(0));
                    for i in a..=b.min(ligne.points.len() - 1) {
                        eprintln!("ligne {i} : {:?} v_max {:.1} km/h", ligne.points[i], ligne.vitesse[i] * 3.6);
                    }
                }
            }
        }
        let mut moteur = moteur_pour_piste(&p.code)?;
        let voiture = moteur.voiture_mut(0).context("voiture absente")?;
        let r = conduire_strox_avec(voiture, &ligne, duree, &Reglages::pour_piste(nom));
        let resultat = match r.fin {
            Fin::Arrivee => {
                let pas = r.arrivee_pas.unwrap_or(0);
                format!("ARRIVÉE pas {pas} ({:.3} s)", f64::from(pas) / 1000.0)
            }
            f => format!(
                "ÉCHEC {} pas {} ({:.0} ; {:.1} ; {:.0}) ligne {}/{}",
                f.texte(), r.commandes.len(), r.position[0], r.position[1], r.position[2], r.indice_ligne, ligne.points.len()
            ),
        };
        tous_finis &= r.fin == Fin::Arrivee;
        // .cmd au format de pilote.cmd (un segment par changement de commande)
        let conv = |c: &strox::Commandes| Commandes { up: c.haut, right: c.droite, down: c.bas, left: c.gauche, reset: c.reset };
        let mut segments: Vec<(u32, Commandes)> = Vec::new();
        for (k, c) in r.commandes.iter().enumerate() {
            let c = conv(c);
            if segments.last().is_none_or(|(_, d)| *d != c) {
                segments.push((k as u32, c));
            }
        }
        let sc = Scenario { nom: "pilote", segments, duree: r.commandes.len() as u32 };
        let chemin = sortie.join(format!("{nom}.cmd"));
        scenarios::ecrire_cmd(&chemin, &sc, &format!("pilote Strox, {nom} : {resultat}"))?;
        println!("{:<12} {:>3}/{:<4} {:<34} {}", nom, r.points_franchis, r.points_total, resultat, chemin.display());
    }
    Ok(tous_finis)
}
