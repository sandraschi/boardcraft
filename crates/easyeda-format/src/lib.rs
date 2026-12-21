//! Clean-room reader for EasyEDA Pro folder projects (`.eprj3`).
//!
//! Step 1 reads each `pcb/*.epcb2` file and returns, per PCB document, the board outline,
//! the layer stackup, component placements (with supplier part and 3D model references) and the
//! 3D Shell enclosure primitives. Lengths stay in **mil** with **y pointing up**; see
//! [`mil_to_mm`]. The format rules implemented here are in `SPEC.md` next to this crate.
//!
//! ```no_run
//! let project = easyeda_format::read_project(std::path::Path::new("MyBoard"))?;
//! for pcb in &project.pcbs {
//!     println!("{}: {} components", pcb.name, pcb.components.len());
//! }
//! # Ok::<(), easyeda_format::Error>(())
//! ```

pub mod dxf;
pub mod path;
pub mod pcb;
pub mod placement;
pub mod project;
pub mod record;

use std::path::PathBuf;

pub use pcb::{Pcb, Warning};
pub use project::{read_pcb_file, read_pcb_str, read_project, Project};

/// Millimetres per mil.
pub const MM_PER_MIL: f64 = 0.0254;

/// Converts a length in mil (the on-disk PCB unit) to millimetres.
pub fn mil_to_mm(mil: f64) -> f64 {
    mil * MM_PER_MIL
}

/// Errors that stop reading a file or project. Uninterpretable geometry is not an error:
/// it becomes a [`Warning`] on the PCB.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A record line breaks the framing rules (SPEC section 2/3). `line` is 1-based.
    #[error("line {line}: {reason}")]
    Framing { line: usize, reason: String },
    /// Reading a file or folder failed.
    #[error("{}: {source}", path.display())]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    /// An error inside a specific file of a project.
    #[error("{}: {source}", path.display())]
    File { path: PathBuf, source: Box<Error> },
}

/// Result alias for this crate.
pub type Result<T> = std::result::Result<T, Error>;
