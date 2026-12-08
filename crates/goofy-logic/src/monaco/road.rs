//! The circuit: the centreline at full resolution, the distance to it, the heights near it, and where things go
//! along it (a point beside the road, the barriers, the tangent...). Port of `circuit()` in apex-monaco.js.

use super::input::Data;
use super::maths::{clamp, hypot, max, min, or, or1, Raster, V2, V3};

/// Kerb and barrier: from the edge of the asphalt to the back of the barrier.
pub const OUTSIDE: f64 = 1.4;
/// Cells of the grid that finds the segments near a point, metres.
const CELL: f64 = 40.0;
/// How far from the road the rasters reach, metres.
const REACH: f64 = 420.0;

pub struct Bounds {
    pub min_x: f64,
    pub max_x: f64,
    pub min_z: f64,
    pub max_z: f64,
}

/// The closest point of the road to a point.
pub struct Near {
    /// distance
    pub d: f64,
    /// waypoint index
    pub i: usize,
    /// position between that waypoint and the next
    pub t: f64,
    /// height of the road there
    pub h: f64,
}

/// A point at a distance along the lap, with the direction of the road there.
pub struct Along {
    pub p: V2,
    pub t: V2,
}

/// The segments of the fine line, by 40 m cell, in the order they were met (the sums depend on it).
struct Grid {
    x0: i64,
    z0: i64,
    cols: i64,
    rows: i64,
    cells: Vec<Vec<usize>>,
}

impl Grid {
    fn get(&self, cx: i64, cz: i64) -> &[usize] {
        let (i, j) = (cx - self.x0, cz - self.z0);
        if i < 0 || j < 0 || i >= self.cols || j >= self.rows {
            &[]
        } else {
            &self.cells[(i * self.rows + j) as usize]
        }
    }
}

pub struct Road {
    pts: Vec<V2>,
    h: Vec<f64>,
    /// asphalt on the left and on the right of each waypoint
    pub half: Vec<V2>,
    pub n: usize,
    fpts: Vec<V2>,
    fh: Vec<f64>,
    fhalf: Vec<V2>,
    fn_: usize,
    /// fine points per waypoint
    r: f64,
    grid: Grid,
    lap: Vec<f64>,
    pub length: f64,
    pub bounds: Bounds,
    dist: Raster,
    road_height: Raster,
    road_floor: Raster,
    town_level: Raster,
    reach_box: [f64; 4],
}

impl Road {
    pub fn new(data: &Data) -> Road {
        let pts: Vec<V2> = data.waypoints.iter().map(|p| [p[0], p[1]]).collect();
        let h: Vec<f64> = data.waypoints.iter().map(|p| or(p[2], 0.0)).collect();
        let hw = or(data.road_half_width, 7.5);
        let half: Vec<V2> = data.waypoints.iter().map(|p| [or(p[3], hw), or(p[4], hw)]).collect();
        let n = pts.len();
        // the centreline at full resolution (3 m), when the circuit has it: distances and heights near the road, the
        // barriers and whatever stands along them follow the road exactly (a 12 m chord cuts 1.4 m into a tight corner)
        let has_fine = !data.fine.is_empty();
        let f = if has_fine { &data.fine } else { &data.waypoints };
        let r = if has_fine { or(data.fine_step, 4.0) } else { 1.0 };
        let fn_ = f.len();
        let fpts: Vec<V2> = f.iter().map(|p| [p[0], p[1]]).collect();
        let fh: Vec<f64> = f.iter().map(|p| or(p[2], 0.0)).collect();
        let fhalf: Vec<V2> = f.iter().map(|p| [or(p[3], 7.5), or(p[4], 7.5)]).collect();

        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut min_z = f64::INFINITY;
        let mut max_z = f64::NEG_INFINITY;
        for p in &pts {
            min_x = min(min_x, p[0]);
            max_x = max(max_x, p[0]);
            min_z = min(min_z, p[1]);
            max_z = max(max_z, p[1]);
        }

        // the grid of segments
        let cell_of = |v: f64| (v / CELL).floor() as i64;
        let mut ranges = Vec::with_capacity(fn_);
        let (mut gx0, mut gx1, mut gz0, mut gz1) = (i64::MAX, i64::MIN, i64::MAX, i64::MIN);
        for i in 0..fn_ {
            let a = fpts[i];
            let b = fpts[(i + 1) % fn_];
            let x0 = cell_of(min(a[0], b[0]));
            let x1 = cell_of(max(a[0], b[0]));
            let z0 = cell_of(min(a[1], b[1]));
            let z1 = cell_of(max(a[1], b[1]));
            gx0 = gx0.min(x0);
            gx1 = gx1.max(x1);
            gz0 = gz0.min(z0);
            gz1 = gz1.max(z1);
            ranges.push((x0, x1, z0, z1));
        }
        let (cols, rows) = (gx1 - gx0 + 1, gz1 - gz0 + 1);
        let mut grid = Grid {
            x0: gx0,
            z0: gz0,
            cols,
            rows,
            cells: vec![Vec::new(); (cols * rows) as usize],
        };
        for (i, (x0, x1, z0, z1)) in ranges.into_iter().enumerate() {
            for x in x0..=x1 {
                for z in z0..=z1 {
                    grid.cells[((x - gx0) * rows + (z - gz0)) as usize].push(i);
                }
            }
        }

        let mut lap = vec![0.0];
        for i in 0..n {
            let a = pts[i];
            let b = pts[(i + 1) % n];
            lap.push(lap[i] + hypot(b[0] - a[0], b[1] - a[1]));
        }
        let length = lap[n];

        let mut road = Road {
            pts,
            h,
            half,
            n,
            fpts,
            fh,
            fhalf,
            fn_,
            r,
            grid,
            lap,
            length,
            bounds: Bounds {
                min_x,
                max_x,
                min_z,
                max_z,
            },
            dist: Raster::empty(),
            road_height: Raster::empty(),
            road_floor: Raster::empty(),
            town_level: Raster::empty(),
            reach_box: [min_x - REACH, min_z - REACH, max_x + REACH, max_z + REACH],
        };
        road.fill_rasters();
        road
    }

