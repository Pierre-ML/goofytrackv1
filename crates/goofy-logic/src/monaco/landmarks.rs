//! The landmarks: the lines painted on the road, the catch fences, the tunnel and the Fairmont, the pits and the
//! footbridge, the swimming pool, the grandstands, the Casino square, the Rock; then the harbour and the palms.
//! Port of `landmarks()` in apex-monaco.js.

use super::buildings::{outward, Style, Windows, FLOOR};
use super::harbour;
use super::input::{Data, Pit};
use super::maths::{cos, max, min, or, round, shade, sign, sin, smooth, Col, V2, V3};
use super::mesh::{DOWN, UP};
use super::palette as C;
use super::road::Road;
use super::scene::{rect, ring, Base, Ctx, ROAD_CLEAR};
use super::terrain::WATER_Y;

/// Height of the barrier, from the road.
pub const BARRIER_H: f64 = 1.3;

/// The right of the road at waypoint `i`.
fn right(road: &Road, i: f64) -> V3 {
    let t = road.tangent(road.wp(i));
    [-t[1], 0.0, t[0]]
}

/// Which side of the road, at waypoint `i`, has more of something (+1 right, -1 left).
fn side_of(road: &Road, i: f64, score: impl Fn(V3) -> f64) -> f64 {
    if score(road.beside(i, 40.0, 0.0)) >= score(road.beside(i, -40.0, 0.0)) {
        1.0
    } else {
        -1.0
    }
}

/// The distance to another stretch of the road (not the one at waypoint `i`), or infinity.
fn other_road(road: &Road, p: V3, i: f64) -> f64 {
    let r = road.nearest(p[0], p[2]);
    let n = road.n as f64;
    let gap = (r.i as f64 - i).abs();
    if min(gap, n - gap) > 8.0 {
        r.d
    } else {
        f64::INFINITY
    }
}

/// A long block that follows the road between two waypoints, from `u0` to `u1` metres off its centreline (the right
/// side is positive), from `y0` to `y1` above the road. Used for the pit garages, the Fairmont, the gallery.
#[allow(clippy::too_many_arguments)]
fn ribbon(ctx: &mut Ctx, i0: f64, i1: f64, u0: f64, u1: f64, y0: f64, y1: f64, col: Col, top: Option<Col>, ends: bool) {
    let road = ctx.road;
    let sg = sign(u1 - u0);
    let mut i = i0;
    while i < i1 {
        let r = right(road, i);
        let a0 = road.beside(i, u0, 0.0);
        let a1 = road.beside(i + 1.0, u0, 0.0);
        let b0 = road.beside(i, u1, 0.0);
        let b1 = road.beside(i + 1.0, u1, 0.0);
        let ya0 = a0[1];
        let ya1 = a1[1];
        ctx.b.quad(
            [a0[0], ya0 + y0, a0[2]],
            [a1[0], ya1 + y0, a1[2]],
            [a1[0], ya1 + y1, a1[2]],
            [a0[0], ya0 + y1, a0[2]],
            col,
            [-r[0] * sg, 0.0, -r[2] * sg],
        );
        ctx.b.quad(
            [b0[0], ya0 + y0, b0[2]],
            [b1[0], ya1 + y0, b1[2]],
            [b1[0], ya1 + y1, b1[2]],
            [b0[0], ya0 + y1, b0[2]],
            col,
            [r[0] * sg, 0.0, r[2] * sg],
        );
        if let Some(top) = top {
            ctx.b.quad(
                [a0[0], ya0 + y1, a0[2]],
                [a1[0], ya1 + y1, a1[2]],
                [b1[0], ya1 + y1, b1[2]],
                [b0[0], ya0 + y1, b0[2]],
                top,
                UP,
            );
        }
        i += 1.0;
    }
    if ends {
        for (i, dir) in [(i0, -1.0), (i1, 1.0)] {
            let t = road.tangent(road.wp(i));
            let a = road.beside(i, u0, 0.0);
            let bp = road.beside(i, u1, 0.0);
            ctx.b.quad(
                [a[0], a[1] + y0, a[2]],
                [bp[0], a[1] + y0, bp[2]],
                [bp[0], a[1] + y1, bp[2]],
                [a[0], a[1] + y1, a[2]],
                col,
                [t[0] * dir, 0.0, t[1] * dir],
            );
        }
    }
}

fn claim_ribbon(ctx: &mut Ctx, i0: f64, i1: f64, u0: f64, u1: f64, pad: f64) {
    let road = ctx.road;
    let mut i = i0;
    while i < i1 {
        let a = road.beside(i, u0, 0.0);
        let b = road.beside(i, u1, 0.0);
        let c = road.beside(i + 1.0, u1, 0.0);
        let d = road.beside(i + 1.0, u0, 0.0);
        ctx.claim(&[[a[0], a[2]], [b[0], b[2]], [c[0], c[2]], [d[0], d[2]]], pad);
        i += 1.0;
    }
}

/// A band across the road, in the frame of a line painted across it.
struct Across {
    i: f64,
    y: f64,
    left: f64,
    right: f64,
}

fn across(road: &Road, gx: f64, gz: f64, gy: f64, level: f64) -> Across {
    let x = gx * 5.0;
    let z = gz * 5.0;
    let r = road.nearest(x, z);
    Across {
        i: r.i as f64 + r.t,
        y: (gy - level) * 5.0 + 0.03,
        left: -road.half[r.i][0],
        right: road.half[r.i][1],
    }
}

fn band(ctx: &mut Ctx, a: &Across, u0: f64, u1: f64, a0: f64, a1: f64, col: Col) {
    let road = ctx.road;
    let p = |along: f64, u: f64| -> V3 {
        let q = road.beside(a.i + along / 12.0, u, 0.0);
        [q[0], a.y, q[2]]
    };
    ctx.b.quad(p(a0, u0), p(a0, u1), p(a1, u1), p(a1, u0), col, UP);
}

/// Lines painted across the road: start, checkpoints, finish. They follow the road exactly; the track parts keep
/// theirs under the asphalt, where the wheels cannot touch them. The grid behind the start line.
fn paint_lines(ctx: &mut Ctx, data: &Data) {
    let road = ctx.road;
    let level = or(data.level, 1.0);
    let a = across(road, 0.0, 0.0, level, level);
    band(ctx, &a, a.left, a.right, -0.3, 0.3, C::LINE_START);
    for c in &data.checkpoints {
        let a = across(road, c[0], c[1], c[2], level);
        band(ctx, &a, a.left, a.right, -0.5, 0.5, C::LINE_CHECKPOINT);
    }
    if let Some(f) = data.finish {
        let a = across(road, f[0], f[1], f[2], level);
        let squares = 10.0;
        let w = (a.right - a.left) / squares;
        for k in 0..10 {
            for row in 0..2 {
                let col = if (k + row) % 2 == 1 {
                    [0.96, 0.96, 0.96]
                } else {
                    [0.08, 0.08, 0.09]
                };
                let (k, row) = (k as f64, row as f64);
                band(ctx, &a, a.left + k * w, a.left + (k + 1.0) * w, row * 0.9 - 0.9, row * 0.9, col);
            }
        }
    }
    // the grid behind the start line (where apex-room.js puts the cars): a box per car, a bar in front of it and a
    // short line down each side
    if let Some(slots) = &data.grid {
        for s in slots {
            let [x, z, y, tx, tz] = *s;
            let at = |u: f64, v: f64| -> V3 { [x - tz * u + tx * v, y + 0.03, z + tx * u + tz * v] };
            let mut paint =
                |u0: f64, u1: f64, v0: f64, v1: f64| ctx.b.quad(at(u0, v0), at(u1, v0), at(u1, v1), at(u0, v1), C::LINE_START, UP);
            paint(-1.6, 1.6, 2.4, 2.75);
            for e in [-1.6, 1.6] {
                paint(e - 0.12, e + 0.12, -2.6, 2.75);
            }
        }
    }
}

