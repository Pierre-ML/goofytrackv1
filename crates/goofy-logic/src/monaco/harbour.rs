//! The harbour: yachts on every quay and pontoon, jetties and their lights, boulders, palms along the quays.
//! Port of `yacht()` and `harbourLife()` in apex-monaco.js.

use super::maths::{cos, hypot, lerp3, or1, shade, sin, Col, V2, V3};
use super::mesh::UP;
use super::palette as C;
use super::scene::{cell4, rect, ring, Ctx};
use super::terrain::{QUAY_FOOT, WATER_Y};

/// A yacht moored at (x, z), bow towards (ux, uz).
fn yacht(ctx: &mut Ctx, x: f64, z: f64, ux: f64, uz: f64, length: f64) {
    let beam = length * (0.24 + ctx.rnd() * 0.03);
    let vx = -uz;
    let vz = ux;
    let deck = 1.3 + length * 0.035;
    let keel = -0.6;
    let at = |along: f64, across: f64, y: f64| -> V3 { [x + ux * along + vx * across, y, z + uz * along + vz * across] };
    let outline: [V2; 7] = [
        [-0.5, -0.44],
        [0.12, -0.5],
        [0.32, -0.40],
        [0.5, 0.0],
        [0.32, 0.40],
        [0.12, 0.5],
        [-0.5, 0.44],
    ];
    let top: Vec<V3> = outline.iter().map(|&[a, c]| at(a * length, c * beam, WATER_Y + deck)).collect();
    let bot: Vec<V3> = outline
        .iter()
        .map(|&[a, c]| at(a * length * 0.94, c * beam * 0.72, WATER_Y + keel))
        .collect();
    for i in 0..outline.len() {
        let k = (i + 1) % outline.len();
        let mx = (top[i][0] + top[k][0]) / 2.0 - x;
        let mz = (top[i][2] + top[k][2]) / 2.0 - z;
        ctx.b.quad(bot[i], bot[k], top[k], top[i], C::HULL, [mx, 0.0, mz]);
        if i < outline.len() - 1 {
            let s1 = lerp3(bot[i], top[i], 0.62);
            let s2 = lerp3(bot[k], top[k], 0.62);
            let e = 0.05 / hypot(mx, mz);
            ctx.b.quad(
                [s1[0] + mx * e, s1[1], s1[2] + mz * e],
                [s2[0] + mx * e, s2[1], s2[2] + mz * e],
                [s2[0] + mx * e, s2[1] + 0.3, s2[2] + mz * e],
                [s1[0] + mx * e, s1[1] + 0.3, s1[2] + mz * e],
                C::STRIPE,
                [mx, 0.0, mz],
            );
        }
    }
    for i in 1..outline.len() - 1 {
        ctx.b.tri3(top[0], top[i], top[i + 1], C::DECK, UP);
    }
    // superstructure: tiers of white cabins with dark glass, getting smaller
    let levels = if length > 34.0 {
        3
    } else if length > 18.0 {
        2
    } else {
        1
    };
    for l in 0..levels {
        let lf = l as f64;
        let a0 = -0.40 + lf * 0.06;
        let a1 = 0.16 - lf * 0.12;
        let c = 0.36 - lf * 0.05;
        let y0 = WATER_Y + deck + lf * 2.0;
        let y1 = y0 + 2.0;
        let boxc = [
            at(a0 * length, -c * beam, 0.0),
            at(a1 * length, -c * beam, 0.0),
            at(a1 * length, c * beam, 0.0),
            at(a0 * length, c * beam, 0.0),
        ];
        for i in 0..4 {
            let p = boxc[i];
            let q = boxc[(i + 1) % 4];
            let mx = (p[0] + q[0]) / 2.0 - x;
            let mz = (p[2] + q[2]) / 2.0 - z;
            let e = 0.05 / or1(hypot(mx, mz));
            ctx.b.quad(
                [p[0], y0, p[2]],
                [q[0], y0, q[2]],
                [q[0], y1, q[2]],
                [p[0], y1, p[2]],
                C::HULL,
                [mx, 0.0, mz],
            );
            let ll = |t: f64, y: f64| -> V3 { [p[0] + (q[0] - p[0]) * t + mx * e, y, p[2] + (q[2] - p[2]) * t + mz * e] };
            ctx.b.quad(
                ll(0.08, y0 + 0.7),
                ll(0.92, y0 + 0.7),
                ll(0.92, y0 + 1.6),
                ll(0.08, y0 + 1.6),
                C::GLASS_DARK,
                [mx, 0.0, mz],
            );
        }
        let roof = if l == levels - 1 { shade(C::GLASS_DARK, 1.3) } else { C::HULL };
        ctx.b.quad(
            [boxc[0][0], y1, boxc[0][2]],
            [boxc[1][0], y1, boxc[1][2]],
            [boxc[2][0], y1, boxc[2][2]],
            [boxc[3][0], y1, boxc[3][2]],
            roof,
            UP,
        );
    }
}

