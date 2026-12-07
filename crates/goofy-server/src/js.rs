// What the JS server did implicitly, done explicitly: JSON.stringify, String(), Number(), truthiness, trim, the
// UTF-16 lengths and slices, Date. The game must not see any difference, so the answers are written the JS way.
use serde_json::{Map, Number, Value};
use std::time::{SystemTime, UNIX_EPOCH};

// ---------------------------------------------------------------- JSON.stringify
pub fn stringify(v: &Value) -> String {
    let mut out = String::new();
    write_value(&mut out, v);
    out
}

fn write_value(out: &mut String, v: &Value) {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => out.push_str(&number_text(n)),
        Value::String(s) => write_str(out, s),
        Value::Array(list) => {
            out.push('[');
            for (i, x) in list.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_value(out, x);
            }
            out.push(']');
        }
        Value::Object(map) => {
            out.push('{');
            for (i, (k, x)) in map.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_str(out, k);
                out.push(':');
                write_value(out, x);
            }
            out.push('}');
        }
    }
}

const SAFE: f64 = 9007199254740991.0;

fn number_text(n: &Number) -> String {
    if let Some(i) = n.as_i64() {
        if (i as f64).abs() <= SAFE {
            return i.to_string();
        }
    } else if let Some(u) = n.as_u64()
        && (u as f64) <= SAFE {
            return u.to_string();
        }
    fmt_number(n.as_f64().unwrap_or(f64::NAN))
}

// Number.prototype.toString(): plain digits from 1e-6 to 1e21, the exponent form outside
pub fn fmt_number(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity".into() } else { "-Infinity".into() };
    }
    if x == 0.0 {
        return "0".into();
    }
    let a = x.abs();
    if a >= 1e21 || a < 1e-6 {
        let s = format!("{x:e}");
        match s.split_once('e') {
            Some((m, e)) if !e.starts_with('-') => format!("{m}e+{e}"),
            _ => s,
        }
    } else {
        format!("{x}")
    }
}

fn write_str(out: &mut String, s: &str) {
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

// JSON.parse: null when it does not parse
pub fn parse(text: &str) -> Option<Value> {
    serde_json::from_str(text).ok()
}

// ---------------------------------------------------------------- numbers as values
// a JS number as JSON: integers without ".0", NaN and the infinities as null (JSON.stringify)
pub fn num(x: f64) -> Value {
    if x.is_finite() && x.fract() == 0.0 && x.abs() < 9.2e18 {
        Value::from(if x == 0.0 { 0 } else { x as i64 })
    } else {
        Number::from_f64(x).map(Value::Number).unwrap_or(Value::Null)
    }
}

pub fn is_integer(x: f64) -> bool {
    x.is_finite() && x.fract() == 0.0
}
pub fn is_safe_integer(x: f64) -> bool {
    is_integer(x) && x.abs() <= SAFE
}
// Number.isInteger / isSafeInteger on a value: only numbers count
pub fn int_value(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| is_integer(*x))
}
pub fn safe_int_value(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| is_safe_integer(*x))
}

// Math.round: halves up
pub fn round(x: f64) -> f64 {
    let r = x.round();
    if (r - x).abs() == 0.5 { (x + 0.5).floor() } else { r }
}

// ---------------------------------------------------------------- coercions
pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

// String(v)
pub fn to_string(v: Option<&Value>) -> String {
    match v {
        None => "undefined".into(),
        Some(Value::Null) => "null".into(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Number(n)) => number_text(n),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(list)) => list
            .iter()
            .map(|x| if x.is_null() { String::new() } else { to_string(Some(x)) })
            .collect::<Vec<_>>()
            .join(","),
        Some(Value::Object(_)) => "[object Object]".into(),
    }
}

// String(v || '')
pub fn string_or_empty(v: Option<&Value>) -> String {
    if truthy(v) { to_string(v) } else { String::new() }
}

// Number(v); a missing value is undefined (NaN)
pub fn to_number(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => str_to_number(s),
        Some(Value::Array(_)) => str_to_number(&to_string(v)),
        Some(Value::Object(_)) => f64::NAN,
    }
}

// Number(param) for a query or form parameter: a missing one is null (0)
pub fn param_number(p: Option<&str>) -> f64 {
    p.map_or(0.0, str_to_number)
}