/// The pit lane of the circuit, in cross-sections of the fine line counted from the start line.
struct PitLane<'a> {
    pit: Option<&'a Pit>,
    side: f64,
    /// fine points per waypoint
    r: f64,
    fine_n: f64,
    lane_from: f64,
    lane_to: f64,
    full_from: f64,
    full_to: f64,
}

impl PitLane<'_> {
    fn signed(&self, f: f64) -> f64 {
        if f > self.fine_n / 2.0 {
            f - self.fine_n
        } else {
            f
        }
    }

    /// Does waypoint `i` (to the next one) touch a mouth of the lane, where the barrier opens during the endurance races?
    fn in_mouth(&self, i: f64) -> bool {
        let mouth_in = self.lane_from + (self.full_from - self.lane_from) / 2.0;
        let mouth_out = self.lane_to - (self.lane_to - self.full_to) / 2.0;
        let k0 = self.signed(((i * self.r) % self.fine_n + self.fine_n) % self.fine_n);
        let k1 = k0 + self.r;
        self.pit.is_some() && ((k1 > self.lane_from && k0 < mouth_in) || (k1 > mouth_out && k0 < self.lane_to))
    }
}

pub fn build(ctx: &mut Ctx, data: &Data) {
    let road = ctx.road;
    let geo = ctx.geo;
    let n = road.n;
    let nf = n as f64;
    let places = &data.places;

    paint_lines(ctx, data);

    // ---- the pit lane (data.pit) in cross-sections of the fine line (3 m) counted from the start line: the lane with
    // its tapers, the stretch at full width along the boxes
    let pit = data.pit.as_ref();
    let pit_side = match pit {
        Some(p) => p.side,
        None => side_of(road, 4.0, |p| -other_road(road, p, 0.0)),
    };
    let fine_n = if data.fine.is_empty() { nf * 4.0 } else { data.fine.len() as f64 };
    let r_pit = or(data.fine_step, 4.0);
    let mut lane = PitLane {
        pit,
        side: pit_side,
        r: r_pit,
        fine_n,
        lane_from: -80.0,
        lane_to: 32.0,
        full_from: -80.0,
        full_to: 32.0,
    };
    if let Some(p) = pit {
        lane.lane_from = lane.signed(p.lane[0]);
        lane.lane_to = lane.signed(p.lane[1]);
        lane.full_from = lane.signed(p.full_first);
        lane.full_to = lane.signed(p.full_last);
    }

    // ---- catch fences on the barriers, all round the lap (not in the tunnel, nor at the mouths of the pit lane)
    let (tunnel_from, tunnel_to) = match places.tunnel_in {
        Some(t) => (t + 1.0, min(t + 28.0, places.tunnel_out.unwrap_or(nf))),
        None => (-1.0, -1.0),
    };
    let in_tunnel = |i: f64| i >= tunnel_from && i < tunnel_to;
    for i in 0..n {
        let i = i as f64;
        if in_tunnel(i) || in_tunnel(i + 1.0) {
            continue;
        }
        for s in [-1.0, 1.0] {
            if s == pit_side && lane.in_mouth(i) {
                continue;
            }
            // on the back edge of the barrier, in four pieces per waypoint so that it follows the curve (a straight
            // rail from post to post would cut across the outside of a tight corner, over the road)
            let edge = |j: f64| road.beside(j, s * (road.barrier(j, s) - 0.3), 0.0);
            let r = right(road, i);
            let out = [r[0] * s, 0.0, r[2] * s];
            let first = edge(i);
            ctx.prism(
                &rect(first[0], first[2], 1.0, 0.0, 0.12, 0.12),
                first[1] + BARRIER_H,
                first[1] + 5.0,
                C::FENCE,
                None,
                None,
            );
            for q in 0..4 {
                let a = edge(i + q as f64 / 4.0);
                let b = edge(i + (q as f64 + 1.0) / 4.0);
                for y in [BARRIER_H + 1.2, 3.2, 4.9] {
                    ctx.b.both(
                        [a[0], a[1] + y, a[2]],
                        [b[0], b[1] + y, b[2]],
                        [b[0], b[1] + y + 0.12, b[2]],
                        [a[0], a[1] + y + 0.12, a[2]],
                        C::FENCE,
                    );
                }
                // the mesh itself: a thin diagonal wire per piece, enough to read as a fence
                ctx.b.both(
                    [a[0], a[1] + BARRIER_H, a[2]],
                    [a[0] + out[0] * 0.01, a[1] + BARRIER_H, a[2] + out[2] * 0.01],
                    [b[0], b[1] + 5.0, b[2]],
                    [b[0] - out[0] * 0.01, b[1] + 5.0, b[2]],
                    shade(C::FENCE, 0.9),
                );
            }
        }
    }

    if tunnel_from >= 0.0 {
        tunnel(ctx, tunnel_from, tunnel_to);
    }

    pits(ctx, &lane);
    footbridge(ctx);
    swimming_pool(ctx, pit_side);

    // ---- grandstands: blue seats in steps rising away from the road
    stand(ctx, -26.0, -21.0, -pit_side, 18.0); // start straight, facing the pits
    stand(ctx, -17.0, 6.0, -pit_side, 20.0);
    if let Some(p) = places.sainte_devote {
        let s = if road.turn(p) > 0.0 { -1.0 } else { 1.0 };
        stand(ctx, p - 3.0, p + 4.0, s, 22.0);
    }
    if let Some(p) = places.casino {
        stand(ctx, p + 3.0, p + 8.0, if road.turn(p) > 0.0 { -1.0 } else { 1.0 }, 12.0);
    }
    if let Some(p) = places.tabac {
        stand(ctx, p - 9.0, p + 1.0, side_of(road, p - 4.0, |q| -geo.land(q[0], q[2])), 14.0);
    }
    if let Some(p) = places.piscine {
        stand(
            ctx,
            p + 1.0,
            places.piscine_out.map_or(0.0, |v| v - 2.0),
            side_of(road, p + 6.0, |q| -geo.land(q[0], q[2])),
            12.0,
        );
    }
    if let Some(p) = places.rascasse {
        let s = if road.turn(p) > 0.0 { -1.0 } else { 1.0 };
        stand(ctx, p - 4.0, p + 3.0, s, 16.0);
    }
    if let Some(p) = places.chicane {
        stand(ctx, p + 3.0, p + 9.0, side_of(road, p + 6.0, |q| -geo.land(q[0], q[2])), 12.0);
    }

    if let Some(casino) = places.casino {
        casino_square(ctx, casino);
    }
    the_rock(ctx);

    harbour::build(ctx);

    // ---- palms along the road wherever the sea is close
    for i in 0..n {
        let i = i as f64;
        for s in [-1.0, 1.0] {
            let p = road.beside(i + 0.5, s * (max(road.barrier(i, s), road.barrier(i + 1.0, s)) + 4.2), 0.0);
            let land = geo.land(p[0], p[2]);
            if land > 70.0 || land < 3.0 || road.dist(p[0], p[2]) < 12.5 {
                continue;
            }
            let near = road.nearest(p[0], p[2]);
            let ni = near.i as f64;
            if road.dist(p[0], p[2]) < max(road.barrier(ni, -1.0), road.barrier(ni, 1.0)) + 3.5 {
                continue;
            }
            let cell = super::scene::cell4(p[0], p[2], 1.0);
            if !ctx.free(&cell, 0.0) {
                continue;
            }
            let base = ctx.height(p[0], p[2]);
            ctx.palm(p[0], p[2], base);
            ctx.claim(&cell, 0.0);
        }
    }
}

