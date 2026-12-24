//! EasyEDA Pro desktop client probe.
//!
//! The same `easyeda-pro.exe` is the GUI and the vendor CLI (help, sessions,
//! `invoke`, and `--mcp`). This module only resolves the executable. It does
//! not start a window, open a project, or bind the HTTP MCP port. Headless
//! ERC, DRC, and fabrication gates stay on `kicad-cli`.

use std::path::{Path, PathBuf};

pub fn resolve_exe_path() -> Option<String> {
    if let Ok(p) = std::env::var("EASYEDA_PRO_PATH") {
        let p = p.trim().to_string();
        if !p.is_empty() && Path::new(&p).is_file() {
            return Some(p);
        }
    }
    if let Some(p) = which_on_path("easyeda-pro") {
        return Some(p);
    }
    windows_install()
}

fn which_on_path(name: &str) -> Option<String> {
    let path = std::env::var_os("PATH")?;
    let exe = if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    };
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join(&exe);
        if candidate.is_file() {
            return candidate.to_str().map(|s| s.to_string());
        }
    }
    None
}

fn windows_install() -> Option<String> {
    if !cfg!(windows) {
        return None;
    }
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        candidates.push(
            PathBuf::from(local)
                .join("Programs")
                .join("easyeda-pro")
                .join("easyeda-pro.exe"),
        );
    }
    if let Some(pf) = std::env::var_os("ProgramFiles") {
        candidates.push(
            PathBuf::from(pf)
                .join("easyeda-pro")
                .join("easyeda-pro.exe"),
        );
    }
    candidates
        .into_iter()
        .find(|p| p.is_file())
        .and_then(|p| p.to_str().map(|s| s.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both tests set `EASYEDA_PRO_PATH`, which is process-wide, and the test
    /// runner is parallel.
    static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn missing_env_override_is_ignored() {
        let _env = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        std::env::set_var("EASYEDA_PRO_PATH", r"Z:\no\such\easyeda-pro.exe");
        let p = resolve_exe_path();
        std::env::remove_var("EASYEDA_PRO_PATH");
        assert_ne!(p.as_deref(), Some(r"Z:\no\such\easyeda-pro.exe"));
    }

    #[test]
    fn env_override_accepts_an_existing_file() {
        let _env = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let dir = std::env::temp_dir().join("boardcraft-easyeda-probe");
        assert!(std::fs::create_dir_all(&dir).is_ok());
        let file = dir.join("easyeda-pro.exe");
        assert!(std::fs::write(&file, b"probe").is_ok());
        std::env::set_var("EASYEDA_PRO_PATH", &file);
        let p = resolve_exe_path();
        std::env::remove_var("EASYEDA_PRO_PATH");
        let _ = std::fs::remove_file(&file);
        assert_eq!(p.as_deref(), file.to_str());
    }
}
