//! Installation du Watcher comme LaunchAgent (démarre à la connexion).

use std::path::{Path, PathBuf};
use std::process::Command;

pub const LABEL: &str = "com.julesbourin.comete.watcher";

pub fn plist_path(home: &Path) -> PathBuf {
    home.join("Library/LaunchAgents").join(format!("{LABEL}.plist"))
}

/// Contenu du plist launchd pour l'exécutable du Watcher.
pub fn plist_content(watcher_bin: &Path, log_file: &Path) -> String {
    let bin = xml_escape(&watcher_bin.to_string_lossy());
    let log = xml_escape(&log_file.to_string_lossy());
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key><string>{LABEL}</string>
    <key>ProgramArguments</key><array><string>{bin}</string></array>
    <key>RunAtLoad</key><true/>
    <key>KeepAlive</key><true/>
    <key>ProcessType</key><string>Background</string>
    <key>StandardErrorPath</key><string>{log}</string>
</dict>
</plist>
"#
    )
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Le Watcher est livré à côté de l'exécutable principal (Contents/MacOS).
pub fn watcher_binary() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let bin = exe.parent()?.join("comete-watcher");
    bin.exists().then_some(bin)
}

fn uid() -> String {
    Command::new("id")
        .arg("-u")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "501".into())
}

/// Active ou désactive le Watcher. Renvoie l'état effectif.
pub fn set_enabled(home: &Path, enabled: bool) -> Result<bool, String> {
    let plist = plist_path(home);
    let domain = format!("gui/{}", uid());
    // On décharge toujours l'ancienne version (sans erreur si absente).
    let _ = Command::new("launchctl").args(["bootout", &format!("{domain}/{LABEL}")]).output();
    if !enabled {
        let _ = std::fs::remove_file(&plist);
        return Ok(false);
    }
    let bin = watcher_binary().ok_or("Watcher introuvable dans l'app (lancer la version compilée)")?;
    std::fs::create_dir_all(plist.parent().unwrap()).map_err(|e| e.to_string())?;
    let log = home.join("Library/Logs/Comete/watcher.log");
    if let Some(dir) = log.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    std::fs::write(&plist, plist_content(&bin, &log)).map_err(|e| e.to_string())?;
    let out = Command::new("launchctl")
        .args(["bootstrap", &domain, &plist.to_string_lossy()])
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plist_contains_label_and_escaped_binary() {
        let p = plist_content(
            Path::new("/Applications/A&B.app/Contents/MacOS/comete-watcher"),
            Path::new("/Users/x/Library/Logs/Comete/watcher.log"),
        );
        assert!(p.contains("<key>StandardErrorPath</key><string>/Users/x/Library/Logs/Comete/watcher.log</string>"));
        assert!(p.contains(LABEL));
        assert!(p.contains("A&amp;B.app"));
        assert!(p.contains("<key>RunAtLoad</key><true/>"));
        plist::Value::from_reader_xml(p.as_bytes()).expect("plist valide");
    }

    #[test]
    fn plist_path_in_launch_agents() {
        assert_eq!(
            plist_path(Path::new("/Users/x")),
            PathBuf::from("/Users/x/Library/LaunchAgents/com.julesbourin.comete.watcher.plist")
        );
    }
}
