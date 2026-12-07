//! Settings of the build (the former sources/config.js): the PolyTrack version the patches target, the chunks they transform,
//! the mod's name and version and the servers it talks to.

use std::fs;

use anyhow::{bail, Context, Result};

use crate::paths;

/// The PolyTrack version the base files come from (the code patches target it).
pub const SUPPORTED_VERSION: &str = "0.6.3";
/// The game's editor, loaded on demand (patched for the Riviera environment).
pub const EDITOR_CHUNK: &str = "112.bundle.js";
/// The garage, loaded on demand (patched for the liveries, apex-livery.js).
pub const GARAGE_CHUNK: &str = "604.bundle.js";
/// Shown on the home screen, with the version.
pub const MOD_NAME: &str = "GoofyTrack";
/// The GitHub repository whose releases the app installs and the game checks at launch (apex-update.js).
pub const GITHUB_REPO: &str = "galmichedany7-jpg/goofytrackv1";

const DEFAULT_SERVER_URL: &str = "https://goofytrack.onrender.com/";

/// Our matchmaking server, in place of the PolyTrack one. `GOOFY_SERVER` overrides it, e.g. for a local test.
pub fn server_url() -> String {
    match std::env::var("GOOFY_SERVER") {
        Ok(url) if !url.is_empty() => url,
        _ => DEFAULT_SERVER_URL.to_string(),
    }
}

/// The mod's version, as shown on the home screen and in the menu footer: the `package.json` version
/// without its patch number when that is 0 ("2.30.0" is "2.30"). It is the only place the version is set.
pub fn mod_version() -> Result<String> {
    let file = paths::package_json();
    let text = fs::read_to_string(&file).with_context(|| format!("cannot read {}", file.display()))?;
    let json: serde_json::Value = serde_json::from_str(&text).with_context(|| format!("{} is not valid JSON", file.display()))?;
    match json.get("version").and_then(|v| v.as_str()) {
        Some(version) => Ok(short_version(version)),
        None => bail!("{} has no version", file.display()),
    }
}

/// "2.30.0" -> "2.30"; any other version is kept as it is.
pub fn short_version(version: &str) -> String {
    match version.strip_suffix(".0") {
        Some(short) if short.matches('.').count() == 1 => short.to_string(),
        _ => version.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_patch_number_is_left_out_when_it_is_zero() {
        assert_eq!(short_version("2.30.0"), "2.30");
        assert_eq!(short_version("2.30.1"), "2.30.1");
        assert_eq!(short_version("2.30"), "2.30");
        assert_eq!(short_version("3.0.0"), "3.0");
    }
}
