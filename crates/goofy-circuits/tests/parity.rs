//! Parite avec les outils Node : chaque circuit dont les entrees sont dans le depot est regenere dans un dossier
//! temporaire et compare au octet ppres.
//!
//! - forest, monaco, coaster : identiques aux fichiers commites de `assets/tracks/`.
//! - montbeliard, strasbourg, dijon, spa : les fichiers commites datent d'une version plus ancienne des scripts
//!   (pas de materiau Sand ni de cles terrain/sand ; spa a un autre algorithme de pente). On compare donc au
//!   sha256 de la sortie des scripts Node actuels (`make_circuit.js <circuit>` de l'ancien outillage Node).
//! - `checksums.json` est calcule dans le jeu : on verifie seulement qu'il existe.

use goofy_circuits::{circuit, forest, monaco, paths::{repo_root, Dirs}, stunt};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("goofy-circuits-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn assets() -> PathBuf {
    repo_root().join("assets")
}

fn same_as_committed(out: &Path, key: &str, ext: &str) {
    let name = format!("{key}.{ext}");
    let made = std::fs::read(out.join("tracks").join(key).join(&name)).unwrap();
    let kept = std::fs::read(assets().join("tracks").join(key).join(&name)).unwrap();
    assert!(made == kept, "{name} differs from assets/tracks/{key}/{name} ({} against {} bytes)", made.len(), kept.len());
    assert!(assets().join("tracks").join(key).join("checksums.json").exists(), "{key}/checksums.json is missing");
}

fn sha(path: PathBuf) -> String {
    Sha256::digest(std::fs::read(path).unwrap()).iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn monaco_is_byte_identical() {
    let out = temp("monaco");
    monaco::run(&Dirs::with_out(&out)).unwrap();
    same_as_committed(&out, "monaco", "glb");
    same_as_committed(&out, "monaco", "json");
}

#[test]
fn coaster_is_byte_identical() {
    let out = temp("coaster");
    stunt::run(&Dirs::with_out(&out), false).unwrap();
    same_as_committed(&out, "coaster", "glb");
    same_as_committed(&out, "coaster", "json");
    stunt::run(&Dirs::with_out(&out), true).unwrap();
}

#[test]
fn forest_is_byte_identical() {
    let out = temp("forest");
    let dirs = Dirs::with_out(&out);
    forest::run(&dirs, &forest::Options { svg: None, pieces: false }).unwrap();
    for map in ["forest_line.json", "forest_osm.json"] {
        let made = std::fs::read(out.join("maps").join(map)).unwrap();
        let kept = std::fs::read(assets().join("maps").join(map)).unwrap();
        assert!(made == kept, "{map} differs from assets/maps/{map}");
    }
    circuit::run("forest", &dirs, false).unwrap();
    same_as_committed(&out, "forest", "glb");
    same_as_committed(&out, "forest", "json");
}

fn node_output(key: &str, glb: &str, json: &str) {
    let out = temp(key);
    circuit::run(key, &Dirs::with_out(&out), false).unwrap();
    let dir = out.join("tracks").join(key);
    assert_eq!(sha(dir.join(format!("{key}.glb"))), glb, "{key}.glb differs from the Node output");
    assert_eq!(sha(dir.join(format!("{key}.json"))), json, "{key}.json differs from the Node output");
    assert!(assets().join("tracks").join(key).join("checksums.json").exists());
}

#[test]
fn montbeliard_matches_node() {
    node_output(
        "montbeliard",
        "c5f79ccc551fb1dd9b9fb0f64c9a8f8dcdbf6a1204fadcc00a3d1933e392b372",
        "7459e2b770a3f5b9bf285f6c117e58bdbc353cf112f83ff66cc048e97fc79e61",
    );
}

#[test]
fn strasbourg_matches_node() {
    node_output(
        "strasbourg",
        "4a1f4b3d1317d9ce6392d52db59ea655edc45a69a05ac4d5421e35ea8df3981e",
        "25518d60407960e134d2cfcf05f80e32b3fae6b131785c9f83da7b7333d6dae9",
    );
}

#[test]
fn dijon_matches_node() {
    node_output(
        "dijon",
        "94285a5e90e4fab122361135408f5166567614ea66034b696cfccb5fa89ba380",
        "7c372fb3a9f4320f4cd2929a517762167b4fea5be9a09a78a8a142bcb8cd8a98",
    );
}

#[test]
fn spa_matches_node() {
    node_output(
        "spa",
        "178036d4c7f90dabca60603cabf704bf2cf734ab91746afe514b0a948d40bb64",
        "ffe5430011cdd1aedfc72ee0402b57ca204ec6655f12c26cd05e30f690a77c62",
    );
}
