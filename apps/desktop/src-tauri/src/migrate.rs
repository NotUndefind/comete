//! Migration depuis l'ancien nom de l'app (Comète) : on ne perd rien.

use std::path::Path;

const OLD_DATA_DIR: &str = "Library/Application Support/Comete";
const OLD_AGENT_PLIST: &str = "Library/LaunchAgents/com.julesbourin.comete.watcher.plist";
const OLD_AGENT_LABEL: &str = "com.julesbourin.comete.watcher";
const OLD_ICON_CACHE: &str = "Library/Caches/com.julesbourin.comete";

/// Renomme l'ancien dossier de données si le nouveau n'existe pas encore.
pub fn migrate_data_dir(home: &Path) -> bool {
    let old = home.join(OLD_DATA_DIR);
    old.exists() && !crate::paths::data_dir(home).exists() && std::fs::rename(old, crate::paths::data_dir(home)).is_ok()
}

/// Supprime le plist de l'ancien LaunchAgent (après `unload` du label). Renvoie true s'il existait.
pub fn remove_legacy_agent(home: &Path, unload: impl FnOnce(&str)) -> bool {
    let plist = home.join(OLD_AGENT_PLIST);
    if !plist.exists() {
        return false;
    }
    unload(OLD_AGENT_LABEL);
    let _ = std::fs::remove_file(plist);
    true
}

/// Supprime l'ancien cache d'icônes (régénéré à la demande).
pub fn remove_legacy_icon_cache(home: &Path) {
    let _ = std::fs::remove_dir_all(home.join(OLD_ICON_CACHE));
}

/// À appeler au démarrage, avant tout accès aux données.
pub fn run(home: &Path) {
    migrate_data_dir(home);
    remove_legacy_icon_cache(home);
    let removed = remove_legacy_agent(home, |label| {
        let uid = std::process::Command::new("id").arg("-u").output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_else(|_| "501".into());
        let _ = std::process::Command::new("launchctl").args(["bootout", &format!("gui/{uid}/{label}")]).output();
    });
    if removed && void_core::settings::load(&crate::paths::settings_file(home)).watcher {
        let _ = crate::watcher_agent::set_enabled(home, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn renames_old_data_dir() {
        let h = tempfile::tempdir().unwrap();
        let old = h.path().join(OLD_DATA_DIR);
        fs::create_dir_all(&old).unwrap();
        fs::write(old.join("history.json"), "[]").unwrap();
        assert!(migrate_data_dir(h.path()));
        assert!(!old.exists());
        assert_eq!(fs::read_to_string(crate::paths::history_file(h.path())).unwrap(), "[]");
    }

    #[test]
    fn keeps_existing_new_data_dir() {
        let h = tempfile::tempdir().unwrap();
        fs::create_dir_all(h.path().join(OLD_DATA_DIR)).unwrap();
        fs::create_dir_all(crate::paths::data_dir(h.path())).unwrap();
        assert!(!migrate_data_dir(h.path()));
        assert!(h.path().join(OLD_DATA_DIR).exists());
    }

    #[test]
    fn noop_without_old_data_dir() {
        let h = tempfile::tempdir().unwrap();
        assert!(!migrate_data_dir(h.path()));
        assert!(!crate::paths::data_dir(h.path()).exists());
    }

    #[test]
    fn removes_legacy_agent_after_unload() {
        let h = tempfile::tempdir().unwrap();
        let plist = h.path().join(OLD_AGENT_PLIST);
        fs::create_dir_all(plist.parent().unwrap()).unwrap();
        fs::write(&plist, "x").unwrap();
        let mut unloaded = None;
        assert!(remove_legacy_agent(h.path(), |l| unloaded = Some(l.to_string())));
        assert_eq!(unloaded.as_deref(), Some(OLD_AGENT_LABEL));
        assert!(!plist.exists());
    }

    #[test]
    fn legacy_agent_absent_is_noop() {
        let h = tempfile::tempdir().unwrap();
        assert!(!remove_legacy_agent(h.path(), |_| panic!("ne doit pas décharger")));
    }

    #[test]
    fn removes_legacy_icon_cache() {
        let h = tempfile::tempdir().unwrap();
        let c = h.path().join(OLD_ICON_CACHE).join("icons");
        fs::create_dir_all(&c).unwrap();
        remove_legacy_icon_cache(h.path());
        assert!(!h.path().join(OLD_ICON_CACHE).exists());
    }
}
