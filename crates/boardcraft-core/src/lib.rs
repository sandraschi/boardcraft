#![forbid(unsafe_code)]

pub mod adapters;
pub use adapters::kicad;
pub mod command;
mod command_parse;
pub mod error;
pub mod gates;
pub mod help;
pub mod import_kicad;
pub mod limits;
pub mod manifest;
pub mod paths;
pub mod pipeline;
pub mod staleness;
pub mod store;

pub use command::{dispatch, seed_demo_gates, Command};
pub use error::{BoardError, Result};
pub use help::{HelpPanel, HelpTopic, ABOUT_TEXT, LICENSES_TEXT};
pub use manifest::GateStatus;
pub use pipeline::{refresh_toolchain, run_erc, run_spice_import, run_spice_validate};
pub use store::BoardStore;

use std::path::PathBuf;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn default_db_path() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("boardcraft").join("boardcraft.db")
}
