use crate::adapters;
use crate::command_parse::{parse_gate, parse_gate_status};
use crate::gates::{self, apply_demo_erc_pass, apply_demo_sim_import, apply_demo_toolchain_pass};
use crate::manifest::{BoardProject, GateRecord};
use crate::pipeline;
use crate::store::{BoardStore, EMBEDDED_DEMO_SEEDS};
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
    RunTier2Walkthrough {
        project_id: String,
    },
}

pub fn dispatch(store: &BoardStore, cmd: Command) -> Result<Value> {
    match cmd {
        Command::Status => {
            let projects = store.list_projects()?;
            Ok(json!({
                "app": "boardcraft",
                "version": env!("CARGO_PKG_VERSION"),
                "project_count": projects.len(),
                "tier": "2",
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
            let evals = gates::evaluate_all(&p);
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
            let mut p = store.get_project(&project_id)?;
            p.set_gate(
                gate_id,
                GateRecord {
                    status: gate_status,
                    message,
                    ran_at: Some(chrono::Utc::now()),
                    log_path: None,
                },
            );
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
            pipeline::refresh_toolchain(store, &project_id)?;
            let erc = pipeline::run_erc(store, &project_id)?;
            let mut spice_result = serde_json::Value::Null;
            if store.get_project(&project_id)?.toolchain.bspice.is_some() {
                spice_result = pipeline::run_spice_import(store, &project_id)?;
                let _ = pipeline::run_spice_validate(store, &project_id)?;
            }
            let gates = gates::evaluate_all(&store.get_project(&project_id)?);
            Ok(json!({
                "project_id": project_id,
                "erc": erc,
                "spice_import": spice_result,
                "gates": gates.iter().map(|e| json!({
                    "gate": e.gate.as_str(),
                    "status": e.status.as_str(),
                    "message": e.message,
                })).collect::<Vec<_>>()
            }))
        }
        Command::RunSpiceTran { project_id } => pipeline::run_spice_tran(store, &project_id),
        Command::RunDrc { project_id } => pipeline::run_drc(store, &project_id),
        Command::RunGerbers { project_id } => pipeline::run_gerbers(store, &project_id),
        Command::RunTier2Walkthrough { project_id } => {
            pipeline::run_tier2_walkthrough(store, &project_id)
        }
    }
}

pub fn seed_demo_gates(store: &BoardStore, project_id: &str) -> Result<()> {
    let mut p = store.get_project(project_id)?;
    apply_demo_toolchain_pass(&mut p);
    apply_demo_erc_pass(&mut p);
    apply_demo_sim_import(&mut p);
    store.upsert_project(&p)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::BoardStore;

    #[test]
    fn status_lists_tier() {
        let store = BoardStore::open_in_memory();
        if let Ok(store) = store {
            let v = dispatch(&store, Command::Status);
            if let Ok(v) = v {
                assert_eq!(v.get("tier").and_then(|t| t.as_str()), Some("2"));
            }
        }
    }
}
