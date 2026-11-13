//! Inventaire des applications installées.

use crate::fsutil;
use crate::model::{App, AppSource, Settings};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::UNIX_EPOCH;

/// Dossiers d'apps à scanner selon les réglages.
/// Toujours `/Applications` ; plus `/System/Applications` si include_apple_apps ;
/// plus `~/Applications` si include_user_apps. Les sous-dossiers (ex. Utilities, ou
/// dossiers d'éditeurs type "Adobe ...") sont parcourus sur 2 niveaux.
pub fn app_roots(home: &Path, settings: &Settings) -> Vec<PathBuf> {
    let mut roots = vec![PathBuf::from("/Applications")];
    if settings.include_apple_apps {
        roots.push(PathBuf::from("/System/Applications"));
    }
    if settings.include_user_apps {
        roots.push(home.join("Applications"));
    }
    roots
}

fn is_app_bundle(path: &Path) -> bool {
    path.extension()
        .map(|e| e.eq_ignore_ascii_case("app"))
        .unwrap_or(false)
}

/// Lit une clé texte du dictionnaire Info.plist (vide => None).
fn plist_str(dict: Option<&plist::Dictionary>, key: &str) -> Option<String> {
    dict?
        .get(key)?
        .as_string()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
}

/// Résout le .icns : CFBundleIconFile (extension facultative), sinon CFBundleIconName.
fn icon_path(bundle: &Path, dict: Option<&plist::Dictionary>) -> Option<PathBuf> {
    let res = bundle.join("Contents/Resources");
    ["CFBundleIconFile", "CFBundleIconName"]
        .iter()
        .filter_map(|k| plist_str(dict, k))
        .map(|name| {
            if Path::new(&name).extension().is_some() {
                res.join(name)
            } else {
                res.join(format!("{name}.icns"))
            }
        })
        .find(|p| p.is_file())
}

fn detect_source(path: &Path, bundle_id: Option<&str>, home: &Path) -> AppSource {
    if path.join("Contents/_MASReceipt").exists() {
        AppSource::AppStore
    } else if path.starts_with("/System")
        || bundle_id.is_some_and(|b| b.to_ascii_lowercase().starts_with("com.apple."))
    {
        AppSource::Apple
    } else if path
        .parent()
        .is_some_and(|p| fsutil::file_name(p).eq_ignore_ascii_case("Utilities"))
    {
        AppSource::Utility
    } else if path.starts_with(home) {
        AppSource::User
    } else {
        AppSource::Other
    }
}

/// Lit un bundle `.app` (Info.plist : CFBundleName/CFBundleDisplayName, CFBundleIdentifier,
/// CFBundleShortVersionString, CFBundleIconFile/CFBundleIconName -> Contents/Resources/<x>.icns).
/// Source : _MASReceipt => AppStore ; sous /System ou bundle com.apple.* => Apple ;
/// dossier parent "Utilities" => Utility ; sous `home` => User ; sinon Other.
/// `size` = fsutil::size_of. `last_used`/`team_id` : None ici (remplis par enrich_*).
pub fn read_bundle(path: &Path, home: &Path) -> Option<App> {
    if !is_app_bundle(path) || !path.is_dir() {
        return None;
    }
    // Plist absent/illisible (ex. apps iOS « wrappées ») : on garde l'app avec son nom de fichier.
    let value = plist::Value::from_file(path.join("Contents/Info.plist")).ok();
    let dict = value.as_ref().and_then(plist::Value::as_dictionary);
    let stem = path.file_stem()?.to_string_lossy().into_owned();
    let name = plist_str(dict, "CFBundleDisplayName")
        .or_else(|| plist_str(dict, "CFBundleName"))
        .unwrap_or(stem);
    let bundle_id = plist_str(dict, "CFBundleIdentifier");
    let source = detect_source(path, bundle_id.as_deref(), home);
    Some(App {
        name,
        version: plist_str(dict, "CFBundleShortVersionString"),
        icon_path: icon_path(path, dict),
        size: fsutil::size_of(path),
        path: path.to_path_buf(),
        bundle_id,
        source,
        last_used: None,
        team_id: None,
    })
}

