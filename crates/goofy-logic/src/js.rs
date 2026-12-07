//! Maths with the exact semantics of JavaScript's `Math` (and `|0`).
//!
//! On wasm32 the transcendental functions are imported from the host (`Math.*` of V8), so they are bit-identical to the
//! JavaScript code; elsewhere (native tests) the standard library stands in.

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "math")]
extern "C" {
    #[link_name = "hypot"]
    fn js_hypot(a: f64, b: f64) -> f64;
    #[link_name = "atan2"]
    fn js_atan2(y: f64, x: f64) -> f64;
    #[link_name = "sin"]
    fn js_sin(x: f64) -> f64;
    #[link_name = "cos"]
    fn js_cos(x: f64) -> f64;
    #[link_name = "exp"]
    fn js_exp(x: f64) -> f64;
    #[link_name = "pow"]
    fn js_pow(a: f64, b: f64) -> f64;
    // Math.hypot itself, called with three and four numbers (V8 does not nest two-number calls)
    #[link_name = "hypot3"]
    fn js_hypot3(a: f64, b: f64, c: f64) -> f64;
    #[link_name = "hypot4"]
    fn js_hypot4(a: f64, b: f64, c: f64, d: f64) -> f64;
}

/// `Math.hypot(a, b, c)` on wasm32 (the host's own); `None` elsewhere, where the caller computes it itself.
pub fn hypot3(a: f64, b: f64, c: f64) -> Option<f64> {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        Some(js_hypot3(a, b, c))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (a, b, c);
        None
    }
}

/// `Math.hypot(a, b, c, d)` on wasm32 (the host's own); `None` elsewhere, where the caller computes it itself.
pub fn hypot4(a: f64, b: f64, c: f64, d: f64) -> Option<f64> {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        Some(js_hypot4(a, b, c, d))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (a, b, c, d);
        None
    }
}

/// `Math.hypot(a, b)`
pub fn hypot(a: f64, b: f64) -> f64 {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        js_hypot(a, b)
    }
    #[cfg(not(target_arch = "wasm32"))]
    a.hypot(b)
}

/// `Math.atan2(y, x)`
pub fn atan2(y: f64, x: f64) -> f64 {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        js_atan2(y, x)
    }
    #[cfg(not(target_arch = "wasm32"))]
    y.atan2(x)
}

/// `Math.sin(x)`
pub fn sin(x: f64) -> f64 {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        js_sin(x)
    }
    #[cfg(not(target_arch = "wasm32"))]
    x.sin()
}

/// `Math.cos(x)`
pub fn cos(x: f64) -> f64 {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        js_cos(x)
    }
    #[cfg(not(target_arch = "wasm32"))]
    x.cos()
}

/// `Math.exp(x)`
pub fn exp(x: f64) -> f64 {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        js_exp(x)
    }
    #[cfg(not(target_arch = "wasm32"))]
    x.exp()
}

/// `Math.pow(a, b)`
pub fn pow(a: f64, b: f64) -> f64 {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        js_pow(a, b)
    }
    #[cfg(not(target_arch = "wasm32"))]
    a.powf(b)
}

/// `Math.max(a, b)`: NaN if either is NaN; `max(-0, +0)` is `+0`.
pub fn max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a == 0.0 && b == 0.0 {
        if a.is_sign_negative() {
            b
        } else {
            a
        }
    } else if a > b {
        a
    } else {
        b
    }
}

/// `Math.min(a, b)`: NaN if either is NaN; `min(-0, +0)` is `-0`.
pub fn min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a == 0.0 && b == 0.0 {
        if a.is_sign_negative() {
            a
        } else {
            b
        }
    } else if a < b {
        a
    } else {
        b
    }
}

/// `Math.round(x)`: rounds half up (towards +infinity); keeps NaN, infinities and the sign of zero.
pub fn round(x: f64) -> f64 {
    if !x.is_finite() || x == 0.0 {
        return x;
    }
    if x.abs() >= 4503599627370496.0 {
        return x; // 2^52: already an integer
    }
    let floor = x.floor();
    let result = if x - floor >= 0.5 { floor + 1.0 } else { floor };
    if result == 0.0 && x < 0.0 {
        -0.0
    } else {
        result
    }
}

/// `Math.sign(x)`
pub fn sign(x: f64) -> f64 {
    if x.is_nan() || x == 0.0 {
        x
    } else if x > 0.0 {
        1.0
    } else {
        -1.0
    }
}

