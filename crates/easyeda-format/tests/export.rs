//! Step 2 outputs: DXF board outline and placement JSON. Invented fixtures only.

mod common;

use common::{atom, close, dochead};
use easyeda_format::dxf::outline_dxf;
use easyeda_format::placement::placements_json;
use easyeda_format::{read_pcb_str, Pcb};
use serde_json::{json, Value};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn pcb_from(lines: &[String]) -> Result<Pcb, Box<dyn std::error::Error>> {
    let mut pcbs = read_pcb_str(&lines.concat(), "Demo")?;
    pcbs.pop().ok_or_else(|| "no PCB".into())
}

/// DXF as (group code, value) pairs.
fn pairs(dxf: &str) -> Result<Vec<(i32, String)>, Box<dyn std::error::Error>> {
    let lines: Vec<&str> = dxf.lines().collect();
    if !lines.len().is_multiple_of(2) {
        return Err("odd number of DXF lines".into());
    }
    lines
        .chunks(2)
        .map(|c| Ok((c[0].trim().parse::<i32>()?, c[1].to_string())))
        .collect()
}

fn values(p: &[(i32, String)], code: i32) -> Vec<f64> {
    p.iter()
        .filter(|(c, _)| *c == code)
        .filter_map(|(_, v)| v.trim().parse().ok())
        .collect()
}

fn count(p: &[(i32, String)], entity: &str) -> usize {
    p.iter().filter(|(c, v)| *c == 0 && v == entity).count()
}

fn outline_poly(id: &str, path: Value) -> String {
    atom(
        "POLY",
        id,
        2,
        json!({"layerId": 11, "polyType": "BOARD_OUTLINE", "width": 10, "path": path}),
    )
}

#[test]
fn dxf_has_sections_units_and_one_closed_polyline_in_mm() -> TestResult {
    let pcb = pcb_from(&[
        dochead("PCB", "pcb0000000000001"),
        outline_poly("o", json!(["R", 0, 1000, 2000, 1000, 0, 0])),
    ])?;
    let dxf = outline_dxf(&pcb);
    let p = pairs(&dxf)?;
    assert_eq!(p.first(), Some(&(0, "SECTION".to_string())));
    assert_eq!(p.last(), Some(&(0, "EOF".to_string())));
    assert!(p.contains(&(9, "$INSUNITS".to_string())));
    assert_eq!(count(&p, "POLYLINE"), 1);
    assert_eq!(count(&p, "VERTEX"), 4);
    assert_eq!(count(&p, "SEQEND"), 1);
    // closed flag on the polyline
    assert!(p.contains(&(70, "1".to_string())));
    // 2000 x 1000 mil = 50.8 x 25.4 mm, y up
    let xs = values(&p, 10);
    let ys = values(&p, 20);
    let max_x = xs.iter().cloned().fold(f64::MIN, f64::max);
    let max_y = ys.iter().cloned().fold(f64::MIN, f64::max);
    let min_y = ys.iter().cloned().fold(f64::MAX, f64::min);
    assert!(close(max_x, 50.8), "max_x {max_x}");
    assert!(close(max_y, 25.4) && close(min_y, 0.0));
    assert!(p.iter().any(|(c, v)| *c == 8 && v == "BOARD_OUTLINE"));
    Ok(())
}

#[test]
fn dxf_arcs_become_vertex_bulges() -> TestResult {
    let pcb = pcb_from(&[
        dochead("PCB", "pcb0000000000001"),
        outline_poly("o", json!(["R", 0, 1000, 1000, 1000, 0, 100])),
    ])?;
    let p = pairs(&outline_dxf(&pcb))?;
    assert_eq!(count(&p, "VERTEX"), 8);
    let bulges = values(&p, 42);
    let quarter = (22.5f64).to_radians().tan();
    assert_eq!(bulges.iter().filter(|b| close(**b, quarter)).count(), 4);
    Ok(())
}

#[test]
fn dxf_clockwise_arc_has_negative_bulge_and_circles_are_circles() -> TestResult {
    let pcb = pcb_from(&[
        dochead("PCB", "pcb0000000000001"),
        outline_poly("a", json!([0, 0, "L", 1000, 0, "ARC", -90, 0, 1000])),
        outline_poly("c", json!(["CIRCLE", 500, 500, 100])),
    ])?;
    let p = pairs(&outline_dxf(&pcb))?;
    assert_eq!(count(&p, "POLYLINE"), 1);
    assert_eq!(count(&p, "CIRCLE"), 1);
    assert!(values(&p, 42)
        .iter()
        .any(|b| close(*b, -(22.5f64).to_radians().tan())));
    assert!(values(&p, 40).iter().any(|r| close(*r, 2.54)));
    Ok(())
}

#[test]
fn dxf_without_outline_is_still_a_valid_empty_drawing() -> TestResult {
    let pcb = pcb_from(&[dochead("PCB", "pcb0000000000001")])?;
    let p = pairs(&outline_dxf(&pcb))?;
    assert_eq!(count(&p, "POLYLINE") + count(&p, "CIRCLE"), 0);
    assert_eq!(p.last(), Some(&(0, "EOF".to_string())));
    Ok(())
}

