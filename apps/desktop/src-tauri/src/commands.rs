//! Commandes Tauri exposées à l'interface (voir docs/contract.md).

use crate::{icons, paths, pending, watcher_agent};
use comete_core::{
    apps, history, leftovers, process, remove, settings, storage, toolkit, App, HistoryEntry, Leftover,
    RemoveMode, RemoveReport, ScanItem, Settings, Tool,
};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

/// Cache des apps (réutilisé par le ToolKit : apps inutilisées, restes).
#[derive(Default)]
pub struct AppState {
    pub apps: Mutex<Vec<App>>,
}

type Res<T> = Result<T, String>;

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

/// Exécute un travail disque hors du thread principal.
async fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Res<T> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())
}

fn current_settings() -> Settings {
    settings::load(&paths::settings_file(&paths::home()))
}

/// Parallélise un travail par élément sur quelques threads.
fn par_each<T: Send>(items: &mut [T], f: impl Fn(&mut T) + Sync) {
    let n = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).min(8);
    let chunk = items.len().div_ceil(n).max(1);
    std::thread::scope(|s| {
        for part in items.chunks_mut(chunk) {
            let f = &f;
            s.spawn(move || part.iter_mut().for_each(f));
        }
    });
}

fn scan_apps() -> Vec<App> {
    let home = paths::home();
    let s = current_settings();
    let roots = apps::app_roots(&home, &s);
    let mut list = apps::list_apps(&roots, &home, &s);
    // On ne propose jamais de désinstaller Comète elle-même.
    list.retain(|a| a.bundle_id.as_deref() != Some(paths::BUNDLE_ID));
    par_each(&mut list, apps::enrich_last_used);
    list
}

#[tauri::command]
pub fn get_settings() -> Settings {
    current_settings()
}

#[tauri::command]
pub fn set_settings(settings: Settings) -> Res<Settings> {
    settings::save(&paths::settings_file(&paths::home()), &settings).map_err(|e| e.to_string())?;
    Ok(settings)
}

#[tauri::command]
pub async fn list_apps(state: tauri::State<'_, AppState>) -> Res<Vec<App>> {
    let list = blocking(scan_apps).await?;
    *state.apps.lock().unwrap() = list.clone();
    Ok(list)
}

#[tauri::command]
pub async fn app_icon(icon_path: PathBuf) -> Res<Option<String>> {
    blocking(move || icons::icon_data_url(&icon_path, &paths::icon_cache(&paths::home()))).await
}

#[tauri::command]
pub async fn inspect_app(path: PathBuf) -> Res<App> {
    blocking(move || {
        let mut app = apps::read_bundle(&path, &paths::home()).ok_or("Ce n'est pas une application valide")?;
        apps::enrich_last_used(&mut app);
        Ok(app)
    })
    .await?
}

#[tauri::command]
pub async fn find_leftovers(app_path: PathBuf) -> Res<Vec<Leftover>> {
    blocking(move || {
        let home = paths::home();
        let mut app = apps::read_bundle(&app_path, &home).ok_or("Application illisible")?;
        apps::enrich_team_id(&mut app);
        Ok(leftovers::find_leftovers(&app, &home, Path::new("/")))
    })
    .await?
}

#[tauri::command]
pub async fn running_pids(app_path: PathBuf) -> Res<Vec<u32>> {
    blocking(move || process::running_pids(&app_path)).await
}

#[tauri::command]
pub async fn quit_app(app_path: PathBuf, bundle_id: Option<String>) -> Res<bool> {
    blocking(move || process::quit_app(&app_path, bundle_id.as_deref())).await
}

/// Son de fin (réglage "Sons") après un nettoyage réussi.
fn done_feedback(report: &RemoveReport) {
    if !report.removed.is_empty() && current_settings().sounds {
        let _ = std::process::Command::new("afplay").arg("/System/Library/Sounds/Glass.aiff").spawn();
    }
}

fn log_history(title: String, bundle_id: Option<String>, mode: RemoveMode, report: &RemoveReport) {
    if report.removed.is_empty() {
        return;
    }
    let entry = HistoryEntry {
        date: now(),
        title,
        bundle_id,
        mode,
        paths: report.removed.clone(),
        freed: report.freed,
    };
    let _ = history::append(&paths::history_file(&paths::home()), entry);
}

/// Progression envoyée à l'interface pendant une suppression.
#[derive(Clone, serde::Serialize)]
struct RemoveProgress {
    done: usize,
    total: usize,
}

fn remove_with_progress(app: &tauri::AppHandle, targets: &[PathBuf], mode: RemoveMode, home: &Path) -> RemoveReport {
    use tauri::Emitter;
    let _ = app.emit("remove-progress", RemoveProgress { done: 0, total: targets.len() });
    remove::remove_paths_with(targets, mode, home, |done, total| {
        let _ = app.emit("remove-progress", RemoveProgress { done, total });
    })
}

