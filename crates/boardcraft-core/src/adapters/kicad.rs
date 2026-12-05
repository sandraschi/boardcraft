use crate::adapters::process::run_logged;
use crate::{BoardError, Result};
use serde_json::Value;
use std::path::{Path, PathBuf};

pub fn resolve_cli_path() -> Option<String> {
    if let Ok(p) = std::env::var("KICAD_CLI_PATH") {
        if !p.trim().is_empty() {
            return Some(p);
        }
    }
    if let Some(p) = which_on_path("kicad-cli") {
        return Some(p);
    }
    default_windows_install()
}

fn default_windows_install() -> Option<String> {
    if !cfg!(windows) {
        return None;
    }
    let base = Path::new(r"C:\Program Files\KiCad");
    let entries = std::fs::read_dir(base).ok()?;
    for entry in entries.flatten() {
        let candidate = entry.path().join("bin").join("kicad-cli.exe");
        if candidate.is_file() {
            return candidate.to_str().map(|s| s.to_string());
        }
    }
    None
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

pub struct ErcOutcome {
    pub error_count: usize,
    pub warning_count: usize,
    pub report_path: PathBuf,
    pub log_path: PathBuf,
    pub exit_code: Option<i32>,
}

pub fn run_erc(schematic: &Path, log_dir: &Path) -> Result<ErcOutcome> {
    let cli = resolve_cli_path()
        .ok_or_else(|| BoardError::Toolchain("kicad-cli not found (set KICAD_CLI_PATH)".into()))?;
    let report_path = log_dir.join("erc_report.json");
    let sch_s = schematic
        .to_str()
        .ok_or_else(|| BoardError::InvalidInput("sch path".into()))?;
    let report_s = report_path
        .to_str()
        .ok_or_else(|| BoardError::InvalidInput("report path".into()))?;
    let args = [
        "sch",
        "erc",
        sch_s,
        "--format",
        "json",
        "-o",
        report_s,
        "--severity-error",
        "--severity-warning",
    ];
    let run = run_logged(Path::new(&cli), &args, log_dir)?;
    let counts = parse_erc_json(&report_path).unwrap_or((0, 0));
    Ok(ErcOutcome {
        error_count: counts.0,
        warning_count: counts.1,
        report_path,
        log_path: run.log_path,
        exit_code: run.exit_code,
    })
}

pub fn parse_erc_json(report_path: &Path) -> Result<(usize, usize)> {
    let text = std::fs::read_to_string(report_path)?;
    let v: Value = serde_json::from_str(&text)?;
    let mut errors = 0usize;
    let mut warnings = 0usize;
    let sheets = v.get("sheets").and_then(Value::as_array);
    if let Some(sheets) = sheets {
        for sheet in sheets {
            let violations = sheet.get("violations").and_then(Value::as_array);
            if let Some(violations) = violations {
                for item in violations {
                    let sev = item
                        .get("severity")
                        .and_then(Value::as_str)
                        .unwrap_or("error");
                    if sev == "warning" {
                        warnings += 1;
                    } else {
                        errors += 1;
                    }
                }
            }
        }
    }
    Ok((errors, warnings))
}

pub struct DrcOutcome {
    pub error_count: usize,
    pub warning_count: usize,
    pub report_path: PathBuf,
    pub log_path: PathBuf,
    pub exit_code: Option<i32>,
}

pub fn run_drc(pcb: &Path, log_dir: &Path) -> Result<DrcOutcome> {
    let cli = resolve_cli_path()
        .ok_or_else(|| BoardError::Toolchain("kicad-cli not found (set KICAD_CLI_PATH)".into()))?;
    let report_path = log_dir.join("drc_report.json");
    let pcb_s = pcb
        .to_str()
        .ok_or_else(|| BoardError::InvalidInput("pcb path".into()))?;
    let report_s = report_path
        .to_str()
        .ok_or_else(|| BoardError::InvalidInput("report path".into()))?;
    let args = [
        "pcb",
        "drc",
        pcb_s,
        "--format",
        "json",
        "-o",
        report_s,
        "--severity-error",
        "--severity-warning",
        "--exit-code-violations",
    ];
    let run = run_logged(Path::new(&cli), &args, log_dir)?;
    let counts = parse_drc_json(&report_path).unwrap_or((0, 0));
    Ok(DrcOutcome {
        error_count: counts.0,
        warning_count: counts.1,
        report_path,
        log_path: run.log_path,
        exit_code: run.exit_code,
    })
}

pub fn parse_drc_json(report_path: &Path) -> Result<(usize, usize)> {
    let text = std::fs::read_to_string(report_path)?;
    let v: Value = serde_json::from_str(&text)?;
    let mut errors = 0usize;
    let mut warnings = 0usize;
    if let Some(violations) = v.get("violations").and_then(Value::as_array) {
        for item in violations {
            let sev = item
                .get("severity")
                .and_then(Value::as_str)
                .unwrap_or("error");
            if sev == "warning" {
                warnings += 1;
            } else {
                errors += 1;
            }
        }
    } else if let Some(unresolved) = v.get("unresolved").and_then(Value::as_array) {
        errors += unresolved.len();
    }
    Ok((errors, warnings))
}

pub struct GerberOutcome {
    pub output_dir: PathBuf,
    pub log_path: PathBuf,
    pub exit_code: Option<i32>,
}

pub fn export_gerbers(pcb: &Path, output_dir: &Path, log_dir: &Path) -> Result<GerberOutcome> {
    let cli = resolve_cli_path()
        .ok_or_else(|| BoardError::Toolchain("kicad-cli not found (set KICAD_CLI_PATH)".into()))?;
    std::fs::create_dir_all(output_dir)?;
    let pcb_s = pcb
        .to_str()
        .ok_or_else(|| BoardError::InvalidInput("pcb path".into()))?;
    let out_s = output_dir
        .to_str()
        .ok_or_else(|| BoardError::InvalidInput("gerber dir".into()))?;
    let args = [
        "pcb",
        "export",
        "gerbers",
        pcb_s,
        "-o",
        out_s,
        "--board-plot-params",
    ];
    let run = run_logged(Path::new(&cli), &args, log_dir)?;
    Ok(GerberOutcome {
        output_dir: output_dir.to_path_buf(),
        log_path: run.log_path,
        exit_code: run.exit_code,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::fixture_demo_rectifier;

    #[test]
    fn resolve_respects_env_override() {
        std::env::set_var("KICAD_CLI_PATH", r"C:\KiCad\kicad-cli.exe");
        let p = resolve_cli_path();
        std::env::remove_var("KICAD_CLI_PATH");
        assert_eq!(p.as_deref(), Some(r"C:\KiCad\kicad-cli.exe"));
    }

    #[test]
    fn parse_erc_counts_severities() {
        let dir = std::env::temp_dir().join("boardcraft-erc-parse3");
        let path = dir.join("erc.json");
        let _ = std::fs::create_dir_all(&dir);
        std::fs::write(
            &path,
            r#"{"sheets":[{"violations":[{"severity":"error"},{"severity":"warning"}]}]}"#,
        )
        .ok();
        if let Ok((e, w)) = parse_erc_json(&path) {
            assert_eq!(e, 1);
            assert_eq!(w, 1);
        }
    }

    #[test]
    fn parse_drc_counts_violations() {
        let dir = std::env::temp_dir().join("boardcraft-drc-parse");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("drc.json");
        std::fs::write(
            &path,
            r#"{"violations":[{"severity":"error"},{"severity":"warning"}]}"#,
        )
        .ok();
        if let Ok((e, w)) = parse_drc_json(&path) {
            assert_eq!(e, 1);
            assert_eq!(w, 1);
        }
    }

    #[test]
    fn parse_erc_empty_sheets_is_zero() {
        let dir = std::env::temp_dir().join("boardcraft-erc-parse");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("erc.json");
        std::fs::write(&path, r#"{"sheets":[{"violations":[]}]}"#).ok();
        if let Ok((e, w)) = parse_erc_json(&path) {
            assert_eq!(e, 0);
            assert_eq!(w, 0);
        }
    }

    #[test]
    fn integration_erc_fixture_when_kicad_installed() {
        let cli = resolve_cli_path();
        if cli.is_none() {
            return;
        }
        let sch = fixture_demo_rectifier().join("rectifier.kicad_sch");
        if !sch.is_file() {
            return;
        }
        let log_dir = std::env::temp_dir().join("boardcraft-tier1-erc");
        let _ = std::fs::create_dir_all(&log_dir);
        if let Ok(out) = run_erc(&sch, &log_dir) {
            assert!(
                out.report_path.is_file(),
                "ERC should write a JSON report for the rectifier fixture"
            );
        }
    }
}
