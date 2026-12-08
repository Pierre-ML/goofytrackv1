//! The buildings of apex-town.js: the plain ones (walls, windows near the road, a hipped or flat roof) and the
//! detailed ones of the towns whose style has `rich` (dressed fronts, mansards with dormers, chimneys).

use super::geom::{centroid, flat_at, in_poly, signed_area};
use super::maths::{clamp, hash2, or, shade, Col, Rng, P2, V3};
use super::mesh::{Builder, UP};
use super::palette as c;
use super::props::{circle, prism};
use super::road::{Road, Towards};
use super::style::Opts;
use crate::js;

/// Storey height.
pub const FLOOR: f64 = 3.1;

/// A building on its footprint: walls, windows near the road, and a hipped tiled roof (the footprint
/// shrunk towards its middle and raised) or a flat one for the big sheds and blocks.
pub fn building(b: &mut Builder, p: &[P2], o: &Opts, base: f64, foot: f64) {
    let ccw = signed_area(p) > 0.0;
    let cen = centroid(p);
    let (y0, y1) = (base, base + o.height);
    let outward = |a: P2, bb: P2| -> V3 {
        if ccw {
            [bb[1] - a[1], 0.0, -(bb[0] - a[0])]
        } else {
            [-(bb[1] - a[1]), 0.0, bb[0] - a[0]]
        }
    };
    for (i, a) in p.iter().enumerate() {
        let bb = p[(i + 1) % p.len()];
        let out = outward(*a, bb);
        let l = js::hypot(bb[0] - a[0], bb[1] - a[1]);
        b.quad([a[0], y0 - foot, a[1]], [bb[0], y0 - foot, bb[1]], [bb[0], y1, bb[1]], [a[0], y1, a[1]], shade(o.wall, 0.94 + 0.12 * hash2(a[0], bb[1])), out);
        if !o.windows || l < 4.5 {
            continue;
        }
        let (ux, uz) = ((bb[0] - a[0]) / l, (bb[1] - a[1]) / l);
        let (nx, nz) = (out[0] / l * 0.07, out[2] / l * 0.07);
        let count = js::max(1.0, (l / or(o.bay, 3.1)).floor());
        let floors = js::max(1.0, js::round(o.height / or(o.storey, FLOOR)));
        let fh = o.height / floors;
        let w = js::min(or(o.window_width, 1.0), l / count - 0.5);
        let wh = js::min(or(o.window_height, 1.6), fh - 0.9);
        let glass = o.glass.unwrap_or(c::WINDOW);
        let mut f = 0.0;
        while f < floors {
            let mut k = 0.0;
            while k < count {
                let s = (k + 0.5) * l / count - w / 2.0;
                let wy = y0 + f * fh + (fh - wh) * 0.55;
                let at = |t: f64| [a[0] + ux * (s + t) + nx, a[1] + uz * (s + t) + nz];
                let (q0, q1) = (at(0.0), at(w));
                b.quad([q0[0], wy, q0[1]], [q1[0], wy, q1[1]], [q1[0], wy + wh, q1[1]], [q0[0], wy + wh, q0[1]], glass, out);
                k += 1.0;
            }
            f += 1.0;
        }
    }
    if o.flat_roof {
        flat_at(b, p, y1, o.lid.unwrap_or(c::FLAT_ROOF));
        return;
    }
    let k = or(o.ridge, 0.38);
    let top: Vec<P2> = p.iter().map(|q| [cen[0] + (q[0] - cen[0]) * k, cen[1] + (q[1] - cen[1]) * k]).collect();
    let bands = if o.glazed { 6 } else { 1 }; // glazed roofs are laid in bands of colour
    for (i, a) in p.iter().enumerate() {
        let j = (i + 1) % p.len();
        let bb = p[j];
        let out = outward(*a, bb);
        let towards = [out[0], js::hypot(out[0], out[2]), out[2]];
        for s in 0..bands {
            let (t0, t1) = (s as f64 / bands as f64, (s + 1) as f64 / bands as f64);
            let at = |p0: P2, q: P2, t: f64| -> V3 { [p0[0] + (q[0] - p0[0]) * t, y1 + o.rise * t, p0[1] + (q[1] - p0[1]) * t] };
            let col = if o.glazed { c::GLAZED[(s + i) % c::GLAZED.len()] } else { shade(o.tiles, 0.9 + 0.2 * hash2(bb[0], a[1])) };
            b.quad(at(*a, top[i], t0), at(bb, top[j], t0), at(bb, top[j], t1), at(*a, top[i], t1), col, towards);
        }
    }
    flat_at(b, &top, y1 + o.rise, if o.glazed { c::GLAZED[2] } else { shade(o.tiles, 1.05) });
}

