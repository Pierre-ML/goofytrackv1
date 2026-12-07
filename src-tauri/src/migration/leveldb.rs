//! Decoding of the Chromium LevelDB entries of the localStorage (origin file://).

const KEY_PREFIX: &[u8] = b"_file://\x00";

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
}
