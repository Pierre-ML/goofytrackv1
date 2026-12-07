//! Port de l'ancien `make_icns.js` : l'icône macOS `.icns` à partir des images PNG de l'icône Windows `.ico`.

use anyhow::{bail, Context, Result};
use std::collections::HashMap;
use std::path::Path;

/// Convertit `ico` en `icns` (un `.icns` est une suite de PNG, chacun marqué de sa taille).
pub fn make(ico_path: &Path, icns_path: &Path) -> Result<()> {
    let ico = std::fs::read(ico_path).with_context(|| format!("lecture de {}", ico_path.display()))?;
    let u16le = |o: usize| u16::from_le_bytes([ico[o], ico[o + 1]]) as usize;
    let u32le = |o: usize| u32::from_le_bytes(ico[o..o + 4].try_into().unwrap()) as usize;
    let mut pngs: HashMap<usize, &[u8]> = HashMap::new();
    for i in 0..u16le(4) {
        let entry = 6 + 16 * i;
        let size = if ico[entry] == 0 { 256 } else { ico[entry] as usize };
        let (len, off) = (u32le(entry + 8), u32le(entry + 12));
        let data = &ico[off..off + len];
        if data.starts_with(&[0x89, 0x50, 0x4e, 0x47]) {
            pngs.insert(size, data);
        }
    }
    const TYPES: [(&str, usize); 8] =
        [("icp4", 16), ("icp5", 32), ("icp6", 64), ("ic07", 128), ("ic08", 256), ("ic11", 32), ("ic12", 64), ("ic13", 256)];
    let mut body = Vec::new();
    let mut count = 0;
    for (ty, size) in TYPES {
        let Some(png) = pngs.get(&size) else { continue };
        body.extend_from_slice(ty.as_bytes());
        body.extend_from_slice(&((8 + png.len()) as u32).to_be_bytes());
        body.extend_from_slice(png);
        count += 1;
    }
    if count == 0 {
        bail!("goofytrack_icon.ico has no PNG image");
    }
    let mut out = b"icns".to_vec();
    out.extend_from_slice(&((8 + body.len()) as u32).to_be_bytes());
    out.extend_from_slice(&body);
    if let Some(dir) = icns_path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(icns_path, out)?;
    println!("Wrote images/goofytrack_icon.icns ({count} images)");
    Ok(())
}
