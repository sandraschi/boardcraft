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
}

impl GateStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            GateStatus::Unknown => "unknown",
            GateStatus::Pass => "pass",
            GateStatus::Fail => "fail",
            GateStatus::Blocked => "blocked",
            GateStatus::Skipped => "skipped",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GateRecord {
    pub status: GateStatus,
    pub message: String,
    #[serde(default)]
    pub ran_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub log_path: Option<String>,
}

impl Default for GateRecord {
    fn default() -> Self {
        Self {
            status: GateStatus::Unknown,
            message: String::new(),
            ran_at: None,
            log_path: None,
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
