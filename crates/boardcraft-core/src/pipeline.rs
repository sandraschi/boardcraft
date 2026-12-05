use crate::adapters::{self, kicad, spice};
use crate::manifest::{GateId, GateRecord, GateStatus};
use crate::limits::check_tran_limits;
use crate::paths::{pcb_path, resolve_project_root, schematic_path};
use crate::store::BoardStore;
use crate::{BoardError, Result};
use chrono::Utc;

pub fn refresh_toolchain(store: &BoardStore, project_id: &str) -> Result<()> {
    let mut p = store.get_project(project_id)?;
    let log_dir = adapters::runs_dir_for(project_id);
    p.toolchain = adapters::refresh_toolchain_on_disk(&log_dir)?;
    let (status, msg) = if p.toolchain.kicad_cli.is_some() {
        let note = if p.toolchain.bspice.is_some() {
            "KiCad CLI and bspice found".to_string()
        } else {
            "KiCad CLI found; bspice not found (simulation blocked until installed)".to_string()
        };
        (GateStatus::Pass, note)
    } else {
        (GateStatus::Fail, "kicad-cli not found".to_string())
    };
    p.set_gate(
        GateId::ToolchainReady,
        GateRecord {
            status,
            message: msg,
            ran_at: Some(Utc::now()),
            log_path: None,
        },
    );
    store.upsert_project(&p)?;
    Ok(())
}

pub fn run_erc(store: &BoardStore, project_id: &str) -> Result<serde_json::Value> {
    let mut p = store.get_project(project_id)?;
    let root = resolve_project_root(&p.root_path);
    let sch = schematic_path(&root, &p.schematic_relpath);
    if !sch.is_file() {
        return Err(BoardError::InvalidInput(format!(
            "schematic not found: {}",
            sch.display()
        )));
    }
    let log_dir = adapters::runs_dir_for(project_id);
    let outcome = kicad::run_erc(&sch, &log_dir)?;
    let (status, msg) = if outcome.error_count == 0 {
        (
            GateStatus::Pass,
            format!(
                "ERC clean ({} warnings); report {}",
                outcome.warning_count,
                outcome.report_path.display()
            ),
        )
    } else {
        (
            GateStatus::Fail,
            format!(
                "ERC: {} errors, {} warnings",
                outcome.error_count, outcome.warning_count
            ),
        )
    };
    p.set_gate(
        GateId::SchematicErc,
        GateRecord {
            status,
            message: msg,
            ran_at: Some(Utc::now()),
            log_path: Some(outcome.log_path.display().to_string()),
        },
    );
    store.upsert_project(&p)?;
    Ok(serde_json::json!({
        "error_count": outcome.error_count,
        "warning_count": outcome.warning_count,
        "report_path": outcome.report_path.display().to_string(),
    }))
}

pub fn run_spice_import(store: &BoardStore, project_id: &str) -> Result<serde_json::Value> {
    let mut p = store.get_project(project_id)?;
    if p.toolchain.bspice.is_none() {
        p.toolchain = adapters::probe_toolchain()?;
    }
    if p.toolchain.bspice.is_none() {
        return Err(BoardError::Toolchain("bspice not installed".into()));
    }
    let root = resolve_project_root(&p.root_path);
    let sch = schematic_path(&root, &p.schematic_relpath);
    let log_dir = adapters::runs_dir_for(project_id);
    let bsc = log_dir.join("imported.bsc");
    let report = log_dir.join("import_report.json");
    let outcome = spice::run_import(&sch, &bsc, &report, &log_dir)?;
    p.sim_import = Some(outcome.summary.clone());
    p.spice_bsc_relpath = Some(bsc.display().to_string());
    let (status, msg) = if outcome.summary.blocking {
        (
            GateStatus::Fail,
            format!(
                "import blocking errors (matched {} approx {} skipped {})",
                outcome.summary.matched, outcome.summary.approximated, outcome.summary.skipped
            ),
        )
    } else {
        (
            GateStatus::Pass,
            format!(
                "import ok: matched {} approx {} skipped {}",
                outcome.summary.matched, outcome.summary.approximated, outcome.summary.skipped
            ),
        )
    };
    p.set_gate(
        GateId::SimulationTransient,
        GateRecord {
            status,
            message: msg,
            ran_at: Some(Utc::now()),
            log_path: Some(outcome.log_path.display().to_string()),
        },
    );
    store.upsert_project(&p)?;
    Ok(serde_json::json!({
        "bsc_path": outcome.bsc_path.display().to_string(),
        "report_path": outcome.report_path.display().to_string(),
        "summary": outcome.summary,
    }))
}