/// The tunnel along the sea, under the Fairmont: walls, ceiling, lights; a gallery of pillars on the sea side.
fn tunnel(ctx: &mut Ctx, tunnel_from: f64, tunnel_to: f64) {
    let road = ctx.road;
    let geo = ctx.geo;
    let sea = side_of(road, tunnel_from + 10.0, |p| -geo.land(p[0], p[2]));
    let mut inner = 0.0;
    let mut i = tunnel_from;
    while i <= tunnel_to {
        inner = max(max(inner, road.barrier(i, -1.0) + 0.7), road.barrier(i, 1.0) + 0.7);
        i += 1.0;
    }
    let ceil = 7.4;
    let hotel_to = tunnel_from + 12.0;
    let mut i = tunnel_from;
    while i < tunnel_to {
        let r = right(road, i);
        for s in [-1.0, 1.0] {
            let a = road.beside(i, s * inner, 0.0);
            let b = road.beside(i + 1.0, s * inner, 0.0);
            let inward = [-r[0] * s, 0.0, -r[2] * s];
            if s == sea && i >= hotel_to {
                // gallery: a pillar every other waypoint, open between
                if i % 2.0 == 0.0 {
                    ctx.prism(
                        &rect(a[0], a[2], r[2], -r[0], 0.6, 0.6),
                        a[1] - 1.0,
                        a[1] + ceil,
                        C::CASINO_TRIM,
                        None,
                        None,
                    );
                }
                ctx.b.quad(
                    [a[0], a[1] + ceil - 1.2, a[2]],
                    [b[0], b[1] + ceil - 1.2, b[2]],
                    [b[0], b[1] + ceil, b[2]],
                    [a[0], a[1] + ceil, a[2]],
                    C::CASINO_TRIM,
                    inward,
                );
                ctx.b.quad(
                    [a[0], a[1] + ceil - 1.2, a[2]],
                    [b[0], b[1] + ceil - 1.2, b[2]],
                    [b[0], b[1] + ceil + 1.2, b[2]],
                    [a[0], a[1] + ceil + 1.2, a[2]],
                    C::CASINO_TRIM,
                    [-inward[0], 0.0, -inward[2]],
                );
            } else {
                ctx.b.quad(
                    [a[0], a[1] - 1.0, a[2]],
                    [b[0], b[1] - 1.0, b[2]],
                    [b[0], b[1] + ceil, b[2]],
                    [a[0], a[1] + ceil, a[2]],
                    C::TUNNEL,
                    inward,
                );
            }
        }
        let a0 = road.beside(i, -inner, ceil);
        let a1 = road.beside(i, inner, ceil);
        let b0 = road.beside(i + 1.0, -inner, ceil);
        let b1 = road.beside(i + 1.0, inner, ceil);
        ctx.b.quad(a0, a1, b1, b0, C::TUNNEL, DOWN);
        let l0 = road.beside(i, -0.7, ceil - 0.05);
        let l1 = road.beside(i, 0.7, ceil - 0.05);
        let m0 = road.beside(i + 0.6, -0.7, ceil - 0.05);
        let m1 = road.beside(i + 0.6, 0.7, ceil - 0.05);
        ctx.b.quad(l0, l1, m1, m0, C::LAMP, DOWN);
        i += 1.0;
    }
    // the gallery's roof: a promenade with a parapet; the hotel stands over the first part
    ribbon(
        ctx,
        hotel_to,
        tunnel_to,
        if sea > 0.0 { -inner - 2.0 } else { inner + 2.0 },
        if sea > 0.0 { inner + 1.0 } else { -inner - 1.0 },
        ceil,
        ceil + 1.2,
        C::CASINO_TRIM,
        Some(C::PLAZA),
        false,
    );
    // the Fairmont: a wide curved block over the road, its sea front stepped with balconies
    let back = -sea * (inner + 4.0);
    let front = sea * 46.0;
    let floors = 8;
    let base = ceil + 1.2;
    // its base, on either side of the tunnel and over it; kept clear of the tunnel's own walls and ceiling,
    // which would otherwise flicker through them
    ribbon(
        ctx,
        tunnel_from,
        hotel_to,
        back,
        -sea * (inner + 0.6),
        -2.0,
        base,
        C::SAND,
        None,
        true,
    );
    ribbon(
        ctx,
        tunnel_from,
        hotel_to,
        sea * (inner + 0.6),
        front,
        -2.0,
        base,
        C::SAND,
        None,
        true,
    );
    ribbon(
        ctx,
        tunnel_from,
        hotel_to,
        -sea * (inner + 0.6),
        sea * (inner + 0.6),
        ceil + 0.4,
        base,
        C::SAND,
        None,
        true,
    );
    for f in 0..floors {
        let f = f as f64;
        let y0 = base + f * FLOOR;
        let edge = front - f * 1.6 * sea; // each floor steps back from the sea
        ribbon(
            ctx,
            tunnel_from,
            hotel_to,
            back,
            edge,
            y0,
            y0 + FLOOR - 0.5,
            C::SAND,
            Some(C::SAND),
            true,
        );
        ribbon(
            ctx,
            tunnel_from,
            hotel_to,
            back - sea * 0.3,
            edge + sea * 1.4,
            y0 + FLOOR - 0.5,
            y0 + FLOOR,
            C::FRAME,
            Some(C::FRAME),
            true,
        ); // balcony slab
        let mut i = tunnel_from;
        while i < hotel_to {
            // window band on the sea front, and on the back
            let r = right(road, i);
            for (u, dir) in [(edge + sea * 0.08, sea), (back - sea * 0.08, -sea)] {
                let a = road.beside(i, u, 0.0);
                let b = road.beside(i + 1.0, u, 0.0);
                ctx.b.quad(
                    [a[0], a[1] + y0 + 0.5, a[2]],
                    [b[0], b[1] + y0 + 0.5, b[2]],
                    [b[0], b[1] + y0 + 2.1, b[2]],
                    [a[0], a[1] + y0 + 2.1, a[2]],
                    C::WINDOW_DARK,
                    [r[0] * dir, 0.0, r[2] * dir],
                );
            }
            i += 1.0;
        }
    }
    let roof_y = base + floors as f64 * FLOOR;
    ribbon(
        ctx,
        tunnel_from + 3.0,
        hotel_to - 3.0,
        back + sea * 4.0,
        back + sea * 22.0,
        roof_y,
        roof_y + 4.0,
        C::CREAM,
        Some(C::ROOF),
        true,
    );
    // its roof: gardens and pools
    let mut i = tunnel_from + 1.0;
    while i < hotel_to - 1.0 {
        let p = road.beside(i + 0.5, sea * 31.0, roof_y + 0.06);
        let t = road.tangent(road.wp(i));
        let c = rect(p[0], p[2], t[0], t[1], 5.0, 3.0);
        ctx.b.quad(
            [c[0][0], p[1], c[0][1]],
            [c[1][0], p[1], c[1][1]],
            [c[2][0], p[1], c[2][1]],
            [c[3][0], p[1], c[3][1]],
            if i % 4.0 != 0.0 { C::LAWN } else { C::POOL },
            UP,
        );
        i += 2.0;
    }
    claim_ribbon(ctx, tunnel_from - 1.0, tunnel_to + 1.0, -sea * (inner + 6.0), sea * 60.0, 2.0);
    // portals
    for (i, dir) in [(tunnel_from, -1.0), (tunnel_to, 1.0)] {
        let t = road.tangent(road.wp(i));
        let face = [t[0] * dir, 0.0, t[1] * dir];
        let a = road.beside(i, -inner - 1.5, -1.0);
        let b = road.beside(i, inner + 1.5, -1.0);
        ctx.b.quad(
            [a[0], a[1] + ceil, a[2]],
            [b[0], b[1] + ceil, b[2]],
            [b[0], b[1] + ceil + 1.6, b[2]],
            [a[0], a[1] + ceil + 1.6, a[2]],
            C::CASINO_TRIM,
            face,
        );
    }
    // boulders along the sea front of the hotel and the gallery
    let mut i = tunnel_from - 6.0;
    while i < tunnel_to + 14.0 {
        for k in 0..3 {
            let mut u = 25.0;
            while u < 90.0 {
                let p = road.beside(i + k as f64 / 3.0, sea * u, 0.0);
                if geo.land(p[0], p[2]) < 4.0 {
                    let x = p[0] + (ctx.rnd() - 0.5) * 3.0;
                    let z = p[2] + (ctx.rnd() - 0.5) * 3.0;
                    let y = WATER_Y + 0.5 + ctx.rnd();
                    let size = 2.0 + ctx.rnd() * 1.8;
                    ctx.boulder(x, z, y, size);
                    break;
                }
                u += 3.0;
            }
        }
        i += 1.0;
    }
}

