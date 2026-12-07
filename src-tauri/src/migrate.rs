// Takes over the saves of the Electron app (GoofyTrack up to 2.29).
//
// They live in the localStorage of the old Electron profile, origin file://, which Chromium keeps in a LevelDB
// (<profile>/Local Storage/leveldb). The Tauri game has another origin: the entries are read here and written once by
// shim.js into the new localStorage. Nothing in here may stop the game from starting: any failure gives None.
use rusty_leveldb::{LdbIterator, Options, DB};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

const KEY_PREFIX: &[u8] = b"_file://\x00";
pub const MARKER_NAME: &str = "electron-migrated";

pub fn marker_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join(MARKER_NAME)
}

/// Text stored by Chromium: `\x01` then Latin-1 bytes, or `\x00` then UTF-16LE.
fn decode_text(data: &[u8]) -> Option<String> {
    let (&format, rest) = data.split_first()?;
    match format {
        0x01 => Some(rest.iter().map(|&b| b as char).collect()),
        0x00 => {
            if rest.len() % 2 != 0 {
                return None;
            }
            let units: Vec<u16> = rest.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
            String::from_utf16(&units).ok()
        }
        _ => None,
    }
}

/// One LevelDB entry of the file:// origin -> (name, value); None for anything else (other origins, META:, VERSION…).
pub fn decode_entry(key: &[u8], value: &[u8]) -> Option<(String, String)> {
    let name = decode_text(key.strip_prefix(KEY_PREFIX)?)?;
    let value = decode_text(value)?;
    Some((name, value))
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

    fn utf16(s: &str, format: u8) -> Vec<u8> {
        let mut v = vec![format];
        for u in s.encode_utf16() {
            v.extend_from_slice(&u.to_le_bytes());
        }
        v
    }

    #[test]
    fn latin1_key_and_value() {
        let mut key = KEY_PREFIX.to_vec();
        key.push(0x01);
        key.extend_from_slice(b"polytrack_v6_settings");
        let mut value = vec![0x01];
        value.extend_from_slice(&[b'a', 0xE9, b'z']); // "aéz"
        assert_eq!(decode_entry(&key, &value), Some(("polytrack_v6_settings".into(), "aéz".into())));
    }

    #[test]
    fn utf16_key_and_value() {
        let mut key = KEY_PREFIX.to_vec();
        key.extend(utf16("clé€", 0x00));
        let value = utf16("valeur 🏁 €", 0x00);
        assert_eq!(decode_entry(&key, &value), Some(("clé€".into(), "valeur 🏁 €".into())));
    }

    #[test]
    fn mixed_encodings() {
        let mut key = KEY_PREFIX.to_vec();
        key.push(0x01);
        key.extend_from_slice(b"token");
        assert_eq!(decode_entry(&key, &utf16("é", 0x00)), Some(("token".into(), "é".into())));
    }

    #[test]
    fn ignores_other_entries() {
        assert_eq!(decode_entry(b"META:file://", b"\x08\x01"), None);
        assert_eq!(decode_entry(b"VERSION", b"1"), None);
        assert_eq!(decode_entry(b"_https://example.com\x00\x01k", b"\x01v"), None);
        assert_eq!(decode_entry(b"_file://\x00", b"\x01v"), None); // no encoding byte
    }

    #[test]
    fn rejects_bad_encodings() {
        let mut key = KEY_PREFIX.to_vec();
        key.push(0x01);
        key.push(b'k');
        assert_eq!(decode_entry(&key, b""), None);
        assert_eq!(decode_entry(&key, b"\x02v"), None);
        assert_eq!(decode_entry(&key, b"\x00a"), None); // odd UTF-16 length
    }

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
