//! Where the tools read and write: `assets/maps/` (OpenStreetMap, GPS lines, relief) and
//! `assets/tracks/<circuit>/` (the circuit's model, data and checksums).

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// The repository: the folder of the Cargo workspace, found from where the crate was compiled, or from the
/// working directory.
pub fn repo_root() -> PathBuf {
    let from_manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let from_cwd = std::env::current_dir().unwrap_or_default();
    [from_manifest, from_cwd]
        .iter()
        .find_map(|start| start.ancestors().find(|dir| is_workspace(dir)).map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

fn is_workspace(dir: &Path) -> bool {
    std::fs::read_to_string(dir.join("Cargo.toml")).is_ok_and(|text| text.contains("[workspace]"))
}

/// The folders the tools work in.
#[derive(Clone, Debug)]
pub struct Dirs {
    /// where the inputs are (`<assets>/maps`, `<assets>/tracks`)
    pub assets: PathBuf,
    /// where the outputs go (`<out>/maps`, `<out>/tracks/<circuit>`); a file already there is read in place
    /// of the one of `assets` (the maps made by `forest`, `osm` and `heights` feed `circuit`)
    pub out: PathBuf,
}

impl Dirs {
    /// The repository's `assets/`, in and out.
    pub fn repo() -> Dirs {
        let assets = repo_root().join("assets");
        Dirs { out: assets.clone(), assets }
    }

    /// The repository's `assets/` for the inputs, `out` for the outputs.
    pub fn with_out(out: impl Into<PathBuf>) -> Dirs {
        Dirs { assets: repo_root().join("assets"), out: out.into() }
    }

    /// A map file to read: the one of the output folder if it has one, else the repository's.
    pub fn map_in(&self, name: &str) -> PathBuf {
        let made = self.out.join("maps").join(name);
        if made.exists() {
            made
        } else {
            self.assets.join("maps").join(name)
        }
    }

    /// A map file to write.
    pub fn map_out(&self, name: &str) -> PathBuf {
        self.out.join("maps").join(name)
    }

    /// A file of a circuit's folder to write: `tracks/<key>/<name>`.
    pub fn track_out(&self, key: &str, name: &str) -> PathBuf {
        self.out.join("tracks").join(key).join(name)
    }

    /// The circuit's folder to write.
    pub fn track_dir(&self, key: &str) -> PathBuf {
        self.out.join("tracks").join(key)
    }
}

/// Writes a file, making its folder first.
pub fn write(path: &Path, bytes: impl AsRef<[u8]>) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).with_context(|| format!("cannot create {}", dir.display()))?;
    }
    std::fs::write(path, bytes).with_context(|| format!("cannot write {}", path.display()))
}

/// Reads and parses a JSON file.
pub fn read_json(path: &Path) -> Result<serde_json::Value> {
    let text = std::fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("{} is not valid JSON", path.display()))
}