pub fn str_to_number(s: &str) -> f64 {
    let t = trim(s);
    if t.is_empty() {
        return 0.0;
    }
    match t {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    let radix = |digits: &str, r: u32| -> f64 {
        if digits.is_empty() || !digits.chars().all(|c| c.is_digit(r)) {
            return f64::NAN;
        }
        digits.chars().fold(0.0, |n, c| n * f64::from(r) + f64::from(c.to_digit(r).unwrap()))
    };
    let lower = t.get(..2).map(str::to_ascii_lowercase);
    match lower.as_deref() {
        Some("0x") => return radix(&t[2..], 16),
        Some("0o") => return radix(&t[2..], 8),
        Some("0b") => return radix(&t[2..], 2),
        _ => {}
    }
    let b = t.as_bytes();
    let mut i = usize::from(matches!(b[0], b'+' | b'-'));
    let (mut int_digits, mut frac_digits) = (0, 0);
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
        int_digits += 1;
    }
    if i < b.len() && b[i] == b'.' {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
            frac_digits += 1;
        }
    }
    if int_digits + frac_digits == 0 {
        return f64::NAN;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        i += 1;
        if i < b.len() && matches!(b[i], b'+' | b'-') {
            i += 1;
        }
        let start = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == start {
            return f64::NAN;
        }
    }
    if i != b.len() {
        return f64::NAN;
    }
    t.parse::<f64>().unwrap_or(f64::NAN)
}

// parseInt(p, 10); a missing parameter is "null" (NaN)
pub fn parse_int(p: Option<&str>) -> f64 {
    let Some(s) = p else { return f64::NAN };
    let t = trim_start(s);
    let (neg, digits) = match t.as_bytes().first() {
        Some(b'-') => (true, &t[1..]),
        Some(b'+') => (false, &t[1..]),
        _ => (false, t),
    };
    let n: String = digits.chars().take_while(char::is_ascii_digit).collect();
    if n.is_empty() {
        return f64::NAN;
    }
    let x = n.parse::<f64>().unwrap_or(f64::NAN);
    if neg { -x } else { x }
}

// ---------------------------------------------------------------- strings
fn js_space(c: char) -> bool {
    matches!(c, '\u{9}'..='\u{d}' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}'
        | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}
pub fn trim(s: &str) -> &str {
    s.trim_matches(js_space)
}
pub fn trim_start(s: &str) -> &str {
    s.trim_start_matches(js_space)
}
// .length: UTF-16 code units
pub fn len(s: &str) -> usize {
    s.chars().map(char::len_utf16).sum()
}
// .slice(0, n), in UTF-16 code units (a pair cut in two is left out: Rust has no lone surrogates)
pub fn slice(s: &str, n: usize) -> String {
    let mut used = 0;
    let mut out = String::new();
    for c in s.chars() {
        used += c.len_utf16();
        if used > n {
            break;
        }
        out.push(c);
    }
    out
}

// ---------------------------------------------------------------- values
pub fn get<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(key),
        _ => None,
    }
}
pub fn get_mut<'a>(v: &'a mut Value, key: &str) -> Option<&'a mut Value> {
    match v {
        Value::Object(m) => m.get_mut(key),
        _ => None,
    }
}
// a ?? null
pub fn present(v: Option<&Value>) -> Option<&Value> {
    v.filter(|x| !x.is_null())
}
pub fn str_of(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str)
}
pub fn f64_of(v: Option<&Value>) -> f64 {
    v.and_then(Value::as_f64).unwrap_or(f64::NAN)
}
// (v || 0) for a number field
pub fn num_or_zero(v: Option<&Value>) -> f64 {
    if truthy(v) { to_number(v) } else { 0.0 }
}
// the object behind a value, made one if it is not
pub fn obj(v: &mut Value) -> &mut Map<String, Value> {
    if !v.is_object() {
        *v = Value::Object(Map::new());
    }
    match v {
        Value::Object(m) => m,
        _ => unreachable!(),
    }
}
// a ??= f()
pub fn nullish_assign(m: &mut Map<String, Value>, key: &str, f: impl FnOnce() -> Value) {
    if m.get(key).is_none_or(Value::is_null) {
        m.insert(key.to_string(), f());
    }
}
// the array behind a field, made one if it is not
pub fn arr<'a>(m: &'a mut Map<String, Value>, key: &str) -> &'a mut Vec<Value> {
    let v = m.entry(key.to_string()).or_insert_with(|| Value::Array(vec![]));
    if !v.is_array() {
        *v = Value::Array(vec![]);
    }
    v.as_array_mut().unwrap()
}
// list.includes(x) for numbers and strings (===)
pub fn includes(list: Option<&Value>, x: &Value) -> bool {
    list.and_then(Value::as_array).is_some_and(|l| l.iter().any(|y| strict_eq(y, x)))
}
pub fn strict_eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::String(x), Value::String(y)) => x == y,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Null, Value::Null) => true,
        _ => false,
    }
}
// building objects in order, leaving out the undefined values
pub struct Obj(pub Map<String, Value>);
impl Obj {
    pub fn new() -> Self {
        Obj(Map::new())
    }
    pub fn set(mut self, k: &str, v: impl Into<Value>) -> Self {
        self.0.insert(k.to_string(), v.into());
        self
    }
    pub fn opt(mut self, k: &str, v: Option<Value>) -> Self {
        if let Some(v) = v {
            self.0.insert(k.to_string(), v);
        }
        self
    }
    // ...spread
    pub fn spread(mut self, v: &Value) -> Self {
        if let Value::Object(m) = v {
            for (k, x) in m {
                self.0.insert(k.clone(), x.clone());
            }
        }
        self
    }
    pub fn done(self) -> Value {
        Value::Object(self.0)
    }
}
impl Default for Obj {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------- Date
pub fn now() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64)
}

