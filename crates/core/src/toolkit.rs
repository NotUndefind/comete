//! ToolKit : outils de nettoyage.
//! Chaque scanner prend `home` explicite. Aucune suppression ici : lecture seule.

use crate::fsutil::{children, file_name, modified_secs, size_of};
use crate::model::{App, FileCategory, ScanItem, Settings, Tool};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Contexte d'un scan.
pub struct ScanContext<'a> {
    pub home: &'a Path,
    pub apps: &'a [App],
    pub settings: &'a Settings,
    /// Maintenant, secondes UNIX (injecté pour les tests).
    pub now: i64,
}

const DAY: i64 = 86_400;

/// Point d'entrée : dispatch vers le bon scanner. Résultats triés par taille décroissante.
pub fn scan(tool: Tool, ctx: &ScanContext) -> Vec<ScanItem> {
    let mut items = match tool {
        Tool::UnusedApps => scan_unused_apps(ctx),
        Tool::Remains => scan_remains(ctx),
        Tool::Caches => scan_caches(ctx),
        Tool::Logs => scan_logs(ctx),
        Tool::Browsers => scan_browsers(ctx),
        Tool::InstallationFiles => scan_installation_files(ctx),
        Tool::MailDownloads => scan_mail_downloads(ctx),
        Tool::Screenshots => scan_screenshots(ctx),
        Tool::UnwantedFiles => scan_unwanted_files(ctx),
        Tool::XcodeJunk => scan_xcode_junk(ctx),
    };
    items.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.path.cmp(&b.path)));
    items
}

/// Catégorie d'un fichier selon son extension.
pub fn categorize(path: &Path) -> FileCategory {
    let ext = extension_lower(path);
    match ext.as_str() {
        "zip" | "rar" | "7z" | "tar" | "gz" | "tgz" | "bz2" | "xz" => FileCategory::Archives,
        "mp3" | "wav" | "aac" | "flac" | "m4a" | "aiff" | "ogg" => FileCategory::Audios,
        "mp4" | "mov" | "mkv" | "avi" | "m4v" | "webm" => FileCategory::Movies,
        "png" | "jpg" | "jpeg" | "heic" | "gif" | "tiff" | "psd" | "raw" | "webp" => {
            FileCategory::Pictures
        }
        "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "key" | "pages" | "numbers"
        | "txt" | "md" | "rtf" | "csv" => FileCategory::Documents,
        "app" | "exe" | "bin" | "command" | "sh" => FileCategory::Executables,
        "dmg" | "pkg" | "mpkg" | "iso" | "xip" => FileCategory::Packages,
        _ => FileCategory::Other,
    }
}

// ---------- Utilitaires internes ----------