    /// The segments of the fine line near a point: the cell of the point and the ones around it, `reach` cells away.
    fn cells_around(&self, x: f64, z: f64, reach: i64) -> impl Iterator<Item = usize> + '_ {
        let cx = (x / CELL).floor() as i64;
        let cz = (z / CELL).floor() as i64;
        (-reach..=reach).flat_map(move |i| (-reach..=reach).flat_map(move |j| self.grid.get(cx + i, cz + j).iter().copied()))
    }

    /// A segment of the fine line: the distance from the point and the position along it.
    fn seg(&self, i: usize, x: f64, z: f64) -> (f64, f64) {
        let a = self.fpts[i];
        let b = self.fpts[(i + 1) % self.fn_];
        let dx = b[0] - a[0];
        let dz = b[1] - a[1];
        let t = clamp(((x - a[0]) * dx + (z - a[1]) * dz) / or1(dx * dx + dz * dz), 0.0, 1.0);
        (hypot(a[0] + dx * t - x, a[1] + dz * t - z), t)
    }

    /// The closest segment: the grid cells around the point first, then every segment.
    pub fn nearest(&self, x: f64, z: f64) -> Near {
        let mut bd = f64::INFINITY;
        let mut bi = 0usize;
        let mut bt = 0.0;
        for s in self.cells_around(x, z, 1) {
            let (d, t) = self.seg(s, x, z);
            if d < bd {
                bd = d;
                bi = s;
                bt = t;
            }
        }
        if bd <= CELL {
            // waypoint index and position between waypoints
            let fi = bi as f64 + bt;
            let ci = ((fi / self.r).floor() % self.n as f64) as usize;
            let t = min(1.0, (fi - (fi / self.r).floor() * self.r) / self.r);
            let h = self.fh[bi] + (self.fh[(bi + 1) % self.fn_] - self.fh[bi]) * bt;
            return Near { d: bd, i: ci, t, h };
        }
        // far away: the waypoints are precise enough
        let n = self.n;
        for s in 0..n {
            let a = self.pts[s];
            let b = self.pts[(s + 1) % n];
            let dx = b[0] - a[0];
            let dz = b[1] - a[1];
            let t = clamp(((x - a[0]) * dx + (z - a[1]) * dz) / or1(dx * dx + dz * dz), 0.0, 1.0);
            let ex = a[0] + dx * t - x;
            let ez = a[1] + dz * t - z;
            let d = ex * ex + ez * ez;
            if d < bd * bd {
                bd = d.sqrt();
                bi = s;
                bt = t;
            }
        }
        Near {
            d: bd,
            i: bi,
            t: bt,
            h: self.height_on(bi, bt),
        }
    }

    fn fill_rasters(&mut self) {
        let [bx0, bz0, bx1, bz1] = self.reach_box;
        let [dist, road_height] = Raster::build(bx0, bz0, bx1, bz1, 4.0, |x, z| {
            let q = self.nearest(x, z);
            [q.d, q.h]
        });
        // the lowest stretch of road whose barriers are within a terrain cell (13 m) of a point: the ground there
        // must stay under it, or a triangle of the ground would show through the asphalt
        let [road_floor] = Raster::build(bx0, bz0, bx1, bz1, 4.0, |x, z| {
            let mut lo = f64::INFINITY;
            for s in self.cells_around(x, z, 1) {
                let (d, t) = self.seg(s, x, z);
                if d < max(self.fhalf[s][0], self.fhalf[s][1]) + OUTSIDE + 13.0 {
                    lo = min(lo, self.fh[s] + (self.fh[(s + 1) % self.fn_] - self.fh[s]) * t);
                }
            }
            [if lo == f64::INFINITY { 1e4 } else { lo }]
        });
        // the town's own level: the road's heights spread around it (inverse distance), so blocks between two
        // stretches of road sit on a slope from one to the other
        let [town_level] = Raster::build(bx0, bz0, bx1, bz1, 10.0, |x, z| {
            let mut sw = 0.0;
            let mut sh = 0.0;
            for s in self.cells_around(x, z, 4) {
                if (s as f64) % self.r != 0.0 {
                    continue; // one point in R is plenty here
                }
                let d = hypot(self.fpts[s][0] - x, self.fpts[s][1] - z);
                let w = 1.0 / (d * d + 400.0);
                sw += w;
                sh += w * self.fh[s];
            }
            [if sw > 0.0 { sh / sw } else { 0.0 }]
        });
        self.dist = dist;
        self.road_height = road_height;
        self.road_floor = road_floor;
        self.town_level = town_level;
    }

    /// Distance to the road (the raster stops 420 m beyond the circuit: past it, the distance to its box plus 420).
    pub fn dist(&self, x: f64, z: f64) -> f64 {
        let b = self.reach_box;
        self.dist.get(x, z, || {
            REACH + hypot(max(max(b[0] - x, x - b[2]), 0.0), max(max(b[1] - z, z - b[3]), 0.0))
        })
    }

    pub fn road_height(&self, x: f64, z: f64) -> f64 {
        self.road_height.get(x, z, || 0.0)
    }

    pub fn road_floor(&self, x: f64, z: f64) -> f64 {
        self.road_floor.get(x, z, || 1e4)
    }

    pub fn town_level(&self, x: f64, z: f64) -> f64 {
        self.town_level.get(x, z, || 0.0)
    }

    /// Height of the road between waypoint `i` and the next, at `t`. Far from the road the closest segment can still be
    /// one of the fine line (an index past the waypoints): the JavaScript read an undefined height there, NaN.
    fn height_on(&self, i: usize, t: f64) -> f64 {
        if i >= self.n {
            return f64::NAN;
        }
        self.h[i] + (self.h[(i + 1) % self.n] - self.h[i]) * t
    }

    /// Unit direction of the road at waypoint `i`.
    pub fn tangent(&self, i: usize) -> V2 {
        let a = self.pts[(i + self.n - 1) % self.n];
        let b = self.pts[(i + 1) % self.n];
        let l = hypot(b[0] - a[0], b[1] - a[1]);
        [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
    }

    fn fine_tangent(&self, i: usize) -> V2 {
        let a = self.fpts[(i + self.fn_ - 1) % self.fn_];
        let b = self.fpts[(i + 1) % self.fn_];
        let l = or1(hypot(b[0] - a[0], b[1] - a[1]));
        [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
    }

    /// A waypoint index, wrapped into the lap (negative or past the end).
    pub fn wp(&self, i: f64) -> usize {
        let n = self.n as f64;
        (((i % n) + n) % n) as usize
    }

    /// A point at a distance along the lap (metres from the start line), with the direction there.
    pub fn along(&self, s: f64) -> Along {
        let n = self.n;
        let total = self.lap[n];
        let s = ((s % total) + total) % total;
        let mut i = min((n - 1) as f64, (s / total * n as f64).floor()) as usize;
        while self.lap[i] > s {
            i -= 1;
        }
        while self.lap[i + 1] < s {
            i += 1;
        }
        let t = (s - self.lap[i]) / (self.lap[i + 1] - self.lap[i]);
        let a = self.pts[i];
        let b = self.pts[(i + 1) % n];
        let dx = b[0] - a[0];
        let dz = b[1] - a[1];
        let l = or1(hypot(dx, dz));
        Along {
            p: [a[0] + dx * t, a[1] + dz * t],
            t: [dx / l, dz / l],
        }
    }

    /// Turning direction at a waypoint: > 0 right, < 0 left (seen from the car).
    pub fn turn(&self, i: f64) -> f64 {
        let n = self.n as f64;
        let a = self.tangent(((i - 3.0 + n) % n) as usize);
        let b = self.tangent(((i + 3.0) % n) as usize);
        a[0] * b[1] - a[1] * b[0]
    }

    /// Back of the barrier at waypoint `i` (fractional), on the left (`s` < 0) or right side.
    pub fn barrier(&self, i: f64, s: f64) -> f64 {
        let f = self.fn_ as f64;
        let k = (((crate::js::round(i * self.r) % f) + f) % f) as usize;
        self.fhalf[k][if s < 0.0 { 0 } else { 1 }] + OUTSIDE
    }

    /// A point beside the road: waypoint `i` (fractional), `u` metres to the right of the centreline, `y` above the road.
    pub fn beside(&self, i: f64, u: f64, y: f64) -> V3 {
        let f = self.fn_ as f64;
        let fi = ((i * self.r) % f + f) % f;
        let k = fi.floor();
        let fr = fi - k;
        let k = k as usize;
        let a = self.fpts[k];
        let b = self.fpts[(k + 1) % self.fn_];
        let ta = self.fine_tangent(k);
        let tb = self.fine_tangent((k + 1) % self.fn_);
        let tx = ta[0] + (tb[0] - ta[0]) * fr;
        let tz = ta[1] + (tb[1] - ta[1]) * fr;
        let tl = or1(hypot(tx, tz));
        let h = self.fh[k] + (self.fh[(k + 1) % self.fn_] - self.fh[k]) * fr;
        [
            a[0] + (b[0] - a[0]) * fr - tz / tl * u,
            h + y,
            a[1] + (b[1] - a[1]) * fr + tx / tl * u,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monaco::input::tests::sample;

    fn road() -> Road {
        Road::new(&Data::parse(&sample()).unwrap())
    }

    #[test]
    fn distance_to_a_circle() {
        let r = road();
        // the sample's road is a 16-gon of radius 200 m: its centre is about 195 m from it
        let d = r.dist(0.0, 0.0);
        assert!((d - 195.0).abs() < 6.0, "{d}");
        assert!(r.dist(200.0, 0.0) < 1.0);
        // beyond the raster: still grows with the distance
        assert!(r.dist(5000.0, 0.0) > 4000.0);
    }

    #[test]
    fn nearest_and_along() {
        let r = road();
        let q = r.nearest(200.0, 3.0);
        assert!(q.d < 4.0 && q.i == 0, "{} {}", q.d, q.i);
        let a = r.along(10.0);
        assert!((a.t[0] * a.t[0] + a.t[1] * a.t[1] - 1.0).abs() < 1e-9);
        // the lap wraps
        let b = r.along(r.length + 10.0);
        assert!((a.p[0] - b.p[0]).abs() < 1e-6 && (a.p[1] - b.p[1]).abs() < 1e-6);
    }

    #[test]
    fn beside_is_u_metres_off() {
        let r = road();
        let on = r.beside(0.0, 0.0, 0.0);
        let off = r.beside(0.0, 10.0, 0.0);
        assert!((on[0] - 200.0).abs() < 1e-9);
        let (dx, dz) = (off[0] - on[0], off[2] - on[2]);
        assert!(((dx * dx + dz * dz).sqrt() - 10.0).abs() < 1e-9);
        // the road leaves waypoint 0 towards +z: its sides are on the x axis
        assert!(dx.abs() > 9.0);
    }

    #[test]
    fn barrier_is_half_width_plus_kerb() {
        let r = road();
        assert_eq!(r.barrier(2.0, -1.0), 7.5 + OUTSIDE);
        assert_eq!(r.barrier(2.0, 1.0), 7.5 + OUTSIDE);
    }

    #[test]
    fn wp_wraps() {
        let r = road();
        assert_eq!(r.wp(-1.0), 15);
        assert_eq!(r.wp(16.0), 0);
        assert_eq!(r.wp(17.0), 1);
    }
}
