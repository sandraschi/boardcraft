use crate::adapters;
use crate::adapters::kicad;
use crate::adapters::spice::valid_stop;
use crate::bridge_http;
use crate::catalog;
use crate::command_parse::{parse_gate, parse_gate_status};
use crate::gates;
use crate::import_kicad;
use crate::manifest::{BoardProject, GateId, GateRecord, GateStatus, SimLimit};
use crate::paths;
use crate::pipeline;
use crate::store::{BoardStore, EMBEDDED_DEMO_SEEDS};
use crate::BoardError;
use crate::Result;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "command", content = "args", rename_all = "snake_case")]
pub enum Command {
    Status,
    ListProjects,
    GetProject {
        project_id: String,
    },
    LoadDemoData,
    ClearDemoData,
    ProbeToolchain,
    EvaluateGates {
        project_id: String,
    },
    MarkGate {
        project_id: String,
        gate: String,
        status: String,
        message: String,
    },
    RefreshToolchain {
        project_id: String,
    },
    RunErc {
        project_id: String,
    },
    RunSpiceImport {
        project_id: String,
    },
    RunSpiceValidate {
        project_id: String,
    },
    RunTier1Walkthrough {
        project_id: String,
    },
    RunSpiceTran {
        project_id: String,
    },
    RunDrc {
        project_id: String,
    },
    RunGerbers {
        project_id: String,
    },
    /// JLCPCB assembly files (gerbers.zip, BOM, CPL) after the fabrication pack passed.
    /// `manifest`: optional MakerCraft assembly TOML checked against the board.
    JlcExport {
        project_id: String,
        #[serde(default)]
        manifest: Option<String>,
    },
    RunTier2Walkthrough {
        project_id: String,
    },
    /// Waive the simulation gate with a written reason (a human decision; not an MCP tool).
    WaiveGate {
        project_id: String,
        gate: String,
        reason: String,
    },
    /// Past results of a project's gates, newest first.
    GateHistory {
        project_id: String,
        #[serde(default)]
        gate: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    },
    /// Replace the transient limits (and optionally the stop time) of a project.
    SetSimLimits {
        project_id: String,
        limits: Vec<SimLimit>,
        #[serde(default)]
        stop: Option<String>,
    },
    /// Register a KiCad project directory from a `.kicad_pro` path under the automation read root.
    /// An id that is already registered is refused unless `replace` is set; replacing resets
    /// that project's gates, limits and waivers (gate history is kept).
    ImportKiCadProject {
        project_id: String,
        kicad_pro_path: String,
        #[serde(default)]
        display_name: Option<String>,
        #[serde(default)]
        read_root: Option<String>,
        #[serde(default)]
        replace: bool,
    },
    /// Export a SPICE netlist from the schematic (`kicad-cli sch export netlist --format spice`).
    /// Read-only review path when BetterSPICE is unavailable; does not change gates.
    ExportSpiceNetlist {
        project_id: String,
    },
    /// Probe the fleet kicad-mcp HTTP backend (`/api/v1/health`, `/api/v1/status`).
    ProbeKicadMesh,
    /// Delegate a `sch_*` or `pcb_*` tool to kicad-mcp REST control (requires confirm).
    KicadMeshCall {
        tool_name: String,
        #[serde(default)]
        arguments: Value,
        confirm: bool,
    },
    /// Search ready-made board designs across catalog sources.
    SearchCatalog {
        query: String,
        #[serde(default)]
        sources: Vec<String>,
        #[serde(default)]
        page: Option<u32>,
        #[serde(default)]
        page_size: Option<u32>,
    },
    /// Download one catalog hit into the local catalog folder, optionally importing it.
    DownloadCatalog {
        source: String,
        id: String,
        #[serde(default)]
        import: bool,
        #[serde(default)]
        project_id: Option<String>,
        #[serde(default)]
        replace: bool,
    },
    /// List designs already saved in the local catalog folder.
    ListCatalogDownloads,
}

