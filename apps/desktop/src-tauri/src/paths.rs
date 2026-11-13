//! Emplacements des fichiers de Comète.

use std::path::{Path, PathBuf};

pub const BUNDLE_ID: &str = "com.julesbourin.comete";

pub fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"))
}

/// ~/Library/Application Support/Comete
pub fn data_dir(home: &Path) -> PathBuf {
    home.join("Library/Application Support/Comete")
}

pub fn settings_file(home: &Path) -> PathBuf {
    data_dir(home).join("settings.json")
}

pub fn history_file(home: &Path) -> PathBuf {
    data_dir(home).join("history.json")
}

/// Dossier où le Watcher dépose les apps mises à la corbeille.
pub fn pending_dir(home: &Path) -> PathBuf {
    data_dir(home).join("pending")
}

/// Cache des icônes PNG.
pub fn icon_cache(home: &Path) -> PathBuf {
    home.join("Library/Caches").join(BUNDLE_ID).join("icons")
}
