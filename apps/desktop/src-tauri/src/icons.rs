//! Conversion des icônes .icns en PNG (data URL) avec `sips`, mises en cache.

use base64::Engine;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Nom de cache stable : hash du chemin + date de modification.
pub fn cache_name(icon: &Path) -> String {
    let mut h = DefaultHasher::new();
    icon.hash(&mut h);
    comete_core::fsutil::modified_secs(icon).hash(&mut h);
    format!("{:016x}.png", h.finish())
}

pub fn icon_data_url(icon: &Path, cache_dir: &Path) -> Option<String> {
    let out: PathBuf = cache_dir.join(cache_name(icon));
    if !out.exists() {
        std::fs::create_dir_all(cache_dir).ok()?;
        let ok = Command::new("sips")
            .args(["-s", "format", "png", "-Z", "128"])
            .arg(icon)
            .arg("--out")
            .arg(&out)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        if !ok {
            return None;
        }
    }
    let bytes = std::fs::read(&out).ok()?;
    Some(format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_name_is_stable_and_differs_by_path() {
        let a = cache_name(Path::new("/a.icns"));
        assert_eq!(a, cache_name(Path::new("/a.icns")));
        assert_ne!(a, cache_name(Path::new("/b.icns")));
        assert!(a.ends_with(".png"));
    }
}
