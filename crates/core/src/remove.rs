//! Suppression de fichiers.

use crate::fsutil;
use crate::model::{RemoveFailure, RemoveMode, RemoveReport};
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

/// Normalisation lexicale (sans toucher au disque) : retire ".", résout "..".
/// None si le chemin est relatif.
fn lexical(path: &Path) -> Option<PathBuf> {
    if !path.is_absolute() {
        return None;
    }
    let mut out = PathBuf::from("/");
    for c in path.components() {
        match c {
            Component::Normal(n) => out.push(n),
            Component::ParentDir => {
                out.pop();
            }
            _ => {}
        }
    }
    Some(out)
}

/// Clé de comparaison : APFS est insensible à la casse.
fn key(p: &Path) -> String {
    p.to_string_lossy().to_lowercase()
}

/// Racines dont tout le sous-arbre est intouchable.
const PROTECTED_TREES: &[&str] = &["/System", "/bin", "/sbin", "/usr/bin", "/usr/sbin", "/usr/lib", "/usr/libexec", "/usr/share"];

/// Chemins exacts protégés (en plus des racines de 1er niveau et des dossiers de recherche).
const PROTECTED_EXACT: &[&str] = &[
    "/Applications/Utilities",
    "/usr",
    "/usr/local",
    "/usr/local/bin",
    "/usr/local/lib",
    "/opt/homebrew",
    "/private/var",
    "/private/etc",
    "/private/tmp",
    "/private/var/db",
    "/private/var/folders",
    "/Users/Shared",
];

/// Dossiers standards directement dans home.
const HOME_STANDARD: &[&str] = &[
    "Library", "Documents", "Desktop", "Downloads", "Movies", "Music", "Pictures", "Public",
    "Applications", ".Trash", ".ssh", ".config", ".local", ".cache",
];

/// Vrai pour les chemins qu'on ne doit jamais supprimer en bloc (racines système,
/// home, dossiers standards de home, ~/Library et ses sous-dossiers directs standards).
pub fn is_protected(path: &Path, home: &Path) -> bool {
    let Some(p) = lexical(path) else { return true };
    let k = key(&p);
    // "/" et tout dossier de 1er niveau (/Applications, /Library, /Users...).
    if p.components().count() <= 2 {
        return true;
    }
    if PROTECTED_TREES.iter().any(|t| {
        let t = t.to_lowercase();
        k == t || k.starts_with(&format!("{t}/"))
    }) {
        return true;
    }
    if PROTECTED_EXACT.iter().any(|e| k == e.to_lowercase()) {
        return true;
    }
    let Some(home) = lexical(home) else { return true };
    // home et ses parents.
    if home.starts_with(&p) || key(&home).starts_with(&format!("{k}/")) || key(&home) == k {
        return true;
    }
    let parent_key = p.parent().map(key).unwrap_or_default();
    // Dossiers standards de home.
    if parent_key == key(&home) && HOME_STANDARD.iter().any(|s| fsutil::file_name(&p).eq_ignore_ascii_case(s)) {
        return true;
    }
    // Tout enfant direct de ~/Library ou /Library (Caches, Preferences, Fonts...).
    if parent_key == key(&home.join("Library")) || parent_key == "/library" {
        return true;
    }
    // Dossiers de recherche plus profonds (Logs/DiagnosticReports, receipts, ByHost...).
    let mut locs: Vec<PathBuf> = crate::leftovers::search_locations(&home, Path::new("/"))
        .into_iter()
        .map(|(l, _)| l)
        .collect();
    locs.push(home.join("Library/Preferences/ByHost"));
    locs.push(PathBuf::from("/Library/Preferences/ByHost"));
    locs.iter().any(|l| key(l) == k)
}

/// Supprime chaque chemin : Trash => crate `trash` ; Permanent => remove_dir_all / remove_file.
/// Calcule la taille AVANT suppression pour `freed`. Une erreur de permission
/// => RemoveFailure { needs_admin: true }. Ne s'arrête jamais à la première erreur.
/// Refuse (failure) tout chemin "dangereux" : "/", home lui-même, /System, /Applications,
/// ~/Library, ~/Documents, ~/Desktop etc. (voir `is_protected`).
/// Corbeille via l'API native (NSFileManager) : pas besoin de piloter le Finder,
/// donc aucune demande d'autorisation « contrôler Finder » (Automation).
fn to_trash(path: &Path) -> Result<(), trash::Error> {
    #[cfg(target_os = "macos")]
    {
        use trash::macos::{DeleteMethod, TrashContextExtMacos};
        let mut ctx = trash::TrashContext::default();
        ctx.set_delete_method(DeleteMethod::NsFileManager);
        ctx.delete(path)
    }
    #[cfg(not(target_os = "macos"))]
    {
        trash::delete(path)
    }
}

