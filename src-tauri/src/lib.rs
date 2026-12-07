// GoofyTrack desktop app (Tauri 2): one window with the launcher (Astro) and the game, one instance, full screen
// (F11 or Alt+Enter), links to kodub.com opened in the browser. Replaces the Electron main.js / preload.js.
//
// - window    : the window, allowed navigation, full screen, window commands;
// - migration : the saves of the Electron app (LevelDB) and the command that marks them as taken;
// - shim      : the init script (shim/electron.js gives the game its window.electron).
mod migration;
mod shim;
mod window;

pub fn run() {
    tauri::Builder::default()
        // first: a second launch only brings the first window back
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| window::restore_main_window(app)))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            window::commands::quit,
            window::commands::log_message,
            window::commands::set_fullscreen,
            window::commands::is_fullscreen,
            window::commands::open_external,
            window::commands::app_args,
            migration::commands::mark_storage_migrated
        ])
        .on_window_event(window::on_window_event)
        .setup(|app| {
            let handle = app.handle().clone();
            window::create(&handle, shim::init_script(&handle))?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running GoofyTrack");
}
