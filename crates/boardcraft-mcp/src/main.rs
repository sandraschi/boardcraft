mod mcp;

use boardcraft_core::{default_db_path, dispatch, BoardStore, Command, APP_VERSION};
use clap::{Parser, Subcommand};
use mcp::{run_mcp_stdio, ToolHost};
use serde_json::{json, Value};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "boardcraft-mcp", version, about = "BoardCraft CLI and MCP stdio")]
struct Cli {
    #[arg(long, global = true)]
    db: Option<PathBuf>,

    #[arg(long, global = true, help = "Automation read root (required for mcp)")]
    automation_read_root: Option<PathBuf>,

    #[arg(long, global = true, help = "Automation write root (required for mcp)")]
    automation_write_root: Option<PathBuf>,

    #[command(subcommand)]
    cmd: SubCmd,
}

#[derive(Subcommand)]
enum SubCmd {
    Mcp,
    Status,
    ListProjects,
    EvaluateGates {
        #[arg(long)]
        project_id: String,
    },
    ProbeToolchain,
    LoadDemo,
    RefreshToolchain {
        #[arg(long)]
        project_id: String,
    },
    RunErc {
        #[arg(long)]
        project_id: String,
    },
    RunSpiceImport {
        #[arg(long)]
        project_id: String,
    },
    Tier1 {
        #[arg(long)]
        project_id: String,
    },
    Tier2 {
        #[arg(long)]
        project_id: String,
    },
    RunSpiceTran {
        #[arg(long)]
        project_id: String,
    },
    RunDrc {
        #[arg(long)]
        project_id: String,
    },
    RunGerbers {
        #[arg(long)]
        project_id: String,
    },
}

struct Host {
    store: BoardStore,
}

impl ToolHost for Host {
    fn server_name(&self) -> &str {
        "boardcraft"
    }

    fn server_version(&self) -> &str {
        APP_VERSION
    }

    fn tools(&self) -> Vec<Value> {
        let pid = json!({ "type": "string" });
        vec![
            tool_schema(
                "boardcraft_status",
                "Server and project count summary",
                json!({ "type": "object", "properties": {} }),
            ),
            tool_schema(
                "boardcraft_probe_toolchain",
                "Probe KiCad CLI and bspice on PATH",
                json!({ "type": "object", "properties": {} }),
            ),
            tool_schema(
                "boardcraft_evaluate_gates",
                "Evaluate gate pipeline for a project",
                json!({
                    "type": "object",
                    "properties": { "project_id": pid.clone() },
                    "required": ["project_id"]
                }),
            ),
            tool_schema(
                "boardcraft_refresh_toolchain",
                "Refresh toolchain probe and toolchain gate",
                json!({
                    "type": "object",
                    "properties": { "project_id": pid.clone() },
                    "required": ["project_id"]
                }),
            ),
            tool_schema(
                "boardcraft_run_erc",
                "Run kicad-cli sch erc on project schematic",
                json!({
                    "type": "object",
                    "properties": { "project_id": pid.clone() },
                    "required": ["project_id"]
                }),
            ),
            tool_schema(
                "boardcraft_run_spice_import",
                "Run bspice import on project schematic",
                json!({
                    "type": "object",
                    "properties": { "project_id": pid.clone() },
                    "required": ["project_id"]
                }),
            ),
            tool_schema(
                "boardcraft_run_tier1",
                "Refresh toolchain, ERC, optional spice import, evaluate gates",
                json!({
                    "type": "object",
                    "properties": { "project_id": pid.clone() },
                    "required": ["project_id"]
                }),
            ),
            tool_schema(
                "boardcraft_run_tier2",
                "Tier 2 walkthrough: tier1 steps plus spice tran, DRC, gerbers when applicable",
                json!({
                    "type": "object",
                    "properties": { "project_id": pid.clone() },
                    "required": ["project_id"]
                }),
            ),
            tool_schema(
                "boardcraft_run_drc",
                "Run kicad-cli pcb drc when board_pcb_relpath is set",
                json!({
                    "type": "object",
                    "properties": { "project_id": pid.clone() },
                    "required": ["project_id"]
                }),
            ),
            tool_schema(
                "boardcraft_run_gerbers",
                "Export gerbers after DRC pass or skip",
                json!({
                    "type": "object",
                    "properties": { "project_id": pid.clone() },
                    "required": ["project_id"]
                }),
            ),
            tool_schema(
                "boardcraft_run_spice_tran",
                "Run bspice tran and sim_limits check",
                json!({
                    "type": "object",
                    "properties": { "project_id": pid },
                    "required": ["project_id"]
                }),
            ),
        ]
    }

