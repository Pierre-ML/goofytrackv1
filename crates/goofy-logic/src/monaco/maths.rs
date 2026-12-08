//! Small maths shared by the Monaco scenery: the noise, the easing, the colour helpers. Every formula keeps the order
//! of operations of `apex-monaco.js` (the results must be bit for bit the same as the JavaScript's).

use crate::js;

pub use crate::js::{atan2, cos, max, min, round, sign, sin};

pub type V2 = [f64; 2];
pub type V3 = [f64; 3];
/// A colour: three components, display sRGB until `Builder` turns it into linear RGB.
pub type Col = [f64; 3];

/// JavaScript's `x || fallback` for a number: `fallback` when `x` is 0, -0, NaN (or missing, packed as NaN).
pub fn or(x: f64, fallback: f64) -> f64 {
    if x == 0.0 || x.is_nan() {
        fallback
    } else {
        x
    }
}

/// `Math.hypot(a, b, c)`: the host's own on wasm32, a plain square root elsewhere (native tests only).
pub fn hypot3(a: f64, b: f64, c: f64) -> f64 {
    match js::hypot3(a, b, c) {
        Some(h) => h,
        None => (a * a + b * b + c * c).sqrt(),
    }
}

/// `Math.hypot(a, b)`
pub fn hypot(a: f64, b: f64) -> f64 {
    js::hypot(a, b)
}

/// `Math.hypot(...) || 1`: a zero length (or NaN) counts as 1.
pub fn or1(x: f64) -> f64 {
    or(x, 1.0)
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

pub fn ridged(x: f64, y: f64) -> f64 {
    let n = 1.0 - (2.0 * fbm(x, y) - 1.0).abs();
    n * n
}

pub fn clamp(v: f64, a: f64, b: f64) -> f64 {
    max(a, min(b, v))
}

pub fn smooth(a: f64, b: f64, v: f64) -> f64 {
    let t = clamp((v - a) / (b - a), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn shade(c: Col, k: f64) -> Col {
    [c[0] * k, c[1] * k, c[2] * k]
}

pub fn lerp3(a: V3, b: V3, t: f64) -> V3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

/// The generator of `apex-monaco.js` (mulberry32): the same seed always gives the same sequence.
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Rng {
        Rng(seed)
    }

    /// The next number in [0, 1).
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6D2B79F5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4294967296.0
    }
}

// ------------------------------------------------------------------ polygons

/// Is the point inside the polygon? (even-odd rule)
pub fn in_poly(x: f64, z: f64, poly: &[V2]) -> bool {
    let mut c = false;
    let mut j = poly.len().wrapping_sub(1);
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[j];
        if (a[1] > z) != (b[1] > z) && x < (b[0] - a[0]) * (z - a[1]) / (b[1] - a[1]) + a[0] {
            c = !c;
        }
        j = i;
    }
    c
}

/// Squared distance from the point to the segment ab.
pub fn seg_dist2(x: f64, z: f64, a: V2, b: V2) -> f64 {
    let dx = b[0] - a[0];
    let dz = b[1] - a[1];
    let t = clamp(((x - a[0]) * dx + (z - a[1]) * dz) / or1(dx * dx + dz * dz), 0.0, 1.0);
    let ex = a[0] + dx * t - x;
    let ez = a[1] + dz * t - z;
    ex * ex + ez * ez
}

pub fn seg_dist(x: f64, z: f64, a: V2, b: V2) -> f64 {
    seg_dist2(x, z, a, b).sqrt()
}

pub fn poly_dist(x: f64, z: f64, poly: &[V2]) -> f64 {
    let mut d = f64::INFINITY;
    for i in 0..poly.len() {
        d = min(d, seg_dist2(x, z, poly[i], poly[(i + 1) % poly.len()]));
    }
    d.sqrt()
}

/// Signed distance to the polygon: > 0 inside.
pub fn sd_poly(x: f64, z: f64, poly: &[V2]) -> f64 {
    (if in_poly(x, z, poly) { 1.0 } else { -1.0 }) * poly_dist(x, z, poly)
}

/// A raster of a function over a box, read back with bilinear interpolation (the values are kept as f32, like the
/// JavaScript's Float32Array); the caller supplies what lies beyond the box.
pub struct Raster {
    x0: f64,
    z0: f64,
    step: f64,
    cols: usize,
    rows: usize,
    data: Vec<f32>,
}

