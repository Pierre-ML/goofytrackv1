//! Commande Tauri de la migration (appelée par shim/electron.js une fois les sauvegardes copiées).

use tauri::{AppHandle, Manager};

#[tauri::command]
pub fn mark_storage_migrated(app: AppHandle) -> Result<(), String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    super::write_marker(&dir).map_err(|e| e.to_string())
}
