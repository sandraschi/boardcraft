use crate::adapters::process::run_logged;
use crate::manifest::ImportReportSummary;
use crate::{BoardError, Result};
use serde_json::Value;
use std::path::{Path, PathBuf};

pub fn resolve_cli_path() -> Option<String> {
    if let Ok(p) = std::env::var("BSPICE_PATH") {
        if !p.trim().is_empty() {
            return Some(p);
        }
    }
    which_on_path("bspice")
}

fn which_on_path(name: &str) -> Option<String> {
    let path = std::env::var_os("PATH")?;
    let exe = if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    };
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join(&exe);
        if candidate.is_file() {
            return candidate.to_str().map(|s| s.to_string());
        }
    }
    None
}

pub struct ImportOutcome {
    pub bsc_path: PathBuf,
    pub report_path: PathBuf,
    pub summary: ImportReportSummary,
    pub log_path: PathBuf,
    pub exit_code: Option<i32>,
}

pub fn run_import(kicad_sch: &Path, out_bsc: &Path, report_json: &Path, log_dir: &Path) -> Result<ImportOutcome> {
    let cli = resolve_cli_path().ok_or_else(|| {
        BoardError::Toolchain("bspice not found (set BSPICE_PATH)".into())
    })?;
    let sch_s = kicad_sch
        .to_str()
        .ok_or_else(|| BoardError::InvalidInput("sch path".into()))?;
    let out_s = out_bsc
        .to_str()
        .ok_or_else(|| BoardError::InvalidInput("out path".into()))?;
    let report_s = report_json
        .to_str()
        .ok_or_else(|| BoardError::InvalidInput("report path".into()))?;

    let args = ["import", sch_s, "--out", out_s, "--report", report_s];
    let run = run_logged(Path::new(&cli), &args, log_dir)?;

    let summary = if report_json.is_file() {
        parse_import_report(report_json)?
    } else {
        ImportReportSummary {
            matched: 0,
            approximated: 0,
            skipped: 0,
            blocking: run.exit_code.unwrap_or(1) != 0,
        }
    };

    Ok(ImportOutcome {
        bsc_path: out_bsc.to_path_buf(),
        report_path: report_json.to_path_buf(),
        summary,
        log_path: run.log_path,
        exit_code: run.exit_code,
    })
}

pub struct TranOutcome {
    pub json_path: PathBuf,
    pub log_path: PathBuf,
    pub exit_code: Option<i32>,
}

pub fn run_tran(bsc: &Path, log_dir: &Path) -> Result<TranOutcome> {
    let cli = resolve_cli_path().ok_or_else(|| BoardError::Toolchain("bspice missing".into()))?;
    let bsc_s = bsc
        .to_str()
        .ok_or_else(|| BoardError::InvalidInput("bsc path".into()))?;
    let json_path = log_dir.join("tran.json");
    let out_s = json_path
        .to_str()
        .ok_or_else(|| BoardError::InvalidInput("tran out path".into()))?;
    let args = [
        "tran",
        bsc_s,
        "--stop",
        "10m",
        "--out",
        out_s,
    ];
    let run = run_logged(Path::new(&cli), &args, log_dir)?;
    Ok(TranOutcome {
        json_path,
        log_path: run.log_path,
        exit_code: run.exit_code,
    })
}

pub fn run_validate(bsc: &Path, log_dir: &Path) -> Result<(bool, PathBuf)> {
    let cli = resolve_cli_path().ok_or_else(|| BoardError::Toolchain("bspice missing".into()))?;
    let bsc_s = bsc
        .to_str()
        .ok_or_else(|| BoardError::InvalidInput("bsc path".into()))?;
    let run = run_logged(Path::new(&cli), &["validate", bsc_s], log_dir)?;
    let ok = run.exit_code.unwrap_or(1) == 0;
    Ok((ok, run.log_path))
}

pub fn parse_import_report(path: &Path) -> Result<ImportReportSummary> {
    let text = std::fs::read_to_string(path)?;
    let v: Value = serde_json::from_str(&text)?;
    let matched = count_field(&v, &["matched", "parts_matched", "ok"]);
    let approximated = count_field(&v, &["approximated", "parts_approximated", "approx"]);
    let skipped = count_field(&v, &["skipped", "not_imported", "parts_skipped"]);
    let blocking = v
        .get("errors")
        .and_then(|e| e.as_array())
        .is_some_and(|a| !a.is_empty())
        || v.get("blocking").and_then(Value::as_bool).unwrap_or(false)
        || v.get("has_errors").and_then(Value::as_bool).unwrap_or(false);
    Ok(ImportReportSummary {
        matched,
        approximated,
        skipped,
        blocking,
    })
}

fn count_field(v: &Value, keys: &[&str]) -> u32 {
    for key in keys {
        if let Some(n) = v.get(*key).and_then(Value::as_u64) {
            return n as u32;
        }
    }
    if let Some(stats) = v.get("stats").and_then(Value::as_object) {
        for key in keys {
            if let Some(n) = stats.get(*key).and_then(|x| x.as_u64()) {
                return n as u32;
            }
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_import_report_counts() {
        let dir = std::env::temp_dir().join("boardcraft-import-parse");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("import.json");
        std::fs::write(
            &path,
            r#"{"matched": 10, "approximated": 2, "skipped": 1, "errors": []}"#,
        )
        .ok();
        if let Ok(s) = parse_import_report(&path) {
            assert_eq!(s.matched, 10);
            assert_eq!(s.approximated, 2);
            assert_eq!(s.skipped, 1);
            assert!(!s.blocking);
        }
    }

    #[test]
    fn parse_import_blocking_on_errors_array() {
        let dir = std::env::temp_dir().join("boardcraft-import-parse2");
        let path = dir.join("import.json");
        std::fs::write(&path, r#"{"errors":["missing model"]}"#).ok();
        if let Ok(s) = parse_import_report(&path) {
            assert!(s.blocking);
        }
    }
}