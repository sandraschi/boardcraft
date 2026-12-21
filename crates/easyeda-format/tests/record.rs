//! Record framing and replay (SPEC sections 2 and 3).

mod common;

use common::{atom, dochead, rec, rec_empty};
use easyeda_format::record::parse_documents;
use easyeda_format::Error;
use serde_json::json;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn larger_ticket_wins_regardless_of_file_order() -> TestResult {
    let text = [
        dochead("PCB", "pcb0000000000001"),
        atom("NET", "n1", 9, json!({"name": "newer"})),
        atom("NET", "n1", 3, json!({"name": "older"})),
    ]
    .concat();
    let docs = parse_documents(&text)?;
    assert_eq!(docs.len(), 1);
    let net = docs[0].get("NET", "n1").ok_or("NET n1 missing")?;
    assert_eq!(net["name"], "newer");
    Ok(())
}

#[test]
fn equal_ticket_keeps_the_later_line() -> TestResult {
    let text = [
        dochead("PCB", "pcb0000000000001"),
        atom("NET", "n1", 4, json!({"name": "first"})),
        atom("NET", "n1", 4, json!({"name": "second"})),
    ]
    .concat();
    let docs = parse_documents(&text)?;
    assert_eq!(docs[0].get("NET", "n1").ok_or("missing")?["name"], "second");
    Ok(())
}

#[test]
fn same_id_different_type_are_separate_keys() -> TestResult {
    let text = [
        dochead("PCB", "pcb0000000000001"),
        atom("NET", "x", 2, json!({"name": "a"})),
        atom("RULE", "x", 2, json!({"name": "b"})),
    ]
    .concat();
    let docs = parse_documents(&text)?;
    assert_eq!(docs[0].get("NET", "x").ok_or("net")?["name"], "a");
    assert_eq!(docs[0].get("RULE", "x").ok_or("rule")?["name"], "b");
    Ok(())
}

#[test]
fn empty_payload_with_larger_ticket_deletes_the_atom() -> TestResult {
    let text = [
        dochead("PCB", "pcb0000000000001"),
        rec_empty(json!({"type": "NET", "id": "n1", "ticket": 7})),
        atom("NET", "n1", 2, json!({"name": "gone"})),
        atom("NET", "n2", 2, json!({"name": "kept"})),
    ]
    .concat();
    let docs = parse_documents(&text)?;
    assert!(docs[0].get("NET", "n1").is_none());
    assert!(docs[0].get("NET", "n2").is_some());
    assert_eq!(docs[0].records("NET").len(), 1);
    Ok(())
}

#[test]
fn delete_doc_skips_the_document_and_is_delete_false_keeps_it() -> TestResult {
    let text = [
        dochead("FOOTPRINT", "fp00000000000001"),
        atom("META", "META", 2, json!({"title": "dropped"})),
        rec(
            json!({"type": "DELETE_DOC", "ticket": 5}),
            json!({"isDelete": true}),
        ),
        dochead("FOOTPRINT", "fp00000000000002"),
        atom("META", "META", 2, json!({"title": "kept"})),
        rec(
            json!({"type": "DELETE_DOC", "ticket": 5}),
            json!({"isDelete": true}),
        ),
        rec(
            json!({"type": "DELETE_DOC", "ticket": 6}),
            json!({"isDelete": false}),
        ),
    ]
    .concat();
    let docs = parse_documents(&text)?;
    assert_eq!(docs.len(), 1);
    assert_eq!(docs[0].uuid, "fp00000000000002");
    assert_eq!(docs[0].doc_type, "FOOTPRINT");
    Ok(())
}

