//! What the patches know about the build: the pristine main bundle, the build's fingerprint, the servers, and the
//! circuits (their data and the collision checksums of their parts).

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::js;
use crate::paths;
use crate::tracks::{CIRCUITS, MOD_TRACKS};

/// A circuit made of free-form track parts (Monaco GP, then the circuits of `tracks::CIRCUITS`): the name of its
/// model and of its meshes, its data (written by the tools that make it: `tracks/<name>/<name>.json`) and the
/// SHA-256 of each part's collision mesh, as the game computes it (`tracks/<name>/checksums.json`).
pub struct CircuitData {
    /// Prefix of the meshes (and of the part names declared in the patches).
    pub name: String,
    /// Name of the model and of the circuit's folder.
    pub model: String,
    pub data: Value,
    sums: Value,
    /// How high above the start line the car appears. The game's own start parts have it 0.35 m up, above their
    /// thicker road; on a circuit whose road is a sheet at the line's height, the car dropped from there and lost
    /// time bouncing. The ones set here appear where the car rests (measured in the game); the others keep 0.35.
    start: Option<f64>,
}

impl CircuitData {
    /// The four part ids: road, start, checkpoint, finish.
    pub fn ids(&self) -> Result<[i64; 4]> {
        let ids = &self.data["ids"];
        let id = |name: &str| ids[name].as_i64().with_context(|| format!("{}: no ids.{name}", self.model));
        Ok([id("road")?, id("start")?, id("checkpoint")?, id("finish")?])
    }

    /// The width of the checkpoint and finish detectors, written as JavaScript writes it.
    pub fn gate_width(&self) -> Result<String> {
        match self.data["gateWidth"].as_f64() {
            Some(width) => Ok(js::number(width)),
            None => bail!("{}: no gateWidth", self.model),
        }
    }

    /// The cells of the road: `[i, j]` pairs.
    pub fn road_cells(&self) -> Result<Vec<(f64, f64)>> {
        let cells = self.data["roadCells"]
            .as_array()
            .with_context(|| format!("{}: no roadCells", self.model))?;
        cells
            .iter()
            .map(|cell| Ok((cell[0].as_f64().context("roadCells")?, cell[1].as_f64().context("roadCells")?)))
            .collect()
    }

    /// The road has walls nobody sees, in a mesh of its own.
    pub fn has_hidden_walls(&self) -> bool {
        js::truthy(self.data.get("hidden"))
    }

    /// The circuit brings its own land, solid (no mountains round it).
    pub fn has_land(&self) -> bool {
        js::truthy(self.data.get("terrain"))
    }

    /// The checksum of a part's collision mesh, or an empty text.
    pub fn checksum(&self, id: i64) -> String {
        self.sums.get(id.to_string()).and_then(|sum| sum.as_str()).unwrap_or("").to_string()
    }

    /// `start ?? 0.35`, written as JavaScript writes it.
    pub fn start_height(&self) -> String {
        js::number(self.start.unwrap_or(0.35))
    }
}

/// A circuit whose pit lane opens in an endurance race (apex-room.js, `TOURNAMENT_CIRCUITS`): one more road part,
/// the same road with the pit lane open. The physics, and the drawing, get it in place of the road during those races.
pub struct OpenPit {
    pub model: String,
    pub id: i64,
    pub mesh: String,
}

pub struct Ctx {
    original_main: String,
    pub mod_version: String,
    pub build_id: String,
    pub server_url: String,
    /// `?mod=<build>`: what the game's multiplayer sockets ask for.
    pub server_query: String,
    pub circuits: Vec<CircuitData>,
    pub open_pits: Vec<OpenPit>,
}

impl Ctx {
    pub fn load(mod_version: &str, server_url: &str) -> Result<Ctx> {
        Ctx::load_from(&paths::originals().join("main.bundle.js"), mod_version, server_url)
    }

