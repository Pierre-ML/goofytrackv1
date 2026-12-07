//! Les petites briques de JavaScript dont la sortie doit être reproduite à l'identique :
//! `Number.prototype.toString`, `toFixed`, `Math.round`, `Math.hypot` (celui de V8) et les fonctions
//! trigonométriques de `Math` (fdlibm, via le crate `libm`) et `Math.pow` (celui de la bibliothèque C).

/// `Number.prototype.toString()` : la plus courte représentation qui revient au même nombre.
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
    // `{:e}` donne les chiffres significatifs les plus courts : « d.ddde-x ».
    let e = format!("{:e}", x);
    let (mant, exp) = e.split_once('e').expect("format {:e}");
    let exp: i32 = exp.parse().expect("exposant");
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

/// `Number.prototype.toFixed(digits)` : arrondi de la valeur exacte, les égalités vers le haut.
pub fn to_fixed(x: f64, digits: usize) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    let neg = x < 0.0;
    let ax = x.abs();
    if ax >= 1e21 {
        return num(x);
    }
    // Développement décimal exact, avec de la marge pour juger l'arrondi.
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

/// `+x.toFixed(3)`
pub fn fix3(x: f64) -> f64 {
    to_fixed(x, 3).parse().expect("nombre")
}

/// `Math.round` : au plus proche, les égalités vers +∞.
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

/// `Math.hypot(...)` tel que V8 le calcule (mise à l'échelle par le maximum, somme de Kahan).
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

#[inline]
pub fn sin(x: f64) -> f64 {
    libm::sin(x)
}
#[inline]
pub fn cos(x: f64) -> f64 {
    libm::cos(x)
}
#[inline]
pub fn atan2(y: f64, x: f64) -> f64 {
    libm::atan2(y, x)
}
/// `Math.pow` : V8 s'en remet à la fonction `pow` de la bibliothèque C de la plateforme, comme `f64::powf` de Rust.
/// (Le `pow` de fdlibm que fournit `libm` donne un dernier bit différent dans ~6 % des cas, d'où des écarts de
/// l'ordre de 1e-16 dans les résidus d'annulation du GLB ; sin, cos et atan2 de `libm` reproduisent V8 exactement.)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nombres() {
        assert_eq!(num(1.0), "1");
        assert_eq!(num(0.1), "0.1");
        assert_eq!(num(-0.0), "0");
        assert_eq!(num(1e21), "1e+21");
        assert_eq!(num(1e-7), "1e-7");
        assert_eq!(num(123456789012345680000.0), "123456789012345680000");
        assert_eq!(num(0.000001), "0.000001");
        assert_eq!(num(1.5e-7), "1.5e-7");
        assert_eq!(num(0.8500000000000001), "0.8500000000000001");
    }

    #[test]
    fn to_fixed_js() {
        assert_eq!(to_fixed(1.97, 3), "1.970");
        assert_eq!(to_fixed(0.03125, 4), "0.0313");
        assert_eq!(to_fixed(-0.33, 3), "-0.330");
        assert_eq!(to_fixed(9.9996, 3), "10.000");
        assert_eq!(to_fixed(0.0, 4), "0.0000");
    }
}