/// The pits along the start straight, on the harbour side: the pit lane, drawn here in every mode, behind the barrier
/// which only opens at its mouths during the endurance races (the road then has the lane too); along the boxes,
/// garages in the teams' colours with their boxes painted in front of them, an awning, the teams' stands on the
/// pit wall, a row of trees behind.
fn pits(ctx: &mut Ctx, lane: &PitLane) {
    let road = ctx.road;
    let pit_side = lane.side;
    let r = lane.r;
    let (lane_from, lane_to, full_from, full_to) = (lane.lane_from, lane.lane_to, lane.full_from, lane.full_to);
    let outer = lane.pit.map_or(23.0, |p| p.outer);
    let f = outer + 0.6; // the lane's outer edge, the fronts of the garages
    let from = (full_from / r).floor(); // waypoints (12 m each) along the garages
    let to = (full_to / r).floor();
    // the pit lane's asphalt, opening from the back of the barrier along its tapers
    let edge = |k: f64| -> [f64; 2] {
        let p = min(
            min(1.0, (k - lane_from) / (full_from - lane_from)),
            (lane_to - k) / (lane_to - full_to),
        );
        let w = road.barrier(k / r, pit_side);
        [w, w + (outer - w) * smooth(0.0, 1.0, min(1.0, p * 2.0))]
    };
    let mut k = lane_from;
    while k < lane_to {
        let [ia, oa] = edge(k);
        let [ib, ob] = edge(k + 1.0);
        ctx.b.quad(
            road.beside(k / r, pit_side * ia, 0.02),
            road.beside(k / r, pit_side * oa, 0.02),
            road.beside((k + 1.0) / r, pit_side * ob, 0.02),
            road.beside((k + 1.0) / r, pit_side * ib, 0.02),
            C::ASPHALT,
            UP,
        );
        k += 1.0;
    }
    claim_ribbon(
        ctx,
        lane_from / r - 1.0,
        lane_to / r + 1.0,
        pit_side * 9.0,
        pit_side * (outer + 1.0),
        1.0,
    );
    // along the boxes: d metres from the start line (< 0 before it), u metres off the centreline on the pits' side
    let at = |d: f64, u: f64, y: f64| -> V3 { road.beside(d / 3.0 / r, pit_side * u, y) };
    let towards_road = |d: f64| -> V3 {
        let rr = right(road, round(d / 3.0 / r));
        [-rr[0] * pit_side, 0.0, -rr[2] * pit_side]
    };
    let d0 = full_from * 3.0;
    let d1 = full_to * 3.0;
    let default_team = [[0.78, 0.08, 0.08]];
    let teams: Vec<Col> = match lane.pit {
        Some(p) if !p.teams.is_empty() => p.teams.clone(),
        _ => default_team.to_vec(),
    };
    // the building: white, two storeys, glass upstairs, red panels on the roof
    ribbon(
        ctx,
        from,
        to,
        pit_side * (f + 0.1),
        pit_side * (f + 12.0),
        -1.0,
        8.4,
        C::WHITE,
        Some(C::WHITE),
        true,
    );
    let wall = |ctx: &mut Ctx, e0: f64, e1: f64, u: f64, y0: f64, y1: f64, col: Col, facing: V3| {
        ctx.b.quad(at(e0, u, y0), at(e1, u, y0), at(e1, u, y1), at(e0, u, y1), col, facing);
    };
    let panel = |ctx: &mut Ctx, e0: f64, e1: f64, u0: f64, u1: f64, y0: f64, y1: f64, col: Col, facing: V3| {
        ctx.b
            .quad(at(e0, u0, y0), at(e1, u0, y0), at(e1, u1, y1), at(e0, u1, y1), col, facing);
    };
    wall(
        ctx,
        from * 12.0,
        to * 12.0,
        f,
        5.4,
        7.8,
        C::GLASS_DARK,
        towards_road((d0 + d1) / 2.0),
    );
    let mut i = from;
    while i < to {
        let p = road.beside(i + 0.15, pit_side * (f + 2.5), 8.45);
        let q = road.beside(i + 0.85, pit_side * (f + 2.5), 8.45);
        let rr = road.beside(i + 0.85, pit_side * (f + 9.5), 8.45);
        let t = road.beside(i + 0.15, pit_side * (f + 9.5), 8.45);
        ctx.b.quad(p, q, rr, t, C::PIT_RED, UP);
        i += 1.0;
    }
    // a garage per team, two cars each: its door open on the garage lit in its colours, its band over the door, tyres
    // stacked inside, and the box painted on the lane in front of it
    // (the garages of the pit lane, metres along the boxes: an endurance race gives each driver one)
    let garages: &[[f64; 3]] = lane.pit.map_or(&[], |p| &p.garages);
    for g in garages {
        let (g0, g1) = (g[0], g[1]);
        let a0 = d0 + g0;
        let a1 = d0 + g1;
        let m = (a0 + a1) / 2.0;
        let team = teams[(g[2].max(0.0) as usize) % teams.len()];
        let face = towards_road(m);
        wall(ctx, a0 + 0.6, a1 - 0.6, f - 0.02, 0.0, 4.4, shade(team, 0.32), face);
        wall(ctx, a0 + 0.6, a1 - 0.6, f - 0.03, 3.7, 3.9, [0.95, 0.93, 0.85], face);
        wall(ctx, a0 + 2.5, a1 - 2.5, f - 0.03, 1.2, 2.4, shade(team, 0.6), face);
        wall(ctx, a0, a1, f - 0.04, 4.5, 5.3, team, face);
        for e in [a0, a1 - 0.5] {
            wall(ctx, e, e + 0.5, f - 0.05, 0.0, 4.5, shade(team, 0.8), face);
        }
        for e in [a0 + 1.4, a1 - 2.2] {
            for h in 0..4 {
                let c = at(e, f + 1.0, 0.0);
                let h = h as f64;
                ctx.prism(
                    &ring(c[0], c[2], 0.36, 8, 0.0),
                    c[1] + h * 0.3,
                    c[1] + h * 0.3 + 0.28,
                    C::CROWN,
                    Some(shade(C::CROWN, 0.7)),
                    None,
                );
            }
        }
        let u0 = outer - 5.2;
        let u1 = outer - 0.5;
        let y = 0.04;
        let line = |ctx: &mut Ctx, a: f64, b: f64, c: f64, e: f64| panel(ctx, a, b, c, e, y, y, C::FRAME, UP);
        line(ctx, a0 + 1.0, a1 - 1.0, u0, u0 + 0.18);
        line(ctx, a0 + 1.0, a0 + 1.18, u0, u1);
        line(ctx, a1 - 1.18, a1 - 1.0, u0, u1);
        panel(ctx, a0 + 1.18, a1 - 1.18, u0 + 0.18, u0 + 0.7, y, y, team, UP);
    }
    // the awning over the boxes, and the line between them and the fast lane, in dashes
    panel(ctx, d0, d1, f, outer - 4.6, 6.2, 6.2, [0.86, 0.87, 0.88], UP);
    panel(ctx, d0, d1, f, outer - 4.6, 6.0, 6.0, [0.60, 0.61, 0.63], DOWN);
    wall(ctx, d0, d1, outer - 4.6, 6.0, 6.2, C::PIT_RED, towards_road((d0 + d1) / 2.0));
    let mut d = d0 + 2.0;
    while d + 3.0 < d1 {
        panel(ctx, d, d + 3.0, outer - 5.6, outer - 5.4, 0.04, 0.04, C::FRAME, UP);
        d += 6.0;
    }
    // the teams' stands on the pit wall (the road's barrier): a roof on posts over it, screens facing the lane
    let mut d = d0 + 4.0;
    let mut k = 0usize;
    while d + 10.0 < d1 {
        let e = d + 16.0;
        let team = teams[k % teams.len()];
        let wall_back = road.barrier(d / 3.0 / r, pit_side);
        let out = towards_road(d).map(|v| -v);
        for a in [d, e] {
            let c = at(a, wall_back - 0.3, 0.0);
            ctx.prism(
                &ring(c[0], c[2], 0.1, 4, 0.0),
                c[1] + BARRIER_H,
                c[1] + 3.4,
                C::STAND_FRAME,
                None,
                None,
            );
        }
        panel(
            ctx,
            d - 0.5,
            e + 0.5,
            wall_back - 1.4,
            wall_back + 0.8,
            3.4,
            3.4,
            [0.92, 0.92, 0.92],
            UP,
        );
        panel(ctx, d - 0.5, e + 0.5, wall_back - 1.4, wall_back + 0.8, 3.2, 3.2, team, DOWN);
        wall(ctx, d - 0.5, e + 0.5, wall_back + 0.8, 3.0, 3.4, team, out);
        let mut q = d + 1.0;
        while q + 1.6 < e {
            wall(
                ctx,
                q,
                q + 1.6,
                wall_back - 0.2,
                BARRIER_H + 0.3,
                BARRIER_H + 1.2,
                [0.08, 0.12, 0.22],
                out,
            );
            q += 2.4;
        }
        d += 22.0;
        k += 1;
    }
    claim_ribbon(ctx, from - 1.0, to + 1.0, pit_side * 9.0, pit_side * (f + 13.0), 1.0);
    // the row of round trees behind the garages
    let mut i = from;
    while i < to {
        let p = road.beside(i, pit_side * (f + 17.0), 0.0);
        if ctx.site(&super::scene::cell4(p[0], p[2], 2.0), 12.0, 6.0, 3.0).is_some() {
            let base = ctx.height(p[0], p[2]);
            ctx.tree(p[0], p[2], base, 1.1, false);
            ctx.stats.trees += 1.0;
        }
        i += 0.5;
    }
    claim_ribbon(ctx, from - 1.0, to + 1.0, pit_side * (f + 13.0), pit_side * (f + 21.0), 0.5);
    ctx.stats.garages = garages.len() as f64;
}