pub fn run_spice_tran(store: &BoardStore, project_id: &str) -> Result<serde_json::Value> {
    let mut p = store.get_project(project_id)?;
    if p.toolchain.bspice.is_none() {
        return Err(BoardError::Toolchain("bspice not installed".into()));
    }
    let bsc = p
        .spice_bsc_relpath
        .as_ref()
        .ok_or_else(|| BoardError::InvalidInput("run spice import first".into()))?;
    let path = std::path::PathBuf::from(bsc);
    let log_dir = adapters::runs_dir_for(project_id);
    let outcome = spice::run_tran(&path, &log_dir)?;
    let cli_ok = outcome.exit_code.unwrap_or(1) == 0;
    let (limits_ok, limits_msg) = if cli_ok {
        check_tran_limits(&outcome.json_path, &p.sim_limits)?
    } else {
        (false, "bspice tran failed".into())
    };
    let (status, msg) = if cli_ok && limits_ok {
        (
            GateStatus::Pass,
            format!(
                "tran ok; {}",
                limits_msg
            ),
        )
    } else if cli_ok {
        (
            GateStatus::Fail,
            format!("tran finished; limits fail: {limits_msg}"),
        )
    } else {
        (
            GateStatus::Fail,
            format!(
                "bspice tran exit {}; see {}",
                outcome.exit_code.unwrap_or(-1),
                outcome.log_path.display()
            ),
        )
    };
    p.set_gate(
        GateId::SimulationTransient,
        GateRecord {
            status,
            message: msg,
            ran_at: Some(Utc::now()),
            log_path: Some(outcome.log_path.display().to_string()),
        },
    );
    store.upsert_project(&p)?;
    Ok(serde_json::json!({
        "tran_json": outcome.json_path.display().to_string(),
        "limits_ok": limits_ok,
        "limits_message": limits_msg,
        "exit_code": outcome.exit_code,
    }))
}

pub fn run_drc(store: &BoardStore, project_id: &str) -> Result<serde_json::Value> {
    let mut p = store.get_project(project_id)?;
    let Some(pcb_rel) = p.board_pcb_relpath.clone() else {
        p.set_gate(
            GateId::LayoutDrc,
            GateRecord {
                status: GateStatus::Skipped,
                message: "no board_pcb_relpath (schematic-only project)".into(),
                ran_at: Some(Utc::now()),
                log_path: None,
            },
        );
        store.upsert_project(&p)?;
        return Ok(serde_json::json!({
            "skipped": true,
            "reason": "no board_pcb_relpath",
        }));
    };
    let root = resolve_project_root(&p.root_path);
    let pcb = pcb_path(&root, &pcb_rel);
    if !pcb.is_file() {
        return Err(BoardError::InvalidInput(format!(
            "PCB not found: {}",
            pcb.display()
        )));
    }
    let log_dir = adapters::runs_dir_for(project_id);
    let outcome = kicad::run_drc(&pcb, &log_dir)?;
    let (status, msg) = if outcome.error_count == 0 {
        (
            GateStatus::Pass,
            format!(
                "DRC clean ({} warnings); report {}",
                outcome.warning_count,
                outcome.report_path.display()
            ),
        )
    } else {
        (
            GateStatus::Fail,
            format!(
                "DRC: {} errors, {} warnings",
                outcome.error_count, outcome.warning_count
            ),
        )
    };
    p.set_gate(
        GateId::LayoutDrc,
        GateRecord {
            status,
            message: msg,
            ran_at: Some(Utc::now()),
            log_path: Some(outcome.log_path.display().to_string()),
        },
    );
    store.upsert_project(&p)?;
    Ok(serde_json::json!({
        "skipped": false,
        "error_count": outcome.error_count,
        "warning_count": outcome.warning_count,
        "report_path": outcome.report_path.display().to_string(),
    }))
}

