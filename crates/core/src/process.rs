//! Processus en cours d'une app.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread::sleep;
use std::time::{Duration, Instant};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, Signal, System, UpdateKind};

fn snapshot() -> System {
    let mut sys = System::new();
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_exe(UpdateKind::Always),
    );
    sys
}

/// Chemin canonique si possible (ex. /var -> /private/var).
fn canon(p: &Path) -> PathBuf {
    p.canonicalize().unwrap_or_else(|_| p.to_path_buf())
}

fn pids_in(sys: &System, app_path: &Path) -> Vec<u32> {
    // Garde-fou : un chemin vide ou "/" engloberait tout le système.
    if app_path.as_os_str().is_empty() || app_path.parent().is_none() {
        return Vec::new();
    }
    let root = canon(app_path);
    let mut pids: Vec<u32> = sys
        .processes()
        .iter()
        .filter(|(_, p)| {
            p.exe()
                .is_some_and(|exe| exe.starts_with(app_path) || exe.starts_with(&root))
        })
        .map(|(pid, _)| pid.as_u32())
        .collect();
    pids.sort_unstable();
    pids
}

/// PIDs des processus dont l'exécutable est à l'intérieur de `app_path`.
pub fn running_pids(app_path: &Path) -> Vec<u32> {
    pids_in(&snapshot(), app_path)
}

/// Bundle id sûr à injecter dans un script AppleScript.
fn safe_bundle_id(b: &str) -> bool {
    !b.is_empty() && b.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

/// Attend jusqu'à `timeout` que plus aucun processus ne tourne.
fn wait_gone(app_path: &Path, timeout: Duration) -> bool {
    let start = Instant::now();
    loop {
        if running_pids(app_path).is_empty() {
            return true;
        }
        if start.elapsed() >= timeout {
            return false;
        }
        sleep(Duration::from_millis(250));
    }
}

/// Demande poliment à l'app de quitter (`osascript -e 'quit app id "<bundle>"'`),
/// puis SIGTERM sur les PIDs restants. Renvoie true si plus rien ne tourne.
pub fn quit_app(app_path: &Path, bundle_id: Option<&str>) -> bool {
    if running_pids(app_path).is_empty() {
        return true;
    }
    if let Some(b) = bundle_id.filter(|b| safe_bundle_id(b)) {
        let _ = Command::new("osascript")
            .arg("-e")
            .arg(format!("quit app id \"{b}\""))
            .output();
        if wait_gone(app_path, Duration::from_secs(5)) {
            return true;
        }
    }
    let sys = snapshot();
    let me = std::process::id();
    for pid in pids_in(&sys, app_path).into_iter().filter(|p| *p != me) {
        if let Some(p) = sys.process(Pid::from_u32(pid)) {
            let _ = p.kill_with(Signal::Term);
        }
    }
    wait_gone(app_path, Duration::from_secs(3))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_current_test_process() {
        let exe = std::env::current_exe().unwrap();
        let dir = exe.parent().unwrap();
        assert!(running_pids(dir).contains(&std::process::id()));
    }

    #[test]
    fn nothing_for_unknown_or_root_paths() {
        let d = tempfile::tempdir().unwrap();
        assert!(running_pids(&d.path().join("Nope.app")).is_empty());
        assert!(running_pids(Path::new("/")).is_empty());
        assert!(running_pids(Path::new("")).is_empty());
    }

    #[test]
    fn quit_app_without_process_is_true() {
        let d = tempfile::tempdir().unwrap();
        assert!(quit_app(&d.path().join("Nope.app"), Some("com.example.nope")));
    }

    #[test]
    fn bundle_id_sanitizing() {
        assert!(safe_bundle_id("com.foo.app-1_x"));
        assert!(!safe_bundle_id("com.foo\" & do shell script \"rm"));
        assert!(!safe_bundle_id(""));
    }
}
