//! The bits of JavaScript whose output must be reproduced to the last digit: `Number.prototype.toString`,
//! `toFixed`, `JSON.stringify`, `Math.round`, `Math.hypot` (V8's) and the trigonometric functions of `Math`
//! (fdlibm, through the `libm` crate), `Math.pow` (the C library's, as `f64::powf`).
//! (Taken from the goofy-models crate, which solved the same problem for the car models.)

use serde_json::{Map, Value};

/// `Number.prototype.toString()`: the shortest representation that reads back as the same number.
pub fn num(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x == 0.0 {
        return "0".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity".into() } else { "-Infinity".into() };
    }
    if x < 0.0 {
        return format!("-{}", num(-x));
    }
    // `{:e}` gives the shortest significant digits: "d.ddde-x".
    let e = format!("{:e}", x);
    let (mant, exp) = e.split_once('e').expect("format {:e}");
    let exp: i32 = exp.parse().expect("exponent");
    let digits: String = mant.chars().filter(|c| *c != '.').collect();
    let k = digits.len() as i32;
    let n = exp + 1;
    if k <= n && n <= 21 {
        format!("{}{}", digits, "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        format!("{}.{}", &digits[..n as usize], &digits[n as usize..])
    } else if -6 < n && n <= 0 {
        format!("0.{}{}", "0".repeat((-n) as usize), digits)
    } else {
        let e = n - 1;
        let sign = if e < 0 { '-' } else { '+' };
        if k == 1 {
            format!("{}e{}{}", digits, sign, e.abs())
        } else {
            format!("{}.{}e{}{}", &digits[..1], &digits[1..], sign, e.abs())
        }
    }
}

/// `Number.prototype.toFixed(digits)`: rounds the exact value, ties upwards.
pub fn to_fixed(x: f64, digits: usize) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    let neg = x < 0.0;
    let ax = x.abs();
    if ax >= 1e21 {
        return num(x);
    }
    // The exact decimal expansion, with room to judge the rounding.
    let s = format!("{:.*}", digits + 30, ax);
    let (int_part, frac) = s.split_once('.').unwrap_or((&s, ""));
    let mut ds: Vec<u8> = int_part.bytes().chain(frac.bytes().take(digits)).map(|b| b - b'0').collect();
    let next = frac.as_bytes().get(digits).map(|b| b - b'0').unwrap_or(0);
    if next >= 5 {
        let mut i = ds.len();
        loop {
            if i == 0 {
                ds.insert(0, 1);
                break;
            }
            i -= 1;
            if ds[i] == 9 {
                ds[i] = 0;
            } else {
                ds[i] += 1;
                break;
            }
        }
    }
    let int_len = ds.len() - digits;
    let mut out = String::new();
    if neg {
        out.push('-');
    }
    for (i, d) in ds.iter().enumerate() {
        if i == int_len {
            out.push('.');
        }
        out.push((b'0' + d) as char);
    }
    out
}

/// `+x.toFixed(digits)`
pub fn fix(x: f64, digits: usize) -> f64 {
    to_fixed(x, digits).parse().expect("number")
}

/// `Math.round`: to the nearest, ties towards +infinity.
pub fn math_round(x: f64) -> f64 {
    if !x.is_finite() {
        return x;
    }
    let f = x.floor();
    if x - f >= 0.5 {
        f + 1.0
    } else {
        f
    }
}

/// `Math.hypot(...)` as V8 computes it (scaled by the maximum, Kahan sum).
pub fn hypot(v: &[f64]) -> f64 {
    let mut max = 0.0f64;
    let mut nan = false;
    for &x in v {
        if x.is_nan() {
            nan = true;
        } else {
            let a = x.abs();
            if a > max {
                max = a;
            }
        }
    }
    if max == f64::INFINITY {
        return f64::INFINITY;
    }
    if nan {
        return f64::NAN;
    }
    if max == 0.0 {
        return 0.0;
    }
    let mut sum = 0.0f64;
    let mut compensation = 0.0f64;
    for &x in v {
        let n = x.abs() / max;
        let summand = n * n - compensation;
        let preliminary = sum + summand;
        compensation = (preliminary - sum) - summand;
        sum = preliminary;
    }
    sum.sqrt() * max
}

/// `Math.hypot(a, b)`
#[inline]
pub fn hypot2(a: f64, b: f64) -> f64 {
    hypot(&[a, b])
}

#[inline]
pub fn sin(x: f64) -> f64 {
    crate::trig::sin(x)
}
#[inline]
pub fn cos(x: f64) -> f64 {
    crate::trig::cos(x)
}
#[inline]
pub fn tan(x: f64) -> f64 {
    libm::tan(x)
}
#[inline]
pub fn atan2(y: f64, x: f64) -> f64 {
    libm::atan2(y, x)
}
#[inline]
pub fn asin(x: f64) -> f64 {
    libm::asin(x)
}
#[inline]
pub fn acos(x: f64) -> f64 {
    libm::acos(x)
}
#[inline]
pub fn atan(x: f64) -> f64 {
    libm::atan(x)
}
#[inline]
pub fn exp(x: f64) -> f64 {
    libm::exp(x)
}
/// `Math.pow` / `**`: V8 leaves it to the C library's `pow`, as `f64::powf` does.
#[inline]
pub fn pow(x: f64, y: f64) -> f64 {
    x.powf(y)
}

