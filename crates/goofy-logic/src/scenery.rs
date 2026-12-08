//! Port of the calculations of game/mod/apex-scenery.js: the landscape around the track, drawn in place of the game's
//! mountains (looks only, the physics keeps colliding with the original mesh).
//!
//! From the heights of the game's mountain mesh (a coarse polar grid) it builds a finer one roughened with noise, a second
//! range behind it for the skyline, faces coloured by slope and altitude for each environment, and the props: pine forests
//! (summer, winter), boulders (desert), or the Riviera's coast with its villages, trees, palms and yachts.
//!
//! Every formula keeps the order of operations of the JavaScript, and the maths go through [`crate::js`] (the engine's
//! own `Math.*` in wasm): the arrays are the same, bit for bit. The random generator is the same too, drawn in the same order.
//!
//! The JavaScript glue copies the positions of the game's mesh in memory (`alloc_f64`), calls [`scenery_build`], then
//! reads the two result arrays with [`scenery_positions`], [`scenery_colors`] and [`scenery_len`], and frees them with
//! [`scenery_release`].

mod field;
mod mesh;
mod noise;
mod palette;
mod props;
mod riviera;
mod terrain;

use std::cell::RefCell;

use field::{Landscape, Original};
use mesh::Mesh;
use noise::Random;
use palette::{Environment, Palette, Props, Tint};

use crate::js;

/// Terrain triangles (at most `terrain::MAX_TRIANGLES`) plus the props: room reserved to avoid regrowing the arrays.
const RESERVED_TRIANGLES: usize = 52000;

/// The landscape drawn for the game's mountain mesh `positions` (x, y, z of each vertex, 6 vertices per quad of the polar
/// grid: `sectors` slices around the track, 7 rings), in the colours of `environment`. `base` is the material's colour
/// (linear): the vertex colours are divided by it so that the display ones come out right. `None` when `positions` is not
/// such a grid.
pub fn build(positions: &[f64], environment: Environment, base: [f64; 3]) -> Option<Mesh> {
    let original = Original::read(positions)?;
    let palette = Palette::of(environment);
    let tint = Tint::new(base);
    let sectors = original.sectors as f64;
    let radius = original.radius;
    let land = Landscape::new(original, matches!(palette.props, Props::Riviera(_)));
    let mut mesh = Mesh::with_capacity(RESERVED_TRIANGLES);
    terrain::build(&land, &palette, &tint, &mut mesh);

    // props on the foothills, never closer to the track than the edge of the plain around it
    let mut rnd = Random::new(sectors * 7919.0 + js::round(radius));
    match (&palette.props, &land.coast) {
        (Props::Riviera(colors), Some(coast)) => riviera::build(&mut mesh, &land, coast, colors, &tint, &mut rnd),
        (Props::Forest { foliage, trunk }, _) => {
            let foliage = foliage.map(|c| tint.apply(c));
            let trunk = tint.apply(*trunk);
            let count = js::max(220.0, js::min(600.0, js::round(radius * 0.7))) as usize;
            props::place(&land, &mut rnd, count, |x, y, z, r| props::pine(&mut mesh, &foliage, trunk, (x, y, z), r));
        }
        (Props::Boulders { boulder }, _) => {
            let color = tint.apply(*boulder);
            props::place(&land, &mut rnd, 240, |x, y, z, r| props::boulder(&mut mesh, color, (x, y, z), r));
        }
        (Props::Riviera(_), None) => {}
    }
    Some(mesh)
}


thread_local! {
    /// The last result, until the glue has read it.
    static RESULT: RefCell<Option<Mesh>> = const { RefCell::new(None) };
}

/// Builds the landscape for the game's mountain mesh and keeps the result for `scenery_positions` and `scenery_colors`
/// (a previous one not yet released is dropped).
///
/// `positions`: `len` f64, the mesh's positions (x, y, z per vertex); `environment`: 0 summer, 1 winter, 2 desert, 3 Riviera;
/// `base_r`, `base_g`, `base_b`: the material's colour (linear). Returns 1 when built, 0 when the mesh is not a polar grid
/// of at least 3 slices (the game's own mountains are then kept).
///
/// # Safety
/// `positions` must point to `len` readable f64.
#[no_mangle]
pub unsafe extern "C" fn scenery_build(positions: *const f64, len: usize, environment: i32, base_r: f64, base_g: f64, base_b: f64) -> i32 {
    let positions = if len == 0 { &[] } else { std::slice::from_raw_parts(positions, len) };
    let result = build(positions, Environment::from_index(environment), [base_r, base_g, base_b]);
    let built = result.is_some() as i32;
    RESULT.with(|r| *r.borrow_mut() = result);
    built
}

/// The number of floats (3 per vertex, 9 per triangle) of each array of the last result; 0 without one.
#[no_mangle]
pub extern "C" fn scenery_len() -> usize {
    RESULT.with(|r| r.borrow().as_ref().map_or(0, |m| m.positions.len()))
}