    /// The context of a build whose pristine main bundle is this file.
    pub fn load_from(main: &Path, mod_version: &str, server_url: &str) -> Result<Ctx> {
        let original_main =
            String::from_utf8_lossy(&fs::read(&main).with_context(|| format!("cannot read {}", main.display()))?).into_owned();

        let read_json = |file: PathBuf| -> Result<Value> {
            let text = fs::read_to_string(&file).with_context(|| format!("cannot read {}", file.display()))?;
            serde_json::from_str(&text).with_context(|| format!("{} is not valid JSON", file.display()))
        };
        let sums_of = |key: &str| -> Result<Value> {
            let file = paths::circuit_checksums(key);
            if file.exists() {
                read_json(file)
            } else {
                Ok(Value::Object(Default::default()))
            }
        };

        let monaco = read_json(paths::circuit_json("monaco"))?;
        let mut circuits = vec![CircuitData {
            name: "Monaco".into(),
            model: "monaco".into(),
            data: monaco.clone(),
            sums: sums_of("monaco")?,
            start: Some(0.18),
        }];
        for c in &CIRCUITS {
            circuits.push(CircuitData {
                name: c.mesh.into(),
                model: c.key.into(),
                data: read_json(paths::circuit_json(c.key))?,
                sums: sums_of(c.key)?,
                start: c.start_height,
            });
        }

        // Monaco GP has a mesh of its own for the road with its pit lane open (goofy-circuits monaco); on the circuits
        // of tracks::CIRCUITS it is the road without the wall nobody sees that closes the pit lane (its road mesh
        // alone, not the "Invisible" one). Its checksum is in tracks/<circuit>/checksums.json too.
        let mut open_pits = Vec::new();
        if js::truthy(monaco.get("openRoad")) {
            open_pits.push(OpenPit {
                model: "monaco".into(),
                id: monaco["openRoad"].as_i64().context("monaco.json: openRoad")?,
                mesh: "MonacoRoadOpen".into(),
            });
        }
        for c in CIRCUITS.iter().filter(|c| c.open_road.is_some()) {
            open_pits.push(OpenPit {
                model: c.key.into(),
                id: i64::from(c.open_road.unwrap_or_default()),
                mesh: format!("{}Road", c.mesh),
            });
        }

        let build_id = build_id(mod_version)?;
        Ok(Ctx {
            original_main,
            mod_version: mod_version.to_string(),
            server_query: format!("?mod={}", js::encode_uri_component(&build_id)),
            build_id,
            server_url: server_url.to_string(),
            circuits,
            open_pits,
        })
    }

    /// The whole text of one of the game's methods, from its start up to the next one: a patch that replaces it entirely.
    pub fn original_method(&self, start: &str, next: &str) -> Result<String> {
        let from = self.original_main.find(start);
        let to = from.and_then(|from| {
            self.original_main[from + start.len()..]
                .find(next)
                .map(|at| from + start.len() + at)
        });
        match (from, to) {
            (Some(from), Some(to)) => Ok(self.original_main[from..to].to_string()),
            _ => bail!("Method \"{start}\" not found. Is this a different game version?"),
        }
    }

    pub fn open_pit(&self, model: &str) -> Option<&OpenPit> {
        self.open_pits.iter().find(|pit| pit.model == model)
    }

    /// The road parts of the circuits that bring their own land (with their open pit lane road).
    pub fn land_roads(&self) -> Result<Vec<i64>> {
        let mut roads = Vec::new();
        for c in self.circuits.iter().filter(|c| c.has_land()) {
            roads.push(c.ids()?[0]);
            roads.extend(self.open_pit(&c.model).map(|pit| pit.id));
        }
        Ok(roads)
    }

    /// `JSON.stringify(land roads)`.
    pub fn land_roads_json(&self) -> String {
        let roads = self.land_roads().unwrap_or_default();
        format!("[{}]", roads.iter().map(i64::to_string).collect::<Vec<_>>().join(","))
    }

