//! Siphon's core. The interface is a web page; everything that touches
//! the network or the disk lives here.

mod commands;
mod convert;
mod db;
mod engine;
mod links;
mod naming;
mod settings;

use tauri::Manager;

pub fn run() {
    let mut builder = tauri::Builder::default();

    // A second launch brings the first window forward instead of opening
    // another copy that would fight over the same queue.
    #[cfg(desktop)]
    {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }));
    }

    builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            #[cfg(desktop)]
            app.handle().plugin(tauri_plugin_updater::Builder::new().build())?;
            let engine = engine::Engine::start(app.handle().clone())?;
            app.manage(engine);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::add_links,
            commands::import_file,
            commands::get_queue,
            commands::pause,
            commands::resume,
            commands::cancel,
            commands::retry,
            commands::pause_all,
            commands::resume_all,
            commands::retry_failed,
            commands::cancel_all,
            commands::clear_completed,
            commands::get_settings,
            commands::set_settings,
            commands::pick_folder,
            commands::reveal_in_folder,
            commands::open_download_folder,
            commands::open_url,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Siphon");
}
