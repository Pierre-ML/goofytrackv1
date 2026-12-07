//! Le format « LGN1 » de `assets/models/calibra.bin` et `laguna.bin` : « LGN1 », le nombre de groupes (u32), puis
//! pour chaque groupe son nom (8 octets ASCII, complété d'espaces), ses nombres de sommets et d'indices (u32), les
//! sommets (int16 x, y, z) et les indices (u16). Tout en petit-boutiste.

use anyhow::{bail, Result};

pub struct Group {
    pub name: String,
    /// x, y, z à la suite, quantifiés
    pub pos: Vec<i16>,
    pub idx: Vec<u16>,
}

pub fn write(groups: &[Group]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(b"LGN1");
    out.extend_from_slice(&(groups.len() as u32).to_le_bytes());
    for g in groups {
        let mut name = g.name.clone().into_bytes();
        name.resize(8, b' ');
        out.extend_from_slice(&name[..8]);
        out.extend_from_slice(&((g.pos.len() / 3) as u32).to_le_bytes());
        out.extend_from_slice(&(g.idx.len() as u32).to_le_bytes());
        for v in &g.pos {
            out.extend_from_slice(&v.to_le_bytes());
        }
        for v in &g.idx {
            out.extend_from_slice(&v.to_le_bytes());
        }
    }
    out
}

pub fn read(b: &[u8]) -> Result<Vec<Group>> {
    if b.len() < 8 || &b[..4] != b"LGN1" {
        bail!("pas un fichier LGN1");
    }
    let u32_at = |o: usize| -> Result<usize> {
        match b.get(o..o + 4) {
            Some(s) => Ok(u32::from_le_bytes(s.try_into().unwrap()) as usize),
            None => bail!("fichier LGN1 tronqué"),
        }
    };
    let n = u32_at(4)?;
    let mut o = 8;
    let mut groups = Vec::new();
    for _ in 0..n {
        let Some(name) = b.get(o..o + 8) else { bail!("fichier LGN1 tronqué") };
        let name = String::from_utf8_lossy(name).trim_end().to_string();
        let nv = u32_at(o + 8)?;
        let ni = u32_at(o + 12)?;
        o += 16;
        let Some(pb) = b.get(o..o + nv * 6) else { bail!("fichier LGN1 tronqué") };
        let pos = pb.as_chunks::<2>().0.iter().map(|&c| i16::from_le_bytes(c)).collect();
        o += nv * 6;
        let Some(ib) = b.get(o..o + ni * 2) else { bail!("fichier LGN1 tronqué") };
        let idx = ib.as_chunks::<2>().0.iter().map(|&c| u16::from_le_bytes(c)).collect();
        o += ni * 2;
        groups.push(Group { name, pos, idx });
    }
    if o != b.len() {
        bail!("fichier LGN1 : {} octets en trop", b.len() - o);
    }
    Ok(groups)
}
