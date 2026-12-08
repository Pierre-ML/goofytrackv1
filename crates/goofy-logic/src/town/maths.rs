//! Small maths of apex-town.js: the seeded generator, the hash and value noise, clamp, smoothstep, shade and the
//! sRGB to linear conversion. All of them keep the order of operations of the JavaScript.

use crate::js;

pub type Col = [f64; 3];
pub type V3 = [f64; 3];
pub type P2 = [f64; 2];

/// The generator of apex-town.js (mulberry32): the same sequence as the JavaScript one for the same seed.
pub struct Rng(u32);

impl Rng {
    /// `random(seed)`: the seed goes through `>>> 0`.
    pub fn new(seed: f64) -> Rng {
        Rng(js::to_int32(seed) as u32)
    }

    /// The next number, in [0, 1).
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6D2B79F5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        ((t ^ (t >> 14)) as f64) / 4294967296.0
    }
}

pub fn hash2(x: f64, y: f64) -> f64 {
    let s = js::sin(x * 127.1 + y * 311.7) * 43758.5453123;
    s - s.floor()
}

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

pub fn fbm(x: f64, y: f64) -> f64 {
    noise(x, y) * 0.55 + noise(x * 2.1 + 5.2, y * 2.1 + 1.3) * 0.30 + noise(x * 4.3 + 9.1, y * 4.3 + 7.7) * 0.15
}

/// `Math.max(a, Math.min(b, v))`
pub fn clamp(v: f64, a: f64, b: f64) -> f64 {
    js::max(a, js::min(b, v))
}

pub fn smooth(a: f64, b: f64, v: f64) -> f64 {
    let t = clamp((v - a) / (b - a), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn shade(c: Col, k: f64) -> Col {
    [c[0] * k, c[1] * k, c[2] * k]
}

/// Display sRGB to the linear RGB of the vertices (`Math.pow(c, 2.2)`).
pub fn lin(c: Col) -> Col {
    [js::pow(c[0], 2.2), js::pow(c[1], 2.2), js::pow(c[2], 2.2)]
}

/// JavaScript's `a || b` on a number: `b` where `a` is 0 or NaN.
pub fn or(a: f64, b: f64) -> f64 {
    if a == 0.0 || a.is_nan() {
        b
    } else {
        a
    }
}

/// An index into a list from a number in [0, 1) (and, should the number reach 1, the last one).
pub fn pick_index(v: f64, len: usize) -> usize {
    let i = (v.floor() as i64).max(0) as usize;
    i.min(len.saturating_sub(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rng_is_mulberry32() {
        // the first numbers of random(seed), computed with the JavaScript of the old apex-town.js
        let mut r = Rng::new(1397.0);
        assert_eq!([r.next(), r.next(), r.next(), r.next()], [0.5245800518896431, 0.004622164648026228, 0.8894767807796597, 0.003688602242618799]);
        let mut r = Rng::new(1922.0);
        assert_eq!([r.next(), r.next(), r.next(), r.next()], [0.6296881281305104, 0.7497393551748246, 0.5465337734203786, 0.22108542500063777]);
        let mut r = Rng::new(0.0);
        assert_eq!([r.next(), r.next()], [0.26642920868471265, 0.0003297457005828619]);
    }

    #[test]
    fn hash_and_noise() {
        // sin comes from the platform here, not from V8: a few ulps are allowed
        assert!((hash2(12.5, -33.25) - 0.5757833766510885).abs() < 1e-6);
        assert!((hash2(1000.3, 2000.7) - 0.37563911242978065).abs() < 1e-6);
        assert!((0.0..1.0).contains(&noise(3.3, -7.1)));
        assert!((0.0..1.0).contains(&fbm(-120.5, 88.25)));
    }

    #[test]
    fn clamp_smooth() {
        assert_eq!(clamp(5.0, 0.0, 1.0), 1.0);
        assert_eq!(clamp(-5.0, 0.0, 1.0), 0.0);
        assert_eq!(smooth(0.0, 10.0, 5.0), 0.5);
        assert_eq!(smooth(0.0, 10.0, -1.0), 0.0);
        assert_eq!(smooth(0.0, 10.0, 11.0), 1.0);
    }

    #[test]
    fn or_like_js() {
        assert_eq!(or(0.0, 3.0), 3.0);
        assert_eq!(or(f64::NAN, 3.0), 3.0);
        assert_eq!(or(2.0, 3.0), 2.0);
    }
}