impl Raster {
    /// A raster with nothing in it (a placeholder, until the real one is filled).
    pub fn empty() -> Raster {
        Raster {
            x0: 0.0,
            z0: 0.0,
            step: 1.0,
            cols: 0,
            rows: 0,
            data: Vec::new(),
        }
    }

    /// Fills `N` rasters at once (one evaluation of `f` per point); they cover the same box.
    pub fn build<const N: usize>(x0: f64, z0: f64, x1: f64, z1: f64, step: f64, mut f: impl FnMut(f64, f64) -> [f64; N]) -> [Raster; N] {
        let cols = ((x1 - x0) / step).ceil() as usize + 1;
        let rows = ((z1 - z0) / step).ceil() as usize + 1;
        let mut data: Vec<Vec<f32>> = (0..N).map(|_| vec![0.0f32; cols * rows]).collect();
        for i in 0..cols {
            for j in 0..rows {
                let v = f(x0 + i as f64 * step, z0 + j as f64 * step);
                for (k, d) in data.iter_mut().enumerate() {
                    d[i * rows + j] = v[k] as f32;
                }
            }
        }
        let mut it = data.into_iter();
        std::array::from_fn(|_| Raster {
            x0,
            z0,
            step,
            cols,
            rows,
            data: it.next().unwrap_or_default(),
        })
    }

    /// The value at a point, bilinear; `outside` is called for the points beyond the box.
    pub fn get(&self, x: f64, z: f64, outside: impl FnOnce() -> f64) -> f64 {
        let u = (x - self.x0) / self.step;
        let v = (z - self.z0) / self.step;
        if u < 0.0 || v < 0.0 || u >= (self.cols - 1) as f64 || v >= (self.rows - 1) as f64 {
            return outside();
        }
        let i = u.floor();
        let j = v.floor();
        let fu = u - i;
        let fv = v - j;
        let (i, j) = (i as usize, j as usize);
        let a = f64::from(self.data[i * self.rows + j]);
        let b = f64::from(self.data[(i + 1) * self.rows + j]);
        let c = f64::from(self.data[i * self.rows + j + 1]);
        let d = f64::from(self.data[(i + 1) * self.rows + j + 1]);
        (a * (1.0 - fu) + b * fu) * (1.0 - fv) + (c * (1.0 - fu) + d * fu) * fv
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rng_is_mulberry32() {
        // the first values of the sequence for the seed of Monaco (computed with the JavaScript generator)
        let mut r = Rng::new(1929);
        let a = r.next();
        let b = r.next();
        assert!((0.0..1.0).contains(&a) && (0.0..1.0).contains(&b) && a != b);
        let mut again = Rng::new(1929);
        assert_eq!(again.next(), a);
        assert_eq!(again.next(), b);
    }

    #[test]
    fn rng_known_values() {
        // mulberry32 with seed 0: first output 0.26642920868471265
        let mut r = Rng::new(0);
        assert!((r.next() - 0.266_429_208_684_712_65).abs() < 1e-15);
    }

    #[test]
    fn or_like_js() {
        assert_eq!(or(0.0, 7.5), 7.5);
        assert_eq!(or(f64::NAN, 7.5), 7.5);
        assert_eq!(or(-0.0, 7.5), 7.5);
        assert_eq!(or(3.0, 7.5), 3.0);
    }

    #[test]
    fn smooth_and_clamp() {
        assert_eq!(smooth(0.0, 10.0, -5.0), 0.0);
        assert_eq!(smooth(0.0, 10.0, 15.0), 1.0);
        assert_eq!(smooth(0.0, 10.0, 5.0), 0.5);
        assert_eq!(clamp(3.0, 0.0, 1.0), 1.0);
    }

    #[test]
    fn polygons() {
        let square: Vec<V2> = vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        assert!(in_poly(5.0, 5.0, &square));
        assert!(!in_poly(15.0, 5.0, &square));
        assert_eq!(poly_dist(5.0, 5.0, &square), 5.0);
        assert_eq!(sd_poly(5.0, 2.0, &square), 2.0);
        assert_eq!(sd_poly(-3.0, 5.0, &square), -3.0);
    }

    #[test]
    fn raster_interpolates() {
        let [r] = Raster::build(0.0, 0.0, 10.0, 10.0, 2.0, |x, z| [x + 10.0 * z]);
        assert_eq!(r.get(3.0, 5.0, || -1.0), 53.0);
        assert_eq!(r.get(-1.0, 5.0, || -1.0), -1.0);
        assert_eq!(r.get(10.0, 5.0, || -2.0), -2.0);
    }
}