/// The green footbridge over the straight, just after the start line.
fn footbridge(ctx: &mut Ctx) {
    let road = ctx.road;
    let i = 3.0;
    let t = road.tangent(3);
    for s in [-1.0, 1.0] {
        let p = road.beside(i, s * 14.0, 0.0);
        ctx.block(&rect(p[0], p[2], t[0], t[1], 1.2, 1.2), p[1] - 1.0, p[1] + 9.5, C::STAND_FRAME);
    }
    let deck = |ctx: &mut Ctx, u0: f64, u1: f64, y0: f64, y1: f64, col: Col| {
        let a = road.beside(i - 0.15, u0, y0);
        let b = road.beside(i - 0.15, u1, y0);
        let c = road.beside(i + 0.15, u1, y0);
        let d = road.beside(i + 0.15, u0, y0);
        ctx.prism(
            &[[a[0], a[2]], [b[0], b[2]], [c[0], c[2]], [d[0], d[2]]],
            a[1],
            a[1] + (y1 - y0),
            col,
            Some(col),
            Some(col),
        );
    };
    deck(ctx, -16.0, 16.0, 7.2, 9.6, C::BRIDGE_GREEN);
    deck(ctx, -16.0, 16.0, 9.6, 10.4, C::FRAME);
}

/// The swimming pool, between the pits and the Piscine section.
fn swimming_pool(ctx: &mut Ctx, pit_side: f64) {
    let road = ctx.road;
    let mut best: Option<(V3, V2, [V2; 4], f64)> = None;
    let mut i = -14.0;
    while i < 0.0 {
        let mut u = 50.0;
        while u < 110.0 {
            let p = road.beside(i, pit_side * u, 0.0);
            let t = road.tangent(road.wp(i));
            let corners = rect(p[0], p[2], t[0], t[1], 30.0, 14.0);
            if ctx.free(&corners, 2.0) && ctx.site(&corners, 22.0, 10.0, 1.5).is_some() && best.as_ref().is_none_or(|b| u < b.3) {
                best = Some((p, t, corners, u));
            }
            u += 4.0;
        }
        i += 1.0;
    }
    let Some((p, t, corners, _)) = best else { return };
    let y = ctx.height(p[0], p[2]);
    ctx.prism(&corners, y - 1.0, y + 0.4, C::SIDEWALK, Some(C::FRAME), None);
    let w = rect(p[0], p[2], t[0], t[1], 25.0, 10.0);
    ctx.b.quad(
        [w[0][0], y + 0.45, w[0][1]],
        [w[1][0], y + 0.45, w[1][1]],
        [w[2][0], y + 0.45, w[2][1]],
        [w[3][0], y + 0.45, w[3][1]],
        C::POOL,
        UP,
    );
    ctx.claim(&corners, 2.0);
    for s in [-1.0, 1.0] {
        let q = [p[0] - t[1] * s * 18.0, p[2] + t[0] * s * 18.0];
        for k in -3..=3 {
            let k = k as f64;
            let x = q[0] + t[0] * k * 8.0;
            let z = q[1] + t[1] * k * 8.0;
            let cell: [V2; 2] = [[x - 1.0, z - 1.0], [x + 1.0, z + 1.0]];
            if ctx.free(&cell, 0.0) {
                let base = ctx.height(x, z);
                ctx.palm(x, z, base);
                ctx.claim(&cell, 0.0);
            }
        }
    }
}

