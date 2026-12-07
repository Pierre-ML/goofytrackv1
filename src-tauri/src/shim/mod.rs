//! Script d'initialisation injecté dans chaque page : `window.__GOOFY_ARGV__`, les sauvegardes
//! Electron à reprendre (`window.__GOOFY_MIGRATION__`), puis `electron.js` qui donne au jeu son
//! `window.electron` (appuyé sur les commandes Tauri).

use tauri::{AppHandle, Manager};

use crate::migration;

const ELECTRON_JS: &str = include_str!("electron.js");

pub fn init_script(app: &AppHandle) -> String {
    let args = serde_json::to_string(&std::env::args().collect::<Vec<_>>()).unwrap_or_else(|_| "[]".into());
    let saves = app
        .path()
        .config_dir()
        .ok()
        .zip(app.path().app_data_dir().ok())
        .and_then(|(roaming, data)| migration::read_electron_saves(&roaming, &data))
        .and_then(|saves| serde_json::to_string(&saves).ok())
        .unwrap_or_else(|| "null".into());
    format!("window.__GOOFY_ARGV__ = {args};\nwindow.__GOOFY_MIGRATION__ = {saves};\n{ELECTRON_JS}")
}
