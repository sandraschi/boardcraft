pub mod easyeda;
pub mod kicad;
pub mod ngspice;
pub mod process;
pub mod spice;

use crate::manifest::ToolchainSnapshot;
use crate::Result;
use std::path::Path;

pub fn probe_toolchain() -> Result<ToolchainSnapshot> {
    Ok(ToolchainSnapshot {
        kicad_cli: kicad::resolve_cli_path(),
        bspice: spice::resolve_cli_path(),
        ngspice: ngspice::resolve_cli_path(),
        easyeda_pro: easyeda::resolve_exe_path(),
    })
}

pub fn runs_dir_for(project_id: &str) -> std::path::PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(std::path::PathBuf::from))
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    base.join("boardcraft").join("runs").join(project_id)
}

pub fn refresh_toolchain_on_disk(_log_dir: &Path) -> Result<ToolchainSnapshot> {
    probe_toolchain()
}
