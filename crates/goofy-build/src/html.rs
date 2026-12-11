//! The game's `index.html`: the game's own page with the mod's scripts, theme and splash card added.

use anyhow::{bail, Result};

use crate::config::MOD_NAME;
use crate::js;

/// The mod's scripts, loaded before the game in this order (the game calls into them from the hooks of the
/// patches). The logic (wasm) is first, then the account: it watches the storage from the start.
pub const MOD_SCRIPTS: [&str; 30] = [
    "apex-logic.js",
    "apex-frame.js",
    "apex-account.js",
    "apex-gfx.js",
    "apex-timer.js",
    "apex-hud.js",
    "apex-records.js",
    "apex-monaco.js",
    "apex-town.js",
    "apex-scenery.js",
    "apex-collide.js",
    "apex-show.js",
    "apex-spectate.js",
    "apex-endurance.js",
    "apex-room.js",
    "apex-tournament.js",
    "apex-lobby.js",
    "apex-notes.js",
    "apex-update.js",
    "apex-rarity.js",
    "apex-livery.js",
    "apex-gearbox.js",
    "apex-rankings.js",
    "apex-economy.js",
    "apex-music.js",
    "apex-home.js",
    "apex-screens.js",
    "apex-editor.js",
    "apex-gamepad.js",
    "apex-moteur.js",
];

const MAIN_SCRIPT: &str = r#"<script defer="defer" src="main.bundle.js">"#;

const FONTS_AND_THEME: &str = r#"<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin/><link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Barlow:wght@400;500;600;700;800&family=Barlow+Condensed:wght@500;600;700;800&display=swap"/><link rel="stylesheet" href="apex-theme.css"/></head>"#;

/// The page: `original` is the game's index.html, `splash` the file of the GoofyGames card (its leading comment is dropped).
pub fn build(original: &str, server_url: &str, splash: &str) -> Result<String> {
    if !original.contains(MAIN_SCRIPT) || !original.contains("<head>") || !original.contains("</head>") {
        bail!("index.html does not look like the supported game version");
    }
    // wake the GoofyTrack server as the game starts: a free host can take ~30 s to come out of sleep
    let wake = format!(
        "<script>fetch({}).catch(()=>{{}})</script>",
        js::json_str(&format!("{server_url}health"))
    );
    let scripts: String = MOD_SCRIPTS
        .iter()
        .map(|file| format!(r#"<script defer="defer" src="{file}"></script>"#))
        .collect();
    // <title>: the window's name
    let html = original
        .replacen("<head>", &format!("<head><title>{MOD_NAME}</title>"), 1)
        .replacen(MAIN_SCRIPT, &format!("{wake}{scripts}{MAIN_SCRIPT}"), 1)
        .replacen("</head>", FONTS_AND_THEME, 1);
    // the GoofyGames card, the page's first paint (apex-splash.html)
    if !html.contains("<body>") {
        bail!("index.html has no <body>");
    }
    Ok(html.replacen("<body>", &format!("<body>{}", without_leading_comment(splash)), 1))
}

/// The splash file without the comment that opens it (and the blanks after it).
fn without_leading_comment(splash: &str) -> &str {
    match splash
        .strip_prefix("<!--")
        .and_then(|rest| rest.find("-->").map(|end| &rest[end + 3..]))
    {
        Some(rest) => rest.trim_start_matches(js::is_space),
        None => splash,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r#"<!doctype html><html><head><meta charset="utf-8"><script defer="defer" src="main.bundle.js"></script></head><body><div id="ui"></div></body></html>"#;

    #[test]
    fn the_page_gets_the_mod_in_it() {
        let html = build(PAGE, "http://localhost:8080/", "<!-- note -->\n  <div id=\"splash\"></div>").unwrap();
        assert!(html.starts_with("<!doctype html><html><head><title>GoofyTrack</title><meta"));
        assert!(html.contains(
            r#"<script>fetch("http://localhost:8080/health").catch(()=>{})</script><script defer="defer" src="apex-logic.js"></script><script defer="defer" src="apex-frame.js"></script><script defer="defer" src="apex-account.js"></script>"#
        ));
        assert!(html.contains(r#"<script defer="defer" src="apex-moteur.js"></script><script defer="defer" src="main.bundle.js">"#));
        assert!(html.contains(r#"<link rel="stylesheet" href="apex-theme.css"/></head><body><div id="splash"></div><div id="ui">"#));
    }

    #[test]
    fn another_game_version_is_refused() {
        assert!(build("<html><head></head><body></body></html>", "x/", "").is_err());
    }

    #[test]
    fn only_a_leading_comment_is_dropped() {
        assert_eq!(without_leading_comment("<!-- a -->\n<p></p><!-- b -->"), "<p></p><!-- b -->");
        assert_eq!(without_leading_comment("<p></p>"), "<p></p>");
    }
}
