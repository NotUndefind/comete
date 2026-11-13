//! Types partagés entre le cœur, l'app Tauri et l'interface.
//! Sérialisés en JSON camelCase : c'est le contrat avec le frontend.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Origine d'une application installée.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AppSource {
    /// Contient `Contents/_MASReceipt`.
    AppStore,
    /// Dans /System/Applications ou bundle id `com.apple.*`.
    Apple,
    /// Dans un dossier `Utilities`.
    Utility,
    /// Dans ~/Applications.
    User,
    /// Tout le reste (téléchargée, Homebrew...).
    Other,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct App {
    pub name: String,
    pub bundle_id: Option<String>,
    pub version: Option<String>,
    pub path: PathBuf,
    /// Chemin absolu du .icns (s'il existe).
    pub icon_path: Option<PathBuf>,
    pub size: u64,
    pub source: AppSource,
    /// Dernière ouverture, secondes UNIX (None = inconnue / jamais).
    pub last_used: Option<i64>,
    /// Team ID de signature (utile pour les Group Containers).
    pub team_id: Option<String>,
}

/// Catégorie d'un fichier restant, déduite du dossier parent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LeftoverKind {
    SupportFiles,     // Application Support, Application Scripts
    Caches,           // Caches, HTTPStorages, WebKit, Cookies
    Preferences,      // Preferences, ByHost
    Containers,       // Containers, Group Containers
    Logs,             // Logs, DiagnosticReports
    LaunchAgents,     // LaunchAgents, LaunchDaemons, PrivilegedHelperTools
    SavedState,       // Saved Application State
    Plugins,          // Internet Plug-Ins, PreferencePanes, Safari extensions
    Receipts,         // /private/var/db/receipts
    ImportantFiles,   // Documents/Desktop : jamais pré-cochés
    Other,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Leftover {
    pub path: PathBuf,
    pub kind: LeftoverKind,
    pub size: u64,
    /// Pré-coché dans l'interface (false pour ImportantFiles).
    pub selected: bool,
    /// Nécessite des droits admin (hors du dossier utilisateur et non inscriptible).
    pub needs_admin: bool,
}

/// Identifiants des outils du ToolKit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Tool {
    UnusedApps,
    Remains,
    Caches,
    Logs,
    Browsers,
    InstallationFiles,
    MailDownloads,
    Screenshots,
    UnwantedFiles,
    XcodeJunk,
}

/// Type de fichier pour l'outil "fichiers indésirables".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FileCategory {
    Archives,
    Audios,
    Movies,
    Pictures,
    Documents,
    Executables,
    Packages,
    Other,
}

/// Un élément trouvé par un outil du ToolKit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanItem {
    pub path: PathBuf,
    /// Libellé lisible (nom de l'app, du navigateur, du fichier...).
    pub label: String,
    /// Sous-groupe affiché (ex. "Chrome", "DerivedData", "Archives").
    pub group: String,
    pub size: u64,
    /// Date de modification, secondes UNIX.
    pub modified: Option<i64>,
    pub category: Option<FileCategory>,
    pub selected: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RemoveMode {
    Trash,
    Permanent,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoveFailure {
    pub path: PathBuf,
    pub reason: String,
    pub needs_admin: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoveReport {
    pub removed: Vec<PathBuf>,
    pub failed: Vec<RemoveFailure>,
    pub freed: u64,
}

/// Entrée d'historique des suppressions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    /// Secondes UNIX.
    pub date: i64,
    /// Ce qui a été supprimé (nom de l'app ou de l'outil).
    pub title: String,
    pub bundle_id: Option<String>,
    pub mode: RemoveMode,
    pub paths: Vec<PathBuf>,
    pub freed: u64,
}

/// Réglages utilisateur (persistés en JSON).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub include_apple_apps: bool,
    pub include_utilities: bool,
    pub include_user_apps: bool,
    pub show_version: bool,
    pub remove_mode: RemoveMode,
    pub quit_after_removal: bool,
    pub sounds: bool,
    pub watcher: bool,
    /// "system" | "light" | "dark"
    pub theme: String,
    pub split_view: bool,
    /// Seuil "apps inutilisées", en jours.
    pub unused_days: u32,
    /// Seuil "gros fichiers", en octets.
    pub large_file_bytes: u64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            include_apple_apps: false,
            include_utilities: false,
            include_user_apps: true,
            show_version: true,
            remove_mode: RemoveMode::Trash,
            quit_after_removal: false,
            sounds: true,
            watcher: false,
            theme: "system".into(),
            split_view: true,
            unused_days: 90,
            large_file_bytes: 100 * 1024 * 1024,
        }
    }
}
