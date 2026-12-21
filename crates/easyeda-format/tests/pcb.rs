//! PCB extraction (SPEC section 6). Invented board, devices and footprints.

mod common;

use common::{atom, close, dochead};
use easyeda_format::pcb::{OutlineSource, Side};
use easyeda_format::read_pcb_str;
use serde_json::json;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PCB: &str = "pcbaaaaaaaaaaaa1";

fn one_pcb(text: &str) -> Result<easyeda_format::Pcb, Box<dyn std::error::Error>> {
    let mut pcbs = read_pcb_str(text, "Demo")?;
    if pcbs.len() != 1 {
        return Err(format!("expected one PCB, got {}", pcbs.len()).into());
    }
    Ok(pcbs.remove(0))
}

fn outline_poly(id: &str, ticket: i64, path: serde_json::Value) -> String {
    atom(
        "POLY",
        id,
        ticket,
        json!({"layerId": 11, "polyType": "BOARD_OUTLINE", "width": 10, "path": path}),
    )
}

#[test]
fn board_record_comes_first_and_outline_polys_are_collected_in_ticket_order() -> TestResult {
    let text = [
        dochead("PCB", PCB),
        outline_poly("p2", 40, json!(["CIRCLE", 0, 0, 20])),
        atom(
            "BOARD",
            "BOARD",
            50,
            json!({"path": [["R", 0, 2000, 3000, 2000, 0, 0], ["CIRCLE", 100, 100, 10]]}),
        ),
        outline_poly("p1", 30, json!(["R", 0, 1000, 1000, 1000, 0, 0])),
        atom(
            "POLY",
            "p3",
            35,
            json!({"layerId": 3, "polyType": "NORMAL", "width": 10, "path": [0, 0, "L", 5, 5]}),
        ),
    ]
    .concat();
    let pcb = one_pcb(&text)?;
    assert_eq!(pcb.name, "Demo");
    assert_eq!(pcb.uuid, PCB);
    let sources: Vec<_> = pcb
        .outline
        .iter()
        .map(|o| (o.source, o.record_id.as_str()))
        .collect();
    assert_eq!(
        sources,
        [
            (OutlineSource::Board, "BOARD"),
            (OutlineSource::Poly, "p1"),
            (OutlineSource::Poly, "p2")
        ]
    );
    // BOARD: outer contour only.
    assert!(close(pcb.outline[0].contour.bounding_box().width(), 3000.0));
    assert!(pcb.warnings.is_empty(), "{:?}", pcb.warnings);
    Ok(())
}

#[test]
fn unsupported_outline_is_a_warning_naming_the_record() -> TestResult {
    let text = [
        dochead("PCB", PCB),
        outline_poly("good", 2, json!(["R", 0, 100, 100, 100, 0, 0])),
        outline_poly("curvy", 3, json!([0, 0, "C", 1, 1, 2, 2, 3, 3])),
        outline_poly("turned", 4, json!(["R", 0, 100, 100, 100, 45, 0])),
    ]
    .concat();
    let pcb = one_pcb(&text)?;
    assert_eq!(pcb.outline.len(), 1);
    let ids: Vec<_> = pcb
        .warnings
        .iter()
        .filter_map(|w| w.record_id.as_deref())
        .collect();
    assert_eq!(ids, ["curvy", "turned"]);
    Ok(())
}

#[test]
fn loose_outline_segments_and_a_missing_outline_warn() -> TestResult {
    let text = [
        dochead("PCB", PCB),
        atom(
            "LINE",
            "l1",
            2,
            json!({"layerId": 11, "startX": 0, "startY": 0, "endX": 10, "endY": 0}),
        ),
        atom(
            "LINE",
            "l2",
            3,
            json!({"layerId": 1, "startX": 0, "startY": 0, "endX": 10, "endY": 0}),
        ),
    ]
    .concat();
    let pcb = one_pcb(&text)?;
    assert!(pcb.outline.is_empty());
    assert_eq!(pcb.warnings.len(), 2, "{:?}", pcb.warnings);
    assert!(pcb.warnings.iter().any(|w| w.message.contains("layer 11")));
    Ok(())
}

