//! Test de bout en bout sur le VRAI disque, avec une app factice créée pour l'occasion.
//! Lancer : cargo test -p comete-core --test e2e_real_disk -- --ignored --nocapture

use comete_core::{apps, history, leftovers, remove, LeftoverKind, RemoveMode, Settings};
use std::fs;
use std::path::{Path, PathBuf};

const BUNDLE: &str = "com.julesbourin.cometetest";

fn write_plist(app: &Path) {
    let mut d = plist::Dictionary::new();
    d.insert("CFBundleName".into(), "CometeTest".into());
    d.insert("CFBundleIdentifier".into(), BUNDLE.into());
    d.insert("CFBundleShortVersionString".into(), "1.0".into());
    fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
    fs::write(app.join("Contents/MacOS/CometeTest"), b"#!/bin/sh\n").unwrap();
    plist::Value::Dictionary(d).to_file_xml(app.join("Contents/Info.plist")).unwrap();
}

#[test]
#[ignore]
fn uninstall_fake_app_end_to_end() {
    let home = PathBuf::from(std::env::var("HOME").unwrap());
    let app = home.join("Applications/CometeTest.app");
    let fakes = [
        home.join("Library/Caches").join(BUNDLE),
        home.join("Library/Application Support/CometeTest"),
        home.join("Library/Preferences").join(format!("{BUNDLE}.plist")),
        home.join("Library/Saved Application State").join(format!("{BUNDLE}.savedState")),
    ];
    write_plist(&app);
    for f in &fakes {
        if f.extension().is_some_and(|e| e == "plist") {
            fs::write(f, vec![1u8; 2048]).unwrap();
        } else {
            fs::create_dir_all(f).unwrap();
            fs::write(f.join("data"), vec![1u8; 4096]).unwrap();
        }
    }

    // 1. L'app apparaît dans l'inventaire (dossier ~/Applications)
    let s = Settings::default();
    let listed = apps::list_apps(&apps::app_roots(&home, &s), &home, &s);
    let found = listed.iter().find(|a| a.bundle_id.as_deref() == Some(BUNDLE)).expect("app listée");
    println!("app trouvée : {} {:?} source={:?} taille={}", found.name, found.version, found.source, found.size);

    // 2. Restes détectés
    let lefts = leftovers::find_leftovers(found, &home, Path::new("/"));
    for l in &lefts {
        println!("  reste {:?} {} ({} o, coché={})", l.kind, l.path.display(), l.size, l.selected);
    }
    for f in &fakes {
        assert!(lefts.iter().any(|l| &l.path == f), "reste manquant : {}", f.display());
    }
    assert!(lefts.iter().any(|l| l.kind == LeftoverKind::Caches));

    // 3. Suppression réelle via la Corbeille
    let mut targets = vec![app.clone()];
    targets.extend(lefts.iter().map(|l| l.path.clone()));
    let report = remove::remove_paths(&targets, RemoveMode::Trash, &home);
    println!("supprimés={} échecs={:?} libérés={} o", report.removed.len(), report.failed, report.freed);
    assert!(report.failed.is_empty());
    assert!(!app.exists());
    assert!(fakes.iter().all(|f| !f.exists()));

    // 4. Historique dans un fichier temporaire
    let hist = std::env::temp_dir().join("comete-e2e-history.json");
    let _ = fs::remove_file(&hist);
    history::append(
        &hist,
        comete_core::HistoryEntry {
            date: 0,
            title: "CometeTest".into(),
            bundle_id: Some(BUNDLE.into()),
            mode: RemoveMode::Trash,
            paths: report.removed.clone(),
            freed: report.freed,
        },
    )
    .unwrap();
    assert_eq!(history::load(&hist).len(), 1);
    let _ = fs::remove_file(&hist);
}