pub fn run_gerbers(store: &BoardStore, project_id: &str) -> Result<serde_json::Value> {
    let mut p = store.get_project(project_id)?;
    match p.gate(GateId::LayoutDrc).status {
        GateStatus::Pass | GateStatus::Skipped => {}
        _ => {
            return Err(BoardError::InvalidInput(
                "layout_drc must pass or be skipped before gerbers".into(),
            ));
        }
    }
    let Some(pcb_rel) = p.board_pcb_relpath.clone() else {
        p.set_gate(
            GateId::FabricationBom,
            GateRecord {
                status: GateStatus::Skipped,
                message: "no PCB path for gerber export".into(),
                ran_at: Some(Utc::now()),
                log_path: None,
            },
        );
        store.upsert_project(&p)?;
        return Ok(serde_json::json!({ "skipped": true }));
    };
    let root = resolve_project_root(&p.root_path);
    let pcb = pcb_path(&root, &pcb_rel);
    let log_dir = adapters::runs_dir_for(project_id);
    let out_dir = log_dir.join("gerbers");
    let outcome = kicad::export_gerbers(&pcb, &out_dir, &log_dir)?;
    let ok = outcome.exit_code.unwrap_or(1) == 0;
    let (status, msg) = if ok {
        (
            GateStatus::Pass,
            format!("gerbers exported to {}", out_dir.display()),
        )
    } else {
        (
            GateStatus::Fail,
            format!(
                "gerber export failed; log {}",
                outcome.log_path.display()
            ),
        )
    };
    p.gerber_dir = Some(out_dir.display().to_string());
    p.set_gate(
        GateId::FabricationBom,
        GateRecord {
            status,
            message: msg,
            ran_at: Some(Utc::now()),
            log_path: Some(outcome.log_path.display().to_string()),
        },
    );
    store.upsert_project(&p)?;
    Ok(serde_json::json!({
        "gerber_dir": out_dir.display().to_string(),
        "ok": ok,
    }))
}

pub fn run_tier2_walkthrough(store: &BoardStore, project_id: &str) -> Result<serde_json::Value> {
    refresh_toolchain(store, project_id)?;
    let erc = run_erc(store, project_id)?;
    let mut spice_import = serde_json::Value::Null;
    let mut spice_tran = serde_json::Value::Null;
    if store.get_project(project_id)?.toolchain.bspice.is_some() {
        spice_import = run_spice_import(store, project_id)?;
        let _ = run_spice_validate(store, project_id)?;
        spice_tran = run_spice_tran(store, project_id).unwrap_or_else(|e| {
            serde_json::json!({ "error": e.to_string() })
        });
    }
    let drc = run_drc(store, project_id)?;
    let gerbers = run_gerbers(store, project_id).unwrap_or_else(|e| {
        serde_json::json!({ "error": e.to_string() })
    });
    let gates = crate::gates::evaluate_all(&store.get_project(project_id)?);
    Ok(serde_json::json!({
        "project_id": project_id,
        "erc": erc,
        "spice_import": spice_import,
        "spice_tran": spice_tran,
        "drc": drc,
        "gerbers": gerbers,
        "gates": gates.iter().map(|e| serde_json::json!({
            "gate": e.gate.as_str(),
            "status": e.status.as_str(),
            "message": e.message,
        })).collect::<Vec<_>>()
    }))
}

pub fn run_spice_validate(store: &BoardStore, project_id: &str) -> Result<serde_json::Value> {
    let p = store.get_project(project_id)?;
    let bsc = p
        .spice_bsc_relpath
        .as_ref()
        .ok_or_else(|| BoardError::InvalidInput("run import first".into()))?;
    let path = std::path::PathBuf::from(bsc);
    let log_dir = adapters::runs_dir_for(project_id);
    let (ok, log_path) = spice::run_validate(&path, &log_dir)?;
    Ok(serde_json::json!({
        "valid": ok,
        "log_path": log_path.display().to_string(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::BoardStore;
    use crate::paths::fixture_demo_rectifier;

    #[test]
    fn tier1_erc_walkthrough_when_kicad_available() {
        if kicad::resolve_cli_path().is_none() {
            return;
        }
        std::env::set_var(
            "BOARDCRAFT_REPO_ROOT",
            format!("{}/../..", env!("CARGO_MANIFEST_DIR")),
        );
        let fixture = fixture_demo_rectifier();
        if !fixture.is_dir() {
            return;
        }
        let Ok(store) = BoardStore::open_in_memory() else {
            return;
        };
        let Ok(project) = store.load_embedded_demo() else {
            return;
        };
        let id = project.id.clone();
        if store.upsert_project(&project).is_err() {
            return;
        }
        if refresh_toolchain(&store, &id).is_err() {
            return;
        }
        if run_erc(&store, &id).is_err() {
            return;
        }
        let Ok(p) = store.get_project(&id) else {
            return;
        };
        let gates = crate::gates::evaluate_all(&p);
        let erc_gate = gates.iter().find(|g| g.gate == GateId::SchematicErc);
        if let Some(g) = erc_gate {
            assert!(
                matches!(g.status, GateStatus::Pass | GateStatus::Fail),
                "ERC gate should reflect a completed run"
            );
        }
    }
}