fn cross(a: P2, b: P2, c: P2) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// The footprint drawn in by d metres from every side (each corner moved along its bisector), or `None` where it is
/// too narrow for that: an edge would turn over, or two edges cross.
pub fn inset_by(p: &[P2], d: f64) -> Option<Vec<P2>> {
    let n = p.len();
    let s = if signed_area(p) > 0.0 { 1.0 } else { -1.0 };
    let mut ins: Vec<P2> = Vec::with_capacity(n);
    let inward = |a: P2, b: P2| -> P2 {
        let h = js::hypot(b[0] - a[0], b[1] - a[1]);
        let l = if h == 0.0 || h.is_nan() { 1.0 } else { h };
        [-(b[1] - a[1]) / l * s, (b[0] - a[0]) / l * s]
    };
    for i in 0..n {
        let (pp, a, b) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]);
        let (n1, n2) = (inward(pp, a), inward(a, b));
        let (mut mx, mut mz) = (n1[0] + n2[0], n1[1] + n2[1]);
        let ml = js::hypot(mx, mz);
        if ml < 1e-6 {
            mx = n2[0];
            mz = n2[1];
        } else {
            mx /= ml;
            mz /= ml;
        }
        let k = d / js::max(0.35, mx * n2[0] + mz * n2[1]);
        ins.push([a[0] + mx * k, a[1] + mz * k]);
    }
    for i in 0..n {
        let (a, b, cc, e) = (p[i], p[(i + 1) % n], ins[i], ins[(i + 1) % n]);
        if (b[0] - a[0]) * (e[0] - cc[0]) + (b[1] - a[1]) * (e[1] - cc[1]) <= 0.0 {
            return None;
        }
    }
    if signed_area(&ins) * s < signed_area(p).abs() * 0.06 {
        return None;
    }
    if n <= 64 {
        for i in 0..n {
            for j in i + 2..n {
                if i == 0 && j == n - 1 {
                    continue;
                }
                let (a, b, cc, e) = (ins[i], ins[(i + 1) % n], ins[j], ins[(j + 1) % n]);
                if cross(a, b, cc) * cross(a, b, e) < 0.0 && cross(cc, e, a) * cross(cc, e, b) < 0.0 {
                    return None;
                }
            }
        }
    }
    Some(ins)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Roof {
    Flat,
    Hip,
    Mansard,
}

/// How the fronts of a detailed building are dressed.
pub struct Look {
    pub glass: Col,
    pub sill: Col,
    pub band: Col,
    pub bay: f64,
    pub window_width: f64,
    pub window_height: f64,
    pub shops: bool,
    pub balconies: bool,
    pub dormers: bool,
    pub dormer_every: usize,
    pub shutter: Option<Col>,
}

/// A building of the town, in detail: `tier` says how much of it is drawn (2: everything, 1: windows and cornices,
/// 0: plain walls), `from` is the road's direction at its middle.
pub struct Rich {
    pub height: f64,
    pub base: f64,
    pub foot: f64,
    pub wall: Col,
    pub roof: Roof,
    pub tiles: Col,
    pub pitch: f64,
    pub glazed: bool,
    pub chimneys: bool,
    pub dormer: Col,
    pub dormer_roof: Col,
    pub look: Look,
    pub tier: u8,
    pub from: Towards,
    pub near: f64,
}

struct Edge {
    l: f64,
    ex: f64,
    ez: f64,
    ox: f64,
    oz: f64,
    full: bool,
    count: f64,
    step: f64,
}