/// Shortest reason accepted for a waiver.
pub const MIN_WAIVER_REASON_CHARS: usize = 12;

/// History rows returned when no limit is given, and the most a caller can ask for.
pub const DEFAULT_HISTORY_LIMIT: u32 = 50;
pub const MAX_HISTORY_LIMIT: u32 = 500;

pub fn dispatch(store: &BoardStore, cmd: Command) -> Result<Value> {
    match cmd {
        Command::Status => {
            let projects = store.list_projects()?;
            Ok(json!({
                "app": "boardcraft",
                "version": env!("CARGO_PKG_VERSION"),
                "project_count": projects.len(),
                "tier": "3",
                "tier_focus": "open project + fleet mesh (kicad-mcp delegate, skills)",
            }))
        }
        Command::ListProjects => {
            let projects = store.list_projects()?;
            Ok(json!({
                "projects": projects.iter().map(|p| json!({
                    "id": p.id,
                    "display_name": p.display_name,
                    "root_path": p.root_path,
                    "is_demo": p.is_demo,
                })).collect::<Vec<_>>()
            }))
        }
        Command::GetProject { project_id } => {
            let p = store.get_project(&project_id)?;
            Ok(json!(p))
        }
        Command::LoadDemoData => {
            store.clear_demo_projects()?;
            let mut ids = Vec::new();
            for json in EMBEDDED_DEMO_SEEDS {
                let mut project: BoardProject = serde_json::from_str(json)?;
                project.toolchain = adapters::probe_toolchain()?;
                store.upsert_project(&project)?;
                ids.push(json!({ "id": project.id, "display_name": project.display_name }));
            }
            Ok(json!({ "loaded": ids }))
        }
        Command::ClearDemoData => {
            let n = store.clear_demo_projects()?;
            Ok(json!({ "removed": n }))
        }
        Command::ProbeToolchain => {
            let snap = adapters::probe_toolchain()?;
            Ok(json!(snap))
        }
        Command::EvaluateGates { project_id } => {
            let p = store.get_project(&project_id)?;
            let evals = gates::evaluate_current(&p);
            Ok(json!({
                "project_id": project_id,
                "gates": evals.iter().map(|e| json!({
                    "gate": e.gate.as_str(),
                    "status": e.status.as_str(),
                    "message": e.message,
                })).collect::<Vec<_>>()
            }))
        }
        Command::MarkGate {
            project_id,
            gate,
            status,
            message,
        } => {
            let gate_id = parse_gate(&gate)?;
            let gate_status = parse_gate_status(&status)?;
            // A gate goes green only through its tool run, and is skipped only by the
            // pipeline or a written waiver. Nobody marks a gate as passed by hand.
            if matches!(gate_status, GateStatus::Pass | GateStatus::Skipped) {
                return Err(BoardError::InvalidInput(format!(
                    "a gate cannot be marked {status} by hand: run its tool (or waive-gate for simulation); MarkGate accepts fail, blocked and unknown"
                )));
            }
            let mut p = store.get_project(&project_id)?;
            p.set_gate(
                gate_id,
                GateRecord {
                    status: gate_status,
                    message,
                    ran_at: Some(chrono::Utc::now()),
                    log_path: None,
                    inputs: Vec::new(),
                },
            );
            store.append_history(&project_id, gate_id, &p.gate(gate_id))?;
            store.upsert_project(&p)?;
            Ok(json!({ "ok": true }))
        }
        Command::RefreshToolchain { project_id } => {
            pipeline::refresh_toolchain(store, &project_id)?;
            let p = store.get_project(&project_id)?;
            Ok(json!({ "toolchain": p.toolchain }))
        }
        Command::RunErc { project_id } => pipeline::run_erc(store, &project_id),
        Command::RunSpiceImport { project_id } => pipeline::run_spice_import(store, &project_id),
        Command::RunSpiceValidate { project_id } => {
            pipeline::run_spice_validate(store, &project_id)
        }
        Command::RunTier1Walkthrough { project_id } => {
            pipeline::run_tier1_walkthrough(store, &project_id)
        }
        Command::RunSpiceTran { project_id } => pipeline::run_spice_tran(store, &project_id),
        Command::RunDrc { project_id } => pipeline::run_drc(store, &project_id),
        Command::RunGerbers { project_id } => pipeline::run_gerbers(store, &project_id),
        Command::JlcExport {
            project_id,
            manifest,
        } => crate::jlc_export::run_jlc_export(store, &project_id, manifest.as_deref()),
        Command::RunTier2Walkthrough { project_id } => {
            pipeline::run_tier2_walkthrough(store, &project_id)
        }
        Command::WaiveGate {
            project_id,
            gate,
            reason,
        } => {
            let gate_id = parse_gate(&gate)?;
            if gate_id != GateId::SimulationTransient {
                return Err(BoardError::InvalidInput(
                    "only simulation_transient can be waived".into(),
                ));
            }
            let reason = reason.trim().to_string();
            if reason.chars().count() < MIN_WAIVER_REASON_CHARS {
                return Err(BoardError::InvalidInput(format!(
                    "a waiver needs a reason of at least {MIN_WAIVER_REASON_CHARS} characters"
                )));
            }
            let mut p = store.get_project(&project_id)?;
            p.set_gate(
                gate_id,
                GateRecord {
                    status: GateStatus::Skipped,
                    message: format!("waived: {reason}"),
                    ran_at: Some(chrono::Utc::now()),
                    log_path: None,
                    inputs: Vec::new(),
                },
            );
            store.append_history(&project_id, gate_id, &p.gate(gate_id))?;
            store.upsert_project(&p)?;
            Ok(json!({ "ok": true, "gate": gate_id.as_str(), "status": "skipped" }))
        }
        Command::GateHistory {
            project_id,
            gate,
            limit,
        } => {
            // An unknown project is an error, not an empty history.
            store.get_project(&project_id)?;
            let gate_id = match gate {
                Some(g) => Some(parse_gate(&g)?),
                None => None,
            };
            let limit = limit
                .unwrap_or(DEFAULT_HISTORY_LIMIT)
                .clamp(1, MAX_HISTORY_LIMIT);
            let entries = store.list_history(&project_id, gate_id, limit)?;
            Ok(json!({
                "project_id": project_id,
                "count": entries.len(),
                "entries": entries,
            }))
        }
        Command::SetSimLimits {
            project_id,
            limits,
            stop,
        } => {
            for lim in &limits {
                if lim.probe.trim().is_empty() {
                    return Err(BoardError::InvalidInput("limit without a probe".into()));
                }
                if lim.min.is_none() && lim.max.is_none() {
                    return Err(BoardError::InvalidInput(format!(
                        "limit for {} has neither min nor max",
                        lim.probe
                    )));
                }
                if let (Some(min), Some(max)) = (lim.min, lim.max) {
                    if min > max {
                        return Err(BoardError::InvalidInput(format!(
                            "limit for {} has min above max",
                            lim.probe
                        )));
                    }
                }
            }
            if let Some(s) = &stop {
                if !valid_stop(s) {
                    return Err(BoardError::InvalidInput(format!(
                        "invalid stop time: {s:?} (expected e.g. 10m)"
                    )));
                }
            }
            let mut p = store.get_project(&project_id)?;
            p.sim_limits = limits;
            if stop.is_some() {
                p.sim_stop = stop;
            }
            // New criteria: an earlier simulation PASS no longer stands.
            if p.gate(GateId::SimulationTransient).status == GateStatus::Pass {
                p.set_gate(
                    GateId::SimulationTransient,
                    GateRecord {
                        status: GateStatus::Unknown,
                        message: "limits changed; run the transient again".into(),
                        ran_at: Some(chrono::Utc::now()),
                        log_path: None,
                        inputs: Vec::new(),
                    },
                );
                store.append_history(
                    &project_id,
                    GateId::SimulationTransient,
                    &p.gate(GateId::SimulationTransient),
                )?;
            }
            store.upsert_project(&p)?;
            Ok(json!({
                "ok": true,
                "limits": p.sim_limits,
                "stop": p.sim_stop,
            }))
        }
        Command::ImportKiCadProject {
            project_id,
            kicad_pro_path,
            display_name,
            read_root,
            replace,
        } => {
            let read =
                import_kicad::resolve_read_root(read_root.as_deref().map(std::path::Path::new))?;
            let pro = std::path::Path::new(&kicad_pro_path);
            let project = import_kicad::build_project(&read, pro, &project_id, display_name)?;
            let replaced = store.list_projects()?.iter().any(|p| p.id == project.id);
            if replaced && !replace {
                return Err(BoardError::InvalidInput(format!(
                    "project id {} is already registered; choose another id, or pass replace to discard its gates, limits and waivers",
                    project.id
                )));
            }
            store.upsert_project(&project)?;
            Ok(json!({
                "ok": true,
                "replaced": replaced,
                "project_id": project.id,
                "display_name": project.display_name,
                "root_path": project.root_path,
                "schematic_relpath": project.schematic_relpath,
                "board_pcb_relpath": project.board_pcb_relpath,
            }))
        }
        Command::ExportSpiceNetlist { project_id } => {
            let p = store.get_project(&project_id)?;
            let root = paths::resolve_project_root(&p.root_path);
            let sch = root.join(&p.schematic_relpath);
            if !sch.is_file() {
                return Err(BoardError::InvalidInput(
                    "no schematic file for spice netlist export".into(),
                ));
            }
            let log_dir = adapters::runs_dir_for(&project_id);
            let out = log_dir.join("spice_netlist.cir");
            let outcome = kicad::export_spice_netlist(&sch, &out, &log_dir)?;
            Ok(json!({
                "path": outcome.output_path.display().to_string(),
                "ngspice": adapters::ngspice::resolve_cli_path(),
                "note": "Gated simulation still requires BetterSPICE. Export is for ngspice review only.",
            }))
        }
        Command::ProbeKicadMesh => {
            let base = bridge_http::kicad_mcp_base_url();
            let health = bridge_http::kicad_mesh_health();
            let status = bridge_http::kicad_mesh_status();
            let health_ok = health.is_ok();
            let status_ok = status.is_ok();
            let err = match (&health, &status) {
                (Ok(_), Ok(_)) => None,
                (Err(e), _) | (_, Err(e)) => Some(e.to_string()),
            };
            Ok(json!({
                "base_url": base,
                "health_ok": health_ok,
                "status_ok": status_ok,
                "health": health.ok(),
                "status": status.ok(),
                "error": err,
            }))
        }
        Command::KicadMeshCall {
            tool_name,
            arguments,
            confirm,
        } => bridge_http::kicad_mesh_call_tool(&tool_name, arguments, confirm),
        Command::SearchCatalog {
            query,
            sources,
            page,
            page_size,
        } => catalog::search(&query, &sources, page.unwrap_or(1), page_size.unwrap_or(20)),
        Command::DownloadCatalog {
            source,
            id,
            import,
            project_id,
            replace,
        } => catalog::download(store, &source, &id, import, project_id.as_deref(), replace),
        Command::ListCatalogDownloads => catalog::list_downloads(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::BoardStore;

    #[test]
    fn status_lists_tier() -> std::result::Result<(), Box<dyn std::error::Error>> {
        let store = BoardStore::open_in_memory()?;
        let v = dispatch(&store, Command::Status)?;
        assert_eq!(v.get("tier").and_then(|t| t.as_str()), Some("3"));
        Ok(())
    }
}