/// Blue seats in steps rising away from the road.
fn stand(ctx: &mut Ctx, i0: f64, i1: f64, side: f64, depth: f64) {
    let road = ctx.road;
    let geo = ctx.geo;
    let mut i = i0;
    while i < i1 {
        let bar = road.barrier(i, side);
        let a0 = road.beside(i, side * (bar + 3.0), 0.0);
        let a1 = road.beside(i + 1.0, side * (bar + 3.0), 0.0);
        let b0 = road.beside(i, side * (bar + 3.0 + depth), 0.0);
        let b1 = road.beside(i + 1.0, side * (bar + 3.0 + depth), 0.0);
        let corners = [[a0[0], a0[2]], [a1[0], a1[2]], [b1[0], b1[2]], [b0[0], b0[2]]];
        if !ctx.free(&corners, 0.0)
            || geo.land(b0[0], b0[2]) < 3.0
            || geo.land(b1[0], b1[2]) < 3.0
            || other_road(road, b0, i) < ROAD_CLEAR
            || other_road(road, b1, i) < ROAD_CLEAR
        {
            i += 1.0;
            continue;
        }
        let r = right(road, i);
        let away = [r[0] * side, 0.0, r[2] * side];
        let toward = [-away[0], 0.0, -away[2]];
        let rows = (depth / 2.0).floor();
        let mut k = 0.0;
        while k < rows {
            let u0 = side * (bar + 3.0 + k * 2.0);
            let u1 = side * (bar + 3.0 + (k + 1.0) * 2.0);
            let y = 0.8 + k * 0.9;
            let p0 = road.beside(i, u0, y);
            let p1 = road.beside(i + 1.0, u0, y);
            let q1 = road.beside(i + 1.0, u1, y);
            let q0 = road.beside(i, u1, y);
            let col = C::SEATS[((((k + i) % 2.0) + 2.0) % 2.0) as usize];
            ctx.b.quad(p0, p1, q1, q0, col, UP);
            ctx.b.quad(
                [p0[0], p0[1] - 0.9, p0[2]],
                [p1[0], p1[1] - 0.9, p1[2]],
                p1,
                p0,
                shade(col, 0.75),
                toward,
            );
            k += 1.0;
        }
        let top = 0.8 + rows * 0.9;
        let e0 = road.beside(i, side * (bar + 3.0 + depth), 0.0);
        let e1 = road.beside(i + 1.0, side * (bar + 3.0 + depth), 0.0);
        ctx.b.quad(
            [e0[0], e0[1] - 1.5, e0[2]],
            [e1[0], e1[1] - 1.5, e1[2]],
            [e1[0], e1[1] + top + 1.0, e1[2]],
            [e0[0], e0[1] + top + 1.0, e0[2]],
            C::STAND_FRAME,
            away,
        );
        let s0 = road.beside(i, side * (bar + 3.0), 0.0);
        let s1 = road.beside(i + 1.0, side * (bar + 3.0), 0.0);
        ctx.b.quad(
            [s0[0], s0[1] - 0.2, s0[2]],
            [s1[0], s1[1] - 0.2, s1[2]],
            [s1[0], s1[1] + 0.8, s1[2]],
            [s0[0], s0[1] + 0.8, s0[2]],
            C::STAND_FRAME,
            toward,
        );
        ctx.claim(&corners, 0.6);
        i += 1.0;
    }
}

/// A dome on an eight-sided (or `sides`-sided) drum, with a gold finial.
fn dome(ctx: &mut Ctx, x: f64, z: f64, r: f64, base: f64, rise: f64, sides: usize) {
    let rim = ring(x, z, r, sides, 0.0);
    let drum: Vec<V3> = rim.iter().map(|p| [p[0], base + rise * 0.4, p[1]]).collect();
    for k in 0..sides {
        let q = (k + 1) % sides;
        let out = [rim[k][0] - x, 0.0, rim[k][1] - z];
        ctx.b.quad(
            [rim[k][0], base, rim[k][1]],
            [rim[q][0], base, rim[q][1]],
            drum[q],
            drum[k],
            C::CASINO,
            out,
        );
        ctx.b.tri3(
            drum[k],
            drum[q],
            [x, base + rise, z],
            shade(C::CASINO_ROOF, 0.9 + 0.1 * (k % 2) as f64),
            [out[0], 1.0, out[2]],
        );
    }
    ctx.block(&rect(x, z, 1.0, 0.0, 0.3, 0.3), base + rise, base + rise + 3.0, C::GOLD);
}