/// Bundles .app d'une racine, sur 2 niveaux (racine + sous-dossiers non-.app).
fn bundles_in(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for child in fsutil::children(root) {
        if is_app_bundle(&child) {
            out.push(child);
        } else if child.is_dir() {
            out.extend(fsutil::children(&child).into_iter().filter(|p| is_app_bundle(p)));
        }
    }
    out
}

/// Liste toutes les apps des racines, filtrées par réglages (Apple / Utility),
/// triées par nom (insensible à la casse), sans doublons de chemin.
pub fn list_apps(roots: &[PathBuf], home: &Path, settings: &Settings) -> Vec<App> {
    let mut seen = HashSet::new();
    let mut apps: Vec<App> = roots
        .iter()
        .flat_map(|r| bundles_in(r))
        .filter(|p| seen.insert(p.canonicalize().unwrap_or_else(|_| p.clone())))
        .filter_map(|p| read_bundle(&p, home))
        .filter(|a| match a.source {
            AppSource::Apple => settings.include_apple_apps,
            AppSource::Utility => settings.include_utilities,
            AppSource::User => settings.include_user_apps,
            _ => true,
        })
        .collect();
    apps.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.path.cmp(&b.path))
    });
    apps
}

/// Parse la sortie de `mdls -raw` ("2026-01-01 12:00:00 +0000" ou "(null)").
fn parse_mdls_date(out: &str) -> Option<i64> {
    chrono::DateTime::parse_from_str(out.trim(), "%Y-%m-%d %H:%M:%S %z")
        .ok()
        .map(|d| d.timestamp())
}

/// Date d'accès du premier binaire de Contents/MacOS.
fn binary_atime(app_path: &Path) -> Option<i64> {
    let bin = fsutil::children(&app_path.join("Contents/MacOS"))
        .into_iter()
        .find(|p| p.is_file())?;
    let t = std::fs::metadata(bin).ok()?.accessed().ok()?;
    Some(t.duration_since(UNIX_EPOCH).ok()?.as_secs() as i64)
}

/// Remplit last_used via `mdls -raw -name kMDItemLastUsedDate` (macOS uniquement ;
/// fallback : date d'accès du binaire). Ne doit jamais paniquer.
pub fn enrich_last_used(app: &mut App) {
    let from_mdls = Command::new("mdls")
        .args(["-raw", "-name", "kMDItemLastUsedDate"])
        .arg(&app.path)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| parse_mdls_date(&String::from_utf8_lossy(&o.stdout)));
    app.last_used = from_mdls.or_else(|| binary_atime(&app.path));
}

/// Extrait "TeamIdentifier=XXXX" de la sortie de `codesign -dv` ("not set" => None).
fn parse_team_id(out: &str) -> Option<String> {
    out.lines()
        .find_map(|l| l.trim().strip_prefix("TeamIdentifier="))
        .map(str::trim)
        .filter(|t| !t.is_empty() && !t.eq_ignore_ascii_case("not set"))
        .map(String::from)
}