/// Comme `remove_paths`, mais appelle `on_progress(faits, total)` après chaque chemin
/// (pour afficher une barre de progression).
pub fn remove_paths_with(
    paths: &[PathBuf],
    mode: RemoveMode,
    home: &Path,
    mut on_progress: impl FnMut(usize, usize),
) -> RemoveReport {
    let mut report = RemoveReport::default();
    for (i, path) in paths.iter().enumerate() {
        let r = remove_paths(std::slice::from_ref(path), mode, home);
        report.removed.extend(r.removed);
        report.failed.extend(r.failed);
        report.freed += r.freed;
        on_progress(i + 1, paths.len());
    }
    report
}

pub fn remove_paths(paths: &[PathBuf], mode: RemoveMode, home: &Path) -> RemoveReport {
    let mut report = RemoveReport::default();
    for path in paths {
        let fail = |reason: String, needs_admin: bool| RemoveFailure { path: path.clone(), reason, needs_admin };
        if is_protected(path, home) {
            report.failed.push(fail("chemin protégé".into(), false));
            continue;
        }
        let meta = match std::fs::symlink_metadata(path) {
            Ok(m) => m,
            Err(e) if e.kind() == ErrorKind::NotFound => {
                report.failed.push(fail("introuvable".into(), false));
                continue;
            }
            Err(e) => {
                let admin = e.kind() == ErrorKind::PermissionDenied;
                report.failed.push(fail(e.to_string(), admin));
                continue;
            }
        };
        let size = fsutil::size_of(path);
        let result: Result<(), (String, bool)> = match mode {
            RemoveMode::Permanent => {
                let r = if meta.is_dir() { std::fs::remove_dir_all(path) } else { std::fs::remove_file(path) };
                r.map_err(|e| (e.to_string(), e.kind() == ErrorKind::PermissionDenied))
            }
            RemoveMode::Trash => to_trash(path).map_err(|e| {
                let msg = format!("{e:?}");
                (msg.clone(), looks_like_permission(&msg))
            }),
        };
        match result {
            Ok(()) => {
                report.freed += size;
                report.removed.push(path.clone());
            }
            Err((reason, admin)) => report.failed.push(fail(reason, admin)),
        }
    }
    report
}

/// Heuristique sur les messages d'erreur de `trash`/Finder.
fn looks_like_permission(msg: &str) -> bool {
    let m = msg.to_lowercase();
    ["permission", "not permitted", "privilege", "-5000", "-8058", "code: 13", "code: 1 "]
        .iter()
        .any(|s| m.contains(s))
}

