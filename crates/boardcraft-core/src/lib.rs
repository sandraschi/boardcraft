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
pub mod mesh_glb;
pub mod paths;
pub mod pcb_parse;
pub mod pcb_preview;
pub mod pipeline;
pub mod viz;
pub mod staleness;
pub mod store;

pub use command::{dispatch, seed_demo_gates, Command};
pub use error::{BoardError, Result};
pub use help::{HelpPanel, HelpTopic, ABOUT_TEXT, LICENSES_TEXT};
pub use manifest::GateStatus;
pub use mesh_glb::{load_board_mesh_glb, probe_cursor_at, BoardMesh, MeshBounds, ProbeCursor};
pub use pcb_parse::{
    board_frame_from_pcb_text, pad_anchors_from_pcb_text, probe_local_xy, BoardFrame, PadAnchor,
};
pub use pcb_preview::{
    board_extents_from_pcb, preview_paths, refresh_kicad_preview, BoardExtents, PcbPreviewPaths,
};
pub use pipeline::{refresh_toolchain, run_erc, run_spice_import, run_spice_validate};
pub use viz::{
    colorful_layer_stack, default_tran_json_path, load_tran_plot, limit_bands, sample_tran_at,
    stack_model_from_pcb, PcbStackModel, Rgb8, StackLayer, TranPlot, TranSeries,
};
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
