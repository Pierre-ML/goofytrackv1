//! Parité avec la sortie de référence du build Node (`target/reference-game/`) : `build_car` et `build_patterns`
//! doivent produire les mêmes octets que `sources/build_car.js` et `sources/build_patterns.js`.

use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().expect("racine du dépôt")
}

/// Un dossier temporaire à part pour ce test, vidé à la fin.
struct Tmp(PathBuf);
impl Tmp {
    fn new(name: &str) -> Tmp {
        let p = std::env::temp_dir().join(format!("goofy-models-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        Tmp(p)
    }
}
impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Décrit le premier octet qui diffère.
fn first_diff(a: &[u8], b: &[u8]) -> String {
    if a == b {
        return "identiques".into();
    }
    let n = a.len().min(b.len());
    let i = (0..n).find(|&i| a[i] != b[i]).unwrap_or(n);
    let ctx = |x: &[u8]| String::from_utf8_lossy(&x[i.saturating_sub(20)..(i + 20).min(x.len())]).into_owned();
    format!("longueurs {} / {}, premier écart à l'octet {i} : {:?} / {:?}", a.len(), b.len(), ctx(a), ctx(b))
}

#[test]
fn car_glb_identique_a_la_reference() {
    let root = root();
    let sources = root.join("sources");
    let reference = fs::read(root.join("target/reference-game/models/car.glb")).expect("car.glb de référence");
    let tmp = Tmp::new("car");
    let out = tmp.0.join("models").join("car.glb");
    goofy_models::build_car(&sources, &sources.join("game/models/car.glb"), &out).expect("build_car");
    let got = fs::read(&out).unwrap();
    assert!(got == reference, "car.glb diffère de la référence : {}", first_diff(&got, &reference));
}

#[test]
fn motifs_identiques_a_la_reference() {
    let root = root();
    let ref_dir = root.join("target/reference-game/images");
    let tmp = Tmp::new("patterns");
    goofy_models::build_patterns(&tmp.0).expect("build_patterns");
    let mut names: Vec<String> = fs::read_dir(&tmp.0).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    assert_eq!(names.len(), 45, "nombre de motifs produits : {names:?}");
    let mut bad = Vec::new();
    for n in &names {
        let got = fs::read(tmp.0.join(n)).unwrap();
        let want = fs::read(ref_dir.join(n)).unwrap_or_else(|_| panic!("{n} absent de la référence"));
        if got != want {
            bad.push(format!("{n} : {}", first_diff(&got, &want)));
        }
    }
    assert!(bad.is_empty(), "motifs différents :\n{}", bad.join("\n"));
}