/// A quay edge seen from its water side.
struct Edge {
    ex: f64,
    ez: f64,
    nx: f64,
    nz: f64,
    l: f64,
}

pub fn build(ctx: &mut Ctx) {
    let road = ctx.road;
    let geo = ctx.geo;
    let quays = &geo.quays;
    let hc = geo.harbour_centre;
    // a boat's hull, kept clear of the quays, the jetties and the other boats
    let water = |x: f64, z: f64, margin: f64| geo.land(x, z) < -margin;
    // the side of a quay edge that is water
    let into_water = |a: V2, b: V2| -> Edge {
        let ex = b[0] - a[0];
        let ez = b[1] - a[1];
        let l = hypot(ex, ez);
        let mx = (a[0] + b[0]) / 2.0;
        let mz = (a[1] + b[1]) / 2.0;
        let mut nx = -ez / l;
        let mut nz = ex / l;
        if geo.land(mx + nx * 6.0, mz + nz * 6.0) > 0.0 {
            nx = -nx;
            nz = -nz;
        }
        Edge {
            ex: ex / l,
            ez: ez / l,
            nx,
            nz,
            l,
        }
    };
    fn berth(ctx: &mut Ctx, x: f64, z: f64, ux: f64, uz: f64, length: f64) -> bool {
        let geo = ctx.geo;
        let beam = length * 0.27;
        let hull = rect(x, z, ux, uz, length / 2.0, beam / 2.0);
        if !hull.iter().all(|c| geo.land(c[0], c[1]) < -0.3) || geo.land(x, z) >= -2.0 {
            return false;
        }
        if !ctx.free(&hull, 0.6) {
            return false;
        }
        yacht(ctx, x, z, ux, uz, length);
        ctx.claim(&hull, 0.6);
        ctx.stats.yachts += 1.0;
        true
    }
    // pontoons from the north quay (the longest edges near the circuit's chicane and Tabac), and boats moored on them
    fn pontoon(ctx: &mut Ctx, x: f64, z: f64, ux: f64, uz: f64, len: f64) {
        let strip = rect(x + ux * len / 2.0, z + uz * len / 2.0, ux, uz, len / 2.0, 1.8);
        ctx.prism(
            &strip,
            WATER_Y - 0.5,
            WATER_Y + 0.9,
            shade(C::PONTOON, 0.85),
            Some(C::PONTOON),
            None,
        );
        ctx.claim(&strip, 0.5);
        let mut s = 7.0;
        while s < len - 4.0 {
            for side in [-1.0, 1.0] {
                if ctx.rnd() < 0.12 {
                    continue;
                }
                let l = 13.0 + ctx.rnd() * 11.0;
                let vx = -uz * side;
                let vz = ux * side;
                berth(ctx, x + ux * s + vx * (2.6 + l / 2.0), z + uz * s + vz * (2.6 + l / 2.0), vx, vz, l);
            }
            s += 7.5;
        }
    }
    // pontoons out from every long quay, square to it, 46 m apart: rows of boats as in the real port
    for k in 0..quays.len() - 1 {
        let a = quays[k];
        let e = into_water(a, quays[k + 1]);
        if e.l < 110.0 {
            continue;
        }
        let mut s = 40.0;
        while s < e.l - 30.0 {
            let x = a[0] + e.ex * s;
            let z = a[1] + e.ez * s;
            let mut len = 0.0;
            while len < 150.0 && water(x + e.nx * (len + 22.0), z + e.nz * (len + 22.0), 14.0) {
                len += 4.0;
            }
            len = super::maths::min(len, 130.0);
            if len > 45.0 {
                pontoon(ctx, x + e.nx * 0.5, z + e.nz * 0.5, e.nx, e.nz, len);
            }
            s += 46.0;
        }
    }
    // every quay: boats moored stern-to, side by side
    for k in 0..quays.len() - 1 {
        let a = quays[k];
        let e = into_water(a, quays[k + 1]);
        let mut s = 6.0;
        while s < e.l - 6.0 {
            let l = 16.0 + ctx.rnd() * 14.0 + if k as f64 > quays.len() as f64 - 4.0 { 16.0 } else { 0.0 };
            let beam = l * 0.27;
            let x = a[0] + e.ex * s + e.nx * (l / 2.0 + 3.0);
            let z = a[1] + e.ez * s + e.nz * (l / 2.0 + 3.0);
            if !berth(ctx, x, z, e.nx, e.nz, l) {
                berth(ctx, x + e.nx * 3.0, z + e.nz * 3.0, e.nx, e.nz, l * 0.8);
            }
            s += beam + 1.0 + ctx.rnd() * 1.2;
        }
    }
    // the jetties: concrete, a light at the tip, boats moored along the inner side
    for j in &geo.jetties {
        let ux = j.to[0] - j.from[0];
        let uz = j.to[1] - j.from[1];
        let l = hypot(ux, uz);
        let ex = ux / l;
        let ez = uz / l;
        let body = rect((j.from[0] + j.to[0]) / 2.0, (j.from[1] + j.to[1]) / 2.0, ex, ez, l / 2.0, j.half);
        ctx.prism(&body, QUAY_FOOT, 1.5, C::QUAY_WALL, Some(C::QUAY), None);
        ctx.claim(&body, 1.0);
        let lx = j.to[0] - ex * 4.0;
        let lz = j.to[1] - ez * 4.0;
        let rings: [(f64, f64, Col); 4] = [
            (1.5, 4.0, C::HULL),
            (4.0, 7.0, C::LIGHT),
            (7.0, 10.0, C::HULL),
            (10.0, 11.5, C::LAMP),
        ];
        for (y0, y1, col) in rings {
            ctx.prism(&ring(lx, lz, 1.6 - y0 * 0.04, 8, 0.0), y0, y1, col, Some(col), None);
        }
        // boulders on the sea side
        let mut s = 4.0;
        while s < l {
            for side in [-1.0, 1.0] {
                let vx = -ez * side;
                let vz = ex * side;
                let bx = j.from[0] + ex * s + vx * (j.half + 2.0);
                let bz = j.from[1] + ez * s + vz * (j.half + 2.0);
                if geo.land(bx, bz) < -1.0 && hypot(bx - hc[0], bz - hc[1]) > hypot(j.from[0] + ex * s - hc[0], j.from[1] + ez * s - hc[1])
                {
                    let size = 1.8 + ctx.rnd() * 1.4;
                    ctx.boulder(bx, bz, WATER_Y + 0.3, size);
                }
            }
            s += 3.2;
        }
        let mut s = 12.0;
        while s < l - 10.0 {
            for side in [-1.0, 1.0] {
                let vx = -ez * side;
                let vz = ex * side;
                let len = 18.0 + ctx.rnd() * 16.0;
                let x = j.from[0] + ex * s + vx * (j.half + 1.5 + len / 2.0);
                let z = j.from[1] + ez * s + vz * (j.half + 1.5 + len / 2.0);
                if hypot(x - hc[0], z - hc[1]) < hypot(j.from[0] + ex * s - hc[0], j.from[1] + ez * s - hc[1]) {
                    berth(ctx, x, z, vx, vz, len);
                }
            }
            s += 7.5;
        }
    }
    // big yachts at anchor offshore
    for _ in 0..30 {
        let a = ctx.rnd() * std::f64::consts::PI * 2.0;
        let r = 500.0 + ctx.rnd() * 900.0;
        let x = hc[0] + cos(a) * r;
        let z = hc[1] + sin(a) * r;
        let h = ctx.rnd() * std::f64::consts::PI * 2.0;
        if geo.land(x, z) < -40.0 {
            let length = 25.0 + ctx.rnd() * 45.0;
            berth(ctx, x, z, cos(h), sin(h), length);
        }
    }
    // palms along the quays
    for k in 0..quays.len() - 1 {
        let a = quays[k];
        let e = into_water(a, quays[k + 1]);
        let mut s = 5.0;
        while s < e.l - 5.0 {
            let x = a[0] + e.ex * s - e.nx * 5.0;
            let z = a[1] + e.ez * s - e.nz * 5.0;
            let cell = cell4(x, z, 1.0);
            if road.dist(x, z) < 16.0 || geo.land(x, z) < 2.0 || !ctx.free(&cell, 0.0) {
                s += 12.0;
                continue;
            }
            let base = super::maths::max(0.0, ctx.height(x, z));
            ctx.palm(x, z, base);
            ctx.claim(&cell, 0.0);
            s += 12.0;
        }
    }
}
