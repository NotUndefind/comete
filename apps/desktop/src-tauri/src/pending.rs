//! Boîte aux lettres Watcher → app : un fichier JSON `{path, name}` par app
//! mise à la corbeille, dans `pending_dir`.

use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Trashed {
    pub path: String,
    pub name: String,
}

/// Lit puis supprime toutes les entrées en attente (ordre chronologique).
pub fn drain(dir: &Path) -> Vec<Trashed> {
    let mut files: Vec<_> = comete_core::fsutil::children(dir)
        .into_iter()
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    files.sort();
    files
        .into_iter()
        .filter_map(|f| {
            let item = std::fs::read(&f).ok().and_then(|b| serde_json::from_slice(&b).ok());
            let _ = std::fs::remove_file(&f);
            item
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drain_reads_in_order_and_empties_dir() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("2.json"), r#"{"path":"/b.app","name":"B"}"#).unwrap();
        std::fs::write(d.path().join("1.json"), r#"{"path":"/a.app","name":"A"}"#).unwrap();
        std::fs::write(d.path().join("bad.json"), "nope").unwrap();
        let got = drain(d.path());
        assert_eq!(got.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(), ["A", "B"]);
        assert!(comete_core::fsutil::children(d.path()).is_empty());
    }

    #[test]
    fn drain_missing_dir_is_empty() {
        assert!(drain(Path::new("/nonexistent/xyz")).is_empty());
    }
}
