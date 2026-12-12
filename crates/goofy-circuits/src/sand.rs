//! The gravel traps and grass of the circuits, as the physics worker's `sand_add_part` takes them
//! (`game/mod/apex-sand.js`, `crates/goofy-logic/src/sand.rs`). One reading for the game's build (which writes them in
//! front of apex-sand.js) and for the Godot track files (`strox-ref`'s `pistes-godot`).

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde_json::Value;

use crate::circuits::CIRCUITS;
use crate::paths::read_json;

/// The traps of one road part, in the circuit's frame (metres, the start line at the origin).
#[derive(Clone, Debug, PartialEq)]
pub struct SandData {
    /// `x, z, height` of each point of the fine line, one after the other (`3 * n` numbers).
    pub fine: Vec<f64>,
    /// `index, left, right` of each trap, one after the other (`3 * traps` numbers): apex-sand.js flattens
    /// `[[index, left, right], ...]` this way.
    pub sand: Vec<f64>,
    /// `left, right` half widths of the road at each point of the fine line (`2 * n` numbers).
    pub half: Vec<f64>,
    /// `left, right` faces of the barriers at each point (`2 * n` numbers), when the circuit has barriers.
    pub edge: Option<Vec<f64>>,
}

impl SandData {
    /// The number of points of the fine line (`n` of `sand_add_part`).
    pub fn points(&self) -> usize {
        self.fine.len() / 3
    }

    /// The number of traps (`nSand` of `sand_add_part`).
    pub fn traps(&self) -> usize {
        self.sand.len() / 3
    }
}

/// A number of a circuit's file.
fn number(value: &Value, what: &str) -> Result<f64> {
    value.as_f64().with_context(|| format!("{what}: not a number"))
}

/// The traps of every circuit of `circuits.rs` that has some (`<assets>/tracks/<key>/<key>.json`), by the id of its
/// road part, and of its road with the pit lane open (the same road, open for the endurance races): in the order of the ids.
pub fn sand_data(assets: &Path) -> Result<BTreeMap<u32, SandData>> {
    let mut by_road = BTreeMap::new();
    for circuit in CIRCUITS.iter().filter(|c| !c.stunt) {
        let file = assets.join("tracks").join(circuit.key).join(format!("{}.json", circuit.key));
        let data = read_json(&file)?;
        let Some(traps) = data["sand"].as_array().filter(|sand| !sand.is_empty()) else {
            continue;
        };
        let fine = data["fine"].as_array().with_context(|| format!("{}: no fine line", file.display()))?;
        let what = |name: &str| format!("{}: {name}", file.display());
        let columns = |picks: &[usize]| -> Result<Vec<f64>> {
            let mut out = Vec::with_capacity(fine.len() * picks.len());
            for point in fine {
                for &at in picks {
                    out.push(number(&point[at], &what("fine line"))?);
                }
            }
            Ok(out)
        };
        let mut sand = Vec::with_capacity(traps.len() * 3);
        for trap in traps {
            let Some(trap) = trap.as_array().filter(|t| t.len() == 3) else {
                bail!("{}: a trap is not [index, left, right]", file.display());
            };
            for value in trap {
                sand.push(number(value, &what("trap"))?);
            }
        }
        let edge = if fine[0].as_array().map_or(0, Vec::len) > 5 { Some(columns(&[5, 6])?) } else { None };
        let entry = SandData { fine: columns(&[0, 1, 2])?, sand, half: columns(&[3, 4])?, edge };
        by_road.insert(circuit.ids[0], entry.clone());
        if let Some(open_road) = circuit.open_road {
            by_road.insert(open_road, entry);
        }
    }
    Ok(by_road)
}
