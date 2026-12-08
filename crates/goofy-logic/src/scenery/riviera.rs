//! The Riviera's props: villages with tiled roofs, umbrella pines and cypresses on the hills, palm trees along the beach,
//! yachts at anchor.

use std::f64::consts::PI;

use super::field::{Coast, Landscape, SEA_ANGLE, SEA_HALF, SEA_Y};
use super::mesh::{BoxSpec, Mesh, V3};
use super::noise::Random;
use super::palette::{RivieraColors, Tint};
use super::props::place;
use crate::js;

/// Dry, gentle ground at a polar position (`size` metres around it): its height, or `None`.
fn dry_ground(land: &Landscape, coast: &Coast, angle: f64, rho: f64, size: f64) -> Option<f64> {
    if coast.is_sea(angle, rho + size) || coast.is_sea(angle, rho - size) {
        return None;
    }
    let y = land.height(angle, rho);
    let dy = js::max((land.height(angle + size / rho, rho) - y).abs(), (land.height(angle, rho + size) - y).abs());
    if dy > size * 0.45 {
        None
    } else {
        Some(y)
    }
}

/// Villages: pastel houses with tiled roofs, clustered on the gentle slopes.
fn villages(mesh: &mut Mesh, land: &Landscape, coast: &Coast, colors: &RivieraColors, tint: &Tint, rnd: &mut Random) {
    let radius = land.original.radius;
    let walls = colors.walls.map(|c| tint.apply(c));
    let tiles = tint.apply(colors.tiles);
    let window = tint.apply(colors.window);
    for _ in 0..9 {
        let va = rnd.next() * 2.0 * PI;
        let vr = radius + 60.0 + rnd.next() * 520.0;
        for _ in 0..34 {
            let angle = va + (rnd.next() - 0.5) * 140.0 / vr;
            let rho = vr + (rnd.next() - 0.5) * 140.0;
            let y = match dry_ground(land, coast, angle, rho, 9.0) {
                Some(y) if y <= 120.0 => y,
                _ => continue,
            };
            let x = js::cos(angle) * rho;
            let z = js::sin(angle) * rho;
            let hw = 3.0 + rnd.next() * 3.0;
            let hd = 3.0 + rnd.next() * 2.5;
            let top = y + 4.0 + (rnd.next() * 3.0).floor() * 3.0;
            let turn = rnd.next() * PI;
            let wall = walls[((rnd.next() * walls.len() as f64).floor() as usize).min(walls.len() - 1)];
            let block = mesh.block(BoxSpec { x, z, y0: y - 3.0, y1: top, hw, hd, turn }, wall, 0.95 + rnd.next() * 0.1);
            for i in (0..4).step_by(2) {
                // a row of windows on the long sides
                let [u0, v0] = block.c[i];
                let [u1, v1] = block.c[(i + 1) % 4];
                let e = 1.03;
                mesh.quad(
                    block.p(u0 * e + (u1 - u0) * 0.2, v0 * e, top - 2.6),
                    block.p(u0 * e + (u1 - u0) * 0.2, v0 * e, top - 1.4),
                    block.p(u1 * e - (u1 - u0) * 0.2, v1 * e, top - 1.4),
                    block.p(u1 * e - (u1 - u0) * 0.2, v1 * e, top - 2.6),
                    window,
                    1.0,
                );
            }
            let peak = block.p(0.0, 0.0, top + js::min(hw, hd) * 0.6);
            for i in 0..4 {
                let [u0, v0] = block.c[i];
                let [u1, v1] = block.c[(i + 1) % 4];
                mesh.tri(block.p(u0 * 1.08, v0 * 1.08, top), block.p(u1 * 1.08, v1 * 1.08, top), peak, tiles, if i % 2 == 1 { 0.86 } else { 1.0 });
            }
        }
    }
}

/// Umbrella pines (a flat, wide crown) and cypresses (tall and narrow) on the hills.
fn trees(mesh: &mut Mesh, land: &Landscape, coast: &Coast, colors: &RivieraColors, tint: &Tint, rnd: &mut Random) {
    let radius = land.original.radius;
    let pine = colors.pine.map(|c| tint.apply(c));
    let cypress = tint.apply(colors.cypress);
    let trunk = tint.apply(colors.trunk);
    let count = js::max(260.0, js::min(700.0, js::round(radius * 0.8))) as usize;
    place(land, rnd, count, |x, y, z, r| {
        if coast.is_sea(js::atan2(z, x), js::hypot(x, z) + 8.0) {
            return;
        }
        let s = 0.8 + r.next() * 0.7;
        let shade = 0.88 + r.next() * 0.24;
        if r.next() < 0.35 {
            // cypress
            let h = (9.0 + r.next() * 5.0) * s;
            let rim: Vec<V3> = (0..6).map(|i| [x + js::cos(i as f64 / 6.0 * 2.0 * PI) * 1.6 * s, y + h * 0.3, z + js::sin(i as f64 / 6.0 * 2.0 * PI) * 1.6 * s]).collect();
            for i in 0..6 {
                mesh.tri(rim[i], [x, y + h, z], rim[(i + 1) % 6], cypress, shade * (0.9 + 0.2 * (i % 2) as f64));
                mesh.tri(rim[i], rim[(i + 1) % 6], [x, y, z], cypress, shade * 0.8);
            }
            return;
        }
        let turn = r.next();
        mesh.block(BoxSpec { x, z, y0: y, y1: y + 5.5 * s, hw: 0.35 * s, hd: 0.35 * s, turn }, trunk, shade);
        let col = pine[((r.next() * pine.len() as f64).floor() as usize).min(pine.len() - 1)];
        let cy = y + 6.0 * s;
        let rim: Vec<V3> = (0..7).map(|i| [x + js::cos(i as f64 / 7.0 * 2.0 * PI) * 4.5 * s, cy, z + js::sin(i as f64 / 7.0 * 2.0 * PI) * 4.5 * s]).collect();
        for i in 0..7 {
            mesh.tri(rim[i], [x, cy + 1.8 * s, z], rim[(i + 1) % 7], col, shade * (0.92 + 0.16 * (i % 2) as f64));
            mesh.tri(rim[i], rim[(i + 1) % 7], [x, cy - 1.2 * s, z], col, shade * 0.75);
        }
    });
}

