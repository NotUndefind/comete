//! Petits utilitaires disque partagés.

use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;
use walkdir::WalkDir;

/// Taille réelle d'un fichier ou d'un dossier (récursif, sans suivre les liens).
pub fn size_of(path: &Path) -> u64 {
    let Ok(meta) = fs::symlink_metadata(path) else { return 0 };
    if !meta.is_dir() {
        return meta.len();
    }
    WalkDir::new(path)
        .follow_links(false)
        .into_iter()
        .filter_map(Result::ok)
        .filter_map(|e| e.metadata().ok())
        .filter(|m| !m.is_dir())
        .map(|m| m.len())
        .sum()
}

/// Place réellement occupée sur le disque (blocs alloués), récursif, sans suivre les liens.
pub fn allocated_size_of(path: &Path) -> u64 {
    use std::os::unix::fs::MetadataExt;
    let Ok(meta) = fs::symlink_metadata(path) else { return 0 };
    if !meta.is_dir() {
        return meta.blocks() * 512;
    }
    WalkDir::new(path)
        .follow_links(false)
        .into_iter()
        .filter_map(Result::ok)
        .filter_map(|e| e.metadata().ok())
        .map(|m| m.blocks() * 512)
        .sum()
}

/// Date de modification en secondes UNIX.
pub fn modified_secs(path: &Path) -> Option<i64> {
    let t = fs::symlink_metadata(path).ok()?.modified().ok()?;
    Some(t.duration_since(UNIX_EPOCH).ok()?.as_secs() as i64)
}

/// Liste les entrées directes d'un dossier (vide si absent/illisible).
pub fn children(dir: &Path) -> Vec<std::path::PathBuf> {
    fs::read_dir(dir)
        .map(|rd| rd.filter_map(Result::ok).map(|e| e.path()).collect())
        .unwrap_or_default()
}

/// Nom de fichier en String (lossy).
pub fn file_name(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Normalise un nom pour comparaison : minuscules, sans espaces/tirets/points/underscores.
pub fn normalize(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_of_counts_nested_files() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join("a/b")).unwrap();
        fs::write(d.path().join("a/x"), vec![0u8; 10]).unwrap();
        fs::write(d.path().join("a/b/y"), vec![0u8; 5]).unwrap();
        assert_eq!(size_of(&d.path().join("a")), 15);
        assert_eq!(size_of(&d.path().join("a/x")), 10);
        assert_eq!(size_of(&d.path().join("missing")), 0);
    }

    #[test]
    fn allocated_size_counts_blocks() {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join("f"), vec![1u8; 10]).unwrap();
        // 10 octets occupent au moins un bloc
        assert!(allocated_size_of(&d.path().join("f")) >= 10);
        assert!(allocated_size_of(d.path()) >= allocated_size_of(&d.path().join("f")));
        assert_eq!(allocated_size_of(&d.path().join("missing")), 0);
    }

    #[test]
    fn normalize_strips_separators() {
        assert_eq!(normalize("Google Chrome"), "googlechrome");
        assert_eq!(normalize("com.foo-Bar_baz"), "comfoobarbaz");
    }
}
