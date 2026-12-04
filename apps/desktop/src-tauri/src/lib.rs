//! Application Tauri de Void.

mod commands;
mod icons;
mod migrate;
mod paths;
mod pending;
mod watcher_agent;

use notify::{RecursiveMode, Watcher};
use tauri::{Emitter, Manager};

/// Surveille la boîte aux lettres du Watcher et prévient l'interface.
fn watch_pending(app: tauri::AppHandle) {
    let dir = paths::pending_dir(&paths::home());
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    std::thread::spawn(move || {
        let (tx, rx) = std::sync::mpsc::channel();
        let Ok(mut watcher) = notify::recommended_watcher(tx) else { return };
        if watcher.watch(&dir, RecursiveMode::NonRecursive).is_err() {
            return;
        }
        for event in rx {
            if !matches!(event, Ok(ref e) if e.kind.is_create() || e.kind.is_modify()) {
                continue;
            }
            // Laisse le Watcher finir d'écrire le fichier.
            std::thread::sleep(std::time::Duration::from_millis(150));
            for t in pending::drain(&dir) {
                let _ = app.emit("trashed-app", &t);
            }
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.show();
                let _ = w.set_focus();
            }
        }
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(commands::AppState::default())
        .setup(|app| {
            migrate::run(&paths::home());
            watch_pending(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_settings,
            commands::set_settings,
            commands::list_apps,
            commands::app_icon,
            commands::inspect_app,
            commands::find_leftovers,
            commands::running_pids,
            commands::quit_app,
            commands::uninstall,
            commands::scan_tool,
            commands::remove_items,
            commands::remove_with_admin,
            commands::history,
            commands::clear_history,
            commands::reveal,
            commands::disk_access,
            commands::open_disk_access_settings,
            commands::set_watcher,
            commands::pending_trashed,
            commands::disk_overview,
            commands::storage_categories,
            commands::storage_measure,
        ])
        .run(tauri::generate_context!())
        .expect("erreur au lancement de Void");
}