#[test]
fn stackup_is_ordered_by_z_index_and_sums_thickness() -> TestResult {
    let text = [
        dochead("PCB", PCB),
        atom(
            "LAYER_PHYS",
            r#"["LAYER_PHYS",2]"#,
            2,
            json!({"material": "Copper", "thickness": 1.5, "zIndex": 2}),
        ),
        atom(
            "LAYER_PHYS",
            r#"["LAYER_PHYS",15]"#,
            2,
            json!({"material": "Core", "thickness": 60.0, "zIndex": 1}),
        ),
        atom(
            "LAYER_PHYS",
            r#"["LAYER_PHYS",1]"#,
            2,
            json!({"material": null, "thickness": 1.5, "zIndex": 0}),
        ),
    ]
    .concat();
    let pcb = one_pcb(&text)?;
    let ids: Vec<i64> = pcb.stackup.iter().map(|l| l.layer_id).collect();
    assert_eq!(ids, [1, 15, 2]);
    assert_eq!(pcb.stackup[0].material, None);
    assert_eq!(pcb.stackup[1].material.as_deref(), Some("Core"));
    assert!(close(pcb.board_thickness_mil(), 63.0));
    // relation: copper is thinner than the core
    assert!(pcb.stackup[0].thickness_mil < pcb.stackup[1].thickness_mil);
    Ok(())
}

fn component_fixture() -> String {
    let device_name = json!({"uuid": "devfallback00001", "name": "X", "source": ""}).to_string();
    [
        dochead("PCB", PCB),
        atom("COMPONENT", "c1", 2, json!({"layerId": 1, "x": 100, "y": 200, "angle": 90, "attrs": {}})),
        atom("ATTR", "a1", 3, json!({"parentId": "c1", "key": "Designator", "value": "U1"})),
        atom("ATTR", "a2", 3, json!({"parentId": "c1", "key": "Device", "value": "dev0000000000001"})),
        atom("ATTR", "a3", 3, json!({"parentId": "c1", "key": "Footprint", "value": "fp00000000000001"})),
        atom("COMPONENT", "c2", 4, json!({"layerId": 2, "x": -50, "y": 0, "angle": 0, "attrs": {"DeviceName": device_name}})),
        atom("ATTR", "a4", 5, json!({"parentId": "c2", "key": "Designator", "value": "R7"})),
        atom("ATTR", "a5", 5, json!({"parentId": "c2", "key": "Footprint", "value": "fpmissing0000001"})),
        atom("COMPONENT", "c3", 6, json!({"layerId": 5, "x": 0, "y": 0, "angle": 0, "attrs": {}})),
        dochead("DEVICE", "dev0000000000001"),
        atom("META", "META", 2, json!({"title": "Widget", "attributes": {
            "Supplier Part": "SP-0001",
            "Manufacturer Part": "WIDGET-9",
            "3D Model": "mdl0000000000001|lib0000000000001",
            "3D Model Title": "WIDGET_BODY",
            "3D Model Transform": "10,20,0,0,0,0,0,0,0"
        }})),
        dochead("DEVICE", "devfallback00001"),
        atom("META", "META", 2, json!({"title": "Resistor", "attributes": {"Supplier Part": "SP-0002"}})),
        dochead("FOOTPRINT", "fp00000000000001"),
        atom("META", "META", 2, json!({"title": "SOIC-8"})),
    ]
    .concat()
}

#[test]
fn components_resolve_designator_side_device_and_footprint_across_documents() -> TestResult {
    let pcb = one_pcb(&component_fixture())?;
    assert_eq!(pcb.components.len(), 3);

    let u1 = &pcb.components[0];
    assert_eq!(u1.designator.as_deref(), Some("U1"));
    assert_eq!(u1.side, Side::Top);
    assert!(close(u1.x, 100.0) && close(u1.y, 200.0) && close(u1.angle, 90.0));
    assert_eq!(u1.device_uuid.as_deref(), Some("dev0000000000001"));
    assert_eq!(u1.footprint_title.as_deref(), Some("SOIC-8"));
    assert_eq!(u1.supplier_part.as_deref(), Some("SP-0001"));
    assert_eq!(u1.manufacturer_part.as_deref(), Some("WIDGET-9"));
    assert_eq!(
        u1.model_3d.as_deref(),
        Some("mdl0000000000001|lib0000000000001")
    );
    assert_eq!(u1.model_3d_title.as_deref(), Some("WIDGET_BODY"));
    assert_eq!(
        u1.model_3d_transform.as_deref(),
        Some("10,20,0,0,0,0,0,0,0")
    );

    // c2: device from attrs.DeviceName, footprint document missing
    let r7 = &pcb.components[1];
    assert_eq!(r7.side, Side::Bottom);
    assert_eq!(r7.device_uuid.as_deref(), Some("devfallback00001"));
    assert_eq!(r7.supplier_part.as_deref(), Some("SP-0002"));
    assert_eq!(r7.footprint_uuid.as_deref(), Some("fpmissing0000001"));
    assert_eq!(r7.footprint_title, None);
    assert_eq!(r7.model_3d, None);

    let c3 = &pcb.components[2];
    assert_eq!(c3.side, Side::Other(5));
    assert_eq!(c3.designator, None);
    assert_eq!(c3.device_uuid, None);
    Ok(())
}

