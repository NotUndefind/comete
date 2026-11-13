//! Recherche des fichiers restants d'une app.

use crate::fsutil;
use crate::model::{App, Leftover, LeftoverKind};
use std::collections::HashSet;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

/// Dossiers de recherche avec leur catégorie. Racines : `home/Library/...` puis
/// `system_root/Library/...` (system_root = "/" en prod, tempdir en test), plus
/// `system_root/private/var/db/receipts` (Receipts) et
/// `home/Library/Containers/com.apple.Safari/Data/Library/Safari/AppExtensions` (Plugins).
pub fn search_locations(home: &Path, system_root: &Path) -> Vec<(PathBuf, LeftoverKind)> {
    use LeftoverKind::*;
    // (sous-dossier de Library, catégorie, côté utilisateur, côté système)
    const DIRS: &[(&str, LeftoverKind, bool, bool)] = &[
        ("Application Support", SupportFiles, true, true),
        ("Application Scripts", SupportFiles, true, false),
        ("Caches", Caches, true, true),
        ("HTTPStorages", Caches, true, false),
        ("WebKit", Caches, true, false),
        ("Cookies", Caches, true, false),
        ("Preferences", Preferences, true, true),
        ("Containers", Containers, true, false),
        ("Group Containers", Containers, true, false),
        ("Logs", Logs, true, true),
        ("Logs/DiagnosticReports", Logs, true, true),
        ("LaunchAgents", LaunchAgents, true, true),
        ("LaunchDaemons", LaunchAgents, false, true),
        ("PrivilegedHelperTools", LaunchAgents, false, true),
        ("Saved Application State", SavedState, true, false),
        ("Internet Plug-Ins", Plugins, true, true),
        ("PreferencePanes", Plugins, true, true),
    ];
    let user_lib = home.join("Library");
    let sys_lib = system_root.join("Library");
    let mut out: Vec<(PathBuf, LeftoverKind)> = DIRS
        .iter()
        .filter(|d| d.2)
        .map(|d| (user_lib.join(d.0), d.1))
        .collect();
    out.extend(DIRS.iter().filter(|d| d.3).map(|d| (sys_lib.join(d.0), d.1)));
    out.push((system_root.join("private/var/db/receipts"), Receipts));
    out.push((
        user_lib.join("Containers/com.apple.Safari/Data/Library/Safari/AppExtensions"),
        Plugins,
    ));
    out
}

/// Vrai si `s` commence par `prefix` (casse ignorée) suivi d'un séparateur ou de la fin.
fn prefix_with_sep(s: &str, prefix: &str, seps: &[char]) -> bool {
    let (s, p) = (s.to_lowercase(), prefix.to_lowercase());
    match s.strip_prefix(&p) {
        Some("") => true,
        Some(rest) => rest.starts_with(seps),
        None => false,
    }
}

/// Extensions tolérées après un bundle id Apple (sinon égalité stricte).
const APPLE_EXTS: &[&str] = &["plist", "savedstate", "binarycookies"];