fn extension_lower(path: &Path) -> String {
    path.extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

fn is_hidden(path: &Path) -> bool {
    file_name(path).starts_with('.')
}

/// Construit un item (taille calculée récursivement).
fn item(path: PathBuf, label: String, group: &str, selected: bool) -> ScanItem {
    ScanItem {
        size: size_of(&path),
        modified: modified_secs(&path),
        label,
        group: group.to_string(),
        category: None,
        selected,
        path,
    }
}

// ---------- UnusedApps ----------

fn scan_unused_apps(ctx: &ScanContext) -> Vec<ScanItem> {
    let limit = i64::from(ctx.settings.unused_days) * DAY;
    ctx.apps
        .iter()
        .filter_map(|app| {
            let group = match app.last_used {
                None => "Jamais ouvertes",
                Some(t) if ctx.now - t > limit => "Inutilisées",
                Some(_) => return None,
            };
            Some(ScanItem {
                path: app.path.clone(),
                label: app.name.clone(),
                group: group.into(),
                size: app.size,
                modified: app.last_used,
                category: None,
                selected: false,
            })
        })
        .collect()
}

// ---------- Remains ----------

const REMAINS_DIRS: &[&str] = &[
    "Containers",
    "Application Support",
    "Caches",
    "Preferences",
    "Saved Application State",
    "HTTPStorages",
    "WebKit",
    "Logs",
];

/// Retire les extensions connues (.plist, .savedState, .binarycookies).
fn strip_known_ext(name: &str) -> &str {
    for ext in [".plist", ".savedState", ".binarycookies"] {
        if let Some(s) = name.strip_suffix(ext) {
            return s;
        }
    }
    name
}

/// Ressemble à un bundle id reverse-DNS : ≥ 3 segments, 1er segment alphabétique.
fn looks_like_bundle_id(s: &str) -> bool {
    let segs: Vec<&str> = s.split('.').collect();
    segs.len() >= 3
        && segs[0].chars().all(|c| c.is_ascii_alphabetic())
        && segs.iter().all(|seg| {
            !seg.is_empty()
                && seg
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        })
}

/// Appartient à une app installée (préfixe insensible à la casse, dans les deux sens).
fn belongs_to_installed(id_lower: &str, installed: &[String]) -> bool {
    installed
        .iter()
        .any(|b| id_lower.starts_with(b.as_str()) || b.starts_with(id_lower))
}

fn scan_remains(ctx: &ScanContext) -> Vec<ScanItem> {
    let installed: Vec<String> = ctx
        .apps
        .iter()
        .filter_map(|a| a.bundle_id.as_deref())
        .map(str::to_lowercase)
        .filter(|b| !b.is_empty())
        .collect();
    let lib = ctx.home.join("Library");
    let mut out = Vec::new();
    for dir in REMAINS_DIRS {
        for path in children(&lib.join(dir)) {
            let name = file_name(&path);
            let id = strip_known_ext(&name);
            let id_lower = id.to_lowercase();
            if !looks_like_bundle_id(id)
                || id_lower.starts_with("com.apple.")
                || belongs_to_installed(&id_lower, &installed)
            {
                continue;
            }
            // size_of uniquement sur les candidats retenus.
            out.push(item(path, (*dir).to_string(), id, true));
        }
    }
    out
}

// ---------- Caches ----------

fn scan_caches(ctx: &ScanContext) -> Vec<ScanItem> {
    children(&ctx.home.join("Library/Caches"))
        .into_iter()
        .map(|p| {
            let name = file_name(&p);
            // Les caches système Apple sont listés mais jamais pré-cochés.
            let apple = name.to_lowercase().starts_with("com.apple.");
            item(p, name, if apple { "Caches système" } else { "Caches" }, !apple)
        })
        .filter(|it| it.size > 0)
        .collect()
}

// ---------- Logs ----------

fn scan_logs(ctx: &ScanContext) -> Vec<ScanItem> {
    let logs = ctx.home.join("Library/Logs");
    let mut out: Vec<ScanItem> = children(&logs)
        .into_iter()
        .filter(|p| file_name(p) != "DiagnosticReports")
        .map(|p| {
            let name = file_name(&p);
            item(p, name, "Logs", true)
        })
        .collect();
    out.extend(
        children(&logs.join("DiagnosticReports"))
            .into_iter()
            .filter(|p| p.is_file())
            .map(|p| {
                let name = file_name(&p);
                item(p, name, "DiagnosticReports", true)
            }),
    );
    out.retain(|it| it.size > 0);
    out
}

// ---------- Browsers ----------

/// Chemins de cache par navigateur, relatifs à ~/Library. `*` = un niveau quelconque.
/// Jamais de cookies, historique ou mots de passe.
const BROWSER_PATHS: &[(&str, &[&str])] = &[
    (
        "Safari",
        &[
            "Caches/com.apple.Safari",
            "Containers/com.apple.Safari/Data/Library/Caches/com.apple.Safari",
            "Safari/LocalStorage",
            "Caches/com.apple.Safari.SafeBrowsing",
        ],
    ),
    (
        "Chrome",
        &[
            "Caches/Google/Chrome/Default/Cache",
            "Application Support/Google/Chrome/Default/Application Cache",
            "Application Support/Google/Chrome/Default/Local Storage",
            "Application Support/Google/Chrome/Default/Session Storage",
            "Application Support/Google/Chrome/Default/Thumbnails",
            "Application Support/Google/Chrome/Default/Service Worker/CacheStorage",
            "Application Support/Google/Chrome/Default/Code Cache",
            "Application Support/Google/Chrome/Default/GPUCache",
        ],
    ),
    ("Firefox", &["Caches/Firefox/Profiles/*/cache2"]),
    (
        "Edge",
        &[
            "Caches/Microsoft Edge",
            "Application Support/Microsoft Edge/Default/Code Cache",
            "Application Support/Microsoft Edge/Default/GPUCache",
            "Application Support/Microsoft Edge/Default/Service Worker/CacheStorage",
        ],
    ),
    (
        "Opera",
        &[
            "Caches/com.operasoftware.Opera",
            "Application Support/com.operasoftware.Opera/GPUCache",
        ],
    ),
    (
        "Brave",
        &[
            "Caches/BraveSoftware/Brave-Browser",
            "Application Support/BraveSoftware/Brave-Browser/Default/Code Cache",
            "Application Support/BraveSoftware/Brave-Browser/Default/GPUCache",
            "Application Support/BraveSoftware/Brave-Browser/Default/Service Worker/CacheStorage",
        ],
    ),
    (
        "Arc",
        &[
            "Caches/Arc",
            "Application Support/Arc/User Data/Default/Cache",
        ],
    ),
];

/// Résout un motif avec au plus des segments `*` (un niveau chacun).
fn expand_glob(base: &Path, pattern: &str) -> Vec<PathBuf> {
    let mut current = vec![base.to_path_buf()];
    for seg in pattern.split('/') {
        current = current
            .into_iter()
            .flat_map(|p| {
                if seg == "*" {
                    children(&p).into_iter().filter(|c| c.is_dir()).collect()
                } else {
                    vec![p.join(seg)]
                }
            })
            .collect();
    }
    current
        .into_iter()
        .filter(|p| fs::symlink_metadata(p).is_ok())
        .collect()
}

fn scan_browsers(ctx: &ScanContext) -> Vec<ScanItem> {
    let lib = ctx.home.join("Library");
    let mut out = Vec::new();
    for (browser, patterns) in BROWSER_PATHS {
        for pat in *patterns {
            for p in expand_glob(&lib, pat) {
                let label = file_name(&p);
                let it = item(p, label, browser, true);
                if it.size > 0 {
                    out.push(it);
                }
            }
        }
    }
    out
}

// ---------- InstallationFiles ----------

const USER_DOC_DIRS: &[&str] = &["Downloads", "Desktop", "Documents"];

fn scan_installation_files(ctx: &ScanContext) -> Vec<ScanItem> {
    let mut out = Vec::new();
    for dir in USER_DOC_DIRS {
        let mut it = WalkDir::new(ctx.home.join(dir))
            .min_depth(1)
            .max_depth(3)
            .follow_links(false)
            .into_iter();
        while let Some(Ok(e)) = it.next() {
            let p = e.path();
            if is_hidden(p) {
                if e.file_type().is_dir() {
                    it.skip_current_dir();
                }
                continue;
            }
            let ext = extension_lower(p);
            if matches!(ext.as_str(), "dmg" | "pkg" | "mpkg" | "xip") {
                // Un .pkg peut être un bundle (dossier) : on ne descend pas dedans.
                if e.file_type().is_dir() {
                    it.skip_current_dir();
                }
                let mut s = item(p.to_path_buf(), file_name(p), &ext.to_uppercase(), true);
                s.category = Some(FileCategory::Packages);
                out.push(s);
            } else if e.file_type().is_dir() && ext == "app" {
                it.skip_current_dir();
            }
        }
    }
    out
}

// ---------- MailDownloads ----------

fn scan_mail_downloads(ctx: &ScanContext) -> Vec<ScanItem> {
    let dir = ctx
        .home
        .join("Library/Containers/com.apple.mail/Data/Library/Mail Downloads");
    children(&dir)
        .into_iter()
        .filter(|p| !is_hidden(p))
        .map(|p| {
            let name = file_name(&p);
            item(p, name, "Mail", true)
        })
        .collect()
}

// ---------- Screenshots ----------

const CAPTURE_PREFIXES: &[&str] = &[
    "Screenshot",
    "Screen Shot",
    "Capture d’écran",
    "Capture d'écran",
    "Bildschirmfoto",
    "Captura de pantalla",
];
const RECORDING_PREFIXES: &[&str] = &[
    "Screen Recording",
    "Enregistrement de l’écran",
    "Enregistrement de l'écran",
];

fn scan_screenshots(ctx: &ScanContext) -> Vec<ScanItem> {
    let dirs = [
        ctx.home.join("Desktop"),
        ctx.home.join("Pictures/Screenshots"),
    ];
    let mut out = Vec::new();
    for dir in &dirs {
        for p in children(dir) {
            if !p.is_file() {
                continue;
            }
            let ext = extension_lower(&p);
            if !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "heic" | "mov") {
                continue;
            }
            let name = file_name(&p);
            let group = if RECORDING_PREFIXES.iter().any(|x| name.starts_with(x)) {
                "Enregistrements"
            } else if CAPTURE_PREFIXES.iter().any(|x| name.starts_with(x)) {
                "Captures"
            } else {
                continue;
            };
            let mut s = item(p.clone(), name, group, false);
            s.category = Some(categorize(&p));
            out.push(s);
        }
    }
    out
}

