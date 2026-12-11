//! Référence native : joue des commandes sur le sol plat avec Strox directement et écrit le fichier
//! (par pas : l'octet des commandes puis les octets de l'état).
//!
//! Usage :
//! - `reference [fichier]` : le scénario intégré (défaut : `target/reference_sol_plat.bin`).
//! - `reference --scenarios <dossier des .cmd> <dossier de sortie>` : pour chaque `<nom>.cmd` (un octet de
//!   commandes par pas, écrit par `scenarios-godot` de strox-ref), écrit `<nom>.bin`.

use std::{path::Path, process::ExitCode};

use strox_godot::sol_plat::{PAS_SCENARIO, TAILLE_ENREGISTREMENT, jouer_commandes, jouer_scenario};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let resultat = if args.first().map(String::as_str) == Some("--scenarios") {
        match (args.get(1), args.get(2)) {
            (Some(entree), Some(sortie)) => scenarios(Path::new(entree), Path::new(sortie)),
            _ => Err("usage : reference --scenarios <dossier des .cmd> <dossier de sortie>".to_string()),
        }
    } else {
        integre(args.first().map_or("target/reference_sol_plat.bin", String::as_str))
    };
    match resultat {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn integre(chemin: &str) -> Result<(), String> {
    let fichier = jouer_scenario();
    std::fs::write(chemin, &fichier).map_err(|e| format!("écriture de {chemin} impossible : {e}"))?;
    println!("{chemin} : {PAS_SCENARIO} pas, {} octets ({TAILLE_ENREGISTREMENT} par pas)", fichier.len());
    Ok(())
}

fn scenarios(entree: &Path, sortie: &Path) -> Result<(), String> {
    std::fs::create_dir_all(sortie).map_err(|e| format!("{} : {e}", sortie.display()))?;
    let mut chemins: Vec<_> = std::fs::read_dir(entree)
        .map_err(|e| format!("lecture de {} impossible : {e}", entree.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "cmd"))
        .collect();
    chemins.sort();
    if chemins.is_empty() {
        return Err(format!("aucun fichier .cmd dans {}", entree.display()));
    }
    for chemin in chemins {
        let commandes = std::fs::read(&chemin).map_err(|e| format!("lecture de {} : {e}", chemin.display()))?;
        let fichier = jouer_commandes(&commandes);
        let cible = sortie.join(chemin.with_extension("bin").file_name().unwrap());
        std::fs::write(&cible, &fichier).map_err(|e| format!("écriture de {} : {e}", cible.display()))?;
        println!("{} : {} pas", cible.display(), commandes.len());
    }
    Ok(())
}
