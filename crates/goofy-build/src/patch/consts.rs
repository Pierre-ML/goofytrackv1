//! The pieces of minified code and the data the patches share (ported from the former sources/patch_bundle.js, top).

use std::collections::BTreeMap;

use serde_json::{Number, Value};

use crate::js;

pub const HOOK: &str = "window.ApexRoom&&window.ApexRoom.";
pub const START: &str = r#"(0,R.gn)(this,ra,"f").getStartTransform();"#;
/// `START` without its semicolon.
pub const START_TRIMMED: &str = r#"(0,R.gn)(this,ra,"f").getStartTransform()"#;
pub const MENU_OPEN: &str = r#"(0,R.gn)(this,fs,"f").isEnabled"#;
pub const DIALOG_OPEN: &str = r#"(0,R.gn)(this,ta,"m",bs).call(this)"#;
pub const LOCKED: &str = "(window.ApexRoom&&window.ApexRoom.locked())";
pub const LIVERY: &str = "window.ApexLivery";
/// The game's language is French (the menu's "Remerciements" screen).
pub const FRENCH: &str = r#"String(window.apexLanguage||navigator.language||"").toLowerCase().startsWith("fr")"#;
/// The Riviera plain, 0x60693a (apex-scenery.js recognises the environment by it).
pub const RIVIERA_GROUND: &str = "6318394";

/// The menu's "Remerciements" screen, in place of the game's "Terms & Privacy":
/// `[name, French role, English role, icon]`, as JSON.
pub const CREDITS_JSON: &str = r#"[["Julio","Créateur & Développeur","Creator & Developer","helmet"],["Shyn","Créateur & Développeur","Creator & Developer","helmet"],["Teknah","Compositeur","Composer","music_on"],["Wakuri","UX/UI Designer","UX/UI Designer","paint"]]"#;

/// The mod's car patterns (build_patterns.js), numbered 16 on after the game's: never reorder them, a car
/// saved with one keeps its number (apex-rarity.js names them in this order).
pub const MOD_PATTERNS: [&str; 29] = [
    "monaco",
    "bignumber",
    "diagonal",
    "wingtips",
    "dotted",
    "camo",
    "lightning",
    "flames",
    "tiger",
    "barcode",
    "carbon",
    "spa",
    "strasbourg",
    "dijon",
    "montbeliard",
    "coaster",
    "killer_loop",
    "goofy",
    "champion",
    "mp4_7a",
    "r26",
    "dash",
    "checkered",
    "circuit",
    "wave",
    "stars",
    "holo",
    "lava",
    "calibra",
];

/// The mod's wings (build_car.js draws Wing0.., apex-rarity.js names them in this order).
pub const WING_COUNT: &str = "15";
/// The mod's bodies (build_car.js: the car's own Body, then Body1..).
pub const BODY_COUNT: &str = "5";
/// The mod's rims and exhausts, after the game's 12 and 8 (Wheel12.., Exhaust8..).
pub const MOD_RIMS: usize = 10;
pub const MOD_EXHAUSTS: usize = 7;

/// The road coupés wear their wings as build_car.js fits them onto them (the rear one up on the boot lid, the brake
/// light their tail lights): by body, the letter after WingN, the Laguna's (Body3) WingNL, the Calibra's (Body4) WingNC.
pub const ROAD_WING_LETTERS_JSON: &str = r#"["L","C"]"#;
const ROAD_WINGS_JSON: &str = r#"{"3":"L","4":"C"}"#;

/// The wing of a body: `body` is the code that reads the body's number.
pub fn wing_set(body: &str) -> String {
    format!("({ROAD_WINGS_JSON}[{body}]??\"\")")
}

/// The rims whose tyres are lettered: on the side the game mirrors, turned round instead (build_car.js).
pub const TURNED_RIMS_JSON: &str = "[12,13,18]";

/// The engine's sound by body (build_car.js), in audio/ (goofy-assets engine-sound); the others have the game's.
pub const ENGINE_SOUNDS: [(u32, &str); 4] = [(1, "engine_mp4_7a"), (2, "engine_r26"), (3, "engine_laguna"), (4, "engine_calibra")];
pub const ENGINE_SOUNDS_JSON: &str = r#"{"1":"engine_mp4_7a","2":"engine_r26","3":"engine_laguna","4":"engine_calibra"}"#;

/// The lettering of the tyres (build_car.js, TireText), from the rims' colour: on dark rims gold, or white on the
/// R26's (Wheel13); black on light ones.
pub fn lettering(hex: &str, rims: &str) -> String {
    format!("((({hex}>>16&255)*.299+({hex}>>8&255)*.587+(255&{hex})*.114)<150?13=={rims}?15263976:15776808:1118481)")
}

