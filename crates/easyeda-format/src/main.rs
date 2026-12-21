//! `easyeda-format <project folder | .eprj3 | .epcb2> [--out DIR]`
//!
//! Writes `<pcb>.outline.dxf` and `<pcb>.placements.json` for every PCB into DIR (default: the
//! current folder), prints each written path, and reports warnings on stderr.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use easyeda_format::dxf::outline_dxf;
use easyeda_format::placement::placements_json;
use easyeda_format::{read_pcb_file, read_project, Pcb};
use serde_json::json;

const USAGE: &str = "usage: easyeda-format <project folder | .eprj3 | .epcb2> [--out DIR]";

struct Args {
    input: PathBuf,
    out: PathBuf,
}

fn parse_args() -> Result<Args, String> {
    let mut input = None;
    let mut out = PathBuf::from(".");
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--out" | "-o") => {
                out = args
                    .next()
                    .map(PathBuf::from)
                    .ok_or("--out needs a folder")?;
            }
            Some("--help" | "-h") => return Err(String::new()),
            _ if input.is_none() => input = Some(PathBuf::from(arg)),
            _ => return Err(format!("unexpected argument {}", arg.to_string_lossy())),
        }
    }
    let input = input.ok_or("missing input path")?;
    Ok(Args { input, out })
}

fn is_epcb2(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("epcb2"))
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    println!("{}", path.display());
    Ok(())
}

fn export(project: Option<&str>, pcbs: &[Pcb], out: &Path) -> Result<(), String> {
    fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    for pcb in pcbs {
        for w in &pcb.warnings {
            eprintln!("warning: {}: {w}", pcb.name);
        }
        write(
            &out.join(format!("{}.outline.dxf", pcb.name)),
            &outline_dxf(pcb),
        )?;
        let mut doc = placements_json(pcb);
        doc["project"] = json!(project);
        let text = serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())?;
        write(&out.join(format!("{}.placements.json", pcb.name)), &text)?;
    }
    Ok(())
}

fn run() -> Result<(), String> {
    let args = parse_args()?;
    if is_epcb2(&args.input) {
        let pcbs = read_pcb_file(&args.input).map_err(|e| e.to_string())?;
        export(None, &pcbs, &args.out)
    } else {
        let project = read_project(&args.input).map_err(|e| e.to_string())?;
        if project.pcbs.is_empty() {
            return Err(format!(
                "no PCB found under {}",
                project.root.join("pcb").display()
            ));
        }
        export(Some(&project.name), &project.pcbs, &args.out)
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            if !msg.is_empty() {
                eprintln!("error: {msg}");
            }
            eprintln!("{USAGE}");
            ExitCode::FAILURE
        }
    }
}