    /// The parts of a circuit as `[name, id]`: its road with the pit lane open if it has one, then its road, start, checkpoint, finish.
    pub fn circuit_parts(&self, c: &CircuitData) -> Result<Vec<(String, i64)>> {
        let [road, start, checkpoint, finish] = c.ids()?;
        let mut parts = Vec::new();
        if let Some(pit) = self.open_pit(&c.model) {
            parts.push((format!("{}RoadOpen", c.name), pit.id));
        }
        parts.extend(
            [("Road", road), ("Start", start), ("Checkpoint", checkpoint), ("Finish", finish)]
                .map(|(part, id)| (format!("{}{part}", c.name), id)),
        );
        Ok(parts)
    }
}

// ---------------------------------------------------------------- the build's fingerprint

/// The fingerprint of this build: the GoofyTrack server only puts players with the same build in a room,
/// so a modified game never meets an older one (their race messages or physics would not match).
/// It is the version and the first 8 hex digits of the SHA-256 of the code that builds the game and the files of
/// its circuits: the Rust sources of the build and of the models, the scripts the physics and the multiplayer
/// run, the tracks and their checksums.
fn build_id(mod_version: &str) -> Result<String> {
    let mut hash = Sha256::new();
    for file in fingerprint_files() {
        hash.update(source_text(&file)?.as_bytes());
    }
    let digest = hash.finalize();
    let hex: String = digest.iter().take(4).map(|byte| format!("{byte:02x}")).collect();
    Ok(format!("{mod_version}-{hex}"))
}

fn fingerprint_files() -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = Vec::new();
    for dir in paths::fingerprint_source_dirs() {
        let mut found = Vec::new();
        rust_files(&dir, &mut found);
        found.sort();
        files.extend(found);
    }
    files.extend(
        [
            "apex-room.js",
            "apex-show.js",
            "apex-collide.js",
            "apex-sand.js",
            "apex-endurance.js",
            "apex-theme.css",
        ]
        .map(paths::source),
    );
    files.push(paths::model("calibra.bin"));
    files.extend([paths::circuit_json("monaco"), paths::circuit_checksums("monaco")]);
    // the checksums stand for the road meshes
    for c in &CIRCUITS {
        files.extend([paths::circuit_json(c.key), paths::circuit_checksums(c.key)]);
    }
    files.extend(MOD_TRACKS.iter().map(|track| paths::track_file(track.file)));
    files
}

fn rust_files(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            found.push(path);
        }
    }
}

/// Hashed as text with LF line endings and no BOM: git on Windows may check the same files out with
/// CRLF (and a ZIP download has LF), which must not make two copies of the same code look different.
fn source_text(file: &Path) -> Result<String> {
    let bytes = fs::read(file).with_context(|| format!("cannot read {}", file.display()))?;
    let text = String::from_utf8_lossy(&bytes);
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    Ok(text.replace("\r\n", "\n").replace('\r', "\n"))
}

#[cfg(test)]
impl Ctx {
    /// A context built from the game's base files and the circuits of the repository.
    pub fn from_sources() -> Ctx {
        Ctx::load_from(&paths::game_files().join("main.bundle.js"), "2.30", "https://goofytrack.test/").expect("the sources are there")
    }

    /// A context for the tests of the patches that need none of the files of the repository.
    pub fn for_tests() -> Ctx {
        Ctx {
            original_main: "first;second;third".to_string(),
            mod_version: "2.30".to_string(),
            build_id: "2.30-12345678".to_string(),
            server_url: "http://localhost:8080/".to_string(),
            server_query: "?mod=2.30-12345678".to_string(),
            circuits: Vec::new(),
            open_pits: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_endings_do_not_change_the_fingerprint() {
        let dir = std::env::temp_dir().join("goofy-build-test-source-text");
        fs::create_dir_all(&dir).unwrap();
        let (unix, windows, bom) = (dir.join("a.txt"), dir.join("b.txt"), dir.join("c.txt"));
        fs::write(&unix, "one\ntwo\n").unwrap();
        fs::write(&windows, "one\r\ntwo\r\n").unwrap();
        fs::write(&bom, "\u{feff}one\rtwo\r").unwrap();
        assert_eq!(source_text(&unix).unwrap(), source_text(&windows).unwrap());
        assert_eq!(source_text(&unix).unwrap(), source_text(&bom).unwrap());
        fs::remove_dir_all(&dir).ok();
    }
}