#[test]
fn several_documents_keep_their_own_atoms() -> TestResult {
    let text = [
        dochead("PCB", "pcb0000000000001"),
        atom("META", "META", 2, json!({"title": "board"})),
        dochead("DEVICE", "dev0000000000001"),
        atom("META", "META", 2, json!({"title": "device"})),
    ]
    .concat();
    let docs = parse_documents(&text)?;
    assert_eq!(docs.len(), 2);
    assert_eq!(docs[0].get("META", "META").ok_or("m0")?["title"], "board");
    assert_eq!(docs[1].get("META", "META").ok_or("m1")?["title"], "device");
    Ok(())
}

#[test]
fn records_come_back_in_ticket_order() -> TestResult {
    let text = [
        dochead("PCB", "pcb0000000000001"),
        atom("POLY", "b", 30, json!({"n": 3})),
        atom("POLY", "a", 10, json!({"n": 1})),
        atom("POLY", "c", 20, json!({"n": 2})),
    ]
    .concat();
    let docs = parse_documents(&text)?;
    let order: Vec<&str> = docs[0]
        .records("POLY")
        .iter()
        .map(|r| r.id.as_str())
        .collect();
    assert_eq!(order, ["a", "c", "b"]);
    Ok(())
}

#[test]
fn crlf_and_missing_final_terminator_are_accepted() -> TestResult {
    let text = format!(
        "{}\r\n{}",
        dochead("PCB", "pcb0000000000001").trim_end(),
        r#"{"type":"NET","id":"n1","ticket":2}||{"name":"last"}"#
    );
    let docs = parse_documents(&text)?;
    assert_eq!(docs[0].get("NET", "n1").ok_or("missing")?["name"], "last");
    Ok(())
}

#[test]
fn json_array_ids_are_opaque_keys() -> TestResult {
    let id = r#"["LAYER_PHYS",1]"#;
    let text = [
        dochead("PCB", "pcb0000000000001"),
        atom("LAYER_PHYS", id, 2, json!({"thickness": 1.0})),
    ]
    .concat();
    let docs = parse_documents(&text)?;
    assert!(docs[0].get("LAYER_PHYS", id).is_some());
    Ok(())
}

fn framing_line(err: Error) -> Option<usize> {
    match err {
        Error::Framing { line, .. } => Some(line),
        _ => None,
    }
}

#[test]
fn missing_ticket_is_an_error_naming_the_line() -> TestResult {
    let text = [
        dochead("PCB", "pcb0000000000001"),
        "\n".to_string(),
        rec(json!({"type": "NET", "id": "n1"}), json!({"name": "x"})),
    ]
    .concat();
    let err = parse_documents(&text).err().ok_or("expected an error")?;
    assert!(err.to_string().contains("line 3"), "{err}");
    assert_eq!(framing_line(err), Some(3));
    Ok(())
}

#[test]
fn record_before_any_dochead_is_an_error() -> TestResult {
    let text = atom("NET", "n1", 2, json!({}));
    let err = parse_documents(&text).err().ok_or("expected an error")?;
    assert_eq!(framing_line(err), Some(1));
    Ok(())
}

#[test]
fn missing_separator_and_bad_json_are_errors_naming_the_line() -> TestResult {
    let no_sep = [
        dochead("PCB", "p"),
        "{\"type\":\"NET\",\"ticket\":1}\n".to_string(),
    ]
    .concat();
    let err = parse_documents(&no_sep).err().ok_or("expected an error")?;
    assert_eq!(framing_line(err), Some(2));

    let bad_inner = [
        dochead("PCB", "p"),
        "{\"type\":\"NET\",\"id\":\"a\",\"ticket\":1}||{nope|\n".to_string(),
    ]
    .concat();
    let err = parse_documents(&bad_inner)
        .err()
        .ok_or("expected an error")?;
    assert_eq!(framing_line(err), Some(2));

    let bad_outer = [dochead("PCB", "p"), "[1,2]||{}|\n".to_string()].concat();
    let err = parse_documents(&bad_outer)
        .err()
        .ok_or("expected an error")?;
    assert_eq!(framing_line(err), Some(2));
    Ok(())
}
