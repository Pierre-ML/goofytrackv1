// GoofyTrack desktop app (Tauri 2): one window with the launcher (Astro) and the game, one instance, full screen
// (F11 or Alt+Enter), links to kodub.com opened in the browser. Replaces the Electron main.js / preload.js: shim.js
// gives the game its window.electron.
mod migrate;

use std::sync::atomic::{AtomicBool, Ordering};
use tauri::webview::Color;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_opener::OpenerExt;

static FULLSCREEN: AtomicBool = AtomicBool::new(false);

fn main_window(app: &AppHandle) -> Result<tauri::WebviewWindow, String> {
    app.get_webview_window("main").ok_or_else(|| "window not found".to_string())
}

#[tauri::command]
fn quit(app: AppHandle) {
    app.exit(0);
}

#[tauri::command]
fn log_message(text: String) {
    println!("{text}");
}

#[tauri::command]
fn set_fullscreen(app: AppHandle, on: bool) -> Result<(), String> {
    main_window(&app)?.set_fullscreen(on).map_err(|e| e.to_string())
}

#[tauri::command]
fn is_fullscreen(app: AppHandle) -> bool {
    main_window(&app).and_then(|w| w.is_fullscreen().map_err(|e| e.to_string())).unwrap_or(false)
}

fn is_external_allowed(url: &str) -> bool {
    url.starts_with("https://www.kodub.com/")
        || url == "https://opengameart.org/content/sci-fi-theme-1"
        || url.starts_with("https://github.com/galmichedany7-jpg/goofytrackv1")
}

#[tauri::command]
fn open_external(app: AppHandle, url: String) -> Result<(), String> {
    if !is_external_allowed(&url) {
        return Err(format!("URL not allowed: {url}"));
    }
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}

#[tauri::command]
fn app_args() -> Vec<String> {
    std::env::args().collect()
}

#[tauri::command]
fn mark_storage_migrated(app: AppHandle) -> Result<(), String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    migrate::write_marker(&dir).map_err(|e| e.to_string())
}

/// Only the app's own pages (the launcher, the game, reloads): never another site.
fn is_app_origin(url: &tauri::Url) -> bool {
    match (url.scheme(), url.host_str(), url.port()) {
        ("tauri", Some("localhost"), None) => true,
        ("http" | "https", Some("tauri.localhost"), None) => true,
        ("http", Some("localhost"), Some(4321)) => cfg!(debug_assertions),
        _ => false,
    }
}

fn restore_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        if win.is_minimized().unwrap_or(false) {
            let _ = win.unminimize();
        }
        let _ = win.show();
        let _ = win.set_focus();
    }
}

fn init_script(app: &AppHandle) -> String {
    let args = serde_json::to_string(&std::env::args().collect::<Vec<_>>()).unwrap_or_else(|_| "[]".into());
    let saves = app
        .path()
        .config_dir()
        .ok()
        .zip(app.path().app_data_dir().ok())
        .and_then(|(roaming, data)| migrate::read_electron_saves(&roaming, &data))
        .and_then(|saves| serde_json::to_string(&saves).ok())
        .unwrap_or_else(|| "null".into());
    format!(
        "window.__GOOFY_ARGV__ = {args};\nwindow.__GOOFY_MIGRATION__ = {saves};\n{}",
        include_str!("shim.js")
    )
}

pub fn run() {
    tauri::Builder::default()
        // first: a second launch only brings the first window back
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| restore_main_window(app)))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            quit,
            log_message,
            set_fullscreen,
            is_fullscreen,
            open_external,
            app_args,
            mark_storage_migrated
        ])
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            if let WindowEvent::Resized(_) = event {
                let now = window.is_fullscreen().unwrap_or(false);
                if FULLSCREEN.swap(now, Ordering::SeqCst) != now {
                    let _ = window.emit("fullscreen-change", now);
                }
            }
        })
        .setup(|app| {
            let handle = app.handle().clone();
            let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("/".into()))
                .title("GoofyTrack")
                .inner_size(1024.0, 800.0)
                .min_inner_size(320.0, 200.0)
                .fullscreen(true)
                .background_color(Color(7, 8, 11, 255))
                .initialization_script(init_script(&handle))
                .on_navigation(is_app_origin)
                .build()?;
            FULLSCREEN.store(window.is_fullscreen().unwrap_or(true), Ordering::SeqCst);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running GoofyTrack");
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