/// ToInt32, as `x | 0` in JavaScript: NaN and infinities give 0, otherwise truncation then modulo 2^32.
pub fn to_int32(x: f64) -> i32 {
    if !x.is_finite() {
        return 0;
    }
    let t = x.trunc();
    let m = t % 4294967296.0; // exact, sign of t
    (if m < 0.0 { m + 4294967296.0 } else { m }) as u32 as i32
}

/// A zeroed array of `len` f64 that JavaScript fills and reads (the memory is leaked until `free_f64`).
#[no_mangle]
pub extern "C" fn alloc_f64(len: usize) -> *mut f64 {
    let mut v = vec![0.0f64; len];
    v.shrink_to_fit();
    let ptr = v.as_mut_ptr();
    std::mem::forget(v);
    ptr
}

/// Frees what `alloc_f64(len)` returned.
#[no_mangle]
pub extern "C" fn free_f64(ptr: *mut f64, len: usize) {
    if !ptr.is_null() {
        drop(unsafe { Vec::from_raw_parts(ptr, len, len) });
    }
}

/// A zeroed array of `len` i32 (see `alloc_f64`).
#[no_mangle]
pub extern "C" fn alloc_i32(len: usize) -> *mut i32 {
    let mut v = vec![0i32; len];
    v.shrink_to_fit();
    let ptr = v.as_mut_ptr();
    std::mem::forget(v);
    ptr
}

/// Frees what `alloc_i32(len)` returned.
#[no_mangle]
pub extern "C" fn free_i32(ptr: *mut i32, len: usize) {
    if !ptr.is_null() {
        drop(unsafe { Vec::from_raw_parts(ptr, len, len) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn max_min() {
        assert!(max(f64::NAN, 1.0).is_nan() && max(1.0, f64::NAN).is_nan());
        assert!(min(f64::NAN, 1.0).is_nan() && min(1.0, f64::NAN).is_nan());
        assert!(max(-0.0, 0.0).is_sign_positive() && max(0.0, -0.0).is_sign_positive());
        assert!(min(-0.0, 0.0).is_sign_negative() && min(0.0, -0.0).is_sign_negative());
        assert_eq!(max(1.0, 2.0), 2.0);
        assert_eq!(min(1.0, 2.0), 1.0);
        assert_eq!(max(f64::NEG_INFINITY, -1.0), -1.0);
    }

    #[test]
    fn round_like_math_round() {
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(-2.5), -2.0);
        assert_eq!(round(1.5), 2.0);
        assert_eq!(round(-1.5), -1.0);
        assert!(round(-0.5).is_sign_negative() && round(-0.5) == 0.0);
        assert!(round(-0.2).is_sign_negative());
        assert_eq!(round(0.49999999999999994), 0.0);
        assert!(round(0.49999999999999994).is_sign_positive());
        assert!(round(-0.0).is_sign_negative());
        assert!(round(0.0).is_sign_positive());
        assert!(round(f64::NAN).is_nan());
        assert_eq!(round(f64::INFINITY), f64::INFINITY);
        assert_eq!(round(f64::NEG_INFINITY), f64::NEG_INFINITY);
        assert_eq!(round(4503599627370497.0), 4503599627370497.0);
        assert_eq!(round(-4503599627370495.5), -4503599627370495.0);
    }

    #[test]
    fn sign_like_math_sign() {
        assert!(sign(f64::NAN).is_nan());
        assert!(sign(-0.0).is_sign_negative() && sign(-0.0) == 0.0);
        assert!(sign(0.0).is_sign_positive());
        assert_eq!(sign(-5.0), -1.0);
        assert_eq!(sign(5.0), 1.0);
        assert_eq!(sign(f64::NEG_INFINITY), -1.0);
    }

    #[test]
    fn to_int32_like_or_zero() {
        assert_eq!(to_int32(f64::NAN), 0);
        assert_eq!(to_int32(f64::INFINITY), 0);
        assert_eq!(to_int32(f64::NEG_INFINITY), 0);
        assert_eq!(to_int32(3.9), 3);
        assert_eq!(to_int32(-3.9), -3);
        assert_eq!(to_int32(2147483648.0), -2147483648);
        assert_eq!(to_int32(4294967296.0), 0);
        assert_eq!(to_int32(4294967297.0), 1);
        assert_eq!(to_int32(-2147483649.0), 2147483647);
        assert_eq!(to_int32(-1.0), -1);
        assert_eq!(to_int32(1e20), 1661992960);
        assert_eq!(to_int32(-0.0), 0);
    }

    #[test]
    fn alloc_roundtrip() {
        let p = alloc_f64(4);
        unsafe { assert_eq!(*p.add(3), 0.0) };
        free_f64(p, 4);
        let q = alloc_i32(3);
        free_i32(q, 3);
    }
}