#[test]
fn device_and_footprint_documents_are_not_reported_as_pcbs() -> TestResult {
    let pcbs = read_pcb_str(&component_fixture(), "Demo")?;
    assert_eq!(pcbs.len(), 1);
    Ok(())
}

#[test]
fn shell_and_boss_fields_are_read() -> TestResult {
    let text = [
        dochead("PCB", PCB),
        atom("SHELL", "s1", 2, json!({
            "shellType": "T&B", "shellHeight": 600, "pcbHeight": 120, "thickness": 60,
            "strokeWidth": 0, "bottomHeight": 200, "topInnerHeight": 340, "bottomInnerHeight": 140,
            "path": [["R", -100, 1100, 1200, 1200, 0, 40], ["CIRCLE", 0, 0, 5]]
        })),
        atom("SHELL", "s2", 3, json!({
            "shellType": "DRAWER", "shellHeight": 500, "pcbHeight": 100, "thickness": 50,
            "direction": "X_AXIS_POSITIVE", "path": [["CIRCLE", 0, 0, 400]]
        })),
        atom("BOSS", "b1", 4, json!({
            "layerId": 54, "centerX": 150, "centerY": 250, "specification": "M3", "depth": 300,
            "thickness": 30, "holeDiameter": 98,
            "counterBore": {"height": 40, "diameter": 200},
            "stiffener": {"topWidth": 20, "bottomWidth": 60, "height": 150, "stiffThickness": 20}
        })),
        atom("BOSS", "b2", 5, json!({
            "layerId": 54, "centerX": 0, "centerY": 0, "specification": null, "depth": 100,
            "thickness": 20, "holeDiameter": 50, "counterBore": null, "stiffener": null
        })),
    ]
    .concat();
    let pcb = one_pcb(&text)?;
    assert_eq!(pcb.shells.len(), 2);
    let tb = &pcb.shells[0];
    assert_eq!(tb.shell_type, "T&B");
    assert!(
        close(tb.shell_height, 600.0) && close(tb.pcb_height, 120.0) && close(tb.thickness, 60.0)
    );
    assert_eq!(tb.bottom_height, Some(200.0));
    assert_eq!(tb.top_inner_height, Some(340.0));
    assert_eq!(tb.bottom_inner_height, Some(140.0));
    assert_eq!(tb.direction, None);
    let outer = tb.outline.as_ref().ok_or("shell outline")?;
    assert!(close(outer.bounding_box().width(), 1200.0));
    // relation: the inner heights fit inside the shell
    assert!(tb.shell_height > tb.top_inner_height.unwrap_or(f64::MAX));

    assert_eq!(pcb.shells[1].direction.as_deref(), Some("X_AXIS_POSITIVE"));
    assert_eq!(pcb.shells[1].bottom_height, None);

    let b1 = &pcb.bosses[0];
    assert_eq!(b1.layer_id, 54);
    assert!(close(b1.center_x, 150.0) && close(b1.center_y, 250.0));
    assert_eq!(b1.specification.as_deref(), Some("M3"));
    assert!(close(b1.depth, 300.0) && close(b1.thickness, 30.0) && close(b1.hole_diameter, 98.0));
    let cb = b1.counter_bore.ok_or("counterbore")?;
    assert!(cb.diameter > b1.hole_diameter);
    let st = b1.stiffener.ok_or("stiffener")?;
    assert!(close(st.top_width, 20.0) && close(st.bottom_width, 60.0));
    assert!(close(st.height, 150.0) && close(st.stiff_thickness, 20.0));

    let b2 = &pcb.bosses[1];
    assert_eq!(b2.specification, None);
    assert!(b2.counter_bore.is_none() && b2.stiffener.is_none());
    Ok(())
}

#[test]
fn record_missing_a_required_number_is_skipped_with_a_warning() -> TestResult {
    let text = [
        dochead("PCB", PCB),
        outline_poly("o", 1, json!(["R", 0, 10, 10, 10, 0, 0])),
        atom("BOSS", "bad", 2, json!({"layerId": 54, "centerX": 1})),
    ]
    .concat();
    let pcb = one_pcb(&text)?;
    assert!(pcb.bosses.is_empty());
    assert!(pcb
        .warnings
        .iter()
        .any(|w| w.record_id.as_deref() == Some("bad")));
    Ok(())
}
