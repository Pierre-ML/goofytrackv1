//! What stands on the foothills: where to put it, pine forests, boulders.

use std::f64::consts::PI;

use super::field::Landscape;
use super::mesh::{Mesh, V3};
use super::noise::{fbm, Random};
use super::palette::Rgb;
use crate::js;

/// Tries `count` times (at most 12 per prop wanted) to find a place on the foothills: never closer to the track than the
/// edge of the plain around it, on dry, gentle, grassy ground below 80 m. `add(x, y, z, rnd)` makes a prop there (y a
/// little under the ground, so it does not hover).
pub fn place(land: &Landscape, rnd: &mut Random, count: usize, mut add: impl FnMut(f64, f64, f64, &mut Random)) {
    let radius = land.original.radius;
    let (mut n, mut tries) = (0, 0);
    while n < count && tries < count * 12 {
        tries += 1;
        let angle = rnd.next() * 2.0 * PI;
        let rho = radius - 95.0 + js::pow(rnd.next(), 1.3) * 560.0;
        let x = js::cos(angle) * rho;
        let z = js::sin(angle) * rho;
        let y = land.height(angle, rho);
        if y > 80.0 || (land.height(angle, rho + 7.0) - y).abs() > 5.5 || fbm(x / 95.0 + 3.0, z / 95.0 + 8.0) < 0.46 {
            continue;
        }
        add(x, y - 0.3, z, rnd);
        n += 1;
    }
}

/// A pine: a square trunk and three tiers of foliage.
pub fn pine(mesh: &mut Mesh, foliage: &[Rgb; 3], trunk: Rgb, (x, y, z): (f64, f64, f64), rnd: &mut Random) {
    let s = 0.8 + rnd.next() * 0.75;
    let turn = rnd.next() * PI;
    let shade = 0.88 + rnd.next() * 0.24;
    // the corners of a regular polygon of `sides`, `radius` wide and `up` high (both scaled by `s`)
    let ring = |radius: f64, up: f64, sides: usize| -> Vec<V3> {
        (0..sides)
            .map(|i| {
                let a = turn + i as f64 / sides as f64 * 2.0 * PI;
                [x + js::cos(a) * radius * s, y + up * s, z + js::sin(a) * radius * s]
            })
            .collect()
    };
    let bottom = ring(0.45, 0.0, 4);
    let top = ring(0.45, 2.4, 4);
    for i in 0..4 {
        let k = (i + 1) % 4;
        mesh.tri(bottom[i], top[i], top[k], trunk, shade);
        mesh.tri(bottom[i], top[k], bottom[k], trunk, shade);
    }
    for (tier, [rad, from, to]) in [[3.0, 2.0, 6.2], [2.3, 4.7, 8.8], [1.5, 7.3, 11.2]].into_iter().enumerate() {
        let rim = ring(rad, from, 6);
        let tip = [x, y + to * s, z];
        for i in 0..6 {
            mesh.tri(rim[i], tip, rim[(i + 1) % 6], foliage[tier], shade * (0.9 + 0.2 * (i % 2) as f64));
        }
    }
}

/// A boulder: a squashed four-sided stone.
pub fn boulder(mesh: &mut Mesh, color: Rgb, (x, y, z): (f64, f64, f64), rnd: &mut Random) {
    let sx = 2.0 + rnd.next() * 5.0;
    let sy = 1.2 + rnd.next() * 3.5;
    let sz = 2.0 + rnd.next() * 5.0;
    let turn = rnd.next() * PI;
    let pt = |a: f64, up: f64, k: f64| [x + js::cos(turn + a) * sx * k, y + up * sy, z + js::sin(turn + a) * sz * k];
    let mut rim = [[0.0; 3]; 4];
    for (i, corner) in rim.iter_mut().enumerate() {
        let a = i as f64 * PI / 2.0 + rnd.next() * 0.5;
        let up = 0.25 + rnd.next() * 0.3;
        let k = 0.8 + rnd.next() * 0.4;
        *corner = pt(a, up, k);
    }
    let top = pt(0.0, 1.0, 0.0);
    let bottom = pt(0.0, -0.4, 0.0);
    for i in 0..4 {
        mesh.tri(rim[i], top, rim[(i + 1) % 4], color, 0.85 + rnd.next() * 0.3);
        mesh.tri(rim[i], rim[(i + 1) % 4], bottom, color, 0.7);
    }
}
