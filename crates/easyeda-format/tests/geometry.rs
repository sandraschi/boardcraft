//! Path grammar (SPEC section 5) and the unit helper (section 4).

mod common;

use common::close;
use easyeda_format::mil_to_mm;
use easyeda_format::path::{parse_complex, parse_single, Contour, PathError, Segment};
use serde_json::json;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn mil_to_mm_uses_0_0254() {
    assert!(close(mil_to_mm(1000.0), 25.4));
    assert!(close(mil_to_mm(0.0), 0.0));
}

#[test]
fn line_path_closes_implicitly_and_bounds_its_points() -> TestResult {
    let c = parse_single(&json!([0, 0, "L", 400, 0, 400, 300, 0, 300]))?;
    let Contour::Path { start, segments } = &c else {
        return Err("expected a path contour".into());
    };
    assert!(close(start.x, 0.0) && close(start.y, 0.0));
    // three explicit segments plus the implicit closing one back to the start
    assert_eq!(segments.len(), 4);
    let b = c.bounding_box();
    assert!(close(b.width(), 400.0) && close(b.height(), 300.0));
    Ok(())
}

#[test]
fn explicitly_closed_path_gets_no_extra_segment() -> TestResult {
    let c = parse_single(&json!([0, 0, "L", 10, 0, 10, 10, 0, 0]))?;
    let Contour::Path { segments, .. } = &c else {
        return Err("expected a path contour".into());
    };
    assert_eq!(segments.len(), 3);
    Ok(())
}

#[test]
fn rectangle_spans_downward_from_its_top_left_corner() -> TestResult {
    let c = parse_single(&json!(["R", 100, 500, 400, 300, 0, 0]))?;
    let b = c.bounding_box();
    assert!(close(b.min_x, 100.0) && close(b.max_x, 500.0));
    assert!(close(b.min_y, 200.0) && close(b.max_y, 500.0));
    Ok(())
}

#[test]
fn rounded_rectangle_has_four_quarter_arcs_and_the_same_bounds() -> TestResult {
    let c = parse_single(&json!(["R", 0, 300, 400, 300, 0, 50]))?;
    let Contour::Path { segments, .. } = &c else {
        return Err("expected a path contour".into());
    };
    let arcs: Vec<f64> = segments
        .iter()
        .filter_map(|s| match s {
            Segment::Arc { sweep_deg, .. } => Some(*sweep_deg),
            Segment::Line { .. } => None,
        })
        .collect();
    assert_eq!(arcs.len(), 4);
    assert!(arcs.iter().all(|a| close(*a, 90.0)));
    let b = c.bounding_box();
    assert!(close(b.min_x, 0.0) && close(b.max_x, 400.0));
    assert!(close(b.min_y, 0.0) && close(b.max_y, 300.0));
    Ok(())
}

#[test]
fn ccw_half_circle_arc_bulges_to_the_left_of_its_chord() -> TestResult {
    // From (100,0) to (-100,0) sweeping +180 deg: centre (0,0), passes through (0,100).
    let c = parse_single(&json!([100, 0, "ARC", 180, -100, 0]))?;
    let b = c.bounding_box();
    assert!(close(b.max_y, 100.0), "max_y = {}", b.max_y);
    assert!(close(b.min_y, 0.0));
    // The opposite sweep bulges the other way.
    let cw = parse_single(&json!([100, 0, "CARC", -180, -100, 0]))?;
    assert!(close(cw.bounding_box().min_y, -100.0));
    Ok(())
}

#[test]
fn flattened_arc_points_lie_on_the_circle() -> TestResult {
    let c = parse_single(&json!([100, 0, "ARC", 90, 0, 100, "L", 0, 0]))?;
    let pts = c.flatten(5.0);
    let on_arc: Vec<_> = pts.iter().filter(|p| p.x > 1e-9 && p.y > 1e-9).collect();
    assert!(on_arc.len() >= 10);
    assert!(on_arc.iter().all(|p| close(p.x.hypot(p.y), 100.0)));
    Ok(())
}

#[test]
fn circle_form_bounds_are_centre_plus_minus_radius() -> TestResult {
    let c = parse_single(&json!(["CIRCLE", 50, -20, 10]))?;
    let b = c.bounding_box();
    assert!(close(b.min_x, 40.0) && close(b.max_x, 60.0));
    assert!(close(b.min_y, -30.0) && close(b.max_y, -10.0));
    Ok(())
}

#[test]
fn bezier_and_rotated_rectangle_are_unsupported_not_malformed() {
    let bez = parse_single(&json!([0, 0, "C", 1, 1, 2, 2, 3, 3]));
    assert!(matches!(bez, Err(PathError::Unsupported(_))));
    let rot = parse_single(&json!(["R", 0, 10, 10, 10, 30, 0]));
    assert!(matches!(rot, Err(PathError::Unsupported(_))));
}

#[test]
fn malformed_paths_are_rejected() {
    for bad in [
        json!([]),
        json!("R"),
        json!([0, 0, 5, 5]),
        json!([0, 0, "L", 5]),
        json!([0, 0, "ARC", 90, 5]),
        json!([0, 0, "Q", 1, 1]),
        json!(["R", 0, 0, 10]),
        json!(["CIRCLE", 0, 0]),
    ] {
        assert!(
            matches!(parse_single(&bad), Err(PathError::Malformed(_))),
            "{bad} should be malformed"
        );
    }
}

#[test]
fn complex_polygon_is_outer_contour_then_holes() -> TestResult {
    let cs = parse_complex(&json!([
        ["R", 0, 1000, 1000, 1000, 0, 0],
        ["CIRCLE", 500, 500, 50]
    ]))?;
    assert_eq!(cs.len(), 2);
    assert!(cs[0].bounding_box().width() > cs[1].bounding_box().width());
    Ok(())
}
