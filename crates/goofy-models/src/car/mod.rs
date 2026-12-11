//! Le modèle F1 de la voiture du mod (port de l'ancien `sources/build_car.js`).
//!
//! Remplace les maillages « Body » et « Suspension » du car.glb d'origine, ajoute les ailerons (Wing0.., un maillage
//! par style), les carrosseries d'icône, les jantes et les échappements, et laisse tout le reste (forme de
//! collision, jantes, échappements du jeu) octet pour octet, de sorte que la physique ne change pas.

mod bodies;
mod chassis;
mod glyphs;
mod godot;
mod model;
mod rims;
mod wings;

use crate::glb::{self, Data, Doc};
use crate::js;
use crate::mesh::*;
use anyhow::{bail, Context, Result};
use bodies::{BodyParts, HELMETS};
use model::{add_fitted, CALIBRA_FIT, LAGUNA_FIT};
use rims::{ExhaustParts, RimParts, EXHAUST_COUNT, RIM_COUNT};
use serde_json::{json, Map, Value};
use std::path::Path;
use wings::{WingParts, WING_COUNT};

// Hauteurs de référence dans l'espace du châssis (fixées par la physique du jeu)
pub const GROUND: f64 = -0.738; // la route, suspension au repos
pub const FRONT_AXLE_Z: f64 = 1.3478;
pub const REAR_AXLE_Z: f64 = -1.52686;
pub const TYRE_RADIUS: f64 = 0.331; // le pneu du jeu (Wheel0)

/// Le Wing des modèles posés sur la Laguna / la Calibra : l'aileron arrière relevé et reculé.
const LAGUNA_WING: (f64, f64) = (0.335, 0.12); // (lift, back)
const CALIBRA_WING: (f64, f64) = (0.335, 0.12);

// Projection UV de la peinture : un « éventail » autour d'un axe sous la voiture.
const UV_AXIS_Y: f64 = -0.80;
const UV_Z_FRONT: f64 = 2.05;
const UV_LENGTH: f64 = 4.10;

/// La voiture de base : une pièce par matériau, plus la suspension.
struct Base {
    main: Part,
    black: Part,
    frame: Part,
    helmet: Part,
    visor: Part,
    susp: Part,
}

