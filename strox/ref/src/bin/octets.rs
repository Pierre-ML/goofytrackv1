//! Compare les 227 octets de l'état, pas à pas : moteur d'origine (wasm sous polysim) contre `strox-wasm`
//! en natif (le code de `strox_physics.wasm`). Voir le README du crate.

use std::{
    path::{Path, PathBuf},
    process::ExitCode,
};

use anyhow::{Context, Result, bail};
use strox_ref::{
    Commandes,
    octets::comparer,
    pistes,
    scenarios::{self, Scenario},
};

const AIDE: &str = "Usage : octets [--piste <plate|nom|fichier.track>] [--scenario <nom|tous|pilote>] [--pas-max <n>]
              [--wasm <chemin>] [--sortie <dossier>] [--taille <dalles>] [--regenerer-pilote] [--duree-pilote <s>]
  --piste      « plate » (défaut, 100 dalles), un nom de assets/tracks ou game/base/tracks/official, ou un .track
  --scenario   un scénario, « pilote » (tour du pilote automatique) ou « tous » (défaut)
  --pas-max    arrête chaque course après n pas (défaut : toute la course)
Avec « pilote », ajoute « reapparition » : le tour du pilote jusqu'au premier point de passage franchi par
l'original, plus 1 pas, puis reset pendant 1 pas, puis 500 pas sans commande.";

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

/// Le tour du pilote coupé un pas après le premier point de passage de l'original, puis un reset.
fn reapparition(pilote: &Scenario, pas_passage: u32) -> Scenario {
    let reset = pas_passage + 2;
    let mut segments: Vec<(u32, Commandes)> = pilote.segments.iter().copied().filter(|(p, _)| *p < reset).collect();
    let rien = Commandes { up: false, right: false, down: false, left: false, reset: false };
    segments.push((reset, Commandes { reset: true, ..rien }));
    segments.push((reset + 1, rien));
    Scenario { nom: "reapparition", segments, duree: reset + 500 }
}

fn executer() -> Result<bool> {
    let racine = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (mut scenario, mut piste, mut taille, mut pas_max) = ("tous".to_string(), "plate".to_string(), 100u32, 0u32);
    let (mut regenerer, mut duree_pilote) = (false, scenarios::DUREE_PILOTE_DEFAUT);
    let mut wasm = racine.join("game/base/goofytrack_physics.wasm");
    let mut sortie = Path::new(env!("CARGO_MANIFEST_DIR")).join("courses");
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut valeur = || args.next().with_context(|| format!("{a} attend une valeur"));
        match a.as_str() {
            "--scenario" => scenario = valeur()?,
            "--piste" => piste = valeur()?,
            "--pas-max" => pas_max = valeur()?.parse().context("--pas-max : entier attendu")?,
            "--regenerer-pilote" => regenerer = true,
            "--duree-pilote" => duree_pilote = valeur()?.parse().context("--duree-pilote : nombre attendu")?,
            "--wasm" => wasm = PathBuf::from(valeur()?),
            "--sortie" => sortie = PathBuf::from(valeur()?),
            "--taille" => taille = valeur()?.parse().context("--taille : entier attendu")?,
            "-h" | "--help" => {
                println!("{AIDE}");
                return Ok(true);
            }
            _ => bail!("option inconnue : {a}\n{AIDE}"),
        }
    }
    let piste = if piste == "plate" { pistes::plate(taille)? } else { pistes::depuis_fichier(&racine, &piste)? };
    let mut choisis = scenarios::selection(&scenario, &piste, &wasm, &sortie, regenerer, duree_pilote)?;
    let mut ok = true;
    let mut i = 0;
    while i < choisis.len() {
        let sc = &choisis[i];
        let r = comparer(&wasm, &piste.code, sc, pas_max)?;
        println!("== {} ({} pas)\n{}", sc.nom, r.pas, r.resume());
        ok &= r.detection_concorde() && r.premier_ecart_jeu.is_none();
        if sc.nom == "pilote"
            && let Some(&(pas, _)) = r.passages_origine.first()
        {
            let reap = reapparition(sc, pas);
            choisis.push(reap);
        }
        i += 1;
    }
    println!(
        "{}",
        if ok {
            "Détection identique sur la trajectoire d'origine, partie « jeu » de l'état identique tant que la physique l'est."
        } else {
            "ÉCART : détection rejouée différente, ou partie « jeu » de l'état différente alors que la physique est identique."
        }
    );
    Ok(ok)
}