    fn call(&mut self, name: &str, args: &Value) -> Result<Value, String> {
        let project_id = || {
            args.get("project_id")
                .and_then(Value::as_str)
                .map(|s| s.to_string())
                .ok_or_else(|| "project_id required".to_string())
        };
        let cmd = match name {
            "boardcraft_status" => Command::Status,
            "boardcraft_probe_toolchain" => Command::ProbeToolchain,
            "boardcraft_evaluate_gates" => Command::EvaluateGates {
                project_id: project_id()?,
            },
            "boardcraft_refresh_toolchain" => Command::RefreshToolchain {
                project_id: project_id()?,
            },
            "boardcraft_run_erc" => Command::RunErc {
                project_id: project_id()?,
            },
            "boardcraft_run_spice_import" => Command::RunSpiceImport {
                project_id: project_id()?,
            },
            "boardcraft_run_tier1" => Command::RunTier1Walkthrough {
                project_id: project_id()?,
            },
            "boardcraft_run_tier2" => Command::RunTier2Walkthrough {
                project_id: project_id()?,
            },
            "boardcraft_run_drc" => Command::RunDrc {
                project_id: project_id()?,
            },
            "boardcraft_run_gerbers" => Command::RunGerbers {
                project_id: project_id()?,
            },
            "boardcraft_run_spice_tran" => Command::RunSpiceTran {
                project_id: project_id()?,
            },
            _ => return Err(format!("unknown tool: {name}")),
        };
        dispatch(&self.store, cmd).map_err(|e| e.to_string())
    }
}

fn tool_schema(name: &str, description: &str, schema: Value) -> Value {
    json!({
        "name": name,
        "description": description,
        "inputSchema": schema
    })
}

fn open_store(db: Option<PathBuf>) -> Result<BoardStore, String> {
    let path = db.unwrap_or_else(default_db_path);
    BoardStore::open(&path).map_err(|e| e.to_string())
}

fn main() {
    let cli = Cli::parse();
    let store = match open_store(cli.db.clone()) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };

    match cli.cmd {
        SubCmd::Mcp => {
            if cli.automation_read_root.is_none() || cli.automation_write_root.is_none() {
                eprintln!("mcp requires --automation-read-root and --automation-write-root");
                std::process::exit(2);
            }
            let mut host = Host { store };
            if let Err(e) = run_mcp_stdio(&mut host) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        SubCmd::Status => print_json(dispatch(&store, Command::Status)),
        SubCmd::ListProjects => print_json(dispatch(&store, Command::ListProjects)),
        SubCmd::EvaluateGates { project_id } => {
            print_json(dispatch(&store, Command::EvaluateGates { project_id }))
        }
        SubCmd::ProbeToolchain => print_json(dispatch(&store, Command::ProbeToolchain)),
        SubCmd::LoadDemo => print_json(dispatch(&store, Command::LoadDemoData)),
        SubCmd::RefreshToolchain { project_id } => {
            print_json(dispatch(&store, Command::RefreshToolchain { project_id }))
        }
        SubCmd::RunErc { project_id } => print_json(dispatch(&store, Command::RunErc { project_id })),
        SubCmd::RunSpiceImport { project_id } => {
            print_json(dispatch(&store, Command::RunSpiceImport { project_id }))
        }
        SubCmd::Tier1 { project_id } => {
            print_json(dispatch(
                &store,
                Command::RunTier1Walkthrough { project_id },
            ))
        }
        SubCmd::Tier2 { project_id } => {
            print_json(dispatch(
                &store,
                Command::RunTier2Walkthrough { project_id },
            ))
        }
        SubCmd::RunSpiceTran { project_id } => {
            print_json(dispatch(&store, Command::RunSpiceTran { project_id }))
        }
        SubCmd::RunDrc { project_id } => {
            print_json(dispatch(&store, Command::RunDrc { project_id }))
        }
        SubCmd::RunGerbers { project_id } => {
            print_json(dispatch(&store, Command::RunGerbers { project_id }))
        }
    }
}

fn print_json(res: Result<Value, boardcraft_core::BoardError>) {
    match res {
        Ok(v) => match serde_json::to_string_pretty(&v) {
            Ok(s) => println!("{s}"),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        },
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}