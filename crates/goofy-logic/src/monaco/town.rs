//! The town: landmarks first, then blocks along the street, up the slopes, villas and trees on the hills.
//! Port of `town()` in apex-monaco.js.

use super::buildings::{outward, Windows};
use super::input::Data;
use super::landmarks;
use super::maths::{atan2, cos, sin};
use super::scene::{cell4, rect, Ctx, ROAD_CLEAR};

/// The values of a `for (let v = start; v < end; v += step)` loop, summed up the same way.
pub fn steps(start: f64, end: f64, step: f64) -> impl Iterator<Item = f64> {
    let mut v = start;
    std::iter::from_fn(move || {
        if v < end {
            let r = v;
            v += step;
            Some(r)
        } else {
            None
        }
    })
}

/// Everything that stands on the ground, into the objects' mesh; the counts end up in `ctx.stats`.
pub fn build(ctx: &mut Ctx, data: &Data) {
    let road = ctx.road;
    let geo = ctx.geo;

    // ---- landmarks first, so the town fills in around them
    landmarks::build(ctx, data);

    // ---- 1. the street front: blocks lining the road on both sides
    for s in [-1.0, 1.0] {
        let mut at = 0.0;
        while at < road.length {
            let w = 12.0 + ctx.rnd() * 12.0;
            let here = road.along(at + w / 2.0);
            let t = here.t;
            let p = here.p;
            let nx = -t[1] * s;
            let nz = t[0] * s;
            let dpt = 13.0 + ctx.rnd() * 10.0;
            let front = ROAD_CLEAR + 3.0 + ctx.rnd() * 2.0;
            let cx = p[0] + nx * (front + dpt / 2.0);
            let cz = p[1] + nz * (front + dpt / 2.0);
            let corners = rect(cx, cz, t[0], t[1], w / 2.0, dpt / 2.0);
            // down a slope, the block gets a tall basement
            let base = ctx.site(&corners, ROAD_CLEAR, 10.0, 16.0);
            if let Some(base) = base {
                if ctx.free(&corners, 0.4) {
                    let mut shop_front = 0;
                    let mut best = f64::NEG_INFINITY;
                    for k in 0..4 {
                        let o = outward(&corners, k);
                        let dot = -(o[0] * nx + o[2] * nz);
                        if dot > best {
                            best = dot;
                            shop_front = k as i32;
                        }
                    }
                    let c = ctx.choose(cx, cz, true);
                    let shop = if c.style.windows == Windows::Grid && c.floors > 9 {
                        -1
                    } else {
                        shop_front
                    };
                    ctx.building(&corners, base, c.floors, &c.style, shop);
                    ctx.claim(&corners, 0.4);
                    ctx.stats.buildings += 1.0;
                }
            }
            at += w + 0.6 + ctx.rnd() * 1.5;
        }
    }

    // ---- 2. the rest of the town, up the slopes
    let b = &road.bounds;
    let (min_x, max_x, min_z, max_z) = (b.min_x, b.max_x, b.min_z, b.max_z);
    for x in steps(min_x - 420.0, max_x + 380.0, 21.0) {
        for z in steps(min_z - 420.0, max_z + 520.0, 21.0) {
            let jx = x + (ctx.rnd() - 0.5) * 7.0;
            let jz = z + (ctx.rnd() - 0.5) * 7.0;
            let d = road.dist(jx, jz);
            if d < 26.0 || d > 360.0 || geo.land(jx, jz) < 12.0 {
                continue;
            }
            let keep = if d < 220.0 { 0.92 } else { 0.92 - (d - 220.0) / 200.0 };
            if ctx.rnd() > keep {
                continue;
            }
            let nr = road.nearest(jx, jz);
            let t = road.tangent(nr.i);
            let spread = if d < 140.0 { 0.0 } else { (ctx.rnd() - 0.5) * 0.4 };
            let angle = atan2(t[1], t[0]) + spread;
            let c = ctx.choose(jx, jz, false);
            let w = if c.tower { 16.0 + ctx.rnd() * 8.0 } else { 13.0 + ctx.rnd() * 9.0 };
            let dpt = if c.tower { 16.0 + ctx.rnd() * 8.0 } else { 12.0 + ctx.rnd() * 10.0 };
            let corners = rect(jx, jz, cos(angle), sin(angle), w / 2.0, dpt / 2.0);
            let Some(base) = ctx.site(&corners, 22.0, 12.0, 6.0) else {
                continue;
            };
            if !ctx.free(&corners, 1.2) {
                continue;
            }
            ctx.building(&corners, base, c.floors, &c.style, -1);
            ctx.claim(&corners, 1.2);
            ctx.stats.buildings += 1.0;
        }
    }

    // ---- 3. villas and trees on the hills, palms by the sea
    for x in steps(min_x - 1300.0, max_x + 900.0, 30.0) {
        for z in steps(min_z - 1300.0, max_z + 700.0, 30.0) {
            let jx = x + (ctx.rnd() - 0.5) * 22.0;
            let jz = z + (ctx.rnd() - 0.5) * 22.0;
            let d = road.dist(jx, jz);
            if d < 200.0 || geo.land(jx, jz) < 30.0 {
                continue;
            }
            let h = ctx.height(jx, jz);
            if h > 520.0 {
                continue;
            }
            if ctx.rnd() < 0.16 && d < 900.0 {
                let a = ctx.rnd() * std::f64::consts::PI;
                let hw = 4.0 + ctx.rnd() * 4.0;
                let hd = 4.0 + ctx.rnd() * 3.0;
                let corners = rect(jx, jz, cos(a), sin(a), hw, hd);
                let base = ctx.site(&corners, 30.0, 30.0, 3.0);
                if let Some(base) = base {
                    if ctx.free(&corners, 1.5) {
                        let floors = 2 + (ctx.rnd() * 2.0).floor() as i32;
                        let style = if ctx.rnd() < 0.6 { ctx.style_old() } else { ctx.style_pink_block() };
                        ctx.building(&corners, base, floors, &style, -1);
                        ctx.claim(&corners, 1.0);
                        ctx.stats.buildings += 1.0;
                        continue;
                    }
                }
            }
            for _ in 0..3 {
                // a clump of trees
                let tx = jx + (ctx.rnd() - 0.5) * 18.0;
                let tz = jz + (ctx.rnd() - 0.5) * 18.0;
                let cell = cell4(tx, tz, 2.0);
                if ctx.rnd() < 0.35 || !ctx.free(&cell, 0.0) || ctx.site(&cell, 30.0, 20.0, 2.5).is_none() {
                    continue;
                }
                let size = 0.9 + ctx.rnd() * 0.6;
                let base = ctx.height(tx, tz);
                ctx.tree(tx, tz, base, size, true);
                ctx.claim(&cell, 0.0);
                ctx.stats.trees += 1.0;
            }
        }
    }
    // trees in the town's gaps and on the Rock's edges
    for x in steps(min_x - 400.0, max_x + 380.0, 13.0) {
        for z in steps(min_z - 400.0, max_z + 560.0, 13.0) {
            let tx = x + (ctx.rnd() - 0.5) * 9.0;
            let tz = z + (ctx.rnd() - 0.5) * 9.0;
            if ctx.rnd() < 0.55 {
                continue;
            }
            let cell = cell4(tx, tz, 2.5);
            if road.dist(tx, tz) < 17.0 || road.dist(tx, tz) > 380.0 || !ctx.free(&cell, 0.5) || ctx.site(&cell, 17.0, 8.0, 2.5).is_none() {
                continue;
            }
            let size = 0.8 + ctx.rnd() * 0.5;
            let base = ctx.height(tx, tz);
            ctx.tree(tx, tz, base, size, false);
            ctx.claim(&cell, 0.0);
            ctx.stats.trees += 1.0;
        }
    }
}
