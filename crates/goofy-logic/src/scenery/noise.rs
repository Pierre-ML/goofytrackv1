//! Small maths of the scenery: value noise, the seeded generator and the colour curve. Same operations, in the same
//! order, as the JavaScript they replace.

use crate::js;

/// A pseudo-random value in [0, 1) from two numbers (the same hash as the shaders').
pub fn hash2(x: f64, y: f64) -> f64 {
    let s = js::sin(x * 127.1 + y * 311.7) * 43758.5453123;
    s - s.floor()
}

/// Smooth value noise in [0, 1].
pub fn noise(x: f64, y: f64) -> f64 {
    let xi = x.floor();
    let yi = y.floor();
    let xf = x - xi;
    let yf = y - yi;
    let u = xf * xf * (3.0 - 2.0 * xf);
    let v = yf * yf * (3.0 - 2.0 * yf);
    let a = hash2(xi, yi);
    let b = hash2(xi + 1.0, yi);
    let c = hash2(xi, yi + 1.0);
    let d = hash2(xi + 1.0, yi + 1.0);
    a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v
}

/// Three octaves of noise.
pub fn fbm(x: f64, y: f64) -> f64 {
    noise(x, y) * 0.55 + noise(x * 2.1 + 5.2, y * 2.1 + 1.3) * 0.30 + noise(x * 4.3 + 9.1, y * 4.3 + 7.7) * 0.15
}

/// Ridged noise: sharp crests where the fbm crosses one half.
pub fn ridged(x: f64, y: f64) -> f64 {
    let n = 1.0 - (2.0 * fbm(x, y) - 1.0).abs();
    n * n
}

/// Catmull-Rom spline through `p1` (t = 0) and `p2` (t = 1).
pub fn catmull(p0: f64, p1: f64, p2: f64, p3: f64, t: f64) -> f64 {
    0.5 * ((2.0 * p1) + (-p0 + p2) * t + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t * t + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t * t * t)
}

/// A display (sRGB) channel to its linear value.
pub fn to_linear(c: f64) -> f64 {
    js::pow(c, 2.2)
}

/// Small deterministic generator (mulberry32): the same track always gets the same forest.
pub struct Random {
    a: u32,
}

impl Random {
    /// `seed` is a JavaScript number, taken as `seed >>> 0`.
    pub fn new(seed: f64) -> Self {
        Random { a: js::to_int32(seed) as u32 }
    }

    /// The next value, in [0, 1).
    pub fn next(&mut self) -> f64 {
        self.a = self.a.wrapping_add(0x6D2B_79F5);
        let mut t = self.a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4294967296.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn random_matches_javascript() {
        // values given by the JavaScript generator (apex-scenery.js before the port) for these seeds
        let mut r = Random::new(12345.0);
        assert_eq!(r.next(), 0.9797282677609473);
        assert_eq!(r.next(), 0.3067522644996643);
        assert_eq!(r.next(), 0.484205421525985);
        let mut r = Random::new(-1.0); // 4294967295 after `>>> 0`
        assert_eq!(r.next(), 0.8964226141106337);
    }

    #[test]
    fn random_is_deterministic_and_in_range() {
        let (mut a, mut b) = (Random::new(7919.0 * 100.0 + 432.0), Random::new(7919.0 * 100.0 + 432.0));
        for _ in 0..1000 {
            let v = a.next();
            assert_eq!(v, b.next());
            assert!((0.0..1.0).contains(&v));
        }
    }

    #[test]
    fn noise_stays_in_range() {
        for i in 0..400 {
            let (x, y) = (f64::from(i) * 0.731 - 90.0, f64::from(i) * 1.37 + 3.0);
            assert!((0.0..=1.0).contains(&noise(x, y)));
            assert!((0.0..=1.0).contains(&fbm(x, y)));
            assert!((0.0..=1.0).contains(&ridged(x, y)));
            assert!((0.0..1.0).contains(&hash2(x, y)));
        }
    }

    #[test]
    fn noise_is_continuous_across_cells() {
        let e = 1e-9;
        assert!((noise(2.0 - e, 3.5) - noise(2.0 + e, 3.5)).abs() < 1e-6);
    }

    #[test]
    fn catmull_passes_through_its_points() {
        assert_eq!(catmull(1.0, 2.0, 5.0, 3.0, 0.0), 2.0);
        assert_eq!(catmull(1.0, 2.0, 5.0, 3.0, 1.0), 5.0);
    }

    #[test]
    fn linear_of_the_ends() {
        assert_eq!(to_linear(0.0), 0.0);
        assert_eq!(to_linear(1.0), 1.0);
    }
}