// ---------- UnwantedFiles ----------

const LARGE_FILE_DIRS: &[&str] = &[
    "Downloads",
    "Desktop",
    "Documents",
    "Movies",
    "Music",
    "Pictures",
];

fn period_group(now: i64, modified: Option<i64>) -> &'static str {
    match modified.map(|m| now - m) {
        Some(age) if age < 7 * DAY => "Cette semaine",
        Some(age) if age < 30 * DAY => "Ce mois-ci",
        Some(age) if age < 365 * DAY => "Cette année",
        _ => "Plus d'un an",
    }
}

fn scan_unwanted_files(ctx: &ScanContext) -> Vec<ScanItem> {
    let min = ctx.settings.large_file_bytes;
    let mut out = Vec::new();
    for dir in LARGE_FILE_DIRS {
        let walker = WalkDir::new(ctx.home.join(dir))
            .follow_links(false)
            .into_iter()
            .filter_entry(|e| {
                if e.depth() == 0 {
                    return true;
                }
                if is_hidden(e.path()) {
                    return false;
                }
                // Ne pas entrer dans les bundles.
                !(e.file_type().is_dir()
                    && matches!(extension_lower(e.path()).as_str(), "app" | "photoslibrary"))
            });
        for e in walker.filter_map(Result::ok) {
            if !e.file_type().is_file() {
                continue;
            }
            // Métadonnées seulement (pas de parcours récursif).
            let Ok(meta) = e.metadata() else { continue };
            if meta.len() < min {
                continue;
            }
            let p = e.path().to_path_buf();
            let modified = modified_secs(&p);
            out.push(ScanItem {
                label: file_name(&p),
                group: period_group(ctx.now, modified).into(),
                size: meta.len(),
                modified,
                category: Some(categorize(&p)),
                selected: false,
                path: p,
            });
        }
    }
    out
}

