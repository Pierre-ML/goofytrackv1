//! Écriture du `pieces.glb` : un maillage par pièce, une primitive par matériau, normales à plat.

use crate::{Materiau, Triangle};

fn srgb_vers_lineaire(c: u8) -> f64 {
    let c = c as f64 / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

/// Construit le GLB des pièces `(nom du maillage, groupes par matériau)`.
pub fn ecrire(maillages: &[(String, Vec<(Materiau, Vec<Triangle>)>)]) -> Vec<u8> {
    let mut bin: Vec<u8> = Vec::new();
    let mut vues = Vec::new();
    let mut accesseurs = Vec::new();
    let mut meshes = Vec::new();
    let mut noeuds = Vec::new();
    for (i, (nom, groupes)) in maillages.iter().enumerate() {
        let mut prims = Vec::new();
        for (m, tris) in groupes {
            let mut pos: Vec<f32> = Vec::new();
            let mut nor: Vec<f32> = Vec::new();
            for t in tris {
                let u = [t[1][0] - t[0][0], t[1][1] - t[0][1], t[1][2] - t[0][2]];
                let v = [t[2][0] - t[0][0], t[2][1] - t[0][1], t[2][2] - t[0][2]];
                let mut n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
                let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-30);
                n = n.map(|c| c / l);
                for s in t {
                    pos.extend_from_slice(s);
                    nor.extend_from_slice(&n);
                }
            }
            let (mut mn, mut mx) = ([f32::MAX; 3], [f32::MIN; 3]);
            for p in pos.chunks(3) {
                for k in 0..3 {
                    mn[k] = mn[k].min(p[k]);
                    mx[k] = mx[k].max(p[k]);
                }
            }
            let mut ajoute = |donnees: &[f32], bornes: Option<([f32; 3], [f32; 3])>| -> usize {
                let debut = bin.len();
                for v in donnees {
                    bin.extend_from_slice(&v.to_le_bytes());
                }
                vues.push(format!("{{\"buffer\":0,\"byteOffset\":{debut},\"byteLength\":{},\"target\":34962}}", donnees.len() * 4));
                let mut a = format!("{{\"bufferView\":{},\"componentType\":5126,\"count\":{},\"type\":\"VEC3\"", vues.len() - 1, donnees.len() / 3);
                if let Some((a0, a1)) = bornes {
                    a += &format!(",\"min\":[{},{},{}],\"max\":[{},{},{}]", a0[0], a0[1], a0[2], a1[0], a1[1], a1[2]);
                }
                a.push('}');
                accesseurs.push(a);
                accesseurs.len() - 1
            };
            let ap = ajoute(&pos, Some((mn, mx)));
            let an = ajoute(&nor, None);
            let mat = Materiau::TOUS.iter().position(|x| x == m).unwrap();
            prims.push(format!("{{\"attributes\":{{\"POSITION\":{ap},\"NORMAL\":{an}}},\"material\":{mat},\"mode\":4}}"));
        }
        meshes.push(format!("{{\"name\":\"{nom}\",\"primitives\":[{}]}}", prims.join(",")));
        noeuds.push(format!("{{\"name\":\"{nom}\",\"mesh\":{i}}}"));
    }
    let materiaux: Vec<String> = Materiau::TOUS
        .iter()
        .map(|m| {
            let [r, g, b] = m.couleur().map(srgb_vers_lineaire);
            format!("{{\"name\":\"{}\",\"pbrMetallicRoughness\":{{\"baseColorFactor\":[{r:.5},{g:.5},{b:.5},1],\"metallicFactor\":0,\"roughnessFactor\":0.9}}}}", m.nom())
        })
        .collect();
    let indices: Vec<String> = (0..noeuds.len()).map(|i| i.to_string()).collect();
    let json = format!(
        "{{\"asset\":{{\"version\":\"2.0\",\"generator\":\"goofy-pieces\"}},\"scene\":0,\"scenes\":[{{\"nodes\":[{}]}}],\"nodes\":[{}],\"meshes\":[{}],\"materials\":[{}],\"accessors\":[{}],\"bufferViews\":[{}],\"buffers\":[{{\"byteLength\":{}}}]}}",
        indices.join(","),
        noeuds.join(","),
        meshes.join(","),
        materiaux.join(","),
        accesseurs.join(","),
        vues.join(","),
        bin.len()
    );
    let mut jb = json.into_bytes();
    jb.resize(jb.len() + (4 - jb.len() % 4) % 4, 0x20);
    let mut bb = bin;
    bb.resize(bb.len() + (4 - bb.len() % 4) % 4, 0);
    let total = 12 + 8 + jb.len() + 8 + bb.len();
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(&0x46546C67u32.to_le_bytes());
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&(total as u32).to_le_bytes());
    out.extend_from_slice(&(jb.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x4E4F534Au32.to_le_bytes());
    out.extend_from_slice(&jb);
    out.extend_from_slice(&(bb.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x004E4942u32.to_le_bytes());
    out.extend_from_slice(&bb);
    out
}
