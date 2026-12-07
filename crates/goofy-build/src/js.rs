//! What the build borrows from JavaScript, so that its text output is the same as the one of the Node build:
//! numbers as `Number.prototype.toString` writes them, `JSON.stringify`, `encodeURIComponent`, `Math.round`.

use serde_json::Value;

/// A number as JavaScript writes it in a string (`String(x)`): `1` and not `1.0`, `1e-7`, `0` for `-0`.
pub fn number(x: f64) -> String {
    ryu_js::Buffer::new().format(x).to_string()
}

/// `JSON.stringify(string)`: quoted, with the escapes JavaScript uses.
pub fn json_str(s: &str) -> String {
    serde_json::to_string(s).expect("a string is always JSON")
}

/// `JSON.stringify(value)`, numbers written as JavaScript does and the keys in the order they have in the value.
pub fn stringify(value: &Value) -> String {
    let mut out = String::new();
    write_value(value, None, 0, &mut out);
    out
}

/// `JSON.stringify(value, null, indent)`, for an indent of 1 to 10 spaces.
pub fn stringify_indent(value: &Value, indent: usize) -> String {
    let mut out = String::new();
    write_value(value, Some(indent), 0, &mut out);
    out
}

fn write_value(value: &Value, indent: Option<usize>, depth: usize, out: &mut String) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => {
            let x = n.as_f64().unwrap_or(f64::NAN);
            // JSON.stringify writes the numbers that are not finite as null
            out.push_str(&if x.is_finite() { number(x) } else { "null".to_string() });
        }
        Value::String(s) => out.push_str(&json_str(s)),
        Value::Array(items) => {
            if items.is_empty() {
                out.push_str("[]");
                return;
            }
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                newline(indent, depth + 1, out);
                write_value(item, indent, depth + 1, out);
            }
            newline(indent, depth, out);
            out.push(']');
        }
        Value::Object(map) => {
            if map.is_empty() {
                out.push_str("{}");
                return;
            }
            out.push('{');
            for (i, (key, item)) in map.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                newline(indent, depth + 1, out);
                out.push_str(&json_str(key));
                out.push(':');
                if indent.is_some() {
                    out.push(' ');
                }
                write_value(item, indent, depth + 1, out);
            }
            newline(indent, depth, out);
            out.push('}');
        }
    }
}

fn newline(indent: Option<usize>, depth: usize, out: &mut String) {
    if let Some(n) = indent {
        out.push('\n');
        out.push_str(&" ".repeat(n * depth));
    }
}

/// `encodeURIComponent(s)`.
pub fn encode_uri_component(s: &str) -> String {
    let mut out = String::new();
    for byte in s.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// `Math.round(x)`: halves go up (towards +infinity), also for the negative numbers.
pub fn round(x: f64) -> f64 {
    if !x.is_finite() {
        return x;
    }
    let floor = x.floor();
    if x - floor >= 0.5 {
        floor + 1.0
    } else {
        floor
    }
}

/// `x.toFixed(digits)` for a small positive number, as a number again (`+x.toFixed(digits)`).
pub fn to_fixed_number(x: f64, digits: usize) -> f64 {
    format!("{x:.digits$}").parse().unwrap_or(f64::NAN)
}

/// The truth of a value in a JavaScript condition (`if (data.hidden)`).
pub fn truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// What a JavaScript regular expression's `\s` matches (and what `trim` removes).
pub fn is_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}'
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn numbers_are_written_like_javascript() {
        assert_eq!(number(1.0), "1");
        assert_eq!(number(-0.0), "0");
        assert_eq!(number(0.1 + 0.2), "0.30000000000000004");
        assert_eq!(number(0.35), "0.35");
        assert_eq!(number(1e21), "1e+21");
        assert_eq!(number(1e-7), "1e-7");
        assert_eq!(number(123456789012345680000.0), "123456789012345680000");
        assert_eq!(number(-2.5), "-2.5");
        assert_eq!(number(5e-324), "5e-324");
    }

    #[test]
    fn json_is_stringified_like_javascript() {
        let value: Value = serde_json::from_str(r#"{"b":[1,2.0,3.50],"a":{"x":1e3,"s":"é\n\"\u0001"},"e":[],"n":null}"#).unwrap();
        assert_eq!(
            stringify(&value),
            r#"{"b":[1,2,3.5],"a":{"x":1000,"s":"é\n\"\u0001"},"e":[],"n":null}"#
        );
        assert_eq!(stringify_indent(&json!(["a", "b"]), 1), "[\n \"a\",\n \"b\"\n]");
        assert_eq!(stringify_indent(&json!({"k": [1]}), 2), "{\n  \"k\": [\n    1\n  ]\n}");
        assert_eq!(stringify_indent(&json!([]), 1), "[]");
    }

    #[test]
    fn uri_components_are_encoded() {
        assert_eq!(encode_uri_component("2.30-1b51d210"), "2.30-1b51d210");
        assert_eq!(encode_uri_component("a b/é"), "a%20b%2F%C3%A9");
    }

    #[test]
    fn rounding_follows_math_round() {
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(-2.5), -2.0);
        assert_eq!(round(0.49999999999999994), 0.0);
        assert_eq!(number(round(-0.2) / 10.0), "0");
    }

    #[test]
    fn javascript_truth() {
        assert!(truthy(Some(&json!(true))));
        assert!(!truthy(Some(&json!(0))));
        assert!(!truthy(None));
        assert!(truthy(Some(&json!({}))));
    }
}