/// Échappe une chaîne pour un littéral AppleScript.
fn applescript_str(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Script Finder : `delete {POSIX file "...", ...}` (Finder demande lui-même le mot de passe).
fn finder_script(paths: &[PathBuf]) -> String {
    let items: Vec<String> = paths
        .iter()
        .map(|p| format!("POSIX file {}", applescript_str(&p.to_string_lossy())))
        .collect();
    format!("tell application \"Finder\" to delete {{{}}}", items.join(", "))
}

/// Supprime via le Finder avec élévation (AppleScript `tell application "Finder" to delete`
/// ou `do shell script ... with administrator privileges` vers la corbeille).
/// Utilisé pour les échecs needs_admin. macOS seulement.
pub fn remove_with_admin(paths: &[PathBuf]) -> RemoveReport {
    let mut report = RemoveReport::default();
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/var/empty"));
    let mut todo: Vec<(PathBuf, u64)> = Vec::new();
    for p in paths {
        if is_protected(p, &home) {
            report.failed.push(RemoveFailure { path: p.clone(), reason: "chemin protégé".into(), needs_admin: false });
        } else if std::fs::symlink_metadata(p).is_err() {
            report.failed.push(RemoveFailure { path: p.clone(), reason: "introuvable".into(), needs_admin: false });
        } else {
            todo.push((p.clone(), fsutil::size_of(p)));
        }
    }
    if todo.is_empty() {
        return report;
    }
    let list: Vec<PathBuf> = todo.iter().map(|(p, _)| p.clone()).collect();
    let err = match Command::new("osascript").arg("-e").arg(finder_script(&list)).output() {
        Ok(o) if o.status.success() => String::new(),
        Ok(o) => String::from_utf8_lossy(&o.stderr).trim().to_string(),
        Err(e) => e.to_string(),
    };
    // Bilan réel : ce qui n'existe plus a été supprimé.
    for (p, size) in todo {
        if std::fs::symlink_metadata(&p).is_err() {
            report.freed += size;
            report.removed.push(p);
        } else {
            let reason = if err.is_empty() { "toujours présent".into() } else { err.clone() };
            report.failed.push(RemoveFailure { path: p, reason, needs_admin: true });
        }
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn protected_paths() {
        let home = Path::new("/Users/jo");
        for p in [
            "/", "/System", "/System/Library/Foo", "/Applications", "/applications", "/Library",
            "/Users", "/Users/jo", "/Users/jo/", "/Users/jo/Library", "/Users/jo/Documents",
            "/Users/jo/Desktop", "/Users/jo/Library/Caches", "/Users/jo/Library/Preferences",
            "/Users/jo/Library/Application Support", "/Users/jo/Library/Logs/DiagnosticReports",
            "/Users/jo/Library/Preferences/ByHost", "/Library/Caches", "/Library/LaunchDaemons",
            "/private/var/db/receipts", "/usr/bin/ls", "/Applications/Utilities",
            "/Users/jo/Library/Caches/..", "relative/path", "", "/foo",
        ] {
            assert!(is_protected(Path::new(p), home), "devrait être protégé : {p:?}");
        }
        for p in [
            "/Applications/Slack.app", "/Users/jo/Library/Caches/com.foo.app",
            "/Users/jo/Library/Preferences/com.foo.app.plist", "/Library/LaunchDaemons/com.foo.helper.plist",
            "/private/var/db/receipts/com.foo.app.bom", "/Users/jo/Documents/x.txt",
            "/Users/jo/Library/Application Support/Slack",
        ] {
            assert!(!is_protected(Path::new(p), home), "ne devrait pas être protégé : {p:?}");
        }
    }

    #[test]
    fn permanent_removes_files_and_dirs_and_counts_freed() {
        let d = tempfile::tempdir().unwrap();
        let home = d.path().join("home");
        let dir = d.path().join("junk/dir");
        fs::create_dir_all(dir.join("sub")).unwrap();
        fs::write(dir.join("sub/a"), vec![0u8; 30]).unwrap();
        let file = d.path().join("junk/file.bin");
        fs::write(&file, vec![0u8; 12]).unwrap();
        let missing = d.path().join("junk/missing");
        let r = remove_paths(&[dir.clone(), missing.clone(), file.clone()], RemoveMode::Permanent, &home);
        assert_eq!(r.removed, vec![dir.clone(), file.clone()]);
        assert_eq!(r.freed, 42);
        assert_eq!(r.failed.len(), 1);
        assert_eq!(r.failed[0].path, missing);
        assert!(!dir.exists() && !file.exists());
    }

    #[test]
    fn permanent_refuses_protected_and_continues() {
        let d = tempfile::tempdir().unwrap();
        let home = d.path().to_path_buf();
        let lib = home.join("Library");
        fs::create_dir_all(&lib).unwrap();
        let ok = home.join("tmpfile");
        fs::write(&ok, b"abc").unwrap();
        let r = remove_paths(&[lib.clone(), home.clone(), ok.clone()], RemoveMode::Permanent, &home);
        assert!(lib.exists() && home.exists());
        assert_eq!(r.removed, vec![ok]);
        assert_eq!(r.failed.len(), 2);
        assert!(r.failed.iter().all(|f| !f.needs_admin && f.reason.contains("protégé")));
    }

    #[test]
    fn permission_error_flags_needs_admin() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let ro = d.path().join("ro");
        fs::create_dir_all(&ro).unwrap();
        let f = ro.join("locked");
        fs::write(&f, b"x").unwrap();
        fs::set_permissions(&ro, fs::Permissions::from_mode(0o555)).unwrap();
        let r = remove_paths(std::slice::from_ref(&f), RemoveMode::Permanent, &d.path().join("home"));
        fs::set_permissions(&ro, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(r.removed.is_empty());
        assert_eq!(r.failed.len(), 1);
        assert!(r.failed[0].needs_admin);
        assert_eq!(r.freed, 0);
    }

    #[test]
    fn finder_script_escapes() {
        let s = finder_script(&[PathBuf::from("/a/b\"c"), PathBuf::from("/x\\y")]);
        assert_eq!(s, r#"tell application "Finder" to delete {POSIX file "/a/b\"c", POSIX file "/x\\y"}"#);
        assert!(looks_like_permission("Os { code: 13, description: \"Permission denied\" }"));
        assert!(!looks_like_permission("Unknown { description: \"boom\" }"));
    }

    /// Utilise la vraie corbeille : lancer à la main.
    #[test]
    #[ignore]
    fn trash_mode_moves_to_trash() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("comete-trash-test.txt");
        fs::write(&f, b"hello").unwrap();
        let r = remove_paths(std::slice::from_ref(&f), RemoveMode::Trash, &d.path().join("home"));
        assert_eq!(r.removed, vec![f.clone()]);
        assert_eq!(r.freed, 5);
        assert!(!f.exists());
    }

    #[test]
    fn progress_is_reported_after_each_path() {
        let d = tempfile::tempdir().unwrap();
        let home = d.path().join("home");
        let dir = home.join("Downloads/x");
        std::fs::create_dir_all(&dir).unwrap();
        let a = dir.join("a");
        let b = dir.join("b");
        std::fs::write(&a, b"1").unwrap();
        std::fs::write(&b, b"22").unwrap();
        let mut seen = vec![];
        let r = remove_paths_with(&[a.clone(), b.clone(), dir.join("missing")], RemoveMode::Permanent, &home, |done, total| {
            seen.push((done, total))
        });
        assert_eq!(seen, vec![(1, 3), (2, 3), (3, 3)]);
        assert_eq!(r.removed, vec![a, b]);
        assert_eq!(r.failed.len(), 1);
        assert_eq!(r.freed, 3);
    }
}
