#![forbid(unsafe_code)]

pub mod adapters;
pub mod bridge_http;
pub mod catalog;
pub use adapters::kicad;
pub mod command;
mod command_parse;
pub mod error;
pub mod fab_pack;
pub mod gates;
pub mod help;
pub mod import_kicad;
pub mod jlc;
pub mod jlc_export;
pub mod limits;
pub mod manifest;
pub mod mesh_glb;
pub mod paths;
pub mod pcb_parse;
pub mod pcb_preview;
pub mod pipeline;
pub mod plot;
pub mod skills;
pub mod staleness;
pub mod store;
pub mod violations;
pub mod viz;

pub use command::{dispatch, Command};
pub use error::{BoardError, Result};
pub use help::{HelpPanel, HelpTopic, ABOUT_TEXT, LICENSES_TEXT, OPERATOR_SKILL};
pub use manifest::GateStatus;
pub use mesh_glb::{load_board_mesh_glb, probe_cursor_at, BoardMesh, MeshBounds, ProbeCursor};
pub use pcb_parse::{
    board_frame_from_pcb_text, pad_anchors_from_pcb_text, probe_local_xy, BoardFrame, PadAnchor,
};
pub use pcb_preview::{
    board_extents_from_pcb, preview_paths, refresh_kicad_preview, BoardExtents, PcbPreviewPaths,
};
pub use pipeline::{refresh_toolchain, run_erc, run_spice_import, run_spice_validate};
pub use plot::{refresh_board_layer_plot, refresh_schematic_plots, PlotSheet, BOARD_LAYERS};
pub use store::BoardStore;
pub use viz::{
    colorful_layer_stack, default_tran_json_path, limit_bands, load_tran_plot, sample_tran_at,
    stack_model_from_pcb, PcbStackModel, Rgb8, StackLayer, TranPlot, TranSeries,
};

use std::path::PathBuf;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn default_db_path() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("boardcraft").join("boardcraft.db")
}
