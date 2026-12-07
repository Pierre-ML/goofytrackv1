//! Commandes Tauri de la fenêtre (appelées par le launcher et par shim/electron.js).

use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

use super::{is_external_allowed, main_window};

#[tauri::command]
pub fn quit(app: AppHandle) {
    app.exit(0);
}

#[tauri::command]
pub fn log_message(text: String) {
    println!("{text}");
}

#[tauri::command]
pub fn set_fullscreen(app: AppHandle, on: bool) -> Result<(), String> {
    main_window(&app)?.set_fullscreen(on).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn is_fullscreen(app: AppHandle) -> bool {
    main_window(&app).and_then(|w| w.is_fullscreen().map_err(|e| e.to_string())).unwrap_or(false)
}

#[tauri::command]
pub fn open_external(app: AppHandle, url: String) -> Result<(), String> {
    if !is_external_allowed(&url) {
        return Err(format!("URL not allowed: {url}"));
    }
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn app_args() -> Vec<String> {
    std::env::args().collect()
}