#[tauri::command]
pub async fn uninstall(
    app: tauri::AppHandle,
    app_path: PathBuf,
    name: String,
    bundle_id: Option<String>,
    leftovers: Vec<PathBuf>,
    mode: RemoveMode,
) -> Res<RemoveReport> {
    blocking(move || {
        let home = paths::home();
        let mut targets = leftovers;
        // Une app déjà dans la corbeille (via le Watcher) : on ne retouche que les restes.
        let in_trash = app_path.starts_with(home.join(".Trash"));
        if !in_trash && app_path.exists() {
            targets.insert(0, app_path);
        }
        let report = remove_with_progress(&app, &targets, mode, &home);
        log_history(name, bundle_id, mode, &report);
        done_feedback(&report);
        // Réglage "Quitter Comète après une désinstallation complète".
        if report.failed.is_empty() && !report.removed.is_empty() && current_settings().quit_after_removal {
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(2500));
                app.exit(0);
            });
        }
        report
    })
    .await
}

#[tauri::command]
pub async fn scan_tool(tool: Tool, state: tauri::State<'_, AppState>) -> Res<Vec<ScanItem>> {
    let mut apps_list = state.apps.lock().unwrap().clone();
    if apps_list.is_empty() && matches!(tool, Tool::UnusedApps | Tool::Remains) {
        apps_list = blocking(scan_apps).await?;
        *state.apps.lock().unwrap() = apps_list.clone();
    }
    blocking(move || {
        let home = paths::home();
        let s = current_settings();
        let ctx = toolkit::ScanContext { home: &home, apps: &apps_list, settings: &s, now: now() };
        toolkit::scan(tool, &ctx)
    })
    .await
}

#[tauri::command]
pub async fn remove_items(
    app: tauri::AppHandle,
    title: String,
    paths: Vec<PathBuf>,
    mode: RemoveMode,
) -> Res<RemoveReport> {
    blocking(move || {
        let report = remove_with_progress(&app, &paths, mode, &paths::home());
        log_history(title, None, mode, &report);
        done_feedback(&report);
        report
    })
    .await
}

#[tauri::command]
pub async fn remove_with_admin(paths: Vec<PathBuf>) -> Res<RemoveReport> {
    blocking(move || {
        let report = remove::remove_with_admin(&paths);
        log_history("Suppression administrateur".into(), None, RemoveMode::Trash, &report);
        report
    })
    .await
}

#[tauri::command]
pub fn disk_overview() -> Option<storage::DiskInfo> {
    storage::disk_info()
}

#[tauri::command]
pub fn storage_categories() -> Vec<storage::StorageCategory> {
    storage::categories(&paths::home(), Path::new("/"))
}

/// Mesure une catégorie (peut prendre plusieurs secondes : appelée en parallèle par l'UI).
#[tauri::command]
pub async fn storage_measure(id: String) -> Res<storage::CategoryUsage> {
    blocking(move || {
        storage::categories(&paths::home(), Path::new("/"))
            .into_iter()
            .find(|c| c.id == id)
            .map(|c| storage::measure(&c, 8))
            .ok_or_else(|| format!("catégorie inconnue : {id}"))
    })
    .await?
}

#[tauri::command]
pub fn history() -> Vec<HistoryEntry> {
    history::load(&paths::history_file(&paths::home()))
}

#[tauri::command]
pub fn clear_history() -> Res<()> {
    history::clear(&paths::history_file(&paths::home())).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn reveal(path: PathBuf) -> Res<()> {
    std::process::Command::new("open")
        .arg("-R")
        .arg(&path)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Test d'Accès complet au disque : un dossier protégé par TCC est-il lisible ?
#[tauri::command]
pub fn disk_access() -> bool {
    let home = paths::home();
    ["Library/Containers/com.apple.stocks", "Library/Safari", "Library/Mail"]
        .iter()
        .map(|p| home.join(p))
        .filter(|p| p.exists())
        .any(|p| std::fs::read_dir(p).is_ok())
}

#[tauri::command]
pub fn open_disk_access_settings() -> Res<()> {
    std::process::Command::new("open")
        .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles")
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_watcher(enabled: bool) -> Res<bool> {
    let home = paths::home();
    let state = watcher_agent::set_enabled(&home, enabled)?;
    let mut s = settings::load(&paths::settings_file(&home));
    s.watcher = state;
    settings::save(&paths::settings_file(&home), &s).map_err(|e| e.to_string())?;
    Ok(state)
}

#[tauri::command]
pub fn pending_trashed() -> Vec<String> {
    pending::drain(&paths::pending_dir(&paths::home())).into_iter().map(|t| t.path).collect()
}