/// The Casino on the inside of the corner, the Hotel de Paris, the gardens and their fountain.
fn casino_square(ctx: &mut Ctx, casino: f64) {
    let road = ctx.road;
    let inside = if road.turn(casino) > 0.0 { 1.0 } else { -1.0 };
    let k = 1.4;
    // as close to the corner as it can stand without touching a road: the circuit runs round it on two sides
    let clear = |c: V3, t: V2| -> bool {
        let at = |along: f64, across: f64| -> V2 {
            [
                c[0] + t[0] * along - t[1] * across * inside,
                c[2] + t[1] * along + t[0] * across * inside,
            ]
        };
        let spots = [
            (-26.0 * k, -14.0 * k - 7.0),
            (26.0 * k, -14.0 * k - 7.0),
            (26.0 * k, 14.0 * k),
            (-26.0 * k, 14.0 * k),
            (0.0, -14.0 * k - 7.0),
            (0.0, 14.0 * k),
            (-26.0 * k, 0.0),
            (26.0 * k, 0.0),
            (-13.0 * k, -14.0 * k - 7.0),
            (13.0 * k, -14.0 * k - 7.0),
        ];
        for (a, b) in spots {
            let q = at(a, b);
            if road.dist(q[0], q[1]) < ROAD_CLEAR + 2.0 {
                return false;
            }
        }
        true
    };
    let mut i = casino;
    let mut c: Option<V3> = None;
    let mut t = road.tangent(road.wp(i));
    'search: for step in 0..24 {
        let d = 58.0 + 4.0 * step as f64;
        for shift in [0.0, -1.0, 1.0, -2.0, 2.0, -3.0, 3.0] {
            let tt = road.tangent(road.wp(casino + shift));
            let cc = road.beside(casino + shift, inside * d, 0.0);
            if clear(cc, tt) {
                i = casino + shift;
                c = Some(cc);
                t = tt;
                break 'search;
            }
        }
    }
    let c = c.unwrap_or_else(|| road.beside(i, inside * 150.0, 0.0));
    let (ux, uz) = (t[0], t[1]);
    let y = max(c[1], ctx.height(c[0], c[2]));
    // across > 0: away from the road
    let off = |along: f64, across: f64| -> V2 { [c[0] + ux * along - uz * across * inside, c[2] + uz * along + ux * across * inside] };
    // the square in front of it: paved, open, nothing tall
    let o = off(0.0, -14.0);
    let square = rect(o[0], o[1], ux, uz, 46.0, 26.0);
    if ctx.site(&square, 14.0, 8.0, 6.0).is_some() {
        ctx.block(&square, y - 4.0, y + 0.1, C::PLAZA);
    }
    let o = off(0.0, -6.0);
    ctx.claim(&rect(o[0], o[1], ux, uz, 60.0, 44.0), 1.0);
    // the main hall: yellow walls, white cornices, light blue mansard roof
    let hall = rect(c[0], c[2], ux, uz, 26.0 * k, 14.0 * k);
    let hh = 13.0 * k;
    ctx.prism(&hall, y - 3.0, y + hh, C::CASINO, None, None);
    ctx.block(
        &rect(c[0], c[2], ux, uz, 26.0 * k + 0.4, 14.0 * k + 0.4),
        y + hh - 0.6,
        y + hh + 0.6,
        C::CASINO_TRIM,
    );
    let mansard = rect(c[0], c[2], ux, uz, 22.0 * k, 10.0 * k);
    let mansard_top = y + hh + 6.0;
    for q in 0..4 {
        let a = hall[q];
        let b = hall[(q + 1) % 4];
        let a2 = mansard[q];
        let b2 = mansard[(q + 1) % 4];
        let o = outward(&hall, q);
        ctx.b.quad(
            [a[0], y + hh + 0.6, a[1]],
            [b[0], y + hh + 0.6, b[1]],
            [b2[0], mansard_top, b2[1]],
            [a2[0], mansard_top, a2[1]],
            C::CASINO_ROOF,
            [o[0], 1.0, o[2]],
        );
    }
    ctx.b.quad(
        [mansard[0][0], mansard_top, mansard[0][1]],
        [mansard[1][0], mansard_top, mansard[1][1]],
        [mansard[2][0], mansard_top, mansard[2][1]],
        [mansard[3][0], mansard_top, mansard[3][1]],
        C::CASINO_ROOF,
        UP,
    );
    // tall arched windows, white pilasters between them
    for q in 0..4 {
        let a = hall[q];
        let b = hall[(q + 1) % 4];
        let o = outward(&hall, q);
        let len = super::maths::hypot(b[0] - a[0], b[1] - a[1]);
        let ex = (b[0] - a[0]) / len;
        let ez = (b[1] - a[1]) / len;
        let p = |t2: f64, e: f64| -> V2 { [a[0] + ex * t2 + o[0] * e, a[1] + ez * t2 + o[2] * e] };
        let mut w = 3.0;
        while w < len - 3.0 {
            for (y0, y1) in [(1.2, 7.5), (9.5, 15.5)] {
                let (p0, p1) = (p(w, 0.08), p(w + 2.2, 0.08));
                ctx.b.quad(
                    [p0[0], y + y0, p0[1]],
                    [p1[0], y + y0, p1[1]],
                    [p1[0], y + y1, p1[1]],
                    [p0[0], y + y1, p0[1]],
                    C::WINDOW_DARK,
                    o,
                );
            }
            let (p0, p1) = (p(w + 3.2, 0.2), p(w + 4.0, 0.2));
            ctx.b.quad(
                [p0[0], y, p0[1]],
                [p1[0], y, p1[1]],
                [p1[0], y + hh - 0.6, p1[1]],
                [p0[0], y + hh - 0.6, p0[1]],
                C::CASINO_TRIM,
                o,
            );
            w += 5.0;
        }
    }
    // the two towers with their domes and clocks, and the central dome
    dome(ctx, c[0], c[2], 9.0, mansard_top, 11.0, 8);
    for s2 in [-1.0, 1.0] {
        let [tx, tz] = off(s2 * 22.0 * k, -11.0 * k);
        ctx.prism(&rect(tx, tz, ux, uz, 6.0, 6.0), y - 3.0, y + 30.0, C::CASINO, None, None);
        ctx.block(&rect(tx, tz, ux, uz, 6.4, 6.4), y + 29.2, y + 30.6, C::CASINO_TRIM);
        let face = [uz * inside, 0.0, -ux * inside];
        let k0 = off(s2 * 22.0 * k - 2.2, -11.0 * k - 6.1); // the clock, facing the square
        let k1 = off(s2 * 22.0 * k + 2.2, -11.0 * k - 6.1);
        ctx.b.quad(
            [k0[0], y + 21.0, k0[1]],
            [k1[0], y + 21.0, k1[1]],
            [k1[0], y + 25.4, k1[1]],
            [k0[0], y + 25.4, k0[1]],
            C::FRAME,
            face,
        );
        dome(ctx, tx, tz, 6.0, y + 30.6, 8.0, 4);
    }
    ctx.claim(&rect(c[0], c[2], ux, uz, 26.0 * k + 6.0, 14.0 * k + 6.0), 2.0);
    // the Hotel de Paris, on the outside of the corner, before it
    let h = road.beside(i - 4.0, -inside * 44.0, 0.0);
    let hc = rect(h[0], h[2], t[0], t[1], 24.0, 15.0);
    if let Some(hb) = ctx.site(&hc, 18.0, 8.0, 12.0) {
        if ctx.free(&hc, 0.0) {
            let style = Style::plain(C::CREAM, Windows::Classic, C::CASINO_ROOF);
            ctx.building(&hc, hb, 6, &style, -1);
            ctx.claim(&hc, 2.0);
        }
    }
    // the gardens with the round fountain, on the outside of the corner
    let g = road.beside(i + 3.0, -inside * 46.0, 0.0);
    let gy = ctx.height(g[0], g[2]);
    let lawn = rect(g[0], g[2], ux, uz, 24.0, 24.0);
    if ctx.free(&lawn, 0.0) && ctx.site(&lawn, 16.0, 8.0, 8.0).is_some() {
        ctx.block(&ring(g[0], g[2], 21.0, 16, 0.0), gy - 2.0, gy + 0.3, C::LAWN);
        ctx.block(&ring(g[0], g[2], 6.0, 12, 0.0), gy, gy + 0.9, C::FRAME);
        let w = rect(g[0], g[2], 1.0, 0.0, 4.2, 4.2);
        ctx.b.quad(
            [w[0][0], gy + 0.95, w[0][1]],
            [w[1][0], gy + 0.95, w[1][1]],
            [w[2][0], gy + 0.95, w[2][1]],
            [w[3][0], gy + 0.95, w[3][1]],
            C::POOL,
            UP,
        );
        ctx.block(&ring(g[0], g[2], 0.8, 6, 0.0), gy, gy + 3.0, C::FRAME);
        for q in 0..8 {
            let a = q as f64 / 8.0 * std::f64::consts::PI * 2.0;
            let x = g[0] + cos(a) * 12.0;
            let z = g[2] + sin(a) * 12.0;
            ctx.palm(x, z, gy);
        }
        ctx.claim(&lawn, 1.0);
    }
}

