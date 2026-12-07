//! Fenêtre principale : création (launcher Astro puis jeu), navigation autorisée, liens externes
//! autorisés et suivi du plein écran (événement `fullscreen-change`).
//!
//! - `commands` : commandes Tauri (quitter, plein écran, liens externes, arguments).

pub mod commands;

use std::sync::atomic::{AtomicBool, Ordering};

use tauri::webview::Color;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, Window, WindowEvent};

static FULLSCREEN: AtomicBool = AtomicBool::new(false);

pub(crate) fn main_window(app: &AppHandle) -> Result<WebviewWindow, String> {
    app.get_webview_window("main").ok_or_else(|| "window not found".to_string())
}

/// Liens que le jeu et le launcher peuvent ouvrir dans le navigateur.
pub(crate) fn is_external_allowed(url: &str) -> bool {
    url.starts_with("https://www.kodub.com/")
        || url == "https://opengameart.org/content/sci-fi-theme-1"
        || url.starts_with("https://github.com/galmichedany7-jpg/goofytrackv1")
}

/// Only the app's own pages (the launcher, the game, reloads): never another site.
fn is_app_origin(url: &tauri::Url) -> bool {
    matches!(
        (url.scheme(), url.host_str(), url.port()),
        ("tauri", Some("localhost"), None) | ("http" | "https", Some("tauri.localhost"), None)
    ) || (cfg!(debug_assertions) && matches!((url.scheme(), url.host_str(), url.port()), ("http", Some("localhost"), Some(4321))))
}

/// Seconde instance lancée : on ramène la première fenêtre.
pub fn restore_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        if win.is_minimized().unwrap_or(false) {
            let _ = win.unminimize();
        }
        let _ = win.show();
        let _ = win.set_focus();
    }
}

/// Émet `fullscreen-change` quand l'état plein écran de la fenêtre principale change.
pub fn on_window_event(window: &Window, event: &WindowEvent) {
    if window.label() != "main" {
        return;
    }
    if let WindowEvent::Resized(_) = event {
        let now = window.is_fullscreen().unwrap_or(false);
        if FULLSCREEN.swap(now, Ordering::SeqCst) != now {
            let _ = window.emit("fullscreen-change", now);
        }
    }
}

/// Crée la fenêtre principale (plein écran, script d'init du shim Electron).
pub fn create(app: &AppHandle, init_script: String) -> tauri::Result<()> {
    let builder = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("/".into()))
        .title("GoofyTrack")
        .inner_size(1024.0, 800.0)
        .min_inner_size(320.0, 200.0)
        .fullscreen(true)
        .background_color(Color(7, 8, 11, 255))
        .initialization_script(init_script)
        .on_navigation(is_app_origin);
    // WebView2 caps the frame rate at the screen's: lift it (the game has its own "FPS limit" setting).
    // Setting the arguments replaces wry's defaults, so its --disable-features list is repeated.
    #[cfg(windows)]
    let builder = builder.additional_browser_args(
        "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --disable-gpu-vsync --disable-frame-rate-limit",
    );
    let window = builder.build()?;
    FULLSCREEN.store(window.is_fullscreen().unwrap_or(true), Ordering::SeqCst);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn external_urls() {
        assert!(is_external_allowed("https://www.kodub.com/polytrack"));
        assert!(is_external_allowed("https://opengameart.org/content/sci-fi-theme-1"));
        assert!(is_external_allowed("https://github.com/galmichedany7-jpg/goofytrackv1/releases"));
        assert!(!is_external_allowed("https://opengameart.org/content/other"));
        assert!(!is_external_allowed("https://evil.com/https://www.kodub.com/"));
        assert!(!is_external_allowed("http://www.kodub.com/"));
    }

    #[test]
    fn app_origins() {
        let ok = |s: &str| is_app_origin(&s.parse().unwrap());
        assert!(ok("tauri://localhost/"));
        assert!(ok("http://tauri.localhost/?update=1"));
        assert!(ok("https://tauri.localhost/game/index.html"));
        assert!(!ok("https://www.kodub.com/"));
        assert!(!ok("http://localhost:9999/"));
        assert!(!ok("file:///etc/passwd"));
    }
}
