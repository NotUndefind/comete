//! Historique des suppressions (JSON).

use crate::model::HistoryEntry;
use std::fs;
use std::path::Path;

/// Nombre maximum d'entrées conservées.
const MAX_ENTRIES: usize = 500;

/// Charge l'historique (vide si fichier absent ou corrompu). Plus récent en premier.
pub fn load(file: &Path) -> Vec<HistoryEntry> {
    let mut entries: Vec<HistoryEntry> = fs::read(file)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    // Tri stable : à date égale, l'ordre du fichier est conservé.
    entries.sort_by_key(|e| std::cmp::Reverse(e.date));
    entries
}

/// Ajoute une entrée (crée les dossiers parents). Garde au plus 500 entrées.
pub fn append(file: &Path, entry: HistoryEntry) -> std::io::Result<()> {
    let mut entries = load(file);
    entries.insert(0, entry);
    entries.sort_by_key(|e| std::cmp::Reverse(e.date));
    entries.truncate(MAX_ENTRIES);
    write(file, &entries)
}

/// Vide l'historique.
pub fn clear(file: &Path) -> std::io::Result<()> {
    write(file, &[])
}

/// Écriture atomique (fichier .tmp + rename).
fn write(file: &Path, entries: &[HistoryEntry]) -> std::io::Result<()> {
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_vec_pretty(entries).map_err(std::io::Error::other)?;
    let tmp = file.with_extension("json.tmp");
    fs::write(&tmp, json)?;
    fs::rename(&tmp, file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::RemoveMode;
    use std::path::PathBuf;

    fn entry(date: i64, title: &str) -> HistoryEntry {
        HistoryEntry {
            date,
            title: title.into(),
            bundle_id: None,
            mode: RemoveMode::Trash,
            paths: vec![PathBuf::from("/tmp/x")],
            freed: 42,
        }
    }

    #[test]
    fn load_missing_or_corrupt_is_empty() {
        let d = tempfile::tempdir().unwrap();
        assert!(load(&d.path().join("absent.json")).is_empty());
        let f = d.path().join("bad.json");
        fs::write(&f, "{pas du json").unwrap();
        assert!(load(&f).is_empty());
    }

    #[test]
    fn append_creates_parents_and_orders_newest_first() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("a/b/history.json");
        append(&f, entry(10, "old")).unwrap();
        append(&f, entry(30, "new")).unwrap();
        append(&f, entry(20, "mid")).unwrap();
        let titles: Vec<_> = load(&f).into_iter().map(|e| e.title).collect();
        assert_eq!(titles, ["new", "mid", "old"]);
    }

    #[test]
    fn append_caps_at_500() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("h.json");
        let many: Vec<_> = (0..500).map(|i| entry(i, "x")).collect();
        write(&f, &many).unwrap();
        append(&f, entry(1000, "last")).unwrap();
        let all = load(&f);
        assert_eq!(all.len(), 500);
        assert_eq!(all[0].title, "last");
        // La plus ancienne (date 0) a été éjectée.
        assert_eq!(all.last().unwrap().date, 1);
    }

    #[test]
    fn clear_empties() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("h.json");
        append(&f, entry(1, "x")).unwrap();
        clear(&f).unwrap();
        assert!(load(&f).is_empty());
    }
}
