//! The `easyeda-format` command line tool on an invented temp project.

mod common;

use common::{atom, dochead};
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> std::io::Result<Self> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "easyeda-format-cli-{tag}-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir)?;
        Ok(Self(dir))
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn exe() -> Command {
    Command::new(env!("CARGO_BIN_EXE_easyeda-format"))
}

#[test]
fn writes_dxf_and_json_per_pcb_into_the_output_folder() -> TestResult {
    let tmp = TempDir::new("ok")?;
    let root = tmp.0.join("Proj");
    fs::create_dir_all(root.join("pcb"))?;
    fs::write(root.join("Proj.eprj3"), "{}")?;
    let text = [
        dochead("PCB", "pcb0000000000001"),
        atom(
            "POLY",
            "o",
            2,
            json!({"layerId": 11, "polyType": "BOARD_OUTLINE", "width": 10,
                   "path": ["R", 0, 1000, 1000, 1000, 0, 0]}),
        ),
        atom(
            "COMPONENT",
            "c1",
            3,
            json!({"layerId": 1, "x": 10, "y": 10, "angle": 0, "attrs": {}}),
        ),
    ]
    .concat();
    fs::write(root.join("pcb").join("Main.epcb2"), text)?;
    let out = tmp.0.join("out");

    let status = exe().arg(&root).arg("--out").arg(&out).output()?;
    assert!(
        status.status.success(),
        "{}",
        String::from_utf8_lossy(&status.stderr)
    );

    let dxf = fs::read_to_string(out.join("Main.outline.dxf"))?;
    assert!(dxf.contains("POLYLINE") && dxf.trim_end().ends_with("EOF"));
    let json: Value = serde_json::from_str(&fs::read_to_string(out.join("Main.placements.json"))?)?;
    assert_eq!(json["components"].as_array().map(Vec::len), Some(1));
    assert_eq!(json["project"], "Proj");
    let stdout = String::from_utf8_lossy(&status.stdout);
    assert!(stdout.contains("Main.outline.dxf") && stdout.contains("Main.placements.json"));
    Ok(())
}

#[test]
fn missing_project_fails_with_a_message() -> TestResult {
    let tmp = TempDir::new("missing")?;
    let status = exe().arg(tmp.0.join("nope")).output()?;
    assert!(!status.status.success());
    assert!(!status.stderr.is_empty());
    Ok(())
}

#[test]
fn no_arguments_prints_usage_and_fails() -> TestResult {
    let status = exe().output()?;
    assert!(!status.status.success());
    assert!(String::from_utf8_lossy(&status.stderr).contains("usage"));
    Ok(())
}
