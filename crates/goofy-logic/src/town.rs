//! Port of the calculations of game/mod/apex-town.js: the real surroundings of the circuits built from maps (ground,
//! streets, buildings, forests, landmarks, grandstands, pit lane) as flat triangles with a colour per vertex.
//!
//! JavaScript hands the circuit's json over as one flat array of numbers (the layout is in `data.rs`), calls
//! `town_build`, then reads the two meshes (the terrain and the objects) out of the module's memory with `town_len` and
//! `town_data` and releases them with `town_free`. Everything is computed in the order and with the maths of the old
//! JavaScript (`js.rs`), so the same seed gives the same town, bit for bit.

mod building;
mod data;
mod geom;
mod ground;
mod land;
mod maths;
mod mesh;
mod palette;
mod place;
mod props;
mod road;
mod style;

use geom::Areas;
use land::Land;
use maths::Rng;
use mesh::{Builder, Mesh};
use place::Stats;
use road::Road;
use std::cell::RefCell;

/// The two meshes of a town and what was drawn.
pub struct Output {
    pub terrain: Mesh,
    pub objects: Mesh,
    pub stats: Stats,
}

/// Safe entry for Rust callers (the Godot extension): the town of a circuit from its flattened data (layout in
/// `data.rs`), without the kept result of the wasm ABI. `None` where the data is not usable.
pub fn construire(input: &[f64]) -> Option<Output> {
    build(input)
}

thread_local! {
    static OUTPUT: RefCell<Option<Output>> = const { RefCell::new(None) };
}

/// `ApexTown.build`: the terrain, then the town drawn on it; `None` where the data is not usable.
fn build(input: &[f64]) -> Option<Output> {
    let data = data::decode(input)?;
    if data.fine.is_empty() {
        return None;
    }
    let style = style::style_of(&data.town);
    let road = Road::new(&data.fine);
    let mut rng = Rng::new(style.seed);
    let land = Land::new(&road, &data, &style);
    let in_woods = Areas::new(data.woods.iter().map(|p| p.as_slice()));
    let mut terrain = Builder::new();
    ground::ground(&mut terrain, &road, &data, &land, &in_woods, &style);
    let mut objects = Builder::new();
    let stats = place::town(&mut objects, &mut rng, &road, &data, &land, &style, &in_woods);
    Some(Output { terrain: terrain.done(), objects: objects.done(), stats })
}

/// Builds the town of a circuit from its data (`len` numbers at `input`, see `data.rs` for the layout) and keeps the
/// two meshes until `town_free`. Returns 1, or 0 where the data is too short or empty (nothing is kept).
///
/// # Safety
/// `input` must point to `len` readable f64 (from `alloc_f64`).
#[no_mangle]
pub unsafe extern "C" fn town_build(input: *const f64, len: usize) -> i32 {
    let input = std::slice::from_raw_parts(input, len);
    let output = build(input);
    let ok = output.is_some();
    OUTPUT.with(|o| *o.borrow_mut() = output);
    ok as i32
}

/// The number of floats of each array of a mesh (`part` 0: the terrain, 1: the objects; 0 where there is none).
#[no_mangle]
pub extern "C" fn town_len(part: i32) -> usize {
    OUTPUT.with(|o| match &*o.borrow() {
        Some(out) => (if part == 0 { &out.terrain } else { &out.objects }).positions.len(),
        None => 0,
    })
}

/// A pointer to an array of a mesh: `kind` 0 the positions, 1 the normals, 2 the colours (`town_len(part)` f32 each,
/// valid until the next `town_build` or `town_free`); null where there is none.
#[no_mangle]
pub extern "C" fn town_data(part: i32, kind: i32) -> *const f32 {
    OUTPUT.with(|o| match &*o.borrow() {
        Some(out) => {
            let mesh = if part == 0 { &out.terrain } else { &out.objects };
            match kind {
                0 => mesh.positions.as_ptr(),
                1 => mesh.normals.as_ptr(),
                _ => mesh.colors.as_ptr(),
            }
        }
        None => std::ptr::null(),
    })
}

