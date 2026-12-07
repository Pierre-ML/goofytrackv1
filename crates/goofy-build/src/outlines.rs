//! The outline of each circuit of the mod, as a small SVG path (24 x 24, north up like a map): drawn on the gold P1
//! badges (apex-account.js). The build hands them to the game with the mod's tracks (ported from the former sources/track_outlines.js).
//!
//! The circuits keep their centre line in `tracks/<name>/<name>.json` (`fine`: `[x, z, ...]` on the ground, with
//! `north`, the real north as a direction of the game's x, z); Goofy Coaster's is `[x, y, z, ...]` in 3D. Killer
//! Loop has none: it is a plain rectangle of road.

use std::fs;

use anyhow::{Context, Result};
use serde_json::Value;

use crate::js;
use crate::paths;
use crate::tracks::ModTrack;

const SIZE: f64 = 24.0;
const PAD: f64 = 2.5;
const POINTS: usize = 90;

/// The track's centre line as points on screen (x right, y down), or `None`.
fn centre_line(track: &ModTrack) -> Result<Option<Vec<(f64, f64)>>> {
    let key = track.key();
    let file = paths::circuit_json(key);
    if !file.exists() {
        return Ok(if key == "killer_loop" {
            Some(vec![(0.0, 0.0), (9.0, 0.0), (9.0, 15.0), (0.0, 15.0)])
        } else {
            None
        });
    }
    let text = fs::read_to_string(&file).with_context(|| format!("cannot read {}", file.display()))?;
    let data: Value = serde_json::from_str(&text).with_context(|| format!("{} is not valid JSON", file.display()))?;
    Ok(rotated_line(&data))
}

fn numbers(value: &Value) -> Vec<f64> {
    value
        .as_array()
        .map(|items| items.iter().map(|n| n.as_f64().unwrap_or(f64::NAN)).collect())
        .unwrap_or_default()
}

/// The centre line of a circuit's data, turned so that the real north is up.
fn rotated_line(data: &Value) -> Option<Vec<(f64, f64)>> {
    let fine = data.get("fine")?.as_array().filter(|fine| fine.len() >= 3)?;
    let points: Vec<Vec<f64>> = fine.iter().map(numbers).collect();
    // six values by point: x, y, z; otherwise x, z
    let ground: Vec<(f64, f64)> = if points[0].len() == 6 {
        points.iter().map(|p| (p[0], p[2])).collect()
    } else {
        points.iter().map(|p| (p[0], p[1])).collect()
    };
    // seen from above, the game's x is to the right and its z down; turned so that the real north is up
    let north = data.get("north").filter(|n| n.is_array()).map(numbers);
    let (nx, nz) = match north.as_deref() {
        Some([nx, nz, ..]) => (*nx, *nz),
        Some(_) => (f64::NAN, f64::NAN),
        None => (0.0, -1.0),
    };
    Some(ground.into_iter().map(|(x, z)| (x * -nz + z * nx, -(x * nx + z * nz))).collect())
}

/// The path of a line: about 90 of its points, fitted in the badge's square.
pub fn path_of(line: &[(f64, f64)]) -> String {
    let step = std::cmp::max(1, line.len() / POINTS);
    let points: Vec<(f64, f64)> = line.iter().enumerate().filter(|(i, _)| i % step == 0).map(|(_, p)| *p).collect();
    let min = |values: &mut dyn Iterator<Item = f64>| values.fold(f64::INFINITY, f64::min);
    let max = |values: &mut dyn Iterator<Item = f64>| values.fold(f64::NEG_INFINITY, f64::max);
    let x0 = min(&mut points.iter().map(|p| p.0));
    let y0 = min(&mut points.iter().map(|p| p.1));
    // `|| 1`: a line as thin as a point still has a size
    let nonzero = |v: f64| if v == 0.0 || v.is_nan() { 1.0 } else { v };
    let w = nonzero(max(&mut points.iter().map(|p| p.0)) - x0);
    let h = nonzero(max(&mut points.iter().map(|p| p.1)) - y0);
    let k = (SIZE - 2.0 * PAD) / w.max(h);
    let ox = (SIZE - w * k) / 2.0;
    let oy = (SIZE - h * k) / 2.0;
    let r = |v: f64| js::number(js::round(v * 10.0) / 10.0);
    let coords: Vec<String> = points
        .iter()
        .map(|(x, y)| format!("{} {}", r(ox + (x - x0) * k), r(oy + (y - y0) * k)))
        .collect();
    format!("M{}Z", coords.join("L"))
}

/// The outline of a mod track, or `None` for a track without a centre line.
pub fn outline(track: &ModTrack) -> Result<Option<String>> {
    Ok(centre_line(track)?.map(|line| path_of(&line)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_rectangle_is_fitted_in_the_square() {
        // 9 x 15: the height gives the scale (19 / 15), the width is centred
        let line = vec![(0.0, 0.0), (9.0, 0.0), (9.0, 15.0), (0.0, 15.0)];
        assert_eq!(path_of(&line), "M6.3 2.5L17.7 2.5L17.7 21.5L6.3 21.5Z");
    }

    #[test]
    fn the_line_is_turned_so_that_the_north_is_up() {
        // north along the game's -z: the screen is the game's x, z as they are
        let data = json!({"fine": [[0, 0, 0, 0, 0], [3, 0, 0, 0, 0], [3, 4, 0, 0, 0]], "north": [0, -1]});
        assert_eq!(rotated_line(&data).unwrap(), vec![(0.0, 0.0), (3.0, 0.0), (3.0, 4.0)]);
        // north along the game's x: a quarter turn, the north goes to the top
        let data = json!({"fine": [[0, 0, 0, 0, 0], [3, 0, 0, 0, 0], [3, 4, 0, 0, 0]], "north": [1, 0]});
        assert_eq!(rotated_line(&data).unwrap(), vec![(0.0, 0.0), (0.0, -3.0), (4.0, -3.0)]);
    }

    #[test]
    fn a_coaster_line_reads_x_and_z() {
        let data = json!({"fine": [[1, 9, 2, 0, 0, 0], [3, 9, 4, 0, 0, 0], [5, 9, 6, 0, 0, 0]]});
        // no north: [0, -1], so (x, z) -> (x * 1 + z * 0, -(x * 0 + z * -1)) = (x, z)
        assert_eq!(rotated_line(&data).unwrap(), vec![(1.0, 2.0), (3.0, 4.0), (5.0, 6.0)]);
    }

    #[test]
    fn a_line_that_is_too_short_has_no_outline() {
        assert!(rotated_line(&json!({"fine": [[0, 0], [1, 1]]})).is_none());
    }

    #[test]
    fn a_flat_line_still_has_a_size() {
        let path = path_of(&[(0.0, 0.0), (0.0, 0.0), (0.0, 0.0)]);
        assert!(path.starts_with("M"));
    }
}
