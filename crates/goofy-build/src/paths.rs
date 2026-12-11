//! Every path the build reads or writes. Nothing else in the crate builds a path of the repository by hand: when
//! the files move, this is the only file to change.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The repository: the folder of the Cargo workspace, found from where the crate was compiled, or from the
/// working directory.
pub fn root() -> &'static Path {
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    ROOT.get_or_init(|| {
        let from_manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let from_cwd = std::env::current_dir().unwrap_or_default();
        [from_manifest, from_cwd]
            .iter()
            .find_map(|start| start.ancestors().find(|dir| is_workspace(dir)).map(Path::to_path_buf))
            .unwrap_or_else(|| PathBuf::from("."))
    })
}

fn is_workspace(dir: &Path) -> bool {
    std::fs::read_to_string(dir.join("Cargo.toml")).is_ok_and(|text| text.contains("[workspace]"))
}

// ---------------------------------------------------------------- inputs

/// The app's `package.json`, whose version is the mod's.
pub fn package_json() -> PathBuf {
    root().join("package.json")
}

/// The mod's data: its audio, images, models, tracks and maps.
pub fn assets() -> PathBuf {
    root().join("assets")
}

/// The game's base files (PolyTrack 0.6.3), before the mod's changes.
pub fn game_files() -> PathBuf {
    root().join("game").join("base")
}

/// A file of the mod's scripts folder (`game/mod/`: the `apex-*.js`, `apex-theme.css`, `apex-splash.html`).
pub fn source(name: &str) -> PathBuf {
    root().join("game").join("mod").join(name)
}

/// The patch notes, shown by the game's "Patch notes" button.
pub fn patchnotes() -> PathBuf {
    root().join("docs").join("PATCHNOTES.md")
}

pub fn audio(name: &str) -> PathBuf {
    assets().join("audio").join(name)
}

pub fn image(name: &str) -> PathBuf {
    assets().join("images").join(name)
}

/// A file of the mod's models (the car bodies' data the model builder reads).
pub fn model(name: &str) -> PathBuf {
    assets().join("models").join(name)
}

/// A mod track's file (`killer_loop.track`, `killer_loop.png`) in the tracks folder.
pub fn track_file(name: &str) -> PathBuf {
    assets().join("tracks").join(name)
}

/// What a circuit keeps in its own folder of the tracks: `monaco.json`, `monaco.glb`, `checksums.json`.
pub fn circuit_file(key: &str, name: &str) -> PathBuf {
    assets().join("tracks").join(key).join(name)
}

/// The circuit's data (centre line, cells, sand...): `tracks/<key>/<key>.json`.
pub fn circuit_json(key: &str) -> PathBuf {
    circuit_file(key, &format!("{key}.json"))
}

/// The circuit's model: `tracks/<key>/<key>.glb`.
pub fn circuit_glb(key: &str) -> PathBuf {
    circuit_file(key, &format!("{key}.glb"))
}

/// The circuit's collision checksums: `tracks/<key>/checksums.json`.
pub fn circuit_checksums(key: &str) -> PathBuf {
    circuit_file(key, "checksums.json")
}

/// The script that lists the garage's items and their rarities (the server's catalogue is checked against it).
pub fn rarity_script() -> PathBuf {
    source("apex-rarity.js")
}

/// Where the legacy (Electron) installs keep their app: if one of them is next to the repository, the build
/// is run by an old updater and sends the user to the releases instead.
pub fn legacy_install_markers() -> Vec<PathBuf> {
    ["resources/app", "GoofyTrack.exe", "GoofyTrack.app"]
        .iter()
        .map(|name| root().join(name))
        .collect()
}

/// The folders whose Rust files make the build's fingerprint (the code that builds the game and its models).
pub fn fingerprint_source_dirs() -> Vec<PathBuf> {
    vec![
        root().join("crates").join("goofy-build").join("src"),
        root().join("crates").join("goofy-models").join("src"),
    ]
}

// ---------------------------------------------------------------- build cache

/// Copies of the base files the build transforms (never committed): the patches always start from these.
pub fn originals() -> PathBuf {
    root().join("target").join("goofy-build").join("original")
}

// ---------------------------------------------------------------- outputs

/// The wasm module `cargo build -p goofy-logic --release --target wasm32-unknown-unknown` makes (`CARGO_TARGET_DIR` respected).
pub fn logic_wasm() -> PathBuf {
    wasm_output("goofy_logic.wasm")
}

/// Le moteur physique Strox compilé en WebAssembly (`cargo build -p strox-wasm --release --target wasm32-unknown-unknown`).
pub fn strox_wasm() -> PathBuf {
    wasm_output("strox_physics.wasm")
}

/// A module in the wasm32 release folder of the target directory (`CARGO_TARGET_DIR` respected).
fn wasm_output(name: &str) -> PathBuf {
    let target = match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) if !dir.is_empty() => {
            let dir = PathBuf::from(dir);
            if dir.is_absolute() {
                dir
            } else {
                std::env::current_dir().unwrap_or_default().join(dir)
            }
        }
        _ => root().join("target"),
    };
    target.join("wasm32-unknown-unknown").join("release").join(name)
}

/// The built game: `public/game/`, which the Tauri app copies and serves at `/game/index.html`.
/// `GOOFY_GAME_OUT` builds it somewhere else.
pub fn out() -> PathBuf {
    match std::env::var_os("GOOFY_GAME_OUT") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => root().join("public").join("game"),
    }
}

/// Where the server keeps what the build tells it (the official tracks, the mod's tracks, the garage's catalogue).
/// `GOOFY_SERVER_DATA` puts it somewhere else.
pub fn server_data() -> PathBuf {
    match std::env::var_os("GOOFY_SERVER_DATA") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => root().join("crates").join("goofy-server").join("data"),
    }
}

/// The server's list of the garage's items, in the server's data folder.
pub fn catalogue_json() -> PathBuf {
    let default_data = root().join("crates").join("goofy-server").join("data");
    [server_data(), default_data]
        .into_iter()
        .map(|dir| dir.join("catalogue.json"))
        .find(|file| file.exists())
        .unwrap_or_else(|| root().join("crates").join("goofy-server").join("data").join("catalogue.json"))
}