/// The icons' patterns (apex-rarity.js): real cars' liveries, which keep their own colours. The car style gives
/// them in place of the primary and secondary colours (those picked stay for the other patterns), and their wings
/// take the pattern. `[primary, secondary]` by pattern, then the colours of its two inks when they are not black and
/// gold (build_patterns.js: blue and black there).
/// (dash, the Laguna GT Monaco GP's, is not an icon but keeps its colours as they do: the pearl white of the real car;
/// calibra, the Calibra's, the Ceramic Blue of Coyotte's)
const ICONS: [(&str, &[u32]); 4] = [
    ("mp4_7a", &[0xf3f3ef, 0xf2361e]),
    ("r26", &[0x1677cc, 0xf7c600, 0x0e1c48, 0xf2f4f7]),
    ("dash", &[0xefefea, 0xefefea]),
    ("calibra", &[0x14093b, 0x14093b]),
];

/// The number of an icon's pattern: 16 on, in the order of `MOD_PATTERNS`.
fn pattern_number(name: &str) -> usize {
    16 + MOD_PATTERNS
        .iter()
        .position(|pattern| *pattern == name)
        .expect("every icon is a pattern of the mod")
}

/// `{ pattern: [primary, secondary] }` as JSON (the keys in numeric order, as JavaScript writes them).
pub fn icon_colours() -> String {
    let by_pattern: BTreeMap<usize, Value> = ICONS
        .iter()
        .map(|(name, colours)| (pattern_number(name), Value::from(colours[..2].to_vec())))
        .collect();
    object_json(by_pattern)
}

/// The inks of the icons that have their own, as the shader takes them (linear, as three.js turns the picked colours).
pub fn icon_inks() -> String {
    let by_pattern: BTreeMap<usize, Value> = ICONS
        .iter()
        .filter(|(_, colours)| colours.len() > 2)
        .map(|(name, colours)| {
            (
                pattern_number(name),
                Value::Array(colours[2..].iter().map(|hex| linear(*hex)).collect()),
            )
        })
        .collect();
    object_json(by_pattern)
}

/// The default inks: black and gold.
pub const INKS: &str = "[[0.012,0.012,0.012],[0.85,0.55,0.02]]";

fn object_json(by_pattern: BTreeMap<usize, Value>) -> String {
    js::stringify(&Value::Object(
        by_pattern.into_iter().map(|(number, value)| (number.to_string(), value)).collect(),
    ))
}

/// A colour as the shader takes it: each channel linear, to 4 decimals.
fn linear(hex: u32) -> Value {
    let channel = |c: u32| {
        let c = f64::from(c & 255) / 255.0;
        let linear = if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
        Value::Number(Number::from_f64(js::to_fixed_number(linear, 4)).expect("a finite number"))
    };
    Value::Array(vec![channel(hex >> 16), channel(hex >> 8), channel(hex)])
}

pub const INK_UNIFORMS: &str = r"uniform vec3 carInkA;\nuniform vec3 carInkB;\n";

/// The paint, from the pattern's picture (build_patterns.js): green is the secondary colour, red the primary, and
/// two inks no picker changes, blue and none of the three: black and gold, unless the icon has its own (carInkA and
/// carInkB, from ICONS; every other pattern is red and green only). `source` scales the pattern (the wings may leave it out).
pub fn shade(source: &str) -> String {
    format!(
        "vec4 apxPattern = texture(carColorPattern, vUv);\\nfloat colorSource = apxPattern.g{source};\\n\
         vec3 apxColor = carColorSecondary * colorSource + diffuse * (1.0 - colorSource);\\n\
         apxColor = mix(apxColor, carInkA, apxPattern.b{source});\\n\
         apxColor = mix(apxColor, carInkB, clamp(1.0 - apxPattern.r - apxPattern.g - apxPattern.b, 0.0, 1.0){source});\\n\
         vec4 diffuseColor = vec4( apxColor, opacity );"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icons_keep_their_colours() {
        assert_eq!(
            icon_colours(),
            r#"{"35":[15987695,15873566],"36":[1472460,16238080],"37":[15724522,15724522],"44":[1313083,1313083]}"#
        );
    }

    #[test]
    fn the_icons_with_their_own_inks_are_written_in_linear_colours() {
        assert_eq!(icon_inks(), r#"{"36":[[0.0044,0.0116,0.0648],[0.8879,0.9047,0.9301]]}"#);
    }

    #[test]
    fn the_pattern_is_shaded_like_the_game_expects() {
        let shader = shade(" * carWingPattern");
        assert!(
            shader.starts_with(r"vec4 apxPattern = texture(carColorPattern, vUv);\nfloat colorSource = apxPattern.g * carWingPattern;\n")
        );
        assert!(shader.ends_with("vec4 diffuseColor = vec4( apxColor, opacity );"));
    }

    #[test]
    fn the_wings_of_the_road_coupes_have_a_letter() {
        assert_eq!(wing_set("e.body"), r#"({"3":"L","4":"C"}[e.body]??"")"#);
        assert_eq!(
            lettering("h", "r"),
            "(((h>>16&255)*.299+(h>>8&255)*.587+(255&h)*.114)<150?13==r?15263976:15776808:1118481)"
        );
    }
}