fn placement_fixture() -> Result<Pcb, Box<dyn std::error::Error>> {
    pcb_from(&[
        dochead("PCB", "pcb0000000000001"),
        outline_poly("o", json!(["R", 0, 1000, 2000, 1000, 0, 0])),
        atom(
            "LAYER_PHYS",
            r#"["LAYER_PHYS",1]"#,
            2,
            json!({"thickness": 1.5, "zIndex": 0}),
        ),
        atom(
            "LAYER_PHYS",
            r#"["LAYER_PHYS",2]"#,
            2,
            json!({"thickness": 60.0, "zIndex": 1}),
        ),
        atom(
            "COMPONENT",
            "c1",
            3,
            json!({"layerId": 1, "x": 1000, "y": 500, "angle": 90, "attrs": {}}),
        ),
        atom(
            "ATTR",
            "a1",
            4,
            json!({"parentId": "c1", "key": "Designator", "value": "U1"}),
        ),
        atom(
            "ATTR",
            "a2",
            4,
            json!({"parentId": "c1", "key": "Device", "value": "dev0000000000001"}),
        ),
        atom(
            "ATTR",
            "a3",
            4,
            json!({"parentId": "c1", "key": "Footprint", "value": "fp00000000000001"}),
        ),
        atom(
            "COMPONENT",
            "c2",
            5,
            json!({"layerId": 2, "x": 0, "y": 0, "angle": 0, "attrs": {}}),
        ),
        atom(
            "SHELL",
            "s1",
            6,
            json!({"shellType": "T&B", "shellHeight": 1000, "pcbHeight": 100,
            "thickness": 50, "path": [["R", -100, 1100, 2200, 1200, 0, 0]]}),
        ),
        atom(
            "BOSS",
            "b1",
            7,
            json!({"layerId": 54, "centerX": 100, "centerY": 100, "specification": "M3",
            "depth": 200, "thickness": 30, "holeDiameter": 100, "counterBore": null, "stiffener": null}),
        ),
        dochead("DEVICE", "dev0000000000001"),
        atom(
            "META",
            "META",
            2,
            json!({"title": "W", "attributes": {
            "Supplier Part": "SP-0001", "Manufacturer Part": "WIDGET-9",
            "3D Model": "mdl0000000000001|lib0000000000001", "3D Model Title": "BODY",
            "3D Model Transform": "1,2,3,0,0,0,0,0,0"}}),
        ),
        dochead("FOOTPRINT", "fp00000000000001"),
        atom("META", "META", 2, json!({"title": "SOIC-8"})),
    ])
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

#[test]
fn placement_json_is_in_mm_with_resolved_references() -> TestResult {
    let j = placements_json(&placement_fixture()?);
    assert_eq!(j["format"], "easyeda-format/placements");
    assert_eq!(j["version"], 1);
    assert_eq!(j["units"], "mm");
    assert_eq!(j["pcb"]["name"], "Demo");
    assert!(close(f(&j["board"]["thickness"]), 61.5 * 0.0254));
    let bbox = &j["board"]["outline_bbox"];
    assert!(close(f(&bbox["max_x"]), 50.8) && close(f(&bbox["min_y"]), 0.0));

    let comps = j["components"].as_array().ok_or("components")?;
    assert_eq!(comps.len(), 2);
    let u1 = &comps[0];
    assert_eq!(u1["designator"], "U1");
    assert_eq!(u1["side"], "top");
    assert!(close(f(&u1["x"]), 25.4) && close(f(&u1["y"]), 12.7));
    assert!(close(f(&u1["rotation"]), 90.0));
    assert_eq!(u1["lcsc"], "SP-0001");
    assert_eq!(u1["mpn"], "WIDGET-9");
    assert_eq!(u1["footprint"], "SOIC-8");
    assert_eq!(u1["model_3d"]["uuid"], "mdl0000000000001");
    assert_eq!(u1["model_3d"]["library_uuid"], "lib0000000000001");
    assert_eq!(u1["model_3d"]["title"], "BODY");
    assert_eq!(u1["model_3d"]["transform"], "1,2,3,0,0,0,0,0,0");

    let c2 = &comps[1];
    assert_eq!(c2["side"], "bottom");
    assert!(c2["designator"].is_null() && c2["lcsc"].is_null() && c2["model_3d"].is_null());
    Ok(())
}

#[test]
fn placement_json_carries_the_enclosure_in_mm() -> TestResult {
    let j = placements_json(&placement_fixture()?);
    let shell = &j["enclosure"]["shells"][0];
    assert_eq!(shell["type"], "T&B");
    assert!(close(f(&shell["shell_height"]), 25.4));
    assert!(close(f(&shell["outline_bbox"]["min_x"]), -2.54));
    let boss = &j["enclosure"]["bosses"][0];
    assert_eq!(boss["specification"], "M3");
    assert!(close(f(&boss["hole_diameter"]), 2.54));
    // relation: the shell encloses the board
    let board = &j["board"]["outline_bbox"];
    assert!(f(&shell["outline_bbox"]["min_x"]) < f(&board["min_x"]));
    assert!(f(&shell["outline_bbox"]["max_x"]) > f(&board["max_x"]));
    Ok(())
}

#[test]
fn placement_json_lists_warnings() -> TestResult {
    let pcb = pcb_from(&[dochead("PCB", "pcb0000000000001")])?;
    let j = placements_json(&pcb);
    assert!(j["board"]["outline_bbox"].is_null());
    assert_eq!(j["warnings"].as_array().map(Vec::len), Some(1));
    Ok(())
}
