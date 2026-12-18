use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GateId {
    ToolchainReady,
    SchematicErc,
    SimulationTransient,
    LayoutDrc,
    FabricationBom,
}

impl GateId {
    pub const PIPELINE: [GateId; 5] = [
        GateId::ToolchainReady,
        GateId::SchematicErc,
        GateId::SimulationTransient,
        GateId::LayoutDrc,
        GateId::FabricationBom,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            GateId::ToolchainReady => "toolchain_ready",
            GateId::SchematicErc => "schematic_erc",
            GateId::SimulationTransient => "simulation_transient",
            GateId::LayoutDrc => "layout_drc",
            GateId::FabricationBom => "fabrication_bom",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GateStatus {
    Unknown,
    Pass,
    Fail,
    Blocked,
    Skipped,
    /// A recorded PASS or FAIL whose input files changed since the run. Never stored;
    /// computed when gates are evaluated.
    Stale,
}

impl GateStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            GateStatus::Unknown => "unknown",
            GateStatus::Pass => "pass",
            GateStatus::Fail => "fail",
            GateStatus::Blocked => "blocked",
            GateStatus::Skipped => "skipped",
            GateStatus::Stale => "stale",
        }
    }
}

/// Fingerprint of one input file at the time a gate ran.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputHash {
    pub path: String,
    pub sha256: String,
    pub len: u64,
    pub modified_ms: u64,
    /// When the fingerprint was taken (ms since the Unix epoch). A file modified close to
    /// this moment is always re-hashed, because its timestamp cannot rule out a later edit.
    #[serde(default)]
    pub taken_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GateRecord {
    pub status: GateStatus,
    pub message: String,
    #[serde(default)]
    pub ran_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub log_path: Option<String>,
    /// The files this result was computed from. Empty for results without a tool run
    /// (skips, waivers); those never go stale.
    #[serde(default)]
    pub inputs: Vec<InputHash>,
}

impl Default for GateRecord {
    fn default() -> Self {
        Self {
            status: GateStatus::Unknown,
            message: String::new(),
            ran_at: None,
            log_path: None,
            inputs: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimLimit {
    pub probe: String,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub unit: String,
}

/// Counts taken from a `bspice import --report` JSON file (BetterSPICE 1.0.0 keys:
/// `components`, `matchedCount`, `unmatchedCount`, `skippedCount`, `errors`, `warnings`).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ImportReportSummary {
    pub matched: u32,
    /// Matched rows whose `confidence` is below 1.0 (pin mapping by convention, not by name).
    #[serde(default, alias = "approximated")]
    pub low_confidence: u32,
    pub skipped: u32,
    pub blocking: bool,
    #[serde(default)]
    pub components: u32,
    #[serde(default)]
    pub unmatched: u32,
    #[serde(default)]
    pub errors: u32,
    #[serde(default)]
    pub warnings: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolchainSnapshot {
    pub kicad_cli: Option<String>,
    pub bspice: Option<String>,
    #[serde(default)]
    pub ngspice: Option<String>,
    /// EasyEDA Pro desktop client (`easyeda-pro.exe`). Present means the editor
    /// and its vendor CLI are installed. It does not satisfy `toolchain_ready`;
    /// that gate still requires `kicad-cli`.
    #[serde(default)]
    pub easyeda_pro: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoardProject {
    pub id: String,
    pub display_name: String,
    pub root_path: String,
    #[serde(default = "default_schematic_relpath")]
    pub schematic_relpath: String,
    #[serde(default)]
    pub board_pcb_relpath: Option<String>,
    #[serde(default)]
    pub spice_bsc_relpath: Option<String>,
    #[serde(default)]
    pub gerber_dir: Option<String>,
    pub gates: std::collections::BTreeMap<String, GateRecord>,
    pub sim_limits: Vec<SimLimit>,
    /// Transient stop time passed to `bspice tran --stop` (SI suffix form, e.g. `10m`).
    #[serde(default)]
    pub sim_stop: Option<String>,
    pub sim_import: Option<ImportReportSummary>,
    /// Fingerprints of the files the last `bspice import` read. Validate and tran results
    /// are tied to these, not to the files as they are when those steps run.
    #[serde(default)]
    pub sim_import_inputs: Vec<InputHash>,
    pub toolchain: ToolchainSnapshot,
    pub is_demo: bool,
}

fn default_schematic_relpath() -> String {
    "divider.kicad_sch".into()
}

impl BoardProject {
    pub fn gate(&self, id: GateId) -> GateRecord {
        self.gates.get(id.as_str()).cloned().unwrap_or_default()
    }

    pub fn set_gate(&mut self, id: GateId, record: GateRecord) {
        self.gates.insert(id.as_str().to_string(), record);
    }
}