/// The positions of the last result: `scenery_len()` f32, valid until `scenery_release` (or the next build).
#[no_mangle]
pub extern "C" fn scenery_positions() -> *const f32 {
    RESULT.with(|r| r.borrow().as_ref().map_or(std::ptr::null(), |m| m.positions.as_ptr()))
}

/// The vertex colours of the last result: `scenery_len()` f32, valid until `scenery_release` (or the next build).
#[no_mangle]
pub extern "C" fn scenery_colors() -> *const f32 {
    RESULT.with(|r| r.borrow().as_ref().map_or(std::ptr::null(), |m| m.colors.as_ptr()))
}

/// Frees the last result.
#[no_mangle]
pub extern "C" fn scenery_release() {
    RESULT.with(|r| *r.borrow_mut() = None);
}

#[cfg(test)]
mod tests {
    use super::field::tests::ring;
    use super::*;

    /// The material's colour for the ground of each environment (linear).
    const BASE: [f64; 3] = [0.1, 0.4, 0.2];

    fn all_finite(m: &Mesh) -> bool {
        m.positions.iter().chain(&m.colors).all(|v| v.is_finite())
    }

    #[test]
    fn every_environment_gets_a_mesh() {
        let p = ring(26, 260.0);
        for env in [Environment::Summer, Environment::Winter, Environment::Desert, Environment::Riviera] {
            let m = build(&p, env, BASE).expect("a ring");
            assert!(!m.positions.is_empty(), "{env:?}");
            assert_eq!(m.positions.len() % 9, 0, "{env:?}");
            assert_eq!(m.positions.len(), m.colors.len(), "{env:?}");
            assert!(all_finite(&m), "{env:?}");
            // the terrain's budget, plus at most ~16000 triangles of props
            assert!(m.positions.len() / 9 < 60000, "{env:?}: {} triangles", m.positions.len() / 9);
        }
    }

    #[test]
    fn it_is_deterministic() {
        let p = ring(40, 400.0);
        let (a, b) = (build(&p, Environment::Riviera, BASE).unwrap(), build(&p, Environment::Riviera, BASE).unwrap());
        assert_eq!(a.positions, b.positions);
        assert_eq!(a.colors, b.colors);
    }

    #[test]
    fn environments_differ() {
        let p = ring(26, 260.0);
        let summer = build(&p, Environment::Summer, BASE).unwrap();
        let desert = build(&p, Environment::Desert, BASE).unwrap();
        assert_ne!(summer.colors, desert.colors);
    }

    #[test]
    fn a_ring_that_is_not_one_is_refused() {
        assert!(build(&[], Environment::Summer, BASE).is_none());
        assert!(build(&vec![0.0; 18 * 7 * 2], Environment::Summer, BASE).is_none());
    }

    #[test]
    fn the_riviera_has_a_sea_on_the_plus_z_side() {
        let m = build(&ring(26, 260.0), Environment::Riviera, BASE).unwrap();
        // vertices at the sea level far out towards +z
        let sea = (0..m.positions.len() / 3).any(|i| m.positions[3 * i + 2] > 3000.0 && m.positions[3 * i + 1] == 1.5);
        assert!(sea);
    }

    #[test]
    fn the_ground_keeps_the_plain_unchanged() {
        // the original mountains start at the ring radius: nothing is drawn closer than that
        let m = build(&ring(26, 260.0), Environment::Summer, BASE).unwrap();
        let nearest = (0..m.positions.len() / 3).map(|i| f64::from(m.positions[3 * i]).hypot(f64::from(m.positions[3 * i + 2]))).fold(f64::MAX, f64::min);
        assert!(nearest > 260.0 - 100.0, "{nearest}");
    }

    #[test]
    fn the_abi_round_trip() {
        let p = ring(26, 260.0);
        unsafe {
            assert_eq!(scenery_build(p.as_ptr(), p.len(), 0, BASE[0], BASE[1], BASE[2]), 1);
            let n = scenery_len();
            assert!(n > 0 && n.is_multiple_of(9));
            assert!(!scenery_positions().is_null() && !scenery_colors().is_null());
            assert_eq!(std::slice::from_raw_parts(scenery_positions(), n).len(), n);
            scenery_release();
            assert_eq!(scenery_len(), 0);
            assert!(scenery_positions().is_null());
            assert_eq!(scenery_build(std::ptr::null(), 0, 0, 1.0, 1.0, 1.0), 0);
            assert_eq!(scenery_len(), 0);
        }
    }

    #[test]
    fn unknown_environments_are_summer() {
        assert_eq!(Environment::from_index(-5), Environment::Summer);
        assert_eq!(Environment::from_index(3), Environment::Riviera);
    }
}
