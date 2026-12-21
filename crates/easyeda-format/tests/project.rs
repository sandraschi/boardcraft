//! Project folder reader (SPEC section 1) plus the opt-in corpus check (section 8).

mod common;

use common::{atom, dochead};
use easyeda_format::{read_project, Error};
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// A temp folder removed on drop.
struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> std::io::Result<Self> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "easyeda-format-{tag}-{}-{nanos}",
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

fn pcb_text(uuid: &str, width: u32) -> String {
    [
        dochead("PCB", uuid),
        atom(
            "POLY",
            "outline",
            2,
            json!({"layerId": 11, "polyType": "BOARD_OUTLINE", "width": 10,
                   "path": ["R", 0, 1000, width, 1000, 0, 0]}),
        ),
    ]
    .concat()
}

fn write(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, text)
}

#[test]
fn project_name_comes_from_the_eprj3_and_each_epcb2_is_one_pcb() -> TestResult {
    let tmp = TempDir::new("proj")?;
    let root = tmp.0.join("folder-name");
    write(&root.join("Gadget.eprj3"), "{}")?;
    write(
        &root.join("pcb").join("Main.epcb2"),
        &pcb_text("pcb00000000000a1", 2000),
    )?;
    write(
        &root.join("pcb").join("Aux.epcb2"),
        &pcb_text("pcb00000000000a2", 500),
    )?;
    write(&root.join("pcb").join("notes.txt"), "not a pcb")?;
    write(
        &root.join("sch").join("Sheet.esch2"),
        "garbage that must not be read",
    )?;

    let project = read_project(&root)?;
    assert_eq!(project.name, "Gadget");
    let names: Vec<&str> = project.pcbs.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["Aux", "Main"]);
    let main_w = project.pcbs[1].outline[0].contour.bounding_box().width();
    let aux_w = project.pcbs[0].outline[0].contour.bounding_box().width();
    assert!(main_w > aux_w);

    // The .eprj3 file itself is also accepted as the entry point.
    let again = read_project(&root.join("Gadget.eprj3"))?;
    assert_eq!(again.pcbs.len(), 2);
    Ok(())
}

#[test]
fn project_without_eprj3_falls_back_to_the_folder_name() -> TestResult {
    let tmp = TempDir::new("noindex")?;
    let root = tmp.0.join("Bare");
    write(
        &root.join("pcb").join("B.epcb2"),
        &pcb_text("pcb00000000000b1", 100),
    )?;
    let project = read_project(&root)?;
    assert_eq!(project.name, "Bare");
    assert_eq!(project.pcbs.len(), 1);
    Ok(())
}

#[test]
fn framing_error_in_a_pcb_file_names_file_and_line() -> TestResult {
    let tmp = TempDir::new("bad")?;
    let root = tmp.0.join("Broken");
    let text = [
        dochead("PCB", "p"),
        "{\"type\":\"NET\",\"id\":\"n\"}||{}|\n".to_string(),
    ]
    .concat();
    write(&root.join("pcb").join("Bad.epcb2"), &text)?;
    let err = read_project(&root).err().ok_or("expected an error")?;
    let msg = err.to_string();
    assert!(msg.contains("Bad.epcb2") && msg.contains("line 2"), "{msg}");
    assert!(matches!(err, Error::File { .. }));
    Ok(())
}

#[test]
fn missing_folder_is_an_io_error() {
    let err = read_project(Path::new("Z:/definitely/not/here/easyeda-format"));
    assert!(matches!(err, Err(Error::Io { .. })));
}

/// Reads a real project folder named by `EASYEDA_FORMAT_CORPUS` (local mirror only, never committed).
#[test]
#[ignore = "needs EASYEDA_FORMAT_CORPUS pointing at a local EasyEDA project folder"]
fn corpus_project_parses() -> TestResult {
    let dir = std::env::var("EASYEDA_FORMAT_CORPUS")?;
    let project = read_project(Path::new(&dir))?;
    println!("project {:?}: {} pcb(s)", project.name, project.pcbs.len());
    assert!(!project.pcbs.is_empty());
    for pcb in &project.pcbs {
        let b = pcb.outline.first().map(|o| o.contour.bounding_box());
        println!(
            "  pcb {:?}: outline contours {}, first bbox {:?}",
            pcb.name,
            pcb.outline.len(),
            b.map(|b| (b.width(), b.height()))
        );
        println!(
            "  stackup {} layers, total {:.3} mil = {:.3} mm",
            pcb.stackup.len(),
            pcb.board_thickness_mil(),
            easyeda_format::mil_to_mm(pcb.board_thickness_mil())
        );
        for l in &pcb.stackup {
            println!(
                "    layer {} {:?} {} mil",
                l.layer_id, l.material, l.thickness_mil
            );
        }
        println!("  components {}", pcb.components.len());
        for c in &pcb.components {
            println!(
                "    {:?} {:?} ({}, {}) {}deg dev={:?} fp={:?} part={:?} model={:?}",
                c.designator,
                c.side,
                c.x,
                c.y,
                c.angle,
                c.device_uuid.is_some(),
                c.footprint_title,
                c.supplier_part.is_some(),
                c.model_3d.is_some()
            );
        }
        println!("  shells {}, bosses {}", pcb.shells.len(), pcb.bosses.len());
        for w in &pcb.warnings {
            println!("  warning: {w}");
        }
        assert!(!pcb.outline.is_empty(), "no outline in {}", pcb.name);
        let total_mm = easyeda_format::mil_to_mm(pcb.board_thickness_mil());
        if !pcb.stackup.is_empty() {
            assert!(
                total_mm > 0.2 && total_mm < 5.0,
                "implausible board thickness {total_mm} mm"
            );
        }
    }
    Ok(())
}