/// The Rock: the Prince's palace, the cathedral, gardens on the cliff tops.
fn the_rock(ctx: &mut Ctx) {
    let rh = ctx.geo.rock_height;
    let outline = ctx.geo.rock_outline();
    // the palace faces the harbour from the west end of the plateau
    let mut best: Option<V2> = None;
    for p in outline {
        if best.is_none_or(|b| p[0] < b[0]) {
            best = Some(*p);
        }
    }
    let Some(best) = best else { return };
    let mut sx = 0.0;
    let mut sz = 0.0;
    for p in outline {
        sx += p[0];
        sz += p[1];
    }
    let cx = sx / outline.len() as f64;
    let cz = sz / outline.len() as f64;
    let px = best[0] + (cx - best[0]) * 0.28;
    let pz = best[1] + (cz - best[1]) * 0.28;
    let palace = rect(px, pz, 1.0, 0.0, 34.0, 20.0);
    let base = Base { lo: rh, hi: rh + 1.0 };
    if ctx.free(&palace, 0.0) {
        let style = Style {
            tiled: true,
            ..Style::plain(C::PALACE, Windows::Classic, C::ROOF)
        };
        ctx.building(&palace, base, 4, &style, -1);
        // crenellated tower at one corner
        let tw = rect(px - 30.0, pz - 16.0, 1.0, 0.0, 4.0, 4.0);
        ctx.block(&tw, rh - 2.0, rh + 22.0, C::PALACE);
        for k in 0..4 {
            let dx = if k % 2 == 1 { 3.0 } else { -3.0 };
            let dz = if k < 2 { 3.0 } else { -3.0 };
            ctx.block(
                &rect(px - 30.0 + dx, pz - 16.0 + dz, 1.0, 0.0, 0.8, 0.8),
                rh + 22.0,
                rh + 23.5,
                C::PALACE,
            );
        }
        ctx.claim(&palace, 4.0);
        ctx.claim(&tw, 1.0);
        // the square in front of it
        let sq = rect(px + 50.0, pz, 1.0, 0.0, 14.0, 22.0);
        ctx.block(&sq, rh - 1.0, rh + 1.1, C::PLAZA);
        ctx.claim(&sq, 1.0);
    }
    // the cathedral, further east
    let kx = px + (cx - px) * 1.4;
    let kz = pz + (cz - pz) * 1.4;
    let nave = rect(kx, kz, 1.0, 0.0, 18.0, 8.0);
    if ctx.free(&nave, 1.0) {
        ctx.prism(&nave, rh - 2.0, rh + 13.0, C::CATHEDRAL, None, None);
        let ridge = [[kx - 18.0, rh + 19.0, kz], [kx + 18.0, rh + 19.0, kz]];
        ctx.b.quad(
            [nave[0][0], rh + 13.0, nave[0][1]],
            [nave[1][0], rh + 13.0, nave[1][1]],
            ridge[1],
            ridge[0],
            C::TILES,
            [0.0, 1.0, -1.0],
        );
        ctx.b.quad(
            [nave[3][0], rh + 13.0, nave[3][1]],
            [nave[2][0], rh + 13.0, nave[2][1]],
            ridge[1],
            ridge[0],
            C::TILES,
            [0.0, 1.0, 1.0],
        );
        ctx.b.tri3(
            [nave[0][0], rh + 13.0, nave[0][1]],
            [nave[3][0], rh + 13.0, nave[3][1]],
            ridge[0],
            C::CATHEDRAL,
            [-1.0, 0.0, 0.0],
        );
        ctx.b.tri3(
            [nave[1][0], rh + 13.0, nave[1][1]],
            [nave[2][0], rh + 13.0, nave[2][1]],
            ridge[1],
            C::CATHEDRAL,
            [1.0, 0.0, 0.0],
        );
        ctx.prism(&ring(kx + 18.0, kz, 6.0, 8, 0.0), rh + 2.0, rh + 15.0, C::CATHEDRAL, None, None);
        let dome_rim = ring(kx + 18.0, kz, 6.0, 8, 0.0);
        for k in 0..8 {
            let q = (k + 1) % 8;
            ctx.b.tri3(
                [dome_rim[k][0], rh + 15.0, dome_rim[k][1]],
                [dome_rim[q][0], rh + 15.0, dome_rim[q][1]],
                [kx + 18.0, rh + 21.0, kz],
                shade(C::CASINO_ROOF, 0.95),
                [dome_rim[k][0] - kx - 18.0, 1.0, dome_rim[k][1] - kz],
            );
        }
        ctx.claim(&nave, 3.0);
        ctx.claim(&rect(kx + 18.0, kz, 1.0, 0.0, 7.0, 7.0), 1.0);
    }
}