/// Vrai si `entry_name` (nom de fichier/dossier) appartient à l'app.
/// Règles (éviter les faux positifs !) :
/// - bundle id : égalité, ou préfixe suivi de '.', '-', '_' ou fin ("com.foo.app.plist",
///   "com.foo.app.helper", "com.foo.app_xyz") — insensible à la casse ;
/// - Group Containers : "<TEAMID>.<quelquechose>" si team_id connu, ou se termine par
///   ".<bundle_id>" ;
/// - nom d'app normalisé (fsutil::normalize) égal au nom d'entrée normalisé sans extension,
///   seulement si le nom normalisé fait >= 4 caractères ;
/// - jamais de match pour bundle id commençant par "com.apple." sauf égalité stricte.
pub fn matches(app: &App, entry_name: &str) -> bool {
    let entry = entry_name.trim();
    if entry.is_empty() {
        return false;
    }
    let lower = entry.to_lowercase();
    let bundle = app
        .bundle_id
        .as_deref()
        .map(str::trim)
        .filter(|b| !b.is_empty())
        .map(str::to_lowercase);

    if let Some(b) = &bundle {
        if b.starts_with("com.apple.") {
            // App Apple : égalité stricte (ou + extension connue), aucun match par nom.
            return lower == *b
                || lower
                    .strip_prefix(b.as_str())
                    .and_then(|r| r.strip_prefix('.'))
                    .is_some_and(|ext| APPLE_EXTS.contains(&ext));
        }
        if prefix_with_sep(&lower, b, &['.', '-', '_']) || lower.ends_with(&format!(".{b}")) {
            return true;
        }
    }

    if let Some(team) = app.team_id.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
        if prefix_with_sep(&lower, team, &['.']) && lower.len() > team.len() + 1 {
            return true;
        }
    }

    let name = fsutil::normalize(&app.name);
    if name.chars().count() >= 4 {
        let stem = Path::new(entry)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        if fsutil::normalize(&stem) == name || fsutil::normalize(entry) == name {
            return true;
        }
    }
    false
}

/// Rapports de plantage : "<NomApp>_2026-...ips" ou "<NomApp>-2026-...".
fn matches_report(app: &App, entry_name: &str) -> bool {
    if app.bundle_id.as_deref().is_some_and(|b| b.to_lowercase().starts_with("com.apple.")) {
        return false;
    }
    let name = app.name.trim();
    fsutil::normalize(name).chars().count() >= 4
        && prefix_with_sep(entry_name, name, &['_', '-'])
        && entry_name.len() > name.len() + 1
}

/// Vrai si l'utilisateur courant (propriétaire de `home`) peut écrire dans `dir`.
/// Approximation par bits de mode (groupe ignoré => prudent).
fn writable_by(dir: &Path, uid: Option<u32>) -> bool {
    let Ok(m) = std::fs::metadata(dir) else { return false };
    let mode = m.mode();
    (Some(m.uid()) == uid && mode & 0o200 != 0) || mode & 0o002 != 0
}

fn needs_admin(path: &Path, home: &Path) -> bool {
    if path.starts_with(home) {
        return false;
    }
    let uid = std::fs::metadata(home).ok().map(|m| m.uid());
    let parent_ok = path.parent().is_some_and(|p| writable_by(p, uid));
    let owned = std::fs::symlink_metadata(path).ok().map(|m| m.uid()) == uid;
    !(parent_ok && owned)
}

/// Cherche tous les restes (entrées directes de chaque dossier de `search_locations`,
/// plus 1 niveau dans Preferences/ByHost). Exclut le bundle .app lui-même.
/// selected = kind != ImportantFiles ; needs_admin = hors de `home` et parent non inscriptible.
/// Trié par kind puis taille décroissante.
pub fn find_leftovers(app: &App, home: &Path, system_root: &Path) -> Vec<Leftover> {
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut out = Vec::new();
    for (loc, kind) in search_locations(home, system_root) {
        let is_reports = loc.ends_with("Logs/DiagnosticReports");
        let mut entries = fsutil::children(&loc);
        if kind == LeftoverKind::Preferences {
            entries.extend(fsutil::children(&loc.join("ByHost")));
        }
        for path in entries {
            let name = fsutil::file_name(&path);
            let hit = matches(app, &name) || (is_reports && matches_report(app, &name));
            if !hit || path.starts_with(&app.path) || app.path.starts_with(&path) {
                continue;
            }
            if !seen.insert(path.clone()) {
                continue;
            }
            out.push(Leftover {
                size: fsutil::size_of(&path),
                // Un dossier partagé par l'éditeur (TEAMID.xxx sans le bundle id)
                // peut servir à d'autres apps : jamais pré-coché.
                selected: kind != LeftoverKind::ImportantFiles && !is_shared_team_entry(app, &name),
                needs_admin: needs_admin(&path, home),
                path,
                kind,
            });
        }
    }
    out.sort_by(|a, b| (a.kind as u8).cmp(&(b.kind as u8)).then(b.size.cmp(&a.size)));
    out
}

