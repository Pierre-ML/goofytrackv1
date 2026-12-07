//! Écrit car.glb et les motifs dans un dossier, pour les comparer à la main :
//! `cargo run -p goofy-models --release --example dump -- <dossier>`
fn main() -> anyhow::Result<()> {
    let out = std::path::PathBuf::from(std::env::args().nth(1).expect("dossier de sortie"));
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let assets = root.join("assets");
    goofy_models::build_car(&assets, &root.join("game/base/models/car.glb"), &out.join("car.glb"))?;
    goofy_models::build_patterns(&out.join("images"))?;
    Ok(())
}
