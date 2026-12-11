//! Écrit, pour chaque scénario fixe de strox-ref, la suite des commandes pas à pas : un fichier
//! `<nom>.cmd` par scénario, un octet par pas (haut = 1, droite = 2, bas = 4, gauche = 8, reset = 16).
//! Le binaire `reference --scenarios` de strox-godot les joue ensuite sur le sol plat.
//!
//! Usage : `scenarios-godot <dossier de sortie>`.

use std::{path::Path, process::ExitCode};

use strox_ref::{Commandes, scenarios};

fn octet(c: Commandes) -> u8 {
    u8::from(c.up) | u8::from(c.right) << 1 | u8::from(c.down) << 2 | u8::from(c.left) << 3 | u8::from(c.reset) << 4
}

fn main() -> ExitCode {
    let Some(dossier) = std::env::args().nth(1) else {
        eprintln!("usage : scenarios-godot <dossier de sortie>");
        return ExitCode::FAILURE;
    };
    let dossier = Path::new(&dossier);
    if let Err(e) = std::fs::create_dir_all(dossier) {
        eprintln!("{} : {e}", dossier.display());
        return ExitCode::FAILURE;
    }
    for sc in scenarios::tous() {
        let octets: Vec<u8> = (0..sc.duree).map(|k| octet(sc.commandes_au_pas(k))).collect();
        let chemin = dossier.join(format!("{}.cmd", sc.nom));
        if let Err(e) = std::fs::write(&chemin, &octets) {
            eprintln!("{} : {e}", chemin.display());
            return ExitCode::FAILURE;
        }
        println!("{} : {} pas", chemin.display(), octets.len());
    }
    ExitCode::SUCCESS
}