/// Remplit team_id via `codesign -dv` (ligne "TeamIdentifier="). Ne doit jamais paniquer.
pub fn enrich_team_id(app: &mut App) {
    // codesign écrit ses infos sur stderr.
    app.team_id = Command::new("codesign")
        .arg("-dv")
        .arg(&app.path)
        .output()
        .ok()
        .and_then(|o| parse_team_id(&String::from_utf8_lossy(&o.stderr)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// Fabrique un faux bundle avec un Info.plist XML.
    fn make_app(dir: &Path, file: &str, keys: &[(&str, &str)]) -> PathBuf {
        let app = dir.join(file);
        fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
        fs::create_dir_all(app.join("Contents/Resources")).unwrap();
        let mut dict = plist::Dictionary::new();
        for (k, v) in keys {
            dict.insert((*k).into(), plist::Value::String((*v).into()));
        }
        plist::Value::Dictionary(dict)
            .to_file_xml(app.join("Contents/Info.plist"))
            .unwrap();
        fs::write(app.join("Contents/MacOS/bin"), vec![0u8; 100]).unwrap();
        app
    }

    fn all_settings() -> Settings {
        Settings {
            include_apple_apps: true,
            include_utilities: true,
            include_user_apps: true,
            ..Settings::default()
        }
    }

    #[test]
    fn app_roots_follow_settings() {
        let home = Path::new("/Users/x");
        let s = Settings { include_apple_apps: false, include_user_apps: false, ..Settings::default() };
        assert_eq!(app_roots(home, &s), vec![PathBuf::from("/Applications")]);
        let r = app_roots(home, &all_settings());
        assert!(r.contains(&PathBuf::from("/System/Applications")));
        assert!(r.contains(&PathBuf::from("/Users/x/Applications")));
    }

    #[test]
    fn read_bundle_reads_plist_fields_and_icon_without_extension() {
        let d = tempfile::tempdir().unwrap();
        let app = make_app(
            d.path(),
            "Slack.app",
            &[
                ("CFBundleName", "Slack"),
                ("CFBundleIdentifier", "com.tinyspeck.slackmacgap"),
                ("CFBundleShortVersionString", "4.1"),
                ("CFBundleIconFile", "electron"),
            ],
        );
        fs::write(app.join("Contents/Resources/electron.icns"), b"icns").unwrap();
        let a = read_bundle(&app, Path::new("/nonexistent-home")).unwrap();
        assert_eq!(a.name, "Slack");
        assert_eq!(a.bundle_id.as_deref(), Some("com.tinyspeck.slackmacgap"));
        assert_eq!(a.version.as_deref(), Some("4.1"));
        assert_eq!(a.icon_path, Some(app.join("Contents/Resources/electron.icns")));
        assert_eq!(a.source, AppSource::Other);
        assert!(a.size >= 100);
        assert_eq!(a.last_used, None);
        assert_eq!(a.team_id, None);
    }

    #[test]
    fn read_bundle_prefers_display_name_and_icon_name_fallback() {
        let d = tempfile::tempdir().unwrap();
        let app = make_app(
            d.path(),
            "X.app",
            &[("CFBundleName", "x"), ("CFBundleDisplayName", "Mon X"), ("CFBundleIconName", "AppIcon")],
        );
        fs::write(app.join("Contents/Resources/AppIcon.icns"), b"i").unwrap();
        let a = read_bundle(&app, d.path()).unwrap();
        assert_eq!(a.name, "Mon X");
        assert_eq!(a.icon_path, Some(app.join("Contents/Resources/AppIcon.icns")));
    }

    #[test]
    fn read_bundle_missing_icon_or_plist() {
        let d = tempfile::tempdir().unwrap();
        let app = make_app(d.path(), "A.app", &[("CFBundleIconFile", "nope.icns")]);
        assert_eq!(read_bundle(&app, d.path()).unwrap().icon_path, None);
        // Sans Info.plist : nom = nom de fichier.
        let bare = d.path().join("Bare.app");
        fs::create_dir_all(&bare).unwrap();
        let a = read_bundle(&bare, d.path()).unwrap();
        assert_eq!(a.name, "Bare");
        assert_eq!(a.bundle_id, None);
        // Pas un bundle.
        assert!(read_bundle(&d.path().join("missing.app"), d.path()).is_none());
        fs::create_dir_all(d.path().join("folder")).unwrap();
        assert!(read_bundle(&d.path().join("folder"), d.path()).is_none());
    }

    #[test]
    fn source_detection() {
        let d = tempfile::tempdir().unwrap();
        let home = d.path().join("home");
        let other = d.path().join("apps");
        let mas = make_app(&other, "Mas.app", &[("CFBundleIdentifier", "com.foo.mas")]);
        fs::write(mas.join("Contents/_MASReceipt"), b"").unwrap();
        let apple = make_app(&other, "Notes.app", &[("CFBundleIdentifier", "com.apple.Notes")]);
        let util = make_app(&other.join("Utilities"), "U.app", &[("CFBundleIdentifier", "com.foo.u")]);
        let user = make_app(&home.join("Applications"), "Me.app", &[]);
        let plain = make_app(&other, "P.app", &[]);
        let src = |p: &Path| read_bundle(p, &home).unwrap().source;
        assert_eq!(src(&mas), AppSource::AppStore);
        assert_eq!(src(&apple), AppSource::Apple);
        assert_eq!(src(&util), AppSource::Utility);
        assert_eq!(src(&user), AppSource::User);
        assert_eq!(src(&plain), AppSource::Other);
    }

    #[test]
    fn list_apps_scans_two_levels_filters_and_sorts() {
        let d = tempfile::tempdir().unwrap();
        let home = d.path().join("home");
        let root = d.path().join("Applications");
        make_app(&root, "zeta.app", &[("CFBundleName", "zeta")]);
        make_app(&root, "Alpha.app", &[("CFBundleName", "Alpha")]);
        make_app(&root.join("Adobe Suite"), "Beta.app", &[("CFBundleName", "Beta")]);
        make_app(&root.join("Utilities"), "Util.app", &[("CFBundleName", "Util")]);
        make_app(&root, "Notes.app", &[("CFBundleIdentifier", "com.apple.Notes")]);
        // 3e niveau : ignoré.
        make_app(&root.join("a/b"), "Deep.app", &[]);
        fs::write(root.join("readme.txt"), b"x").unwrap();

        let roots = vec![root.clone(), root.clone(), d.path().join("missing")];
        let names: Vec<_> = list_apps(&roots, &home, &all_settings()).into_iter().map(|a| a.name).collect();
        assert_eq!(names, vec!["Alpha", "Beta", "Notes", "Util", "zeta"]);

        let s = Settings { include_apple_apps: false, include_utilities: false, ..Settings::default() };
        let names: Vec<_> = list_apps(&roots, &home, &s).into_iter().map(|a| a.name).collect();
        assert_eq!(names, vec!["Alpha", "Beta", "zeta"]);
    }

    #[test]
    fn parsers() {
        assert_eq!(parse_mdls_date("2026-01-01 00:00:00 +0000\n"), Some(1767225600));
        assert_eq!(parse_mdls_date("(null)"), None);
        let err = "Executable=/x\nIdentifier=com.foo\nTeamIdentifier=ABCDE12345\nSealed Resources=none\n";
        assert_eq!(parse_team_id(err).as_deref(), Some("ABCDE12345"));
        assert_eq!(parse_team_id("TeamIdentifier=not set\n"), None);
        assert_eq!(parse_team_id("code object is not signed at all"), None);
    }

    #[test]
    fn enrich_never_panics_on_fake_bundle() {
        let d = tempfile::tempdir().unwrap();
        let app = make_app(d.path(), "F.app", &[]);
        let mut a = read_bundle(&app, d.path()).unwrap();
        enrich_team_id(&mut a);
        assert_eq!(a.team_id, None);
        enrich_last_used(&mut a);
        // Fallback sur l'atime du binaire factice.
        assert!(a.last_used.is_some());
        let mut ghost = a.clone();
        ghost.path = d.path().join("ghost.app");
        enrich_last_used(&mut ghost);
        enrich_team_id(&mut ghost);
        assert_eq!(ghost.last_used, None);
    }

    /// Vérification manuelle sur le vrai disque (lecture seule).
    #[test]
    #[ignore]
    fn real_applications() {
        let home = PathBuf::from(std::env::var("HOME").unwrap());
        let s = all_settings();
        let apps = list_apps(&app_roots(&home, &s), &home, &s);
        for mut a in apps.into_iter().take(15) {
            enrich_last_used(&mut a);
            enrich_team_id(&mut a);
            println!("{:?} {:?} {:?} {:?} {} {:?} {:?}", a.name, a.bundle_id, a.version, a.source, a.size, a.last_used, a.team_id);
        }
    }
}
