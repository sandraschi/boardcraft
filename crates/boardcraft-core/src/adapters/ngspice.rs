//! ngspice probe adapter (simulation fallback path without BetterSPICE).
//!
//! BoardCraft still relies on BetterSPICE for gated simulation; ngspice is probed for
//! optional netlist review and documented fallback workflows.

use crate::adapters::process::run_logged;
use crate::{BoardError, Result};
use std::path::Path;

pub fn resolve_cli_path() -> Option<String> {
    if let Ok(p) = std::env::var("NGSPICE_PATH") {
        let p = p.trim().to_string();
        if !p.is_empty() && Path::new(&p).is_file() {
            return Some(p);
        }
    }
    which_on_path("ngspice")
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

fn cli() -> Result<String> {
    resolve_cli_path()
        .ok_or_else(|| BoardError::Toolchain("ngspice not found (set NGSPICE_PATH)".into()))
}

/// `ngspice -v` (or `-h` on builds without `-v`): exit 0 means the binary runs.
pub fn probe_version(log_dir: &Path) -> Result<String> {
    let cli = cli()?;
    std::fs::create_dir_all(log_dir)?;
    let run = run_logged(Path::new(&cli), &["-v"], log_dir)?;
    if run.exit_code == Some(0) && !run.stdout.trim().is_empty() {
        return Ok(run.stdout.lines().next().unwrap_or("ngspice").to_string());
    }
    let run_h = run_logged(Path::new(&cli), &["-h"], log_dir)?;
    if run_h.exit_code == Some(0) {
        return Ok("ngspice (help)".to_string());
    }
    Err(BoardError::Toolchain(format!(
        "ngspice probe failed (exit {:?}); log {}",
        run_h.exit_code,
        run_h.log_path.display()
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn env_override_must_point_at_a_file() {
        std::env::set_var("NGSPICE_PATH", r"Z:\no\such\ngspice.exe");
        let p = resolve_cli_path();
        std::env::remove_var("NGSPICE_PATH");
        assert_ne!(p.as_deref(), Some(r"Z:\no\such\ngspice.exe"));
    }
}
