//! Persistance des réglages.

use crate::model::Settings;
use std::fs;
use std::path::Path;

/// Charge les réglages (défauts si absent/corrompu ; champs manquants => défauts).
pub fn load(file: &Path) -> Settings {
    fs::read(file)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

/// Sauvegarde (crée les dossiers parents, écriture atomique via fichier .tmp + rename).
pub fn save(file: &Path, s: &Settings) -> std::io::Result<()> {
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_vec_pretty(s).map_err(std::io::Error::other)?;
    let tmp = file.with_extension("json.tmp");
    fs::write(&tmp, json)?;
    fs::rename(&tmp, file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::RemoveMode;

    #[test]
    fn missing_or_corrupt_gives_defaults() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(load(&d.path().join("absent.json")), Settings::default());
        let f = d.path().join("bad.json");
        fs::write(&f, "not json").unwrap();
        assert_eq!(load(&f), Settings::default());
    }

    #[test]
    fn roundtrip_and_creates_parents() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("x/y/settings.json");
        let s = Settings {
            remove_mode: RemoveMode::Permanent,
            unused_days: 30,
            theme: "dark".into(),
            ..Settings::default()
        };
        save(&f, &s).unwrap();
        assert_eq!(load(&f), s);
        // Pas de fichier temporaire résiduel.
        assert!(!f.with_extension("json.tmp").exists());
    }

    #[test]
    fn missing_fields_use_defaults() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("s.json");
        fs::write(&f, r#"{"unusedDays": 7, "theme": "light"}"#).unwrap();
        let s = load(&f);
        assert_eq!(s.unused_days, 7);
        assert_eq!(s.theme, "light");
        assert_eq!(s.large_file_bytes, Settings::default().large_file_bytes);
        assert!(s.sounds);
    }
}