/// `Math.sign`
#[inline]
pub fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}

/// `Math.min(a, b)` for numbers that are not NaN.
#[inline]
pub fn min(a: f64, b: f64) -> f64 {
    if b < a {
        b
    } else {
        a
    }
}
/// `Math.max(a, b)` for numbers that are not NaN.
#[inline]
pub fn max(a: f64, b: f64) -> f64 {
    if b > a {
        b
    } else {
        a
    }
}

/// A JSON number as `JSON.stringify` sees it (NaN and the infinities are `null`).
pub fn n(x: f64) -> Value {
    serde_json::Number::from_f64(x).map(Value::Number).unwrap_or(Value::Null)
}

/// A JSON array of numbers.
pub fn nums(v: &[f64]) -> Value {
    Value::Array(v.iter().map(|&x| n(x)).collect())
}

/// A JSON array of arrays of numbers.
pub fn nums2(v: &[Vec<f64>]) -> Value {
    Value::Array(v.iter().map(|p| nums(p)).collect())
}

pub fn s(x: &str) -> Value {
    Value::String(x.to_string())
}

/// An object from `(key, value)` pairs in order (the keys keep it).
pub fn obj(pairs: Vec<(&str, Value)>) -> Value {
    let mut m = Map::new();
    for (k, v) in pairs {
        m.insert(k.to_string(), v);
    }
    Value::Object(m)
}

/// `JSON.stringify(value)`
pub fn stringify(v: &Value) -> String {
    let mut out = String::new();
    write_value(v, &mut out);
    out
}

fn write_value(v: &Value, out: &mut String) {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(x) => {
            let x = x.as_f64().unwrap_or(f64::NAN);
            if x.is_finite() {
                out.push_str(&num(x));
            } else {
                out.push_str("null");
            }
        }
        Value::String(s) => write_str(s, out),
        Value::Array(a) => {
            out.push('[');
            for (i, e) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_value(e, out);
            }
            out.push(']');
        }
        Value::Object(m) => {
            out.push('{');
            for (i, (k, e)) in m.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_str(k, out);
                out.push(':');
                write_value(e, out);
            }
            out.push('}');
        }
    }
}

fn write_str(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// The number at `v[i]` of a JSON array (or a JSON number).
pub fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        assert_eq!(num(1.0), "1");
        assert_eq!(num(0.1), "0.1");
        assert_eq!(num(-0.0), "0");
        assert_eq!(num(1e21), "1e+21");
        assert_eq!(num(1e-7), "1e-7");
        assert_eq!(num(0.8500000000000001), "0.8500000000000001");
    }

    #[test]
    fn to_fixed_js() {
        assert_eq!(to_fixed(1.97, 3), "1.970");
        assert_eq!(to_fixed(0.03125, 4), "0.0313");
        assert_eq!(to_fixed(-0.33, 3), "-0.330");
        assert_eq!(to_fixed(-0.04, 1), "-0.0");
        assert_eq!(to_fixed(0.0, 4), "0.0000");
    }

    #[test]
    fn stringify_like_node() {
        let v = obj(vec![("a", n(1.5)), ("b", nums(&[0.1, -0.0, f64::NAN])), ("c", s("é\"x"))]);
        assert_eq!(stringify(&v), r#"{"a":1.5,"b":[0.1,0,null],"c":"é\"x"}"#);
    }
}

/// `+string` (the `Number` conversion): blank is 0, anything that is not a number is NaN.
pub fn to_number(text: &str) -> f64 {
    let t = text.trim();
    if t.is_empty() {
        return 0.0;
    }
    match t {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    if t.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | '+' | '-' | 'e' | 'E')) {
        t.parse::<f64>().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

/// `parseFloat(string)`: the number a string starts with (NaN when it does not start with one).
pub fn parse_float(text: &str) -> f64 {
    let t = text.trim_start();
    let b = t.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    let digits_from = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i < b.len() && b[i] == b'.' {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
    }
    if i == digits_from || (i == digits_from + 1 && b[digits_from] == b'.') {
        return f64::NAN;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
            j += 1;
        }
        let exp_from = j;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        if j > exp_from {
            i = j;
        }
    }
    t[..i].parse::<f64>().unwrap_or(f64::NAN)
}

#[cfg(test)]
mod number_tests {
    use super::*;

    #[test]
    fn number_conversions() {
        assert_eq!(to_number("3"), 3.0);
        assert_eq!(to_number(" 2.5 "), 2.5);
        assert_eq!(to_number(""), 0.0);
        assert!(to_number("2;3").is_nan());
        assert_eq!(parse_float("12 m"), 12.0);
        assert_eq!(parse_float("5.5m"), 5.5);
        assert_eq!(parse_float("1e2x"), 100.0);
        assert!(parse_float("high").is_nan());
    }
}
