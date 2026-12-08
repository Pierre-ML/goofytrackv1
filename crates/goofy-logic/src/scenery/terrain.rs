//! The ground: a polar grid over the height field, drawn as flat-shaded triangles coloured by slope and altitude.

use std::f64::consts::PI;

use super::field::{Coast, Landscape, BACKDROP_RINGS, RING, RINGS, SEA_Y};
use super::mesh::{Mesh, V3};
use super::noise::{fbm, hash2};
use super::palette::{Palette, Props, Rgb, Tint};
use crate::js;

/// Budget for the terrain, in triangles (the props add at most ~16000).
pub const MAX_TRIANGLES: f64 = 44000.0;

/// The colours the terrain uses, ready for the material (`Tint`).
struct Colors {
    rock: Rgb,
    high: Rgb,
    snow: Rgb,
    strata: Option<[Rgb; 3]>,
    patch: f64,
    /// Sea and beach, with the Riviera's coast.
    shore: Option<(Rgb, Rgb)>,
}

/// The ground's colour (vertex colour and shade) of the triangle `a`, `b`, `c`.
fn color(a: V3, b: V3, c: V3, colors: &Colors, coast: Option<&Coast>) -> (Rgb, f64) {
    let y = (a[1] + b[1] + c[1]) / 3.0;
    let cx = (a[0] + b[0] + c[0]) / 3.0;
    let cz = (a[2] + b[2] + c[2]) / 3.0;
    let (ux, uy, uz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
    let (vx, vy, vz) = (c[0] - a[0], c[1] - a[1], c[2] - a[2]);
    let (nx, ny, nz) = (uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx);
    let length = js::hypot3(nx, ny, nz).unwrap_or_else(|| (nx * nx + ny * ny + nz * nz).sqrt());
    let flat = ny.abs() / (if length == 0.0 || length.is_nan() { 1.0 } else { length }); // 1 = level ground, 0 = cliff
    let shade = 0.94 + 0.12 * hash2(cx * 0.37, cz * 0.37);
    if let (Some(coast), Some((sea, sand))) = (coast, colors.shore) {
        let angle = js::atan2(cz, cx);
        let rho = js::hypot(cx, cz);
        let s = coast.shore(angle);
        if rho > s {
            return (sea, 0.97 + 0.06 * hash2(cx * 0.01, cz * 0.01));
        }
        if rho > s - 22.0 && y < SEA_Y + 3.0 {
            return (sand, shade);
        }
    }
    if y > 185.0 && flat > 0.5 {
        return (colors.snow, shade);
    }
    if y > 120.0 {
        return (if flat > 0.62 { colors.high } else { colors.rock }, shade);
    }
    if flat < 0.80 && y > 6.0 {
        return match colors.strata {
            Some(strata) => (strata[((y / 11.0).floor().abs() % strata.len() as f64) as usize], shade),
            None => (colors.rock, shade),
        };
    }
    (Tint::ground(), shade * (if fbm(cx / 85.0, cz / 85.0) > 0.58 { colors.patch } else { 1.0 }))
}

/// Draws the ground into `mesh`: radial rows fine across the original hills, coarser across the far range (and the sea,
/// out to the horizon in the Riviera).
pub fn build(land: &Landscape, palette: &Palette, tint: &Tint, mesh: &mut Mesh) {
    let sectors = land.original.sectors as f64;
    let radius = land.original.radius;
    let colors = Colors {
        rock: tint.apply(palette.rock),
        high: tint.apply(palette.high),
        snow: tint.apply(palette.snow),
        strata: palette.strata.map(|s| s.map(|c| tint.apply(c))),
        patch: palette.patch,
        shore: match &palette.props {
            Props::Riviera(r) => Some((tint.apply(r.sea), tint.apply(r.sand))),
            _ => None,
        },
    };
    let coast = land.coast.as_ref();

    let mut rows = Vec::new();
    for i in 0..=RINGS * 3 {
        rows.push(radius + i as f64 * RING / 3.0);
    }
    for i in 1..=12 {
        rows.push(radius + RINGS as f64 * RING + i as f64 * BACKDROP_RINGS * RING / 12.0);
    }
    if coast.is_some() {
        for far in [3000.0, 6000.0, 12000.0] {
            rows.push(radius + far);
        }
    }
    let strips = rows.len() - 1;
    let mut columns = sectors * js::max(3.0, js::min(8.0, (170.0 / sectors).ceil()));
    columns = js::max(sectors, js::min(columns, (MAX_TRIANGLES / (strips as f64 * 2.0)).floor()));
    let columns = columns as usize;

    let mut grid: Vec<Vec<V3>> = Vec::with_capacity(columns + 1);
    for i in 0..=columns {
        let angle = (i % columns) as f64 / columns as f64 * 2.0 * PI;
        grid.push(rows.iter().map(|&rho| [js::cos(angle) * rho, land.height(angle, rho), js::sin(angle) * rho]).collect());
    }
    for i in 0..columns {
        for j in 0..strips {
            let (a, b, c, d) = (grid[i][j], grid[i + 1][j], grid[i + 1][j + 1], grid[i][j + 1]);
            if a[1] == 0.0 && b[1] == 0.0 && c[1] == 0.0 && d[1] == 0.0 && j > RINGS * 3 {
                continue; // flat beyond the range: nothing to draw
            }
            // alternate the diagonal so the facets do not line up
            let triangles = if (i + j) % 2 == 0 { [[a, b, c], [a, c, d]] } else { [[a, b, d], [b, c, d]] };
            for t in triangles {
                let (rgb, shade) = color(t[0], t[1], t[2], &colors, coast);
                mesh.tri(t[0], t[1], t[2], rgb, shade);
            }
        }
    }
}
