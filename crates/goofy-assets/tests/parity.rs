//! Parité octet pour octet avec les fichiers commités (fabriqués par les anciens outils Node).

use goofy_assets::{bin_format, engine_sound, icns, livery_map, simplify::simplify};
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn same(name: &str, got: &[u8], want: &[u8]) {
    if got != want {
        let at = got.iter().zip(want).position(|(a, b)| a != b);
        panic!("{name} diffère : {} octets contre {}, premier écart à {at:?}", got.len(), want.len());
    }
}

#[test]
fn engine_sound_wav() {
    for name in engine_sound::NAMES {
        let (wav, _, _) = engine_sound::make(name).unwrap();
        let want = std::fs::read(root().join(format!("assets/audio/engine_{name}.wav"))).unwrap();
        same(name, &wav, &want);
    }
}

#[test]
fn livery_maps_svg() {
    let dir = tempfile::tempdir().unwrap();
    livery_map::run(&root(), dir.path()).unwrap();
    // Les svg de docs/images sont plus anciens que le car.glb actuel (faits avec la 2.20.1) : la référence est la
    // sortie de l'ancien outil Node (`make_livery_map.js` de l'ancien outillage Node) sur le car.glb d'aujourd'hui.
    for f in ["standard", "mp4_7a", "r26"] {
        let file = format!("livery_map_{f}.svg");
        let got = std::fs::read(dir.path().join(&file)).unwrap();
        let want = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/images").join(&file)).unwrap();
        same(&file, &got, &want);
    }
}

#[test]
fn icns_file() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("goofytrack_icon.icns");
    icns::make(&root().join("assets/images/goofytrack_icon.ico"), &out).unwrap();
    same("icns", &std::fs::read(out).unwrap(), &std::fs::read(root().join("assets/images/goofytrack_icon.icns")).unwrap());
}

#[test]
fn lgn1_round_trip() {
    for f in ["calibra", "laguna"] {
        let bytes = std::fs::read(root().join(format!("assets/models/{f}.bin"))).unwrap();
        let groups = bin_format::read(&bytes).unwrap();
        assert!(!groups.is_empty());
        same(f, &bin_format::write(&groups), &bytes);
    }
}

#[test]
fn simplify_grid() {
    // une grille plane de 9 x 9 sommets (128 triangles), réduite à 40
    let n = 9usize;
    let mut pos = Vec::new();
    for y in 0..n {
        for x in 0..n {
            pos.extend_from_slice(&[x as f64, y as f64, 0.0]);
        }
    }
    let mut idx = Vec::new();
    for y in 0..n - 1 {
        for x in 0..n - 1 {
            let a = (y * n + x) as u32;
            let (b, c, d) = (a + 1, a + n as u32, a + n as u32 + 1);
            idx.extend_from_slice(&[a, b, d, a, d, c]);
        }
    }
    let (p, i) = simplify(&pos, &idx, 40);
    assert!(i.len() / 3 <= 40 && i.len() / 3 > 0);
    assert!(i.iter().all(|&v| (v as usize) < p.len() / 3));
    // le contour tient : les quatre coins restent
    for corner in [[0.0, 0.0], [8.0, 0.0], [0.0, 8.0], [8.0, 8.0]] {
        assert!(p.chunks(3).any(|v| v[0] == corner[0] && v[1] == corner[1]), "coin {corner:?} perdu");
    }
    // déterministe
    assert_eq!(simplify(&pos, &idx, 40), (p, i));
}