/// What was drawn, written to `out[0..8]`: buildings, detailed buildings, trees, firs, grandstands, rocks, lamps, garages.
/// # Safety
/// `out` must point to 8 writable f64.
#[no_mangle]
pub unsafe extern "C" fn town_stats(out: *mut f64) {
    let out = std::slice::from_raw_parts_mut(out, 8);
    OUTPUT.with(|o| {
        let s = o.borrow().as_ref().map(|o| o.stats).unwrap_or_default();
        out.copy_from_slice(&[s.buildings, s.detailed, s.trees, s.firs, s.stands, s.rocks, s.lamps, s.garages]);
    });
}

/// Releases the meshes kept by `town_build`.
#[no_mangle]
pub extern "C" fn town_free() {
    OUTPUT.with(|o| *o.borrow_mut() = None);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn poly(a: &mut Vec<f64>, p: &[[f64; 2]]) {
        a.push(p.len() as f64);
        for q in p {
            a.extend(q);
        }
    }

    /// A small made-up circuit in the layout of `data.rs`: a straight road along z, three buildings, a street, a park.
    fn small(town: &str) -> Vec<f64> {
        let mut a: Vec<f64> = vec![town.len() as f64];
        a.extend(town.chars().map(|c| c as u32 as f64));
        a.push(200.0); // fine
        for i in 0..200 {
            a.extend([5.0, 0.0, i as f64 * 4.0, 0.0, 7.5, 7.5]);
        }
        a.push(0.0); // no north
        a.push(3.0); // buildings: kind, levels, height, footprint
        for k in 0..3 {
            let (x, z) = (30.0 + k as f64 * 40.0, 100.0 + k as f64 * 90.0);
            a.extend([0.0, if k == 2 { 4.0 } else { 0.0 }, 0.0]);
            poly(&mut a, &[[x, z], [x + 20.0, z], [x + 20.0, z + 14.0], [x, z + 14.0]]);
        }
        a.push(1.0); // streets
        a.push(1.0);
        poly(&mut a, &[[-50.0, 0.0], [-50.0, 400.0]]);
        a.extend([0.0, 6.0]);
        a.push(0.0); // no water
        a.push(0.0); // no rails
        a.push(1.0); // a park
        poly(&mut a, &[[-120.0, 100.0], [-80.0, 100.0], [-80.0, 160.0], [-120.0, 160.0]]);
        a.extend([0.0, 0.0, 0.0, 0.0]); // no woods, landmarks, relief, terrain
        a.push(0.0); // no spins
        a.push(0.0); // no sand
        a.extend([1.0, 20.0, 40.0]); // a checkpoint
        a.extend([0.0, 1.0]); // the finish
        a.extend([0.0, 0.0]); // no grid, no pit
        a
    }

    #[test]
    fn short_data_builds_nothing() {
        assert!(build(&[]).is_none());
        assert!(build(&small("dijon")[..40]).is_none());
        assert_eq!(unsafe { town_build([0.0f64].as_ptr(), 1) }, 0);
        assert_eq!(town_len(1), 0);
        assert!(town_data(1, 0).is_null());
    }

    #[test]
    fn a_small_town_is_built_the_same_way_each_time() {
        for name in ["dijon", "montbeliard", "forest"] {
            let input = small(name);
            let (a, b) = (build(&input).unwrap(), build(&input).unwrap());
            assert_eq!(a.objects.positions, b.objects.positions);
            assert_eq!(a.terrain.colors, b.terrain.colors);
            assert_eq!(a.stats.buildings, 3.0);
            for mesh in [&a.terrain, &a.objects] {
                assert!(!mesh.positions.is_empty() && mesh.positions.len() % 9 == 0);
                assert_eq!(mesh.positions.len(), mesh.normals.len());
                assert_eq!(mesh.positions.len(), mesh.colors.len());
                assert!(mesh.positions.iter().chain(&mesh.normals).chain(&mesh.colors).all(|v| v.is_finite()));
            }
        }
    }

    #[test]
    fn the_exports_hand_the_meshes_over() {
        let input = small("spa");
        assert_eq!(unsafe { town_build(input.as_ptr(), input.len()) }, 1);
        let n = town_len(1);
        assert!(n > 0 && !town_data(1, 0).is_null() && !town_data(1, 2).is_null());
        let mut stats = [0.0f64; 8];
        unsafe { town_stats(stats.as_mut_ptr()) };
        assert_eq!(stats[0], 3.0);
        town_free();
        assert_eq!(town_len(1), 0);
    }
}
