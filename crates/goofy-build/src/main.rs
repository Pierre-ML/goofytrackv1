//! Builds GoofyTrack: the game goes to `public/game/`, which the Tauri app copies and serves at `/game/index.html`.
//!
//! ```text
//! cargo run -p goofy-build --release        then: npm run tauri dev
//! ```
//!
//! Everything the game is made of is in `game/` and `assets/`: its base files (`game/base/`, from PolyTrack 0.6.3, distributed with
//! Kodub's agreement) and the mod. Every run rebuilds the modified files from `game/`, so it is safe to run again
//! after editing the code. The mod's version is the one of `package.json`.
//!
//! `GOOFY_GAME_OUT` builds the game somewhere else; `GOOFY_SERVER` sets the server the game talks to.

mod config;
mod files;
mod html;
mod js;
mod outlines;
mod patch;
mod paths;
mod server_data;
mod tracks;

use std::collections::BTreeMap;
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{bail, Context, Result};
use regex::Regex;
use serde_json::{json, Value};

use crate::config::{EDITOR_CHUNK, GARAGE_CHUNK, GITHUB_REPO, MOD_NAME};
use crate::tracks::{CIRCUITS, MOD_TRACKS};

fn main() {
    if let Err(error) = run() {
        eprintln!("Error: {error:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    if legacy_install() {
        return Ok(());
    }
    let mod_version = config::mod_version()?;
    let server_url = config::server_url();
    let app = paths::out();
    let originals = paths::originals();

    // 1. The game's base files, copied over the output (the mod's files already there are kept, then rebuilt below).
    std::fs::create_dir_all(&app).with_context(|| format!("cannot create {}", app.display()))?;
    for old in [app.join("lib").join("polytrack_physics.js"), app.join("polytrack_physics.wasm")] {
        files::remove_file(&old);
    }
    files::copy_dir_all(&paths::game_files(), &app)?;
    // Le moteur physique d'origine n'est plus chargé par le jeu (Strox est le seul) : son module et son wasm ne sont
    // pas livrés. Ils restent dans game/base/ pour les comparaisons de strox/ref.
    for old in [app.join("lib").join("goofytrack_physics.js"), app.join("goofytrack_physics.wasm")] {
        files::remove_file(&old);
    }

    // 2. Copies of the files the build transforms
    for (inner, name) in [
        ("models/car.glb", "car.glb"),
        ("main.bundle.js", "main.bundle.js"),
        ("simulation_worker.bundle.js", "simulation_worker.bundle.js"),
        (EDITOR_CHUNK, EDITOR_CHUNK),
        (GARAGE_CHUNK, GARAGE_CHUNK),
        ("index.html", "index.html"),
    ] {
        files::copy_file(&paths::game_files().join(inner), &originals.join(name))?;
    }

    // 3. Build
    goofy_models::build_car(&paths::assets(), &originals.join("car.glb"), &app.join("models").join("car.glb"))?;
    goofy_models::build_patterns(&app.join("images"))?;
    let ctx = patch::Ctx::load(&mod_version, &server_url)?;
    println!("{}", patch::run(&ctx)?);

    // The mod's scripts, loaded before the game in this order (the game calls into them from the hooks of the patches)
    for file in html::MOD_SCRIPTS {
        files::copy_file(&paths::source(file), &app.join(file))?;
    }
    build_logic(&app)?;
    build_strox(&app)?;
    write_prefixed_scripts(&app, &mod_version, &server_url)?;
    copy_assets(&app)?;
    copy_tracks(&app)?;

    files::remove_file(&app.join("apex-montbeliard.js")); // scenery script of 2.8
    files::remove_file(&app.join("apex-moteur.js")); // choix du moteur physique de 3.1 (Strox est le seul moteur)
    for old in ["monaco_decor.bin", "monaco_decor.jpg"] {
        files::remove_file(&app.join("tracks").join(old)); // scenery of 2.3 and 2.4
    }
    let page = html::build(
        &files::read_text(&originals.join("index.html"))?,
        &server_url,
        &files::read_text(&paths::source("apex-splash.html"))?,
    )?;
    files::write(&app.join("index.html"), page)?;

    let tracks: Vec<&str> = MOD_TRACKS.iter().map(|t| t.file).collect();
    println!(
        "{MOD_NAME} {mod_version} installed: apex-theme.css, {}, goofy_logic.wasm, strox_physics.wasm, strox.js, goofytrack-logo.svg, goofytrack_music.mp3, goofytrack_waiting.mp3, goofytrack_garage.mp3, goofytrack_results.mp3, goofytrack_galactiv.mp3, goofytrack_shop.mp3, {}",
        html::MOD_SCRIPTS.join(", "),
        tracks.join(", ")
    );
    println!("Done. Run: npm run tauri dev");
    Ok(())
}

/// Compiles the mod's logic (crates/goofy-logic) to WebAssembly and copies the module next to the game.
fn build_logic(app: &Path) -> Result<()> {
    let status = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .args(["build", "-p", "goofy-logic", "--release", "--target", "wasm32-unknown-unknown"])
        .current_dir(paths::root())
        .status()
        .context("cannot run cargo to build goofy-logic (is the wasm32-unknown-unknown target installed? rustup target add wasm32-unknown-unknown)")?;
    if !status.success() {
        bail!("`cargo build -p goofy-logic --release --target wasm32-unknown-unknown` failed ({status})");
    }
    files::copy_file(&paths::logic_wasm(), &app.join("goofy_logic.wasm"))
}

/// Compile le moteur physique Strox (strox/wasm) en WebAssembly et le copie à côté du jeu, avec sa colle
/// (`game/mod/strox.js`), que le worker physique charge (voir patch/worker.rs).
fn build_strox(app: &Path) -> Result<()> {
    let status = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .args(["build", "-p", "strox-wasm", "--release", "--target", "wasm32-unknown-unknown"])
        .current_dir(paths::root())
        .status()
        .context("cannot run cargo to build strox-wasm (is the wasm32-unknown-unknown target installed? rustup target add wasm32-unknown-unknown)")?;
    if !status.success() {
        bail!("`cargo build -p strox-wasm --release --target wasm32-unknown-unknown` failed ({status})");
    }
    files::copy_file(&paths::strox_wasm(), &app.join("strox_physics.wasm"))?;
    files::copy_file(&paths::source("strox.js"), &app.join("strox.js"))
}

/// An old install (Electron: resources/app, GoofyTrack.exe or GoofyTrack.app next to the sources) whose old updater
/// has just downloaded this code and runs the build: GoofyTrack is now a Tauri app, to install from the releases.
/// `GOOFYTRACK_FORCE_BUILD=1` skips this check. Returns whether the build is to stop.
fn legacy_install() -> bool {
    let forced = std::env::var_os("GOOFYTRACK_FORCE_BUILD").is_some_and(|value| !value.is_empty());
    if forced || !paths::legacy_install_markers().iter().any(|marker| marker.exists()) {
        return false;
    }
    let releases = format!("https://github.com/{GITHUB_REPO}/releases/latest");
    println!("\nGoofyTrack passe à Tauri : cette installation (Electron) ne se met plus à jour ici.");
    println!("Installez la nouvelle version depuis la page des releases :");
    println!("  {releases}\n");
    // no browser: the address is above
    let _ = if cfg!(windows) {
        Command::new("cmd")
            .args(["/c", "start", "", &releases])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
    } else {
        Command::new(if cfg!(target_os = "macos") { "open" } else { "xdg-open" })
            .arg(&releases)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
    };
    true
}

/// The ids of the game's official tracks, read from its code (the profile card counts the official tracks finished).
fn game_tracks() -> Result<Vec<String>> {
    let main = files::read_text(&paths::originals().join("main.bundle.js"))?;
    let official = Regex::new(
        r#"\{id:"([0-9a-f]{64})",(?:trackMetadata:\{name:"[^"]+",author:"Kodub"|group:"[^"]+",trackMetadata:\{name:"[^"]+",author:)"#,
    )?;
    let ids: Vec<String> = official.captures_iter(&main).map(|m| m[1].to_string()).collect();
    if ids.is_empty() {
        bail!("main.bundle.js: the official tracks were not found");
    }
    Ok(ids)
}

/// Writes the scripts that are handed data in front of their code (the account, the sand, the lobby, the patch
/// notes, the update popup, the theme), and what the build tells the server.
fn write_prefixed_scripts(app: &Path, mod_version: &str, server_url: &str) -> Result<()> {
    let game_tracks = game_tracks()?;
    let data = paths::server_data();
    // The server draws the Track of the Week among the same tracks (server/weekly.js): their ids
    let mod_ids: Vec<String> = MOD_TRACKS.iter().map(|t| t.id.to_string()).collect();
    let weekly: Vec<String> = game_tracks.iter().cloned().chain(mod_ids.iter().cloned()).collect();
    server_data::write_ids(&data.join("official_tracks.json"), &weekly)?;
    // The mod's own circuits among them: the ones whose records pay coins and give the podium badges (server/records.js)
    server_data::write_ids(&data.join("mod_tracks.json"), &mod_ids)?;
    // The garage's items and their rarities (apex-rarity.js), for the crates the server draws, are kept in a file
    server_data::check_catalogue()?;

    let script = |name: &str| files::read_text(&paths::source(name));

    // The account keeps its save on our server, whose address it is handed in front of its script, with the mod's
    // tracks (the profile card counts the circuits finished and asks the server for their boards; the P1 badges
    // draw their outline) and the game's own official tracks
    let mut mod_tracks = Vec::new();
    for track in &MOD_TRACKS {
        mod_tracks.push(json!({ "id": track.id, "name": track.name, "author": track.author, "outline": outlines::outline(track)? }));
    }
    files::write(
        &app.join("apex-account.js"),
        format!(
            "window.GOOFY_SERVER = {};\nwindow.GOOFY_GAME_TRACKS = {};\nwindow.GOOFY_MOD_TRACKS = {};\n{}",
            js::json_str(server_url),
            js::stringify(&Value::from(game_tracks)),
            js::stringify(&Value::Array(mod_tracks)),
            script("apex-account.js")?
        ),
    )?;

    // The physics worker slows the cars down in the gravel traps and, a little, on the grass (apex-sand.js): the traps
    // of each circuit and where its barriers stand, in front of its script
    files::write(
        &app.join("apex-sand.js"),
        format!("self.APEX_SAND = {};\n{}", js::stringify(&sand_data()?), script("apex-sand.js")?),
    )?;

    // The room list asks the server for the rooms of this very build: the one the patched game connects with
    let patched_main = files::read_text(&app.join("main.bundle.js"))?;
    let build_query = Regex::new(r#"multiplayer/join(\?mod=[^"]+)""#)?
        .captures(&patched_main)
        .map(|m| m[1].to_string())
        .context("main.bundle.js: the multiplayer address of the build was not found")?;
    files::write(
        &app.join("apex-lobby.js"),
        format!(
            "window.GOOFY_ROOMS = {};\n{}",
            js::json_str(&format!("{server_url}rooms{build_query}")),
            script("apex-lobby.js")?
        ),
    )?;

    // The patch notes button shows PATCHNOTES.md, handed to it in front of its script
    files::write(
        &app.join("apex-notes.js"),
        format!(
            "window.GOOFY_PATCHNOTES = {};\n{}",
            js::json_str(&files::read_text(&paths::patchnotes())?),
            script("apex-notes.js")?
        ),
    )?;

    // The update popup compares this build's version with the latest release of the repository, handed to it in front of its script
    files::write(
        &app.join("apex-update.js"),
        format!(
            "window.GOOFY_VERSION = {};\nwindow.GOOFY_REPO = {};\n{}",
            js::json_str(mod_version),
            js::json_str(GITHUB_REPO),
            script("apex-update.js")?
        ),
    )?;

    // The theme reads the version from a CSS variable (home screen badge)
    let theme = script("apex-theme.css")?;
    files::write(
        &app.join("apex-theme.css"),
        format!(
            "html:root {{ --apx-version: \"VERSION {mod_version}\"; }}\n{}",
            theme.strip_prefix('\u{feff}').unwrap_or(&theme)
        ),
    )
}

/// The gravel traps of each circuit and where its barriers stand, by the id of its road (and of its road with the
/// pit lane open: the same road, open for the endurance races), in the order of the ids.
fn sand_data() -> Result<Value> {
    let mut by_road: BTreeMap<u32, Value> = BTreeMap::new();
    for circuit in CIRCUITS.iter().filter(|c| !c.stunt) {
        let file = paths::circuit_json(circuit.key);
        let data: Value =
            serde_json::from_str(&files::read_text(&file)?).with_context(|| format!("{} is not valid JSON", file.display()))?;
        let Some(sand) = data["sand"].as_array().filter(|sand| !sand.is_empty()) else {
            continue;
        };
        let fine = data["fine"]
            .as_array()
            .with_context(|| format!("{}: no fine line", file.display()))?;
        let columns = |picks: &[usize]| -> Vec<Value> { fine.iter().flat_map(|point| picks.iter().map(|&at| point[at].clone())).collect() };
        let edge = if fine[0].as_array().map_or(0, Vec::len) > 5 {
            Value::Array(columns(&[5, 6]))
        } else {
            Value::Null
        };
        let entry = json!({ "fine": columns(&[0, 1, 2]), "half": columns(&[3, 4]), "sand": sand, "edge": edge });
        by_road.insert(circuit.ids[0], entry.clone());
        if let Some(open_road) = circuit.open_road {
            by_road.insert(open_road, entry); // the same road, pit lane open (endurance races)
        }
    }
    Ok(Value::Object(
        by_road.into_iter().map(|(road, entry)| (road.to_string(), entry)).collect(),
    ))
}

/// The audio, images and icons of the mod.
fn copy_assets(app: &Path) -> Result<()> {
    files::copy_file(&paths::image("goofytrack-logo.svg"), &app.join("images").join("logo.svg"))?;
    for audio in [
        "goofytrack_music.mp3",    // "Vroum Vroum" by Teknah
        "goofytrack_waiting.mp3",  // "WAITING" by Teknah (track selection menu)
        "goofytrack_garage.mp3",   // "SPACING OUT" by Teknah (garage, car customization)
        "goofytrack_results.mp3",  // "RÉSULTATS" by Teknah (results, podium)
        "goofytrack_galactiv.mp3", // "GALACTIV" by Teknah (the menus, in turn with "Vroum Vroum")
        "goofytrack_shop.mp3",     // "EMPTY" by Teknah (the Boutique)
        "engine_mp4_7a.wav",       // the MP4/7A body's V12 (goofy-assets engine-sound)
        "engine_r26.wav",          // the R26 body's V8
        "engine_laguna.wav",       // the Laguna's V6 dCi
        "engine_calibra.wav",      // the Calibra's 2.0 16V
    ] {
        files::copy_file(&paths::audio(audio), &app.join("audio").join(audio))?;
    }
    for image in [
        "goofytrack_ost_cover.png", // the soundtrack's cover (apex-music.js, "Now playing")
        "riviera.svg",              // Riviera environment
        "riviera_colored.svg",
        "wing.svg",         // the garage's Wing tab
        "body.svg",         // the garage's Body tab
        "crate_stands.jpg", // the crates' scene: the Monaco GP pits (apex-economy.js)
    ] {
        files::copy_file(&paths::image(image), &app.join("images").join(image))?;
    }
    // the icons of the Figma (apex-theme.css), in place of some of the game's
    files::copy_dir_all(&paths::image("ui"), &app.join("images").join("ui"))?;
    // App icon: the web manifest's .svg
    files::copy_file(
        &paths::image("goofytrack_icon.svg"),
        &app.join("images").join("icons").join("icon.svg"),
    )
}

/// The mod's tracks go next to the game's official ones; the circuits' parts go with the game's models.
fn copy_tracks(app: &Path) -> Result<()> {
    for track in &MOD_TRACKS {
        files::copy_file(
            &paths::track_file(track.file),
            &app.join("tracks").join("official").join(track.file),
        )?;
        files::copy_file(
            &paths::track_file(track.thumbnail),
            &app.join("tracks").join("official").join("thumbnails").join(track.thumbnail),
        )?;
    }
    // Monaco: its track parts go with the game's models; its centreline, from which apex-monaco.js builds the town
    files::copy_file(&paths::circuit_glb("monaco"), &app.join("models").join("monaco.glb"))?;
    files::copy_file(&paths::circuit_json("monaco"), &app.join("tracks").join("monaco.json"))?;
    // The circuits built from real maps: the same, with the map of the place in their json (apex-town.js draws it)
    for circuit in &CIRCUITS {
        files::copy_file(
            &paths::circuit_glb(circuit.key),
            &app.join("models").join(format!("{}.glb", circuit.key)),
        )?;
        files::copy_file(
            &paths::circuit_json(circuit.key),
            &app.join("tracks").join(format!("{}.json", circuit.key)),
        )?;
    }
    Ok(())
}
