//! Fixture builders. All data here is invented for the tests; nothing is copied from a vendor file.
#![allow(dead_code)]

use serde_json::{json, Value};

/// One framed record line: `OUTER||INNER|` + LF.
pub fn rec(outer: Value, inner: Value) -> String {
    format!("{outer}||{inner}|\n")
}

/// A record with an empty payload (deletes the atom).
pub fn rec_empty(outer: Value) -> String {
    format!("{outer}|||\n")
}

pub fn dochead(doc_type: &str, uuid: &str) -> String {
    rec(
        json!({"type": "DOCHEAD", "ticket": 1}),
        json!({"docType": doc_type, "uuid": uuid, "client": "c0ffee00c0ffee00"}),
    )
}

pub fn atom(kind: &str, id: &str, ticket: i64, payload: Value) -> String {
    rec(json!({"type": kind, "id": id, "ticket": ticket}), payload)
}

/// Approximate float equality for geometry assertions.
pub fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}