fn civil(days: i64) -> (i64, i64, i64) {
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d)
}
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}
// new Date(ms).toISOString()
pub fn iso(ms: f64) -> String {
    let ms = ms.floor() as i64;
    let days = ms.div_euclid(86_400_000);
    let rest = ms.rem_euclid(86_400_000);
    let (y, m, d) = civil(days);
    let year = if (0..=9999).contains(&y) { format!("{y:04}") } else if y < 0 { format!("-{:06}", -y) } else { format!("+{y:06}") };
    format!("{year}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{:03}Z", rest / 3_600_000, rest / 60_000 % 60, rest / 1000 % 60, rest % 1000)
}
// Date.UTC(y, m (0-based), d)
pub fn utc(y: i64, m0: i64, d: i64) -> f64 {
    (days_from_civil(y, m0 + 1, d) * 86_400_000) as f64
}
// Date.parse for the ISO forms this server ever wrote ('YYYY-MM-DD', 'YYYY-MM-DDTHH:MM:SS.sssZ'); NaN otherwise
pub fn parse_date(s: &str) -> f64 {
    let b = s.as_bytes();
    let n = |from: usize, len: usize| -> Option<i64> {
        let part = s.get(from..from + len)?;
        part.bytes().all(|c| c.is_ascii_digit()).then(|| part.parse().ok())?
    };
    let date = (|| {
        if b.len() < 10 || b[4] != b'-' || b[7] != b'-' {
            return None;
        }
        let (y, m, d) = (n(0, 4)?, n(5, 2)?, n(8, 2)?);
        if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
            return None;
        }
        let mut ms = days_from_civil(y, m, d) * 86_400_000;
        if b.len() == 10 {
            return Some(ms);
        }
        if b[10] != b'T' || b.len() < 16 || b[13] != b':' {
            return None;
        }
        ms += n(11, 2)? * 3_600_000 + n(14, 2)? * 60_000;
        let mut i = 16;
        if b.get(i) == Some(&b':') {
            ms += n(17, 2)? * 1000;
            i = 19;
            if b.get(i) == Some(&b'.') {
                let digits = b[i + 1..].iter().take_while(|c| c.is_ascii_digit()).count();
                if digits == 0 {
                    return None;
                }
                let frac = &s[i + 1..i + 1 + digits];
                ms += format!("{:0<3}", &frac[..digits.min(3)]).parse::<i64>().ok()?;
                i += 1 + digits;
            }
        }
        (s.get(i..) == Some("Z")).then_some(ms)
    })();
    date.map_or(f64::NAN, |ms| ms as f64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn stringify_like_js() {
        assert_eq!(stringify(&json!({"a": 1.0, "b": [0.1, 1e21, 1e-7, -0.0], "c": "x\"\n\u{1}"})), r#"{"a":1,"b":[0.1,1e+21,1e-7,0],"c":"x\"\n\u0001"}"#);
        assert_eq!(stringify(&json!(8e15)), "8000000000000000");
        assert_eq!(fmt_number(574.8), "574.8");
    }

    #[test]
    fn numbers_like_js() {
        assert_eq!(str_to_number(" 12 "), 12.0);
        assert_eq!(str_to_number(""), 0.0);
        assert_eq!(str_to_number("0x10"), 16.0);
        assert!(str_to_number("12px").is_nan());
        assert!(str_to_number("inf").is_nan());
        assert_eq!(parse_int(Some("12px")), 12.0);
        assert!(parse_int(None).is_nan());
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(-2.5), -2.0);
    }

    #[test]
    fn dates_like_js() {
        assert_eq!(iso(utc(2026, 9, 19)), "2026-10-19T00:00:00.000Z");
        assert_eq!(parse_date("2026-12-05"), utc(2026, 11, 5));
        assert_eq!(parse_date("2026-12-05T01:02:03.004Z"), utc(2026, 11, 5) + 3_723_004.0);
        assert!(parse_date("nope").is_nan());
    }

    #[test]
    fn strings_like_js() {
        assert_eq!(trim("\u{feff} a \u{3000}"), "a");
        assert_eq!(len("a😀"), 3);
        assert_eq!(slice("ab😀c", 3), "ab");
    }
}