// ---------- XcodeJunk ----------

const XCODE_DIRS: &[&str] = &[
    "Developer/Xcode/DerivedData",
    "Developer/Xcode/Archives",
    "Developer/Xcode/iOS DeviceSupport",
    "Developer/Xcode/watchOS DeviceSupport",
    "Developer/Xcode/DocumentationCache",
    "Developer/CoreSimulator/Caches",
    "Caches/com.apple.dt.Xcode",
];

fn scan_xcode_junk(ctx: &ScanContext) -> Vec<ScanItem> {
    let lib = ctx.home.join("Library");
    let mut out = Vec::new();
    for rel in XCODE_DIRS {
        let dir = lib.join(rel);
        let group = file_name(&dir);
        for p in children(&dir) {
            if is_hidden(&p) {
                continue;
            }
            let name = file_name(&p);
            out.push(item(p, name, &group, true));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::AppSource;

    const NOW: i64 = 1_800_000_000;

    fn put(root: &Path, rel: &str, bytes: usize) -> PathBuf {
        let p = root.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, vec![0u8; bytes]).unwrap();
        p
    }

    fn app(name: &str, bid: &str, last_used: Option<i64>) -> App {
        App {
            name: name.into(),
            bundle_id: Some(bid.into()),
            version: None,
            path: PathBuf::from(format!("/Applications/{name}.app")),
            icon_path: None,
            size: 1000,
            source: AppSource::Other,
            last_used,
            team_id: None,
        }
    }

    fn run(tool: Tool, home: &Path, apps: &[App], settings: &Settings) -> Vec<ScanItem> {
        scan(
            tool,
            &ScanContext {
                home,
                apps,
                settings,
                now: NOW,
            },
        )
    }

    fn names(items: &[ScanItem]) -> Vec<String> {
        items.iter().map(|i| file_name(&i.path)).collect()
    }

    #[test]
    fn categorize_by_extension_case_insensitive() {
        assert_eq!(categorize(Path::new("a.ZIP")), FileCategory::Archives);
        assert_eq!(categorize(Path::new("a.flac")), FileCategory::Audios);
        assert_eq!(categorize(Path::new("a.MKV")), FileCategory::Movies);
        assert_eq!(categorize(Path::new("a.heic")), FileCategory::Pictures);
        assert_eq!(categorize(Path::new("a.docx")), FileCategory::Documents);
        assert_eq!(categorize(Path::new("Foo.app")), FileCategory::Executables);
        assert_eq!(categorize(Path::new("x.dmg")), FileCategory::Packages);
        assert_eq!(categorize(Path::new("noext")), FileCategory::Other);
        assert_eq!(categorize(Path::new("a.xyz")), FileCategory::Other);
    }

    #[test]
    fn unused_apps_groups_and_threshold() {
        let d = tempfile::tempdir().unwrap();
        let s = Settings::default(); // 90 jours
        let apps = [
            app("Never", "a.b.never", None),
            app("Old", "a.b.old", Some(NOW - 100 * DAY)),
            app("Recent", "a.b.recent", Some(NOW - 10 * DAY)),
        ];
        let items = run(Tool::UnusedApps, d.path(), &apps, &s);
        assert_eq!(items.len(), 2);
        let never = items.iter().find(|i| i.label == "Never").unwrap();
        assert_eq!(never.group, "Jamais ouvertes");
        assert_eq!(never.size, 1000);
        assert!(!never.selected);
        let old = items.iter().find(|i| i.label == "Old").unwrap();
        assert_eq!(old.group, "Inutilisées");
    }

    #[test]
    fn bundle_id_heuristic() {
        assert!(looks_like_bundle_id("com.foo.bar"));
        assert!(looks_like_bundle_id("io.my-app.Helper_2"));
        assert!(!looks_like_bundle_id("com.foo"));
        assert!(!looks_like_bundle_id("Google Chrome"));
        assert!(!looks_like_bundle_id("1.2.3"));
        assert!(!looks_like_bundle_id("com..foo"));
        assert_eq!(strip_known_ext("com.a.b.plist"), "com.a.b");
        assert_eq!(strip_known_ext("com.a.b.savedState"), "com.a.b");
    }

    #[test]
    fn remains_finds_orphans_only() {
        let d = tempfile::tempdir().unwrap();
        let h = d.path();
        put(h, "Library/Preferences/com.gone.app.plist", 10);
        put(h, "Library/Caches/com.gone.app/data", 20);
        put(h, "Library/Containers/com.Installed.App/x", 5);
        put(h, "Library/Caches/com.installed.app.helper/x", 5);
        put(h, "Library/Caches/com.apple.Safari/x", 5);
        put(h, "Library/Application Support/Google/x", 5);
        put(
            h,
            "Library/Saved Application State/org.other.thing.savedState/w",
            3,
        );
        let apps = [app("Installed", "com.installed.app", None)];
        let items = run(Tool::Remains, h, &apps, &Settings::default());
        let mut n = names(&items);
        n.sort();
        assert_eq!(
            n,
            [
                "com.gone.app",
                "com.gone.app.plist",
                "org.other.thing.savedState"
            ]
        );
        let cache = items.iter().find(|i| i.label == "Caches").unwrap();
        assert_eq!(cache.group, "com.gone.app");
        assert_eq!(cache.size, 20);
        assert!(cache.selected);
        // Trié par taille décroissante.
        assert_eq!(items[0].size, 20);
    }

    #[test]
    fn caches_skip_empty() {
        let d = tempfile::tempdir().unwrap();
        let h = d.path();
        put(h, "Library/Caches/org.big/a", 50);
        put(h, "Library/Caches/com.apple.x/a", 7);
        fs::create_dir_all(h.join("Library/Caches/com.apple.empty")).unwrap();
        fs::create_dir_all(h.join("Library/Caches/empty")).unwrap();
        let items = run(Tool::Caches, h, &[], &Settings::default());
        assert_eq!(names(&items), ["org.big", "com.apple.x"]);
        assert!(items[0].group == "Caches" && items[0].selected);
        // Caches Apple : listés, jamais pré-cochés.
        assert!(items[1].group == "Caches système" && !items[1].selected);
    }

    #[test]
    fn logs_and_diagnostic_reports() {
        let d = tempfile::tempdir().unwrap();
        let h = d.path();
        put(h, "Library/Logs/app.log", 10);
        put(h, "Library/Logs/SomeApp/x.log", 30);
        put(h, "Library/Logs/DiagnosticReports/crash.ips", 20);
        put(h, "Library/Logs/empty.log", 0);
        let items = run(Tool::Logs, h, &[], &Settings::default());
        assert_eq!(names(&items), ["SomeApp", "crash.ips", "app.log"]);
        assert_eq!(items[1].group, "DiagnosticReports");
        assert_eq!(items[0].group, "Logs");
    }

    #[test]
    fn browsers_only_caches_never_cookies() {
        let d = tempfile::tempdir().unwrap();
        let h = d.path();
        put(h, "Library/Caches/Google/Chrome/Default/Cache/f", 40);
        put(
            h,
            "Library/Application Support/Google/Chrome/Default/GPUCache/f",
            10,
        );
        put(
            h,
            "Library/Application Support/Google/Chrome/Default/Cookies",
            99,
        );
        put(
            h,
            "Library/Application Support/Google/Chrome/Default/History",
            99,
        );
        put(
            h,
            "Library/Caches/Firefox/Profiles/abc.default/cache2/f",
            15,
        );
        put(h, "Library/Caches/com.apple.Safari/f", 5);
        fs::create_dir_all(h.join("Library/Caches/Arc")).unwrap(); // vide => ignoré
        let items = run(Tool::Browsers, h, &[], &Settings::default());
        assert_eq!(items.len(), 4);
        assert_eq!(items[0].group, "Chrome");
        assert_eq!(items[0].size, 40);
        assert!(items.iter().any(|i| i.group == "Firefox" && i.size == 15));
        assert!(items.iter().any(|i| i.group == "Safari"));
        assert!(items
            .iter()
            .all(|i| !i.path.ends_with("Cookies") && !i.path.ends_with("History")));
    }

    #[test]
    fn installation_files_depth_and_groups() {
        let d = tempfile::tempdir().unwrap();
        let h = d.path();
        put(h, "Downloads/a.dmg", 30);
        put(h, "Desktop/sub/b.PKG", 20);
        put(h, "Documents/x/y/c.xip", 10);
        put(h, "Documents/x/y/z/too-deep.dmg", 10);
        put(h, "Downloads/.hidden/d.dmg", 10);
        put(h, "Downloads/notes.txt", 10);
        let items = run(Tool::InstallationFiles, h, &[], &Settings::default());
        assert_eq!(names(&items), ["a.dmg", "b.PKG", "c.xip"]);
        assert_eq!(items[0].group, "DMG");
        assert_eq!(items[1].group, "PKG");
        assert!(items.iter().all(|i| i.selected));
    }

    #[test]
    fn mail_downloads_direct_entries() {
        let d = tempfile::tempdir().unwrap();
        let h = d.path();
        let base = "Library/Containers/com.apple.mail/Data/Library/Mail Downloads";
        put(h, &format!("{base}/ABC/file.pdf"), 12);
        put(h, &format!("{base}/doc.zip"), 3);
        let items = run(Tool::MailDownloads, h, &[], &Settings::default());
        assert_eq!(names(&items), ["ABC", "doc.zip"]);
        assert_eq!(items[0].size, 12);
    }

    #[test]
    fn screenshots_by_prefix() {
        let d = tempfile::tempdir().unwrap();
        let h = d.path();
        put(h, "Desktop/Screenshot 2024-01-01 at 10.00.png", 10);
        put(h, "Desktop/Capture d’écran 2024.png", 11);
        put(h, "Desktop/Bildschirmfoto 1.jpg", 12);
        put(h, "Desktop/Screen Recording 2024.mov", 50);
        put(h, "Pictures/Screenshots/Screen Shot 1.heic", 13);
        put(h, "Desktop/vacances.png", 10);
        put(h, "Desktop/Screenshot notes.txt", 10);
        let items = run(Tool::Screenshots, h, &[], &Settings::default());
        assert_eq!(items.len(), 5);
        assert_eq!(items[0].group, "Enregistrements");
        assert!(items[1..].iter().all(|i| i.group == "Captures"));
        assert!(items.iter().all(|i| !i.selected));
    }

    #[test]
    fn unwanted_files_threshold_skips_and_periods() {
        let d = tempfile::tempdir().unwrap();
        let h = d.path();
        let s = Settings {
            large_file_bytes: 100,
            ..Settings::default()
        };
        put(h, "Downloads/big.zip", 200);
        put(h, "Movies/sub/film.mkv", 300);
        put(h, "Downloads/small.zip", 50);
        put(h, "Documents/.cache/big.bin", 500);
        put(h, "Pictures/Photos.photoslibrary/big.jpg", 500);
        put(h, "Downloads/Foo.app/Contents/big", 500);
        let items = run(Tool::UnwantedFiles, h, &[], &s);
        assert_eq!(names(&items), ["film.mkv", "big.zip"]);
        assert_eq!(items[0].category, Some(FileCategory::Movies));
        assert!(items.iter().all(|i| !i.selected));
        // Période calculée par rapport à `now` injecté.
        let m = Some(NOW);
        assert_eq!(period_group(NOW, m), "Cette semaine");
        assert_eq!(period_group(NOW, Some(NOW - 10 * DAY)), "Ce mois-ci");
        assert_eq!(period_group(NOW, Some(NOW - 100 * DAY)), "Cette année");
        assert_eq!(period_group(NOW, Some(NOW - 400 * DAY)), "Plus d'un an");
    }

    #[test]
    fn xcode_junk_one_line_per_entry() {
        let d = tempfile::tempdir().unwrap();
        let h = d.path();
        put(h, "Library/Developer/Xcode/DerivedData/Proj-abc/x", 40);
        put(h, "Library/Developer/Xcode/iOS DeviceSupport/17.0/x", 30);
        put(h, "Library/Developer/CoreSimulator/Caches/dyld/x", 20);
        put(h, "Library/Caches/com.apple.dt.Xcode/x", 10);
        let items = run(Tool::XcodeJunk, h, &[], &Settings::default());
        let groups: Vec<_> = items.iter().map(|i| i.group.as_str()).collect();
        assert_eq!(
            groups,
            [
                "DerivedData",
                "iOS DeviceSupport",
                "Caches",
                "com.apple.dt.Xcode"
            ]
        );
        assert!(items.iter().all(|i| i.selected));
    }

    #[test]
    fn missing_home_never_panics() {
        let d = tempfile::tempdir().unwrap();
        let h = d.path().join("nope");
        for t in ALL_TOOLS {
            assert!(run(*t, &h, &[], &Settings::default()).is_empty());
        }
    }

    const ALL_TOOLS: &[Tool] = &[
        Tool::UnusedApps,
        Tool::Remains,
        Tool::Caches,
        Tool::Logs,
        Tool::Browsers,
        Tool::InstallationFiles,
        Tool::MailDownloads,
        Tool::Screenshots,
        Tool::UnwantedFiles,
        Tool::XcodeJunk,
    ];

    /// Scan réel du home (lecture seule). `cargo test -p comete-core real_home -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn real_home_scan() {
        let home = PathBuf::from(std::env::var("HOME").unwrap());
        let s = Settings::default();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        for t in ALL_TOOLS {
            let start = std::time::Instant::now();
            let items = scan(
                *t,
                &ScanContext {
                    home: &home,
                    apps: &[],
                    settings: &s,
                    now,
                },
            );
            let total: u64 = items.iter().map(|i| i.size).sum();
            println!(
                "{t:?}: {} items, {:.1} Mo, {:?}",
                items.len(),
                total as f64 / 1e6,
                start.elapsed()
            );
        }
    }
}
