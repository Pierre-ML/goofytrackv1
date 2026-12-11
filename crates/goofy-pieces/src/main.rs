//! `cargo run -p goofy-pieces -- glb [sortie.glb]` : écrit `godot/assets/pieces/pieces.glb`.

use std::path::PathBuf;

use anyhow::{Result, bail};

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) != Some("glb") {
        bail!("usage : goofy-pieces glb [sortie.glb]");
    }
    let sortie = match args.get(1) {
        Some(s) => PathBuf::from(s),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../godot/assets/pieces/pieces.glb"),
    };
    let mut maillages = Vec::new();
    for id in goofy_pieces::identifiants() {
        let nom = goofy_pieces::nom(id).unwrap().to_string();
        maillages.push((nom, goofy_pieces::affichage(id).unwrap()));
    }
    if let Some(dossier) = sortie.parent() {
        std::fs::create_dir_all(dossier)?;
    }
    let octets = goofy_pieces::glb::ecrire(&maillages);
    std::fs::write(&sortie, &octets)?;
    println!("{} : {} octets, {} maillages", sortie.display(), octets.len(), maillages.len());
    Ok(())
}