fn build_base() -> Base {
    let mut b = Base {
        main: Part::new(),
        black: Part::new(),
        frame: Part::new(),
        helmet: Part::new(),
        visor: Part::new(),
        susp: Part::new(),
    };
    let tube_keys: [[f64; 5]; 15] = [
        [1.97, 0.035, -0.540, -0.580, 2.2],
        [1.92, 0.062, -0.512, -0.594, 2.4],
        [1.75, 0.090, -0.458, -0.594, 2.6],
        [1.50, 0.115, -0.388, -0.580, 2.8],
        [1.20, 0.145, -0.308, -0.570, 3.0],
        [0.90, 0.185, -0.238, -0.585, 3.2],
        [0.60, 0.230, -0.182, -0.610, 3.4],
        [0.40, 0.250, -0.156, -0.620, 3.5],
        [0.00, 0.270, -0.126, -0.620, 3.5],
        [-0.30, 0.275, -0.110, -0.620, 3.5],
        [-0.60, 0.270, -0.130, -0.620, 3.2],
        [-0.95, 0.235, -0.200, -0.610, 3.0],
        [-1.30, 0.170, -0.280, -0.570, 2.8],
        [-1.55, 0.125, -0.305, -0.500, 2.5],
        [-1.72, 0.100, -0.315, -0.445, 2.2],
    ];
    // Monocoque : nez, baignoire, boîte de vitesses
    chassis::monocoque(&tube_keys, &mut b.main, &mut b.black, &mut b.frame);

    // Airbox et colonne du capot moteur
    let spine_keys: [[f64; 5]; 7] = [
        [-0.20, 0.085, 0.185, -0.140, 2.6],
        [-0.32, 0.100, 0.192, -0.160, 2.6],
        [-0.55, 0.115, 0.176, -0.200, 2.6],
        [-0.90, 0.100, 0.100, -0.250, 2.4],
        [-1.25, 0.065, -0.020, -0.300, 2.2],
        [-1.55, 0.036, -0.150, -0.330, 2.0],
        [-1.70, 0.022, -0.240, -0.350, 2.0],
    ];
    chassis::cover(&mut b.main, &spine_keys, -0.20, 0.62, 28);
    // Entrée d'air au-dessus de la tête du pilote
    cap(&mut b.black, &ring(-0.196, RingSpec { w: 0.05, top: 0.165, bot: 0.045, n: 2.4, np: 20, ..Default::default() }), true);
    // Aileron de requin
    extrude(
        &mut b.main,
        &[[-0.78, 0.09], [-0.95, 0.105], [-1.52, 0.02], [-1.60, -0.16], [-1.30, -0.10]],
        -0.006,
        0.006,
        &|z, y, x| [x, y, z],
    );
    // Caméra T
    box_(&mut b.black, 0.0, 0.207, -0.40, 0.032, 0.036, 0.11);

    // Pontons
    let pod_keys: [[f64; 6]; 7] = [
        [0.44, 0.400, 0.165, -0.225, -0.430, 3.0],
        [0.30, 0.415, 0.185, -0.205, -0.470, 3.2],
        [0.00, 0.425, 0.195, -0.200, -0.540, 3.4],
        [-0.40, 0.410, 0.195, -0.225, -0.600, 3.4],
        [-0.80, 0.355, 0.170, -0.300, -0.615, 3.2],
        [-1.10, 0.280, 0.130, -0.390, -0.615, 3.0],
        [-1.35, 0.200, 0.070, -0.470, -0.610, 2.6],
    ];
    chassis::sidepods(&pod_keys, &mut b.main, &mut b.black);

    // Plancher et diffuseur
    chassis::floor(&mut b.frame);

    // Halo, pilote, rétroviseurs
    {
        let arm: [V3; 7] = [
            [0.19, -0.13, -0.46],
            [0.202, -0.045, -0.36],
            [0.212, 0.022, -0.22],
            [0.208, 0.05, -0.06],
            [0.178, 0.06, 0.12],
            [0.10, 0.056, 0.26],
            [0.0, 0.042, 0.325],
        ];
        let mut hoop: Vec<V3> = arm[..6].iter().map(|p| [-p[0], p[1], p[2]]).collect();
        hoop.push(arm[6]);
        hoop.extend(arm[..6].iter().rev());
        tube(&mut b.frame, &smooth_path(&hoop, 4), 0.021, TubeOpts { sides: 10, ..Default::default() });
        let radii = [0.019, 0.018, 0.017, 0.016, 0.016, 0.016, 0.016, 0.016, 0.016, 0.016, 0.016, 0.016, 0.016];
        tube(
            &mut b.frame,
            &smooth_path(&[[0.0, 0.04, 0.325], [0.0, 0.0, 0.385], [0.0, -0.09, 0.44], [0.0, -0.17, 0.47]], 4),
            &radii[..],
            TubeOpts { sides: 8, caps: true, flatten: 1.6 },
        );

        let hc = [0.0, -0.045, -0.06];
        let hr = [0.100, 0.110, 0.122];
        ellipsoid(&mut b.helmet, hc, hr, EllOpts::default());
        ellipsoid(
            &mut b.visor,
            hc,
            [hr[0] * 1.025, hr[1] * 1.025, hr[2] * 1.025],
            EllOpts { az0: -1.15, az1: 1.15, el0: -0.12, el1: 0.42, n_az: 14, n_el: 5 },
        );

        for side in [1.0, -1.0] {
            let x = side * 0.335;
            box_(&mut b.main, x, -0.085, 0.335, 0.105, 0.05, 0.035);
            box_(&mut b.black, x, -0.085, 0.3165, 0.09, 0.038, 0.004);
            tube(&mut b.frame, &[[side * 0.24, -0.165, 0.34], [side * 0.30, -0.10, 0.335]], 0.008, TubeOpts { sides: 6, ..Default::default() });
        }
    }

    // Suspension (les morph targets suivent les roues)
    {
        let susp = &mut b.susp;
        let mut arm = |a: Pt, bb: V3, r: f64| {
            tube_m(susp, &[a, Pt::new(bb)], r, TubeOpts { sides: 6, caps: true, flatten: 1.0 });
        };
        for (si, s) in [1.0, -1.0].into_iter().enumerate() {
            // Coin avant : cible 0 = +x, 1 = -x
            let m = Some(Morph { t: si as u8, w: 1.0 });
            let fz = FRONT_AXLE_Z;
            let at = |p: V3| Pt { p, m };
            let fl = at([s * 0.548, -0.42, fz]);
            let fu = at([s * 0.548, -0.19, fz - 0.02]);
            arm(fl, [s * 0.105, -0.555, 1.55], 0.012);
            arm(fl, [s * 0.140, -0.555, 1.10], 0.012);
            arm(fu, [s * 0.100, -0.405, 1.50], 0.012);
            arm(fu, [s * 0.130, -0.335, 1.12], 0.012);
            arm(at([s * 0.50, -0.43, fz]), [s * 0.11, -0.36, 1.30], 0.010); // biellette de poussée
            arm(at([s * 0.548, -0.30, fz + 0.12]), [s * 0.11, -0.45, 1.47], 0.009); // biellette de direction
            // Coin arrière : cible 2 = +x, 3 = -x
            let m = Some(Morph { t: 2 + si as u8, w: 1.0 });
            let at = |p: V3| Pt { p, m };
            let rz = REAR_AXLE_Z;
            let rl = at([s * 0.584, -0.42, rz]);
            let ru = at([s * 0.584, -0.19, rz]);
            arm(rl, [s * 0.160, -0.555, -1.20], 0.012);
            arm(rl, [s * 0.070, -0.540, -1.62], 0.012);
            arm(ru, [s * 0.150, -0.350, -1.22], 0.012);
            arm(ru, [s * 0.070, -0.360, -1.60], 0.012);
            arm(at([s * 0.584, -0.30, rz]), [s * 0.09, -0.42, rz], 0.020); // arbre de transmission
            arm(at([s * 0.52, -0.21, rz + 0.03]), [s * 0.12, -0.52, -1.40], 0.010); // tirant
        }
    }
    b
}