/// A building of the town, in detail. `o.look` says how its fronts are dressed.
///   walls       windows on every floor (sills, shutters), a door or a shop with its sign and awning on the ground
///               floor, a string course over it, balconies on the 2nd and top floors of the stone buildings, a cornice
///   roof        hipped (tiles) or mansard (slate, zinc on top, dormers), drawn in from the footprint whatever its
///               shape; chimneys on the tiled ones; flat for the large halls
pub fn rich_building(b: &mut Builder, rng: &mut Rng, road: &Road, p: &[P2], o: &Rich) {
    let l_ = &o.look;
    let ccw = signed_area(p) > 0.0;
    let (y0, y1) = (o.base, o.base + o.height);
    let floors = js::max(1.0, js::round(o.height / FLOOR));
    let fh = o.height / floors;
    let mut edges: Vec<Option<Edge>> = Vec::with_capacity(p.len());
    for (i, a) in p.iter().enumerate() {
        let bb = p[(i + 1) % p.len()];
        let l = js::hypot(bb[0] - a[0], bb[1] - a[1]);
        if l < 0.05 {
            edges.push(None);
            continue;
        }
        let (ex, ez) = ((bb[0] - a[0]) / l, (bb[1] - a[1]) / l);
        let (ox, oz) = (if ccw { ez } else { -ez }, if ccw { -ex } else { ex });
        let out = [ox, 0.0, oz];
        b.quad([a[0], y0 - o.foot, a[1]], [bb[0], y0 - o.foot, bb[1]], [bb[0], y1, bb[1]], [a[0], y1, a[1]], shade(o.wall, 0.94 + 0.12 * hash2(a[0], bb[1])), out);
        let mut e = Edge { l, ex, ez, ox, oz, full: false, count: 0.0, step: 0.0 };
        if o.tier == 0 || l < 2.6 {
            edges.push(Some(e));
            continue;
        }
        // the backs and the courtyards are not seen from the road
        let mut to = road.towards((a[0] + bb[0]) / 2.0, (a[1] + bb[1]) / 2.0, 3);
        if to.d == f64::INFINITY {
            to = o.from;
        }
        let facing = ox * to.x + oz * to.z;
        let full = o.tier == 2 && to.d < o.near;
        if facing < (if to.d < 45.0 { -0.6 } else if full { -0.15 } else { 0.1 }) {
            edges.push(Some(e));
            continue;
        }
        e.full = full;
        let at = |t: f64, y: f64, off: f64| -> V3 { [a[0] + ex * t + ox * off, y, a[1] + ez * t + oz * off] };
        // a rectangle on the front between two distances along it and two heights, `off` metres out of the wall
        let face = |b: &mut Builder, t0: f64, t1: f64, ya: f64, yb: f64, col: Col, off: f64| b.quad(at(t0, ya, off), at(t1, ya, off), at(t1, yb, off), at(t0, yb, off), col, out);
        let slab = |b: &mut Builder, t0: f64, t1: f64, y: f64, d0: f64, d1: f64, col: Col| {
            b.quad(at(t0, y, d0), at(t1, y, d0), at(t1, y, d1), at(t0, y, d1), col, UP);
            b.quad(at(t0, y - 0.15, d0), at(t1, y - 0.15, d0), at(t1, y - 0.15, d1), at(t0, y - 0.15, d1), shade(col, 0.7), [0.0, -1.0, 0.0]);
        };
        // ground floor: a shop where the front faces the road close by
        let mut first = 0.0;
        if full && l_.shops && to.d < 55.0 && facing > 0.35 && l > 5.0 && fh > 2.9 && rng.next() < 0.85 {
            let top = y0 + js::min(2.8, fh - 0.4);
            face(b, 0.5, l - 0.5, y0 + 0.15, top, c::GLASS, 0.1);
            let sign = c::SIGNS[(rng.next() * c::SIGNS.len() as f64).floor() as usize % c::SIGNS.len()];
            face(b, 0.35, l - 0.35, top + 0.05, top + 0.42, sign, 0.16);
            if rng.next() < 0.55 {
                let col = c::AWNINGS[(rng.next() * c::AWNINGS.len() as f64).floor() as usize % c::AWNINGS.len()];
                let (ya, t0, t1) = (top + 0.2, 0.4, js::min(l - 0.4, 0.4 + 12.0));
                b.quad(at(t0, ya, 0.18), at(t1, ya, 0.18), at(t1, ya - 0.6, 1.6), at(t0, ya - 0.6, 1.6), col, [ox, 1.0, oz]);
                b.quad(at(t0, ya, 0.18), at(t1, ya, 0.18), at(t1, ya - 0.6, 1.6), at(t0, ya - 0.6, 1.6), shade(col, 0.6), [-ox, -1.0, -oz]);
                face(b, t0, t1, ya - 0.95, ya - 0.6, shade(col, 0.9), 1.6);
            }
            first = 1.0;
        }
        let count = js::max(1.0, ((l - 0.6) / l_.bay).floor());
        let step = l / count;
        let w = js::min(l_.window_width, step - 0.7);
        e.count = count;
        e.step = step;
        if !full && w >= 0.5 && floors >= 2.0 {
            // seen from afar: a column of glass in every bay, the floors drawn across it in the wall's colour (as Monaco's towers)
            let wh = js::min(l_.window_height, fh - 1.1);
            let gap = (fh - wh) / 2.0;
            if wh >= 0.6 {
                let mut k = 0.0;
                while k < count {
                    let t = (k + 0.5) * step - w / 2.0;
                    face(b, t, t + w, y0 + gap, y1 - gap, l_.glass, 0.06);
                    k += 1.0;
                }
                let mut f = 1.0;
                while f < floors {
                    face(b, 0.0, l, y0 + f * fh - gap, y0 + f * fh + gap, shade(o.wall, 0.97), 0.1);
                    f += 1.0;
                }
            }
        } else if w >= 0.5 {
            let mut f = first;
            while f < floors {
                let fy = y0 + f * fh;
                let wh = js::min(l_.window_height, fh - 1.1);
                let wy = fy + js::max(0.5, (fh - wh) * 0.5);
                if wh < 0.6 {
                    break;
                }
                let mut k = 0.0;
                while k < count {
                    let t = (k + 0.5) * step - w / 2.0;
                    if f == 0.0 && full && k == (count as i64 >> 1) as f64 {
                        face(b, t - 0.1, t + w + 0.1, fy, fy + js::min(2.5, fh - 0.4), c::DOOR, 0.06);
                        k += 1.0;
                        continue;
                    }
                    face(b, t, t + w, wy, wy + wh, l_.glass, 0.06);
                    if !full {
                        k += 1.0;
                        continue;
                    }
                    if to.d < 60.0 {
                        face(b, t - 0.12, t + w + 0.12, wy - 0.2, wy, l_.sill, 0.14);
                    }
                    if let Some(shutter) = l_.shutter {
                        if step - w > 1.25 {
                            face(b, t - 0.58, t - 0.06, wy, wy + wh, shutter, 0.1);
                            face(b, t + w + 0.06, t + w + 0.58, wy, wy + wh, shutter, 0.1);
                        }
                    }
                    k += 1.0;
                }
                if full && l_.balconies && floors >= 4.0 && f >= 1.0 && (f == 2.0 || f == floors - 1.0) && l > 3.0 {
                    slab(b, 0.2, l - 0.2, fy + 0.15, 0.05, 0.75, l_.sill); // the balcony, its railing: a band of ironwork and a handrail
                    face(b, 0.2, l - 0.2, fy + 0.15, fy + 0.45, c::IRONWORK, 0.75);
                    face(b, 0.2, l - 0.2, fy + 0.92, fy + 1.02, c::IRONWORK, 0.75);
                }
                f += 1.0;
            }
        }
        if full && floors >= 2.0 {
            face(b, 0.0, l, y0 + fh - 0.1, y0 + fh + 0.2, l_.band, 0.12); // string course over the ground floor
        }
        face(b, 0.0, l, y1 - 0.55, y1, l_.band, 0.3); // cornice
        edges.push(Some(e));
    }

    if o.roof == Roof::Flat {
        flat_at(b, p, y1, c::FLAT_ROOF);
        return;
    }
    let area = signed_area(p).abs();
    let mansard = o.roof == Roof::Mansard;
    let mut d = if mansard { 2.4 } else { clamp(area.sqrt() * 0.3, 1.6, 6.0) };
    let mut inset = None;
    let mut k = 0;
    while k < 4 && inset.is_none() {
        inset = inset_by(p, d);
        if inset.is_none() {
            d *= 0.6;
        }
        k += 1;
    }
    let Some(ins) = inset else {
        flat_at(b, p, y1, shade(o.tiles, 0.9)); // too thin for a roof: a terrace
        return;
    };
    let rise = if mansard { d * 1.75 } else { js::min(7.0, d * o.pitch) };
    let top = y1 + rise;
    let bands = if o.glazed { 4 } else { 1 };
    for (i, a) in p.iter().enumerate() {
        let Some(e) = &edges[i] else { continue };
        let j = (i + 1) % p.len();
        let bb = p[j];
        let towards = [e.ox, if mansard { 0.6 } else { 1.0 }, e.oz];
        for s in 0..bands {
            let (t0, t1) = (s as f64 / bands as f64, (s + 1) as f64 / bands as f64);
            let on = |p0: P2, q: P2, t: f64| -> V3 { [p0[0] + (q[0] - p0[0]) * t, y1 + rise * t, p0[1] + (q[1] - p0[1]) * t] };
            let col = if o.glazed { c::GLAZED[(s + i) % c::GLAZED.len()] } else { shade(o.tiles, 0.9 + 0.2 * hash2(bb[0], a[1])) };
            b.quad(on(*a, ins[i], t0), on(bb, ins[j], t0), on(bb, ins[j], t1), on(*a, ins[i], t1), col, towards);
        }
        // dormers on the fronts seen from the road, one over every window (every other one on a house)
        if !e.full || !l_.dormers || rise < 2.6 || e.l < 4.5 {
            continue;
        }
        let ff = |t: f64, s: f64| -> V3 {
            let u = t / e.l;
            let ix = ins[i][0] + (ins[j][0] - ins[i][0]) * u;
            let iz = ins[i][1] + (ins[j][1] - ins[i][1]) * u;
            let bx = a[0] + e.ex * t;
            let bz = a[1] + e.ez * t;
            [bx + (ix - bx) * s, y1 + rise * s, bz + (iz - bz) * s]
        };
        let up = |q: V3, h: f64| -> V3 { [q[0], q[1] + h, q[2]] };
        let fwd = |q: V3, k: f64| -> V3 { [q[0] + e.ox * k, q[1], q[2] + e.oz * k] };
        let s0 = 0.12;
        let s1 = s0 + 1.4 / rise;
        let sp = s0 + 2.0 / rise;
        if sp > 0.95 {
            continue;
        }
        let mut k = 0.0;
        while k < e.count {
            let tc = (k + 0.5) * e.step;
            if tc < 1.0 || tc > e.l - 1.0 {
                k += l_.dormer_every as f64;
                continue;
            }
            let (bl, br) = (ff(tc - 0.6, s0), ff(tc + 0.6, s0));
            let (tl, tr) = (up(bl, 1.4), up(br, 1.4));
            let pf = up([(tl[0] + tr[0]) / 2.0, tl[1], (tl[2] + tr[2]) / 2.0], 0.6);
            let (kl, kr, pb) = (ff(tc - 0.6, s1), ff(tc + 0.6, s1), ff(tc, sp));
            let out = [e.ox, 0.0, e.oz];
            b.quad(bl, br, tr, tl, o.dormer, out);
            b.tri3(tl, tr, pf, o.dormer, out);
            let (wl, wr) = (fwd(ff(tc - 0.38, s0), 0.04), fwd(ff(tc + 0.38, s0), 0.04));
            b.quad(up(wl, 0.25), up(wr, 0.25), up(wr, 1.2), up(wl, 1.2), l_.glass, out);
            b.tri3(bl, tl, kl, shade(o.dormer, 0.85), [-e.ex, 0.0, -e.ez]);
            b.tri3(br, tr, kr, shade(o.dormer, 0.85), [e.ex, 0.0, e.ez]);
            b.quad(tl, pf, pb, kl, o.dormer_roof, [e.ox - e.ex, 1.0, e.oz - e.ez]);
            b.quad(tr, pf, pb, kr, o.dormer_roof, [e.ox + e.ex, 1.0, e.oz + e.ez]);
            k += l_.dormer_every as f64;
        }
    }
    flat_at(b, &ins, top, if mansard { c::ZINC } else if o.glazed { c::GLAZED[2] } else { shade(o.tiles, 1.05) });
    // chimneys on the tiled roofs
    if o.chimneys && o.tier != 0 {
        let cen = centroid(&ins);
        let n = if area > 220.0 { 2 } else { 1 };
        for _ in 0..n {
            let pk = ins[((rng.next() * ins.len() as f64).floor() as usize).min(ins.len() - 1)];
            let (x, z) = (pk[0] + (cen[0] - pk[0]) * 0.3, pk[1] + (cen[1] - pk[1]) * 0.3);
            if !in_poly(x, z, &ins) {
                continue;
            }
            let turn = match &edges[0] {
                Some(e) => js::atan2(e.ez, e.ex),
                None => js::atan2(0.0, 1.0),
            } + std::f64::consts::PI / 4.0;
            let ring = circle(x, z, 0.5, 4, turn);
            let h = top + 1.2 + rng.next() * 0.7;
            prism(b, &ring, top - 0.4, h, c::CHIMNEY, Some(shade(c::CHIMNEY, 0.6)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SQUARE: [P2; 4] = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];

    #[test]
    fn inset_of_a_square() {
        let i = inset_by(&SQUARE, 2.0).unwrap();
        assert!(i.iter().all(|q| (q[0] - 2.0).abs() < 1e-9 || (q[0] - 8.0).abs() < 1e-9));
        assert!(inset_by(&SQUARE, 6.0).is_none()); // too narrow for that
    }

    #[test]
    fn a_house_has_walls_a_roof_and_windows() {
        let o = Opts { height: 9.0, wall: [0.8; 3], tiles: [0.5; 3], rise: 3.0, windows: true, ..Default::default() };
        let mut plain = Builder::new();
        building(&mut plain, &SQUARE, &o, 0.0, 0.0);
        let mut bare = Builder::new();
        building(&mut bare, &SQUARE, &Opts { windows: false, ..o.clone() }, 0.0, 0.0);
        assert!(plain.done().positions.len() > bare.done().positions.len());
    }
}
