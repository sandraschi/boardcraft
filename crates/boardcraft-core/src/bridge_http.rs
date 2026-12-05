//! Optional HTTP client to the fleet **kicad-mcp** REST API (layout/schematic edits).

use crate::{BoardError, Result};
use serde_json::Value;

const DEFAULT_BASE: &str = "http://127.0.0.1:11016";

pub fn kicad_mcp_base_url() -> String {
    for key in ["BOARDCRAFT_KICAD_MCP_URL", "KICAD_MCP_URL"] {
        if let Ok(v) = std::env::var(key) {
            let t = v.trim();
            if !t.is_empty() {
                return t.trim_end_matches('/').to_string();
            }
        }
    }
    DEFAULT_BASE.into()
}

fn get_json(path: &str) -> Result<Value> {
    let url = format!("{}{}", kicad_mcp_base_url(), path);
    let response = ureq::get(&url)
        .call()
        .map_err(|e| BoardError::Toolchain(format!("kicad-mcp GET {url}: {e}")))?;
    response
        .into_json()
        .map_err(|e| BoardError::Toolchain(format!("kicad-mcp JSON {url}: {e}")))
}

fn post_json(path: &str, body: &Value) -> Result<Value> {
    let url = format!("{}{}", kicad_mcp_base_url(), path);
    let response = ureq::post(&url)
        .send_json(body)
        .map_err(|e| BoardError::Toolchain(format!("kicad-mcp POST {url}: {e}")))?;
    response
        .into_json()
        .map_err(|e| BoardError::Toolchain(format!("kicad-mcp JSON {url}: {e}")))
}

pub fn kicad_mesh_health() -> Result<Value> {
    get_json("/api/v1/health")
}

pub fn kicad_mesh_status() -> Result<Value> {
    get_json("/api/v1/status")
}

pub fn kicad_mesh_list_tools() -> Result<Value> {
    get_json("/api/v1/tools")
}

/// Delegate a kicad-mcp tool by name (`sch_*` / `pcb_*` only).
pub fn kicad_mesh_call_tool(tool_name: &str, args: Value, confirm: bool) -> Result<Value> {
    let name = tool_name.trim().replace('.', "_");
    if !is_delegate_tool(&name) {
        return Err(BoardError::InvalidInput(format!(
            "tool {name} is not delegated (only sch_* and pcb_* prefixes)"
        )));
    }
    if !confirm {
        return Err(BoardError::InvalidInput(
            "set confirm=true to invoke kicad-mcp layout/schematic tools".into(),
        ));
    }
    post_json(&format!("/api/v1/control/{name}"), &args)
}

fn is_delegate_tool(name: &str) -> bool {
    name.starts_with("sch_") || name.starts_with("pcb_")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delegate_filter() {
        assert!(is_delegate_tool("sch_list"));
        assert!(is_delegate_tool("pcb_place"));
        assert!(!is_delegate_tool("boardcraft_status"));
    }
}
