//! Vue « Stockage » : espace du disque et répartition par catégorie.
//!
//! Les tailles sont la place réellement occupée (blocs alloués), pas la taille
//! logique : un fichier iCloud non téléchargé compte donc pour ~0.

use crate::fsutil;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskInfo {
    pub name: String,
    pub total: u64,
    pub available: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageCategory {
    pub id: String,
    pub label: String,
    /// Dossiers mesurés (seuls ceux qui existent sont gardés).
    pub paths: Vec<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageItem {
    pub path: PathBuf,
    pub name: String,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryUsage {
    pub id: String,
    pub size: u64,
    pub count: usize,
    /// Plus gros éléments (enfants directs des dossiers), du plus gros au plus petit.
    pub top: Vec<StorageItem>,
}

/// Catégories mesurées, dans l'ordre d'affichage. Elles ne se chevauchent pas.
pub fn categories(home: &Path, system_root: &Path) -> Vec<StorageCategory> {
    let lib = home.join("Library");
    let defs: Vec<(&str, &str, Vec<PathBuf>)> = vec![
        ("applications", "Applications", vec![system_root.join("Applications"), home.join("Applications")]),
        ("documents", "Documents et Bureau", vec![home.join("Documents"), home.join("Desktop")]),
        ("downloads", "Téléchargements", vec![home.join("Downloads")]),
        ("media", "Photos, vidéos et musique", vec![home.join("Pictures"), home.join("Movies"), home.join("Music")]),
        (
            "appData",
            "Données des apps",
            vec![lib.join("Application Support"), lib.join("Containers"), lib.join("Group Containers")],
        ),
        ("caches", "Caches", vec![lib.join("Caches")]),
        (
            "developer",
            "Développement",
            vec![lib.join("Developer"), home.join(".cargo"), home.join(".rustup"), home.join(".npm"), home.join(".gradle")],
        ),
        ("trash", "Corbeille", vec![home.join(".Trash")]),
    ];
    defs.into_iter()
        .map(|(id, label, paths)| StorageCategory {
            id: id.into(),
            label: label.into(),
            paths: paths.into_iter().filter(|p| p.exists()).collect(),
        })
        .collect()
}

/// Mesure une catégorie : taille totale + `top_n` plus gros éléments.
pub fn measure(cat: &StorageCategory, top_n: usize) -> CategoryUsage {
    let mut items: Vec<StorageItem> = cat
        .paths
        .iter()
        .flat_map(|root| fsutil::children(root))
        .map(|p| StorageItem { name: display_name(&p), size: fsutil::allocated_size_of(&p), path: p })
        .collect();
    let size = items.iter().map(|i| i.size).sum();
    let count = items.len();
    items.sort_by_key(|i| std::cmp::Reverse(i.size));
    items.truncate(top_n);
    items.retain(|i| i.size > 0);
    CategoryUsage { id: cat.id.clone(), size, count, top: items }
}

/// Nom lisible : sans l'extension `.app`.
fn display_name(p: &Path) -> String {
    let name = fsutil::file_name(p);
    name.strip_suffix(".app").map(str::to_owned).unwrap_or(name)
}

/// Espace du disque de démarrage (volume de données APFS si présent).
pub fn disk_info() -> Option<DiskInfo> {
    let disks = sysinfo::Disks::new_with_refreshed_list();
    let pick = |mount: &str| disks.list().iter().find(|d| d.mount_point() == Path::new(mount));
    let d = pick("/System/Volumes/Data").or_else(|| pick("/"))?;
    let raw = d.name().to_string_lossy().into_owned();
    let name = raw.strip_suffix(" - Data").unwrap_or(&raw).to_string();
    Some(DiskInfo {
        name: if name.is_empty() { "Disque".into() } else { name },
        total: d.total_space(),
        available: d.available_space(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn put(root: &Path, rel: &str, bytes: usize) {
        let p = root.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, vec![7u8; bytes]).unwrap();
    }

    #[test]
    fn categories_keep_only_existing_paths_in_display_order() {
        let d = tempfile::tempdir().unwrap();
        let (home, sys) = (d.path().join("home"), d.path().join("sys"));
        fs::create_dir_all(home.join("Documents")).unwrap();
        fs::create_dir_all(sys.join("Applications")).unwrap();
        let cats = categories(&home, &sys);
        assert_eq!(cats.len(), 8, "8 catégories = 8 couleurs de la palette");
        assert_eq!(cats[0].id, "applications");
        assert_eq!(cats[0].paths, vec![sys.join("Applications")]);
        assert_eq!(cats[1].paths, vec![home.join("Documents")]);
        assert!(cats.iter().find(|c| c.id == "trash").unwrap().paths.is_empty());
        // Identifiants uniques
        let mut ids: Vec<_> = cats.iter().map(|c| c.id.clone()).collect();
        ids.dedup();
        assert_eq!(ids.len(), cats.len());
    }

    #[test]
    fn measure_sums_children_and_returns_biggest_first() {
        let d = tempfile::tempdir().unwrap();
        let home = d.path();
        put(home, "Downloads/big.bin", 200_000);
        put(home, "Downloads/small.txt", 10);
        put(home, "Downloads/Folder.app/Contents/x", 50_000);
        let cat = categories(home, &home.join("nosys")).into_iter().find(|c| c.id == "downloads").unwrap();
        let u = measure(&cat, 2);
        assert_eq!(u.count, 3);
        assert_eq!(u.top.len(), 2);
        assert_eq!(u.top[0].name, "big.bin");
        assert_eq!(u.top[1].name, "Folder"); // ".app" retiré
        assert!(u.size >= 250_000, "taille allouée attendue ≥ données écrites");
    }

    #[test]
    fn measure_empty_category_is_zero() {
        let cat = StorageCategory { id: "x".into(), label: "X".into(), paths: vec![] };
        let u = measure(&cat, 5);
        assert_eq!((u.size, u.count, u.top.len()), (0, 0, 0));
    }

    #[test]
    fn disk_info_reports_sane_values() {
        let info = disk_info().expect("disque de démarrage");
        assert!(info.total > 0 && info.available <= info.total);
    }
}