// ---------------------------------------------------------------- Assemblage du GLB

struct Builder {
    doc: Doc,
}

/// Réglages d'une primitive.
#[derive(Default, Clone, Copy)]
struct PrimOpts {
    with_uv: bool,
    with_morph: bool,
    bare: bool,
    /// Décalage en y déjà appliqué aux sommets : les UV se calculent dans l'espace du châssis (0 pour `build_car`).
    uv_dy: f64,
}

impl Builder {
    fn arr(&mut self, key: &str) -> &mut Vec<Value> {
        self.doc.arr(key)
    }

    /// Les UV de peinture : projection en éventail autour d'un axe sous la voiture. u suit l'angle autour du corps
    /// (0,5 = axe central), v va du nez (0) à la queue (1).
    fn uvs(part: &Part, dy: f64) -> Vec<f32> {
        let mut uv = vec![0.0f32; part.count() * 2];
        for i in 0..part.count() {
            let (x, y, z) = (part.pos[i * 3], part.pos[i * 3 + 1], part.pos[i * 3 + 2]);
            uv[i * 2] = (0.5 + js::atan2(x, (y - dy) - UV_AXIS_Y) / std::f64::consts::PI) as f32;
            uv[i * 2 + 1] = (1.0f64.min(0.0f64.max((UV_Z_FRONT - z) / UV_LENGTH))) as f32;
        }
        uv
    }

    /// Une primitive du maillage `part` avec le matériau d'indice `material`.
    fn primitive(&mut self, part: &Part, material: usize, o: PrimOpts) -> Value {
        let pos: Vec<f32> = part.pos.iter().map(|&x| x as f32).collect();
        let mut attributes = Map::new();
        attributes.insert("POSITION".into(), json!(self.doc.add_accessor(Data::F32(&pos), "VEC3", true)));
        if !o.bare {
            let normals = compute_normals(part);
            attributes.insert("NORMAL".into(), json!(self.doc.add_accessor(Data::F32(&normals), "VEC3", false)));
        }
        let indices = if part.count() > 65535 {
            let idx: Vec<u32> = part.idx.iter().map(|&i| i as u32).collect();
            self.doc.add_accessor(Data::U32(&idx), "SCALAR", false)
        } else {
            let idx: Vec<u16> = part.idx.iter().map(|&i| i as u16).collect();
            self.doc.add_accessor(Data::U16(&idx), "SCALAR", false)
        };
        let mut prim = Map::new();
        prim.insert("indices".into(), json!(indices));
        prim.insert("material".into(), json!(material));
        prim.insert("mode".into(), json!(4));
        if o.with_uv {
            let uv = Self::uvs(part, o.uv_dy);
            attributes.insert("TEXCOORD_0".into(), json!(self.doc.add_accessor(Data::F32(&uv), "VEC2", false)));
        }
        let mut out = Map::new();
        out.insert("attributes".into(), Value::Object(attributes));
        for (k, v) in prim {
            out.insert(k, v);
        }
        if o.with_morph {
            let mut targets = Vec::new();
            for t in 0..4u8 {
                let mut d = vec![0.0f32; part.pos.len()];
                for (i, m) in part.morph.iter().enumerate() {
                    if let Some(m) = m {
                        if m.t == t {
                            d[i * 3 + 1] = (-0.5 * m.w) as f32;
                        }
                    }
                }
                let acc = self.doc.add_accessor(Data::F32(&d), "VEC3", true);
                targets.push(json!({ "POSITION": acc }));
            }
            out.insert("targets".into(), Value::Array(targets));
        }
        Value::Object(out)
    }

