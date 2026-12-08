//! Port of the calculations of `game/mod/apex-monaco.js`: the principality around the Monaco GP circuit, generated from
//! the circuit's json (centreline with heights, named corners, coast, harbour, Rock). The terrain, the town, the pits
//! and grandstands, the Casino, the Fairmont, the harbour with its yachts, the palms and trees are all computed here;
//! the page only copies the circuit in, and makes three.js meshes out of the arrays that come back.
//!
//! Everything is generated: no model, no texture. The same seed always gives the same town: the random generator, the
//! order in which it is drawn and every formula keep the order of operations of the JavaScript, and the maths go through
//! [`crate::js`] (the engine's own `Math.*` when compiled to wasm), so the arrays are bit for bit the JavaScript's.
//!
//! Coordinates are the circuit's own: metres, the start line at the origin, the road at its own height (the harbour's
//! level is 0), the plain of the game 5 m below. Nothing here is collided with.
//!
//! ABI (used by `apex-monaco.js`): `monaco_build` reads the circuit from a buffer of f64 made with `alloc_f64` (layout in
//! [`input`]), builds the two meshes (the terrain, the objects) and keeps them; `monaco_part_ptr` / `monaco_part_len` give
//! the arrays of f32 (positions, normals, colours) to copy out; `monaco_release` frees them.

mod buildings;
mod geo;
mod harbour;
mod input;
mod landmarks;
mod maths;
mod mesh;
mod palette;
mod road;
mod scene;
mod terrain;
mod town;

use std::cell::RefCell;

use geo::Geo;
use input::Data;
use mesh::{Builder, Part};
use road::Road;
use scene::{Ctx, Stats};

/// The first Monaco Grand Prix: the seed of the town.
const SEED: u32 = 1929;

/// A finished principality.
pub struct Town {
    pub terrain: Part,
    pub objects: Part,
    pub stats: Stats,
}

/// Builds the principality from the flattened circuit (`None` if the circuit is not valid).
pub fn build(values: &[f64]) -> Option<Town> {
    let data = Data::parse(values)?;
    let road = Road::new(&data);
    let geo = Geo::new(&road, &data);
    let mut ground = Builder::new();
    terrain::build(&road, &geo, &mut ground);
    let mut ctx = Ctx::new(&road, &geo, SEED);
    town::build(&mut ctx, &data);
    let Ctx { b, stats, .. } = ctx;
    Some(Town {
        terrain: ground.done(),
        objects: b.done(),
        stats,
    })
}

thread_local! {
    static TOWN: RefCell<Option<Town>> = const { RefCell::new(None) };
}

/// Builds the principality from the circuit read in `input[0..len]` (see the layout in `input.rs`). The result is kept
/// until `monaco_release` (or the next build). Writes the counts (buildings, trees, yachts, garages) to `stats[0..4]`.
/// Returns 1 when built, 0 when the circuit is not valid.
///
/// # Safety
/// `input` must point to `len` readable f64 and `stats` to 4 writable f64.
#[no_mangle]
pub unsafe extern "C" fn monaco_build(input: *const f64, len: usize, stats: *mut f64) -> i32 {
    let values = std::slice::from_raw_parts(input, len);
    match build(values) {
        Some(town) => {
            let out = std::slice::from_raw_parts_mut(stats, 4);
            out[0] = town.stats.buildings;
            out[1] = town.stats.trees;
            out[2] = town.stats.yachts;
            out[3] = town.stats.garages;
            TOWN.with(|t| *t.borrow_mut() = Some(town));
            1
        }
        None => 0,
    }
}

/// Runs `f` on one array of the kept principality: `part` 0 the terrain, 1 the objects; `kind` 0 the positions,
/// 1 the normals, 2 the colours.
fn with_array<T>(part: i32, kind: i32, f: impl FnOnce(&[f32]) -> T) -> Option<T> {
    TOWN.with(|t| {
        let t = t.borrow();
        let town = t.as_ref()?;
        let p = if part == 0 { &town.terrain } else { &town.objects };
        let a = match kind {
            0 => &p.positions,
            1 => &p.normals,
            _ => &p.colors,
        };
        Some(f(a))
    })
}

/// The number of f32 in an array of the kept principality (`part` 0: terrain, 1: objects; `kind` 0: positions,
/// 1: normals, 2: colours); 0 when nothing is kept.
#[no_mangle]
pub extern "C" fn monaco_part_len(part: i32, kind: i32) -> usize {
    with_array(part, kind, <[f32]>::len).unwrap_or(0)
}

/// Where an array of the kept principality starts in the wasm memory (see `monaco_part_len`); valid until
/// `monaco_release` or the next build.
#[no_mangle]
pub extern "C" fn monaco_part_ptr(part: i32, kind: i32) -> *const f32 {
    with_array(part, kind, <[f32]>::as_ptr).unwrap_or(std::ptr::null())
}

/// Frees the kept principality (once the page has copied the arrays out).
#[no_mangle]
pub extern "C" fn monaco_release() {
    TOWN.with(|t| *t.borrow_mut() = None);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn built() -> Town {
        build(&input::tests::sample()).expect("the sample circuit builds")
    }

    #[test]
    fn builds_a_town() {
        let t = built();
        for part in [&t.terrain, &t.objects] {
            assert!(!part.positions.is_empty());
            assert_eq!(part.positions.len() % 9, 0);
            assert_eq!(part.positions.len(), part.normals.len());
            assert_eq!(part.positions.len(), part.colors.len());
            assert!(part.positions.iter().all(|v| v.is_finite()));
            assert!(part.colors.iter().all(|v| (0.0..=1.5).contains(v)));
        }
        // the town has something in it
        assert!(t.stats.buildings > 0.0, "{}", t.stats.buildings);
    }

    #[test]
    fn normals_are_unit_or_zero() {
        let t = built();
        for n in t.terrain.normals.chunks(3).chain(t.objects.normals.chunks(3)) {
            let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            assert!((l - 1.0).abs() < 1e-4 || l == 0.0, "{l}");
        }
    }

    #[test]
    fn the_same_seed_gives_the_same_town() {
        let (a, b) = (built(), built());
        assert_eq!(a.terrain.positions, b.terrain.positions);
        assert_eq!(a.objects.positions, b.objects.positions);
        assert_eq!(a.objects.colors, b.objects.colors);
        assert_eq!(a.stats.buildings, b.stats.buildings);
    }

    #[test]
    fn rejects_a_broken_circuit() {
        assert!(build(&[]).is_none());
        assert!(build(&[1.0, 2.0, 3.0]).is_none());
    }

    #[test]
    fn abi_round_trip() {
        let input = input::tests::sample();
        let mut stats = [0.0f64; 4];
        let ok = unsafe { monaco_build(input.as_ptr(), input.len(), stats.as_mut_ptr()) };
        assert_eq!(ok, 1);
        assert!(stats[0] > 0.0);
        let len = monaco_part_len(1, 0);
        assert!(len > 0 && len == monaco_part_len(1, 2));
        assert!(!monaco_part_ptr(1, 0).is_null());
        monaco_release();
        assert_eq!(monaco_part_len(1, 0), 0);
        assert!(monaco_part_ptr(0, 0).is_null());
    }
}