/// Vrai si l'entrée n'est rattachée à l'app que par le Team ID (sans contenir son bundle id).
fn is_shared_team_entry(app: &App, entry_name: &str) -> bool {
    let lower = entry_name.to_lowercase();
    let team = app.team_id.as_deref().map(|t| t.trim().to_lowercase()).unwrap_or_default();
    let bundle = app.bundle_id.as_deref().map(str::to_lowercase).unwrap_or_default();
    !team.is_empty() && lower.starts_with(&format!("{team}.")) && (bundle.is_empty() || !lower.contains(&bundle))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::AppSource;
    use std::fs;

    fn app(name: &str, bundle: Option<&str>, team: Option<&str>) -> App {
        App {
            name: name.into(),
            bundle_id: bundle.map(Into::into),
            version: None,
            path: PathBuf::from(format!("/Applications/{name}.app")),
            icon_path: None,
            size: 0,
            source: AppSource::Other,
            last_used: None,
            team_id: team.map(Into::into),
        }
    }

    fn touch(p: &Path, len: usize) {
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, vec![0u8; len]).unwrap();
    }

    #[test]
    fn locations_cover_user_and_system() {
        let h = Path::new("/h");
        let s = Path::new("/s");
        let locs = search_locations(h, s);
        let has = |p: &str, k: LeftoverKind| locs.contains(&(PathBuf::from(p), k));
        use LeftoverKind::*;
        assert!(has("/h/Library/Application Support", SupportFiles));
        assert!(has("/h/Library/Application Scripts", SupportFiles));
        assert!(!locs.iter().any(|(p, _)| p == Path::new("/s/Library/Application Scripts")));
        assert!(has("/h/Library/HTTPStorages", Caches));
        assert!(has("/h/Library/Group Containers", Containers));
        assert!(has("/h/Library/Logs/DiagnosticReports", Logs));
        assert!(has("/s/Library/Logs/DiagnosticReports", Logs));
        assert!(has("/s/Library/LaunchDaemons", LaunchAgents));
        assert!(has("/s/Library/PrivilegedHelperTools", LaunchAgents));
        assert!(has("/h/Library/Saved Application State", SavedState));
        assert!(has("/s/Library/Internet Plug-Ins", Plugins));
        assert!(has("/h/Library/PreferencePanes", Plugins));
        assert!(has("/s/private/var/db/receipts", Receipts));
        assert!(has(
            "/h/Library/Containers/com.apple.Safari/Data/Library/Safari/AppExtensions",
            Plugins
        ));
    }

    #[test]
    fn bundle_prefix_needs_separator() {
        let a = app("Foo", Some("com.foo.app"), None);
        assert!(matches(&a, "com.foo.app"));
        assert!(matches(&a, "COM.FOO.APP.plist"));
        assert!(matches(&a, "com.foo.app.helper"));
        assert!(matches(&a, "com.foo.app_xyz"));
        assert!(matches(&a, "com.foo.app-1"));
        assert!(matches(&a, "com.foo.app.bom"));
        assert!(matches(&a, "com.foo.app.savedState"));
        assert!(!matches(&a, "com.foo.application"));
        assert!(!matches(&a, "com.foo.ap"));
        assert!(!matches(&a, "xcom.foo.app"));
        assert!(!matches(&a, ""));
    }

    #[test]
    fn apple_bundles_are_strict() {
        let a = app("Notes", Some("com.apple.Notes"), None);
        assert!(matches(&a, "com.apple.Notes"));
        assert!(matches(&a, "com.apple.Notes.plist"));
        assert!(!matches(&a, "com.apple.NotesFoo"));
        assert!(!matches(&a, "com.apple.Notes.helper"));
        assert!(!matches(&a, "Notes")); // pas de match par nom pour Apple
        assert!(!matches(&a, "group.com.apple.notes"));
    }

    #[test]
    fn name_matching_rules() {
        let go = app("Go", Some("org.golang.go"), None);
        assert!(!matches(&go, "go"));
        assert!(!matches(&go, "Go"));
        let slack = app("Slack", Some("com.tinyspeck.slackmacgap"), None);
        assert!(matches(&slack, "Slack"));
        assert!(matches(&slack, "slack.json"));
        assert!(!matches(&slack, "Slack Helper"));
        assert!(!matches(&slack, "Slacker"));
        let chrome = app("Google Chrome", Some("com.google.Chrome"), None);
        assert!(matches(&chrome, "Google Chrome"));
        assert!(matches(&chrome, "google-chrome"));
        assert!(!matches(&chrome, "Google"));
        // Sans bundle id, seul le nom compte.
        let x = app("Transmit", None, None);
        assert!(matches(&x, "Transmit"));
        assert!(!matches(&x, "com.panic.Transmit5"));
    }

    #[test]
    fn group_containers_rules() {
        let a = app("Foo", Some("com.foo.app"), Some("ABCDE12345"));
        assert!(matches(&a, "ABCDE12345.com.foo.shared"));
        assert!(matches(&a, "group.com.foo.app"));
        assert!(!matches(&a, "ABCDE12345"));
        assert!(!matches(&a, "ABCDE123456.x"));
        assert!(!matches(&a, "ZZZZZ12345.com.foo.other"));
        let no_team = app("Foo", Some("com.foo.app"), None);
        assert!(!matches(&no_team, "ABCDE12345.com.foo.shared"));
    }

    #[test]
    fn diagnostic_reports_by_name() {
        let a = app("Slack", Some("com.tinyspeck.slackmacgap"), None);
        assert!(matches_report(&a, "Slack_2026-01-01-120000_mac.ips"));
        assert!(matches_report(&a, "Slack-2026-01-01.crash"));
        assert!(!matches_report(&a, "Slacker_2026.ips"));
        assert!(!matches_report(&a, "Slack_"));
        assert!(!matches_report(&app("Go", None, None), "Go_2026.ips"));
        assert!(!matches_report(&app("Notes", Some("com.apple.Notes"), None), "Notes_2026.ips"));
    }

    #[test]
    fn find_leftovers_end_to_end() {
        let d = tempfile::tempdir().unwrap();
        let home = d.path().join("home");
        let sys = d.path().join("sys");
        let a = {
            let mut a = app("Slack", Some("com.tinyspeck.slackmacgap"), Some("BQR82RBBHL"));
            a.path = home.join("Applications/Slack.app");
            a
        };
        let lib = home.join("Library");
        touch(&lib.join("Application Support/Slack/big"), 500);
        touch(&lib.join("Caches/com.tinyspeck.slackmacgap/c"), 50);
        touch(&lib.join("Caches/com.tinyspeck.slackmacgapx/c"), 50); // faux positif
        touch(&lib.join("Preferences/com.tinyspeck.slackmacgap.plist"), 10);
        touch(&lib.join("Preferences/ByHost/com.tinyspeck.slackmacgap.1234.plist"), 5);
        touch(&lib.join("Group Containers/BQR82RBBHL.com.tinyspeck.slackmacgap/x"), 7);
        touch(&lib.join("Logs/DiagnosticReports/Slack_2026-01-01.ips"), 3);
        touch(&lib.join("Logs/DiagnosticReports/Other_2026.ips"), 3);
        touch(&lib.join("Saved Application State/com.tinyspeck.slackmacgap.savedState/w"), 2);
        touch(&sys.join("Library/LaunchDaemons/com.tinyspeck.slackmacgap.helper.plist"), 4);
        touch(&sys.join("private/var/db/receipts/com.tinyspeck.slackmacgap.bom"), 8);
        touch(&sys.join("private/var/db/receipts/com.tinyspeck.slackmacgap.plist"), 9);
        // Le bundle lui-même ne doit pas sortir.
        touch(&a.path.join("Contents/Info.plist"), 1);

        let found = find_leftovers(&a, &home, &sys);
        let paths: Vec<_> = found.iter().map(|l| l.path.clone()).collect();
        assert_eq!(found.len(), 10, "{paths:#?}");
        assert!(!paths.iter().any(|p| p.to_string_lossy().contains("slackmacgapx")));
        assert!(!paths.iter().any(|p| p.to_string_lossy().contains("Other_")));
        assert!(paths.contains(&lib.join("Preferences/ByHost/com.tinyspeck.slackmacgap.1234.plist")));
        assert!(found.iter().all(|l| l.selected));
        // Fichiers temporaires à nous : pas besoin d'admin.
        assert!(found.iter().all(|l| !l.needs_admin));
        // Tri : kind puis taille décroissante.
        for w in found.windows(2) {
            let (x, y) = (&w[0], &w[1]);
            assert!((x.kind as u8) < (y.kind as u8) || (x.kind == y.kind && x.size >= y.size));
        }
        let receipts: Vec<_> = found.iter().filter(|l| l.kind == LeftoverKind::Receipts).collect();
        assert_eq!(receipts[0].size, 9);
        assert_eq!(found[0].kind, LeftoverKind::SupportFiles);
        assert_eq!(found[0].size, 500);
    }

    #[test]
    fn needs_admin_when_parent_read_only() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let home = d.path().join("home");
        fs::create_dir_all(&home).unwrap();
        let ro = d.path().join("sys/Library/LaunchDaemons");
        touch(&ro.join("com.foo.app.plist"), 1);
        fs::set_permissions(&ro, fs::Permissions::from_mode(0o555)).unwrap();
        let a = app("Foo", Some("com.foo.app"), None);
        let found = find_leftovers(&a, &home, &d.path().join("sys"));
        fs::set_permissions(&ro, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(found.len(), 1);
        assert!(found[0].needs_admin);
    }

    #[test]
    fn missing_dirs_give_nothing() {
        let d = tempfile::tempdir().unwrap();
        let a = app("Foo", Some("com.foo.app"), None);
        assert!(find_leftovers(&a, &d.path().join("h"), &d.path().join("s")).is_empty());
    }

    /// Vérification manuelle sur le vrai disque (lecture seule, rien n'est supprimé).
    #[test]
    #[ignore]
    fn real_leftovers() {
        use crate::{apps, model::Settings};
        let home = PathBuf::from(std::env::var("HOME").unwrap());
        let s = Settings::default();
        let list = apps::list_apps(&apps::app_roots(&home, &s), &home, &s);
        for mut a in list.into_iter().take(8) {
            apps::enrich_team_id(&mut a);
            let found = find_leftovers(&a, &home, Path::new("/"));
            println!("== {} ({:?}, team {:?}) : {} restes", a.name, a.bundle_id, a.team_id, found.len());
            for l in found {
                println!("   {:?} {:>10} admin={} {}", l.kind, l.size, l.needs_admin, l.path.display());
            }
        }
    }

    #[test]
    fn shared_team_container_is_found_but_not_preselected() {
        let d = tempfile::tempdir().unwrap();
        let home = d.path().join("home");
        let gc = home.join("Library/Group Containers");
        fs::create_dir_all(gc.join("UBF8T346G9.Office")).unwrap();
        fs::create_dir_all(gc.join("UBF8T346G9.com.microsoft.Word")).unwrap();
        let a = app("Microsoft Word", Some("com.microsoft.Word"), Some("UBF8T346G9"));
        let found = find_leftovers(&a, &home, &d.path().join("sys"));
        let office = found.iter().find(|l| l.path.ends_with("UBF8T346G9.Office")).unwrap();
        let word = found.iter().find(|l| l.path.ends_with("UBF8T346G9.com.microsoft.Word")).unwrap();
        assert!(!office.selected);
        assert!(word.selected);
    }
}