    /// L'indice du premier matériau de ce nom (`findIndex`).
    fn mat(&mut self, name: &str) -> Result<usize> {
        self.arr("materials")
            .iter()
            .position(|m| m["name"] == name)
            .with_context(|| format!("matériau « {name} » introuvable dans le car.glb d'origine"))
    }

    /// Les primitives des maillages non vides de `list` : (maillage, matériau).
    fn prims(&mut self, list: &[(&Part, &str)], o: PrimOpts) -> Result<Vec<Value>> {
        let mut out = Vec::new();
        for (part, m) in list {
            if part.count() > 0 {
                let mi = self.mat(m)?;
                out.push(self.primitive(part, mi, o));
            }
        }
        Ok(out)
    }

    /// Ajoute un maillage, son nœud, et le nœud à la scène.
    fn add_mesh(&mut self, name: &str, primitives: Vec<Value>) {
        self.arr("meshes").push(json!({ "name": name, "primitives": primitives }));
        let mesh = self.arr("meshes").len() - 1;
        self.arr("nodes").push(json!({ "mesh": mesh, "name": name }));
        let node = self.arr("nodes").len() - 1;
        self.doc.json["scenes"][0]["nodes"].as_array_mut().expect("scenes[0].nodes").push(json!(node));
    }

    fn add_material(&mut self, v: Value) {
        self.arr("materials").push(v);
    }
}

fn pbr(color: [f64; 4], metallic: f64, roughness: f64) -> Value {
    json!({ "baseColorFactor": color, "metallicFactor": metallic, "roughnessFactor": roughness })
}

/// Pose un aileron sur la Laguna ou la Calibra : le morceau arrière relevé et reculé.
fn lift_wing(parts: &mut WingParts, (lift, back): (f64, f64)) {
    for part in [&mut parts.w, &mut parts.f, &mut parts.light] {
        for v in (0..part.pos.len()).step_by(3) {
            if part.pos[v + 2] < 0.0 {
                part.pos[v + 1] += lift;
                part.pos[v + 2] -= back;
            }
        }
    }
}

pub use godot::build_car_godot;

