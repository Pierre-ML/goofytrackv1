//! Patches that register the circuits: free-form tracks made of custom track parts (Monaco GP, Montbéliard...).

use super::ctx::CircuitData;
use super::{Ctx, Patch};
use crate::js;
use anyhow::Result;
use serde_json::{json, Value};

/// Circuits: free-form tracks made of custom track parts.
pub fn circuits(ctx: &Ctx) -> Result<Vec<Patch>> {
    let _ = ctx;
    Ok(vec![
        // A track part is any mesh: the game draws it and the physics collides with it as it is. A circuit
        // is one big part (the road), plus a start line and checkpoint / finish gates carrying the detectors.
        // Track files only accept ids from the game's part list, so each circuit's four ids are added to it; the game
        // then checks their collision meshes like any stock part, against the checksums in tracks/<circuit>/checksums.json.
        // Track files only accept ids from the game's part list, so each circuit's four ids are added to it; the game
        // then checks their collision meshes like any stock part, against the checksums in tracks/<circuit>/checksums.json.
        Patch::replace(
            "circuit part ids are valid in track files",
            r#"e[e.StartWide=91]="StartWide","#,
            cat![r#"e[e.StartWide=91]="StartWide","#, part_ids(ctx, "e")?],
        ),
        Patch::replace(
            "circuit models are loaded with the other track parts",
            r#""models/road_wide.glb","models/signs.glb","models/wall_track.glb"]"#,
            cat![
                r#""models/road_wide.glb","models/signs.glb","models/wall_track.glb","#,
                ctx.circuits
                    .iter()
                    .map(|c| format!("\"models/{}.glb\"", c.model))
                    .collect::<Vec<_>>()
                    .join(","),
                "]",
            ],
        ),
        // the road may have walls nobody sees, in a mesh of its own (goofy-circuits circuit)
        // the road with its pit lane open (OPEN_PITS)
        Patch::replace(
            "circuit track parts are registered",
            r#"],f=new Map;for(const e of u){if(f.has(e.id))throw new Error("Duplicate track part id ""#,
            cat![
                registered_parts(ctx)?,
                r#"],f=new Map;for(const e of u){if(f.has(e.id))throw new Error("Duplicate track part id ""#
            ],
        ),
    ])
}

/// The enum entries that declare the parts of every circuit (`var` is the enum's name in the code: `e` in the game, `t` in the worker).
pub(super) fn part_ids(ctx: &Ctx, var: &str) -> Result<String> {
    let mut entries = String::new();
    for c in &ctx.circuits {
        for (name, id) in ctx.circuit_parts(c)? {
            entries.push_str(&format!("{var}[{var}.{name}={id}]=\"{name}\","));
        }
    }
    Ok(entries)
}

/// The cells of the road, as the parts of a circuit are placed in them.
fn road_tiles(c: &CircuitData) -> Result<String> {
    let tiles: Vec<Value> = c
        .road_cells()?
        .into_iter()
        .map(|(i, j)| json!([[4.0 * i - 2.0, 0, 4.0 * j - 2.0], [4.0 * i + 1.0, 0, 4.0 * j + 1.0]]))
        .collect();
    Ok(js::stringify(&Value::Array(tiles)))
}

/// The parts of every circuit, as the game's list of track parts takes them.
fn registered_parts(ctx: &Ctx) -> Result<String> {
    const CELL: &str = "[[[-2,0,-2],[1,0,1]]]";
    let mut parts = String::new();
    for c in &ctx.circuits {
        let name = &c.name;
        let [road, start, checkpoint, finish] = c.ids()?;
        let detector = |kind: &str| Ok::<_, anyhow::Error>(format!("{{type:o.A.{kind},center:[0,3.5,0],size:[{},7,1]}}", c.gate_width()?));
        let road_tiles = road_tiles(c)?;
        // the road may have walls nobody sees, in a mesh of its own (goofy-circuits circuit)
        let part = |kind: &str, id: i64, rest: &str| {
            let invisible = if kind == "Road" && c.has_hidden_walls() {
                format!(r#",["{name}","{name}RoadInvisible"]"#)
            } else {
                String::new()
            };
            format!(
                ",new d({},r.A.Special,{id},[[\"{name}\",\"{name}{kind}\"]{invisible}],c,{rest})",
                js::json_str(&c.checksum(id))
            )
        };
        parts.push_str(&part("Road", road, &road_tiles));
        // the road with its pit lane open
        if let Some(pit) = ctx.open_pit(&c.model) {
            parts.push_str(&format!(
                ",new d({},r.A.Special,{},[[\"{name}\",\"{}\"]],c,{road_tiles})",
                js::json_str(&c.checksum(pit.id)),
                pit.id,
                pit.mesh
            ));
        }
        parts.push_str(&part("Start", start, &format!("{CELL},null,new i.Pq0(0,{},0)", c.start_height())));
        parts.push_str(&part("Checkpoint", checkpoint, &format!("{CELL},{}", detector("Checkpoint")?)));
        parts.push_str(&part("Finish", finish, &format!("{CELL},{}", detector("Finish")?)));
    }
    Ok(parts)
}

/// The same parts for the physics worker, which has its own copy of the part list: it must know the circuits' parts
/// too, or it refuses their tracks. Same four ids, same detectors and start offset as in the game's list.
pub(super) fn registered_parts_for_worker(ctx: &Ctx) -> Result<String> {
    const CELL: &str = "[[[-2,0,-2],[1,0,1]]]";
    let mut parts = String::new();
    for c in &ctx.circuits {
        let name = &c.name;
        let [road, start, checkpoint, finish] = c.ids()?;
        let detector = |kind: &str| Ok::<_, anyhow::Error>(format!("{{type:to.{kind},center:[0,3.5,0],size:[{},7,1]}}", c.gate_width()?));
        let part =
            |kind: &str, id: i64, rest: &str| format!(",new lo(\"\",Xa.Special,{id},[[\"{name}\",\"{name}{kind}\"]],ao,{CELL}{rest})");
        parts.push_str(&part("Road", road, ""));
        if let Some(pit) = ctx.open_pit(&c.model) {
            parts.push_str(&format!(
                ",new lo(\"\",Xa.Special,{},[[\"{name}\",\"{}\"]],ao,{CELL})",
                pit.id, pit.mesh
            ));
        }
        parts.push_str(&part("Start", start, &format!(",null,new R(0,{},0)", c.start_height())));
        parts.push_str(&part("Checkpoint", checkpoint, &format!(",{}", detector("Checkpoint")?)));
        parts.push_str(&part("Finish", finish, &format!(",{}", detector("Finish")?)));
    }
    Ok(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_parts_of_every_circuit_are_declared_to_the_game_and_the_worker() {
        let ctx = Ctx::from_sources();
        let ids = part_ids(&ctx, "e").unwrap();
        assert!(ids.starts_with(r#"e[e.MonacoRoadOpen=226]="MonacoRoadOpen",e[e.MonacoRoad=240]="MonacoRoad","#));
        assert!(ids.contains(r#"e[e.ForestRoadOpen=227]="ForestRoadOpen",e[e.ForestRoad=228]="ForestRoad","#));
        assert!(ids.ends_with(r#"e[e.CoasterFinish=235]="CoasterFinish","#));
        assert!(part_ids(&ctx, "t").unwrap().starts_with("t[t.MonacoRoadOpen=226]"));
    }

    #[test]
    fn a_circuit_part_carries_its_checksum_and_its_detectors() {
        let ctx = Ctx::from_sources();
        let parts = registered_parts(&ctx).unwrap();
        // Monaco GP: the start appears 0.18 m above the line, the gates are 23.8 m wide
        assert!(parts.contains(r#",new d("39850c4b7617f6affe96c21f3e53ba48a66f4b8ba44f1735cb9bf82255eb41da",r.A.Special,241,"#));
        assert!(parts.contains("],c,[[[-2,0,-2],[1,0,1]]],null,new i.Pq0(0,0.18,0))"));
        assert!(parts.contains("{type:o.A.Checkpoint,center:[0,3.5,0],size:[23.8,7,1]}"));
        // Forest Speedway: 40.8 m gates, the car rests on the road, walls nobody sees round the pit lane
        assert!(parts.contains("{type:o.A.Finish,center:[0,3.5,0],size:[40.8,7,1]}"));
        assert!(parts.contains("new i.Pq0(0,0.13,0)"));
        assert!(parts.contains(r#"["Forest","ForestRoadInvisible"]"#));
        assert!(!parts.contains(r#"["Spa","SpaRoadInvisible"]"#));
        // the others keep the game's 0.35
        assert!(parts.contains("new i.Pq0(0,0.35,0)"));
    }

    #[test]
    fn the_worker_has_its_own_names_for_the_same_parts() {
        let ctx = Ctx::from_sources();
        let parts = registered_parts_for_worker(&ctx).unwrap();
        assert!(parts.starts_with(r#",new lo("",Xa.Special,240,[["Monaco","MonacoRoad"]],ao,[[[-2,0,-2],[1,0,1]]])"#));
        assert!(parts.contains(",null,new R(0,0.18,0))"));
        assert!(parts.contains("{type:to.Finish,center:[0,3.5,0],size:[20,7,1]}"));
    }

    #[test]
    fn only_forest_brings_its_own_land() {
        assert_eq!(Ctx::from_sources().land_roads_json(), "[228,227]");
    }
}
