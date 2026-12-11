//! Référence native : joue le scénario du sol plat avec Strox directement et écrit le fichier
//! (par pas : l'octet des commandes puis les octets de l'état).
//!
//! Usage : `reference [fichier]` (défaut : `target/reference_sol_plat.bin`).

use std::process::ExitCode;

use strox_godot::sol_plat::{PAS_SCENARIO, TAILLE_ENREGISTREMENT, jouer_scenario};

fn main() -> ExitCode {
    let chemin = std::env::args().nth(1).unwrap_or_else(|| "target/reference_sol_plat.bin".to_string());
    let fichier = jouer_scenario();
    if let Err(e) = std::fs::write(&chemin, &fichier) {
        eprintln!("écriture de {chemin} impossible : {e}");
        return ExitCode::FAILURE;
    }
    println!("{chemin} : {PAS_SCENARIO} pas, {} octets ({TAILLE_ENREGISTREMENT} par pas)", fichier.len());
    ExitCode::SUCCESS
}
