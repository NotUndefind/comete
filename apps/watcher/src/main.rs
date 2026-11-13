//! Comète Watcher : surveille ~/.Trash en arrière-plan. Quand une app y arrive,
//! dépose `{path, name}` dans la boîte aux lettres et ouvre Comète.

use notify::{RecursiveMode, Watcher};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const APP_BUNDLE_ID: &str = "com.julesbourin.comete";

fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"))
}

fn pending_dir(home: &Path) -> PathBuf {
    home.join("Library/Application Support/Comete/pending")
}

/// Une app mise à la corbeille = un `.app` directement dans ~/.Trash.
fn trashed_app(path: &Path, trash: &Path) -> Option<PathBuf> {
    let is_app = path.extension().is_some_and(|e| e == "app");
    (is_app && path.parent() == Some(trash) && path.is_dir()).then(|| path.to_path_buf())
}

/// Nom lisible de l'app (Info.plist, sinon nom du dossier).
fn app_name(app: &Path) -> String {
    let fallback = app.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    plist::Value::from_file(app.join("Contents/Info.plist"))
        .ok()
        .and_then(|v| {
            let d = v.into_dictionary()?;
            ["CFBundleDisplayName", "CFBundleName"]
                .iter()
                .find_map(|k| d.get(k).and_then(|v| v.as_string()).map(str::to_owned))
        })
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback)
}

fn write_pending(dir: &Path, app: &Path) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    let ts = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let file = dir.join(format!("{ts}.json"));
    let tmp = file.with_extension("tmp");
    let body = serde_json::json!({ "path": app.to_string_lossy(), "name": app_name(app) });
    std::fs::write(&tmp, body.to_string())?;
    std::fs::rename(&tmp, &file)?;
    Ok(file)
}

fn main() {
    let home = home();
    let trash = home.join(".Trash");
    let mailbox = pending_dir(&home);
    let (tx, rx) = std::sync::mpsc::channel();
    let mut watcher = notify::recommended_watcher(tx).expect("FSEvents indisponible");
    if let Err(e) = watcher.watch(&trash, RecursiveMode::NonRecursive) {
        eprintln!("Impossible de surveiller la corbeille (Accès complet au disque ?) : {e}");
        std::process::exit(1);
    }
    // Évite de traiter deux fois la même app (plusieurs événements par déplacement).
    let mut seen: HashSet<PathBuf> = HashSet::new();
    for event in rx.into_iter().flatten() {
        if !(event.kind.is_create() || event.kind.is_modify()) {
            continue;
        }
        for p in &event.paths {
            let Some(app) = trashed_app(p, &trash) else { continue };
            if !seen.insert(app.clone()) {
                continue;
            }
            if write_pending(&mailbox, &app).is_ok() {
                let _ = Command::new("open").args(["-b", APP_BUNDLE_ID]).status();
            }
        }
        seen.retain(|p| p.exists());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_app(dir: &Path, name: &str, display: Option<&str>) -> PathBuf {
        let app = dir.join(format!("{name}.app"));
        std::fs::create_dir_all(app.join("Contents")).unwrap();
        if let Some(d) = display {
            let mut dict = plist::Dictionary::new();
            dict.insert("CFBundleName".into(), d.into());
            plist::Value::Dictionary(dict).to_file_xml(app.join("Contents/Info.plist")).unwrap();
        }
        app
    }

    #[test]
    fn only_direct_app_children_of_trash() {
        let d = tempfile::tempdir().unwrap();
        let trash = d.path().join(".Trash");
        let app = fake_app(&trash, "Foo", None);
        assert_eq!(trashed_app(&app, &trash), Some(app.clone()));
        let nested = fake_app(&trash.join("dir"), "Bar", None);
        assert_eq!(trashed_app(&nested, &trash), None);
        std::fs::write(trash.join("x.txt"), "").unwrap();
        assert_eq!(trashed_app(&trash.join("x.txt"), &trash), None);
    }

    #[test]
    fn name_from_plist_or_folder() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(app_name(&fake_app(d.path(), "foo", Some("Foo Pro"))), "Foo Pro");
        assert_eq!(app_name(&fake_app(d.path(), "bar", None)), "bar");
    }

    #[test]
    fn pending_file_is_valid_json() {
        let d = tempfile::tempdir().unwrap();
        let app = fake_app(d.path(), "Foo", Some("Foo"));
        let f = write_pending(&d.path().join("pending"), &app).unwrap();
        let v: serde_json::Value = serde_json::from_slice(&std::fs::read(f).unwrap()).unwrap();
        assert_eq!(v["name"], "Foo");
        assert!(v["path"].as_str().unwrap().ends_with("Foo.app"));
    }
}