/// Palm trees along the beach.
fn palms(mesh: &mut Mesh, land: &Landscape, coast: &Coast, colors: &RivieraColors, tint: &Tint, rnd: &mut Random) {
    let frond = tint.apply(colors.frond);
    let trunk = tint.apply(colors.trunk);
    for _ in 0..140 {
        let angle = SEA_ANGLE + (rnd.next() - 0.5) * 2.0 * SEA_HALF * 0.9;
        let s = coast.shore(angle);
        if s == f64::INFINITY {
            continue;
        }
        let rho = s - 9.0 - rnd.next() * 10.0;
        let x = js::cos(angle) * rho;
        let z = js::sin(angle) * rho;
        let y = land.height(angle, rho) - 0.3;
        let h = 7.0 + rnd.next() * 4.0;
        let turn = rnd.next();
        mesh.block(BoxSpec { x, z, y0: y, y1: y + h, hw: 0.25, hd: 0.25, turn }, trunk, 0.9);
        for i in 0..6 {
            let a = i as f64 / 6.0 * 2.0 * PI + rnd.next();
            let tip = [x + js::cos(a) * 3.6, y + h - 1.4, z + js::sin(a) * 3.6];
            let w = [-js::sin(a) * 0.7, js::cos(a) * 0.7];
            mesh.tri([x, y + h + 0.3, z], [tip[0] + w[0], tip[1] + 1.0, tip[2] + w[1]], tip, frond, 1.0);
            mesh.tri([x, y + h + 0.3, z], tip, [tip[0] - w[0], tip[1] + 1.0, tip[2] - w[1]], frond, 0.85);
        }
    }
}

/// Yachts at anchor.
fn yachts(mesh: &mut Mesh, coast: &Coast, colors: &RivieraColors, tint: &Tint, rnd: &mut Random) {
    let hull = tint.apply(colors.hull);
    let deck = tint.apply(colors.deck);
    for _ in 0..40 {
        let angle = SEA_ANGLE + (rnd.next() - 0.5) * 2.0 * SEA_HALF * 0.8;
        let s = coast.shore(angle);
        if s == f64::INFINITY {
            continue;
        }
        let rho = s + 60.0 + rnd.next() * 1100.0;
        let x = js::cos(angle) * rho;
        let z = js::sin(angle) * rho;
        let length = 14.0 + rnd.next() * 30.0;
        let turn = rnd.next() * PI;
        let l = length;
        let spec = BoxSpec { x, z, y0: SEA_Y - 0.5, y1: SEA_Y + 1.6 + l * 0.03, hw: l / 2.0, hd: l * 0.13, turn };
        let block = mesh.block(spec, hull, 1.0);
        let y = SEA_Y + 1.6 + l * 0.03;
        mesh.quad(block.p(-l / 2.0, -l * 0.13, y), block.p(l / 2.0, -l * 0.13, y), block.p(l / 2.0, l * 0.13, y), block.p(-l / 2.0, l * 0.13, y), deck, 1.0);
        mesh.tri(block.p(l / 2.0, -l * 0.13, y), block.p(l * 0.7, 0.0, y), block.p(l / 2.0, l * 0.13, y), deck, 1.0); // the bow
        let cabin = BoxSpec { x: x - js::cos(turn) * l * 0.08, z: z - js::sin(turn) * l * 0.08, y0: y, y1: SEA_Y + 3.6 + l * 0.05, hw: l * 0.22, hd: l * 0.09, turn };
        mesh.block(cabin, hull, 1.05);
    }
}

/// All the Riviera's props, in the order the random generator is drawn.
pub fn build(mesh: &mut Mesh, land: &Landscape, coast: &Coast, colors: &RivieraColors, tint: &Tint, rnd: &mut Random) {
    villages(mesh, land, coast, colors, tint, rnd);
    trees(mesh, land, coast, colors, tint, rnd);
    palms(mesh, land, coast, colors, tint, rnd);
    yachts(mesh, coast, colors, tint, rnd);
}
