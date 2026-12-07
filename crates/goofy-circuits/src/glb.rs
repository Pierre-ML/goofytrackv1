//! The circuits' GLB: one node and one mesh per part (`<Name>Road`, `<Name>Start`...), one primitive per material,
//! positions as 32-bit floats, the JSON written like `JSON.stringify` does (the builders' own writer: the chunk
//! lengths are not padded beyond what the data needs).

use crate::js::{self, n, nums, obj, s};
use crate::road::Parts;
use serde_json::Value;

/// A material: name and linear RGB.
pub type Material = (&'static str, [f64; 3]);
/// Same, for materials made at run time.
pub type OwnedMaterial = (String, [f64; 3]);

/// The GLB of `parts`. `generator` is the builder's name, `scene` the scene's name.
pub fn write(parts: &Parts, materials: &[OwnedMaterial], generator: &str, scene: &str) -> Vec<u8> {
    let mut nodes = Vec::new();
    let mut meshes = Vec::new();
    let mut accessors = Vec::new();
    let mut views = Vec::new();
    let mut scene_nodes = Vec::new();
    let mut bin: Vec<u8> = Vec::new();
    for (name, by_material) in &parts.meshes {
        let mut primitives = Vec::new();
        for (material, positions) in by_material {
            let start = bin.len();
            for &x in positions {
                bin.extend_from_slice(&(x as f32).to_le_bytes());
            }
            let length = bin.len() - start;
            let mut lo = [f64::INFINITY; 3];
            let mut hi = [f64::NEG_INFINITY; 3];
            for (i, &x) in positions.iter().enumerate() {
                lo[i % 3] = js::min(lo[i % 3], x);
                hi[i % 3] = js::max(hi[i % 3], x);
            }
            views.push(obj(vec![("buffer", n(0.0)), ("byteOffset", n(start as f64)), ("byteLength", n(length as f64)), ("target", n(34962.0))]));
            accessors.push(obj(vec![
                ("bufferView", n((views.len() - 1) as f64)),
                ("componentType", n(5126.0)),
                ("count", n((positions.len() / 3) as f64)),
                ("type", s("VEC3")),
                ("min", nums(&lo)),
                ("max", nums(&hi)),
            ]));
            let index = materials.iter().position(|(m, _)| m == material).map(|i| i as f64).unwrap_or(-1.0);
            primitives.push(obj(vec![
                ("attributes", obj(vec![("POSITION", n((accessors.len() - 1) as f64))])),
                ("material", n(index)),
                ("mode", n(4.0)),
            ]));
        }
        meshes.push(obj(vec![("name", s(name)), ("primitives", Value::Array(primitives))]));
        nodes.push(obj(vec![("name", s(name)), ("mesh", n((meshes.len() - 1) as f64))]));
        scene_nodes.push(n((nodes.len() - 1) as f64));
    }
    let materials_json: Vec<Value> = materials
        .iter()
        .map(|(name, rgb)| {
            obj(vec![
                ("name", s(name)),
                (
                    "pbrMetallicRoughness",
                    obj(vec![("baseColorFactor", nums(&[rgb[0], rgb[1], rgb[2], 1.0])), ("metallicFactor", n(0.0)), ("roughnessFactor", n(0.8))]),
                ),
            ])
        })
        .collect();
    let gltf = obj(vec![
        ("asset", obj(vec![("version", s("2.0")), ("generator", s(generator))])),
        ("scene", n(0.0)),
        ("scenes", Value::Array(vec![obj(vec![("name", s(scene)), ("nodes", Value::Array(scene_nodes))])])),
        ("nodes", Value::Array(nodes)),
        ("meshes", Value::Array(meshes)),
        ("materials", Value::Array(materials_json)),
        ("accessors", Value::Array(accessors)),
        ("bufferViews", Value::Array(views)),
        ("buffers", Value::Array(vec![obj(vec![("byteLength", n(bin.len() as f64))])])),
    ]);
    let mut json = js::stringify(&gltf).into_bytes();
    json.resize(json.len() + (4 - json.len() % 4) % 4, 0x20);
    let mut out = Vec::with_capacity(28 + json.len() + bin.len());
    out.extend_from_slice(&0x46546C67u32.to_le_bytes());
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&((28 + json.len() + bin.len()) as u32).to_le_bytes());
    out.extend_from_slice(&(json.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x4E4F534Au32.to_le_bytes());
    out.extend_from_slice(&json);
    out.extend_from_slice(&(bin.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x004E4942u32.to_le_bytes());
    out.extend_from_slice(&bin);
    out
}

/// The materials of the circuits' roads, linear RGB: road, kerb and line colours are the ones of the game's own
/// road parts, the barrier is a lighter steel.
pub fn base_materials(with_sand: bool) -> Vec<OwnedMaterial> {
    let mut m: Vec<OwnedMaterial> = vec![
        ("Road".into(), [0.2957, 0.2957, 0.2957]),
        ("RoadEdgeRed".into(), [0.8, 0.0323, 0.0127]),
        ("RoadEdgeWhite".into(), [0.8, 0.8, 0.8]),
        ("RoadBarrier".into(), [0.33, 0.35, 0.38]),
        ("StartLine".into(), [0.8, 0.8, 0.8]),
        ("Checkpoint".into(), [0.76, 0.52, 0.02]),
        ("FinishWhite".into(), [0.8, 0.8, 0.8]),
        ("FinishBlack".into(), [0.01, 0.01, 0.012]),
        ("Finish".into(), [0.64, 0.02, 0.02]),
    ];
    if with_sand {
        m.push(("Sand".into(), [0.62, 0.47, 0.25]));
    }
    m
}
