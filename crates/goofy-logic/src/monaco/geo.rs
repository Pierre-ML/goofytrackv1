//! Land and sea, and the heights of the ground. Port of `geography()` and `relief()` in apex-monaco.js.

use super::input::{Data, Jetty};
use super::maths::{fbm, max, min, ridged, sd_poly, seg_dist, smooth, Raster, V2};
use super::road::Road;

pub struct Geo {
    water: Vec<V2>,
    rock_line: Vec<V2>,
    pub jetties: Vec<Jetty>,
    pub quays: Vec<V2>,
    pub harbour_centre: V2,
    pub rock_height: f64,
    land: Raster,
    rock_sd: Raster,
}

impl Geo {
    pub fn new(road: &Road, data: &Data) -> Geo {
        let b = &road.bounds;
        let (x0, z0, x1, z1) = (b.min_x - 700.0, b.min_z - 700.0, b.max_x + 700.0, b.max_z + 900.0);
        let mut geo = Geo {
            water: data.water.clone(),
            rock_line: data.rock_outline.clone(),
            jetties: data
                .jetties
                .iter()
                .map(|j| Jetty {
                    from: j.from,
                    to: j.to,
                    half: j.half,
                })
                .collect(),
            quays: data.quays.clone(),
            harbour_centre: [0.0, 0.0],
            rock_height: data.rock_height,
            land: Raster::empty(),
            rock_sd: Raster::empty(),
        };
        // > 0 on land, metres from the shore
        let [land] = Raster::build(x0, z0, x1, z1, 6.0, |x, z| [geo.exact(x, z)]);
        let [rock_sd] = Raster::build(x0, z0, x1, z1, 8.0, |x, z| [sd_poly(x, z, &geo.rock_line)]);
        geo.land = land;
        geo.rock_sd = rock_sd;
        let mut hx = 0.0;
        let mut hz = 0.0;
        for q in &geo.quays {
            hx += q[0];
            hz += q[1];
        }
        geo.harbour_centre = [hx / geo.quays.len() as f64, hz / geo.quays.len() as f64];
        geo
    }

    fn jetty_dist(&self, x: f64, z: f64) -> f64 {
        let mut d = f64::INFINITY;
        for j in &self.jetties {
            d = min(d, seg_dist(x, z, j.from, j.to) - j.half);
        }
        d
    }

    /// The shore worked out from the outlines (the raster of it is what everything reads).
    fn exact(&self, x: f64, z: f64) -> f64 {
        max(-sd_poly(x, z, &self.water), -self.jetty_dist(x, z))
    }

    /// Metres from the shore: > 0 on land.
    pub fn land(&self, x: f64, z: f64) -> f64 {
        self.land.get(x, z, || self.exact(x, z))
    }

    /// Signed distance to the Rock's outline: > 0 inside.
    pub fn rock_sd(&self, x: f64, z: f64) -> f64 {
        self.rock_sd.get(x, z, || sd_poly(x, z, &self.rock_line))
    }

    /// The Rock's outline.
    pub fn rock_outline(&self) -> &[V2] {
        &self.rock_line
    }
}

fn terraces(v: f64, step: f64) -> f64 {
    let f = v / step;
    let i = f.floor();
    step * (i + smooth(0.5, 1.0, f - i))
}

/// The height of the ground at a point (the town on the slopes at the road's own heights; hills, mountains, the Rock).
pub fn height(road: &Road, geo: &Geo, x: f64, z: f64) -> f64 {
    let d = road.dist(x, z);
    let shore = geo.land(x, z);
    let base = road.town_level(x, z);
    // the hills start behind the town, away from both the road and the sea
    let up = max(0.0, min(d - 150.0, shore - 160.0));
    let hill = terraces(up * 0.32 + 26.0 * (fbm(x / 160.0, z / 160.0) - 0.5) * smooth(0.0, 120.0, up), 11.0) * smooth(0.0, 60.0, up);
    let mountains =
        smooth(900.0, 3200.0, up) * (260.0 + 480.0 * ridged(x / 1100.0 + 3.0, z / 1100.0)) * (0.75 + 0.5 * fbm(x / 500.0, z / 500.0));
    let mut h = base + hill + mountains;
    let rock = geo.rock_sd(x, z); // the Rock: a plateau with cliffs all round
    if rock > -40.0 {
        h = max(
            h,
            geo.rock_height * smooth(-34.0, 6.0, rock) + (if rock > 6.0 { 3.0 * fbm(x / 40.0, z / 40.0) } else { 0.0 }),
        );
    }
    if d < 30.0 {
        h += (road.road_height(x, z) - 0.25 - h) * (1.0 - smooth(11.0, 30.0, d));
    }
    min(h, road.road_floor(x, z) - 0.5)
}
