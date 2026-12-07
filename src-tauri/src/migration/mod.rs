//! Takes over the saves of the Electron app (GoofyTrack up to 2.29).
//!
//! They live in the localStorage of the old Electron profile, origin file://, which Chromium keeps in a LevelDB
//! (<profile>/Local Storage/leveldb). The Tauri game has another origin: the entries are read here and written once by
//! shim/electron.js into the new localStorage. Nothing in here may stop the game from starting: any failure gives None.
//!
//! - `leveldb` : decoding of the Chromium keys and values;
//! - `commands` : Tauri command that marks the saves as taken.

pub mod commands;
mod leveldb;

use leveldb::decode_entry;
use rusty_leveldb::{LdbIterator, Options, DB};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

const MARKER_NAME: &str = "electron-migrated";

pub fn marker_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join(MARKER_NAME)
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        if name == "LOCK" {
            continue; // held by an Electron GoofyTrack that would still be running
        }
        let target = to.join(&name);
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

fn read_db(dir: &Path) -> Result<HashMap<String, String>, String> {
    let mut options = Options::default();
    options.create_if_missing = false;
    let mut db = DB::open(dir, options).map_err(|e| format!("open: {e}"))?;
    let mut iter = db.new_iter().map_err(|e| format!("iter: {e}"))?;
    let mut saves = HashMap::new();
    while let Some((key, value)) = iter.next() {
        if let Some((name, value)) = decode_entry(&key, &value) {
            saves.insert(name, value);
        }
    }
    Ok(saves)
}

/// `roaming_dir`: %APPDATA% (Windows), ~/Library/Application Support (macOS), ~/.config (Linux).
fn find_leveldb(roaming_dir: &Path) -> Option<PathBuf> {
    ["GoofyTrack", "PolyTrack"]
        .iter()
        .map(|profile| roaming_dir.join(profile))
        .find(|profile| profile.is_dir())
        .map(|profile| profile.join("Local Storage").join("leveldb"))
        .filter(|db| db.is_dir())
}

/// The saves of the Electron profile, or None (already migrated, no old profile, nothing to take, any error).
pub fn read_electron_saves(roaming_dir: &Path, app_data_dir: &Path) -> Option<HashMap<String, String>> {
    if marker_path(app_data_dir).exists() {
        return None;
    }
    let source = find_leveldb(roaming_dir)?;
    let tmp = std::env::temp_dir().join(format!("goofytrack-migration-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    let result = copy_dir(&source, &tmp).map_err(|e| format!("copy: {e}")).and_then(|_| read_db(&tmp));
    let _ = fs::remove_dir_all(&tmp);
    match result {
        Ok(saves) if !saves.is_empty() => Some(saves),
        Ok(_) => None,
        Err(e) => {
            eprintln!("GoofyTrack: could not read the saves of the Electron app: {e}");
            None
        }
    }
}

pub fn write_marker(app_data_dir: &Path) -> std::io::Result<()> {
    fs::create_dir_all(app_data_dir)?;
    fs::write(marker_path(app_data_dir), b"1")
}

#[cfg(test)]
mod tests {
    use super::*;
    // cargo test -- --ignored --nocapture: reads the real Electron profile of this machine
    #[test]
    #[ignore]
    fn real_profile() {
        let roaming = PathBuf::from(std::env::var("APPDATA").unwrap());
        let none = std::env::temp_dir().join("goofytrack-no-marker");
        let saves = read_electron_saves(&roaming, &none).expect("no saves");
        println!("{} entries: {:?}", saves.len(), saves.keys().collect::<Vec<_>>());
    }

    #[test]
    fn marker_stops_migration() {
        let dir = std::env::temp_dir().join(format!("goofytrack-test-marker-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        write_marker(&dir).unwrap();
        assert!(read_electron_saves(&dir, &dir).is_none());
        let _ = fs::remove_dir_all(&dir);
    }
}