pub fn build_car(assets: &Path, original_car_glb: &Path, out_glb: &Path) -> Result<()> {
    let laguna = model::load(assets, "laguna.bin", 1.0)?;
    let calibra = model::load(assets, "calibra.bin", 4.0)?; // stocké en unités de 4 m
    let base = build_base();

    let original = std::fs::read(original_car_glb).with_context(|| format!("lecture de {}", original_car_glb.display()))?;
    let g = glb::read(&original)?;
    let mut b = Builder { doc: Doc { json: g.json, bin: g.bin } };

    // Peinture plus brillante, carbone satiné
    for (name, roughness) in [("Main", 0.28), ("Metal", 0.45), ("AirIntake", 0.6)] {
        let i = b.mat(name)?;
        b.arr("materials")[i]["pbrMetallicRoughness"]["roughnessFactor"] = json!(roughness);
    }
    b.add_material(json!({ "name": "Helmet", "pbrMetallicRoughness": pbr([0.85, 0.85, 0.85, 1.0], 0.0, 0.25) }));
    b.add_material(json!({ "name": "Visor", "pbrMetallicRoughness": pbr([0.01, 0.01, 0.015, 1.0], 0.0, 0.08) }));
    // La peinture des ailerons : celle de la carrosserie (motif et couleur primaire), ou une couleur à eux
    {
        let i = b.mat("Main")?;
        let mut wing_mat = b.arr("materials")[i].clone();
        wing_mat["name"] = json!("Wing");
        b.add_material(wing_mat);
    }

    let opts_uv = PrimOpts { with_uv: true, ..Default::default() };

    // Body et Suspension
    let prims = b.prims(
        &[
            (&base.main, "Main"),
            (&base.black, "AirIntake"),
            (&base.frame, "Metal"),
            (&base.helmet, "Helmet"),
            (&base.visor, "Visor"),
        ],
        opts_uv,
    )?;
    // (la primitive de chaque pièce est créée même vide dans le JS : ces pièces ne le sont jamais)
    if prims.len() != 5 {
        bail!("le corps de la voiture a une pièce vide");
    }
    set_mesh_primitives(&mut b, "Body", prims)?;
    let susp_mat = b.mat("Metal")?;
    let sp = b.primitive(&base.susp, susp_mat, PrimOpts { with_morph: true, ..Default::default() });
    set_mesh_primitives(&mut b, "Suspension", vec![sp])?;

    // Ailerons
    for i in 0..WING_COUNT {
        let mut parts = WingParts::default();
        wings::build(i, &mut parts);
        let prims = b.prims(&[(&parts.w, "Wing"), (&parts.f, "Metal"), (&parts.light, "BrakeLight")], opts_uv)?;
        b.add_mesh(&format!("Wing{i}"), prims);
    }

    // Les couleurs propres des pièces d'icône : les casques (jaune en 1992, bleu en 2006), le lettrage des pneus
    b.add_material(json!({ "name": "Helmet92", "pbrMetallicRoughness": pbr([0.95, 0.62, 0.0, 1.0], 0.0, 0.25) }));
    b.add_material(json!({ "name": "Helmet06", "pbrMetallicRoughness": pbr([0.03, 0.12, 0.48, 1.0], 0.0, 0.25) }));
    b.add_material(json!({ "name": "TireText", "pbrMetallicRoughness": pbr([0.80, 0.52, 0.06, 1.0], 0.0, 0.6) }));
    // ceux de la Laguna : son chrome et ses phares ; son badge Monaco GP et ses étriers rouges
    b.add_material(json!({ "name": "Chrome", "pbrMetallicRoughness": pbr([0.78, 0.79, 0.81, 1.0], 0.55, 0.22) }));
    b.add_material(json!({ "name": "Headlight", "pbrMetallicRoughness": pbr([0.86, 0.88, 0.92, 1.0], 0.3, 0.12) }));
    b.add_material(json!({ "name": "BadgeFace", "pbrMetallicRoughness": pbr([0.84, 0.85, 0.87, 1.0], 0.4, 0.3) }));
    b.add_material(json!({ "name": "BadgeRed", "pbrMetallicRoughness": pbr([0.80, 0.03, 0.05, 1.0], 0.0, 0.35) }));
    b.add_material(json!({ "name": "Caliper", "pbrMetallicRoughness": pbr([0.72, 0.02, 0.03, 1.0], 0.1, 0.35) }));

    // Les carrosseries d'icône
    for (i, helmet) in HELMETS.iter().enumerate() {
        let p: BodyParts = bodies::build(i, &laguna, &calibra)?;
        let prims = b.prims(
            &[
                (&p.main, "Main"),
                (&p.black, "AirIntake"),
                (&p.frame, "Metal"),
                (&p.helmet, *helmet),
                (&p.visor, "Visor"),
                (&p.chrome, "Chrome"),
                (&p.lamp, "Headlight"),
                (&p.badge, "BadgeFace"),
                (&p.red, "BadgeRed"),
                (&p.caliper, "Caliper"),
            ],
            opts_uv,
        )?;
        b.add_mesh(&format!("Body{}", i + 1), prims);
    }

    // Les ailerons tels qu'ils sont posés sur la Laguna (WingNL) : l'arrière relevé et reculé, et les feux arrière
    // de la Laguna pour leur feu stop
    for i in 0..WING_COUNT {
        let mut parts = WingParts::default();
        wings::build(i, &mut parts);
        lift_wing(&mut parts, LAGUNA_WING);
        add_fitted(&mut parts.light, laguna.tail("laguna.bin")?, &LAGUNA_FIT);
        let prims = b.prims(&[(&parts.w, "Wing"), (&parts.f, "Metal"), (&parts.light, "BrakeLight")], opts_uv)?;
        b.add_mesh(&format!("Wing{i}L"), prims);
    }
    // Et sur la Calibra (WingNC) : sur son coffre, ses feux arrière pour feu stop. L'aileron Standard (Wing0C) n'est
    // pas un aileron du tout, la voiture telle qu'elle est sortie d'usine : les autres en mettent un
    for i in 0..WING_COUNT {
        let mut parts = WingParts::default();
        if i > 0 {
            wings::build(i, &mut parts);
        }
        lift_wing(&mut parts, CALIBRA_WING);
        add_fitted(&mut parts.light, calibra.tail("calibra.bin")?, &CALIBRA_FIT);
        let prims = b.prims(&[(&parts.w, "Wing"), (&parts.f, "Metal"), (&parts.light, "BrakeLight")], opts_uv)?;
        b.add_mesh(&format!("Wing{i}C"), prims);
    }

    // Les parties lumineuses des jantes 2.28 (néon) et des échappements (jet)
    b.add_material(json!({
        "name": "Neon",
        "emissiveFactor": [0.15, 0.95, 1.0],
        "pbrMetallicRoughness": pbr([0.3, 1.0, 1.0, 1.0], 0.0, 0.4)
    }));
    b.add_material(json!({
        "name": "Jet",
        "emissiveFactor": [0.2, 0.55, 1.0],
        "pbrMetallicRoughness": pbr([0.35, 0.65, 1.0, 1.0], 0.0, 0.4)
    }));
    // le pneu du jeu, tel que Wheel0 l'a (compressé Draco : sa primitive est partagée telle quelle)
    let tyre = {
        let nodes = b.arr("nodes").clone();
        let wheel0 = nodes.iter().find(|n| n["name"] == "Wheel0").context("nœud Wheel0 introuvable")?;
        let mesh_i = wheel0["mesh"].as_u64().context("Wheel0 sans maillage")? as usize;
        let meshes = b.arr("meshes").clone();
        let mats = b.arr("materials").clone();
        meshes[mesh_i]["primitives"]
            .as_array()
            .context("primitives de Wheel0")?
            .iter()
            .find(|p| p["material"].as_u64().map(|m| mats[m as usize]["name"] == "Tire").unwrap_or(false))
            .context("pneu de Wheel0 introuvable")?
            .clone()
    };
    let bare = PrimOpts { bare: true, ..Default::default() };
    for i in 0..RIM_COUNT {
        let mut p = RimParts::default();
        rims::build_rim(i, &mut p);
        let mut prims = vec![tyre.clone()];
        prims.extend(b.prims(
            &[(&p.rim, "Rim"), (&p.metal, "Metal"), (&p.text, "TireText"), (&p.chrome, "Chrome"), (&p.glow, "Neon")],
            bare,
        )?);
        b.add_mesh(&format!("Wheel{}", 12 + i), prims);
    }
    for i in 0..EXHAUST_COUNT {
        let mut p = ExhaustParts::default();
        rims::build_exhaust(i, &mut p);
        let prims = b.prims(&[(&p.metal, "Metal"), (&p.black, "AirIntake"), (&p.glow, "Jet")], bare)?;
        b.add_mesh(&format!("Exhaust{}", 8 + i), prims);
    }

    let bin_size = b.doc.bin.len();
    b.doc.json["buffers"][0]["byteLength"] = json!(bin_size);
    let generator = b.doc.json["asset"]["generator"].as_str().unwrap_or("").to_string() + " + PolyTrack F1 mod";
    b.doc.json["asset"]["generator"] = json!(generator);

    let bytes = glb::write(&b.doc.json, &b.doc.bin);
    if let Some(dir) = out_glb.parent() {
        std::fs::create_dir_all(dir).with_context(|| format!("création de {}", dir.display()))?;
    }
    std::fs::write(out_glb, bytes).with_context(|| format!("écriture de {}", out_glb.display()))?;
    Ok(())
}

/// `json.meshes.find(m => m.name === name).primitives = prims`
fn set_mesh_primitives(b: &mut Builder, name: &str, prims: Vec<Value>) -> Result<()> {
    let mesh = b
        .arr("meshes")
        .iter_mut()
        .find(|m| m["name"] == name)
        .with_context(|| format!("maillage « {name} » introuvable dans le car.glb d'origine"))?;
    mesh["primitives"] = Value::Array(prims);
    Ok(())
}
