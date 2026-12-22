mod mcp;

use boardcraft_core::{default_db_path, dispatch, BoardStore, Command, APP_VERSION};
use clap::{Parser, Subcommand};
use mcp::{run_mcp_stdio, ToolHost};
use serde_json::{json, Value};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "boardcraft-mcp",
    version,
    about = "BoardCraft CLI and MCP stdio"
)]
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
    /// JLCPCB assembly files after the fabrication pack passed
    JlcExport {
        #[arg(long)]
        project_id: String,
        /// MakerCraft assembly TOML to check the board against
        #[arg(long)]
        manifest: Option<String>,
    },
    RunSpiceValidate {
        #[arg(long)]
        project_id: String,
    },
    /// Past gate results of a project, newest first
    GateHistory {
        #[arg(long)]
        project_id: String,
        #[arg(long)]
        gate: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
    },
    /// Waive the simulation gate with a written reason (CLI only, not an MCP tool)
    WaiveGate {
        #[arg(long)]
        project_id: String,
        #[arg(long, default_value = "simulation_transient")]
        gate: String,
        #[arg(long)]
        reason: String,
    },
    /// Set transient limits, e.g. --limits '[{"probe":"V(OUT)","min":4.9,"max":5.1,"unit":"V"}]'
    SetSimLimits {
        #[arg(long)]
        project_id: String,
        #[arg(long, help = "JSON array of {probe, min, max, unit}")]
        limits: String,
        #[arg(long, help = "Transient stop time, e.g. 10m")]
        stop: Option<String>,
    },
    /// Register a KiCad project from a .kicad_pro path under --automation-read-root
    #[command(name = "import-kicad", alias = "import-ki-cad")]
    ImportKiCad {
        #[arg(long)]
        project_id: String,
        #[arg(
            long,
            help = "Path to .kicad_pro, a bare .kicad_pcb, or the project directory"
        )]
        kicad_pro: PathBuf,
        #[arg(long)]
        display_name: Option<String>,
        #[arg(
            long,
            help = "Replace an already registered id (discards its gates, limits and waivers)"
        )]
        replace: bool,
    },
    /// Search ready-made board designs
    SearchCatalog {
        #[arg(long)]
        query: String,
        #[arg(long, help = "Comma-separated sources; empty means every source")]
        sources: Option<String>,
        #[arg(long, default_value_t = 1)]
        page: u32,
        #[arg(long, default_value_t = 20)]
        page_size: u32,
    },
    /// Download one catalog hit
    DownloadCatalog {
        #[arg(long)]
        source: String,
        #[arg(long)]
        id: String,
        #[arg(long)]
        import: bool,
        #[arg(long)]
        project_id: Option<String>,
        #[arg(long)]
        replace: bool,
    },
    /// List designs already saved in the catalog folder
    ListCatalogDownloads,
}

fn parse_limits(text: &str) -> Result<Vec<boardcraft_core::manifest::SimLimit>, String> {
    serde_json::from_str(text).map_err(|e| format!("limits must be a JSON array: {e}"))
}

struct Host {
    store: BoardStore,
    read_root: PathBuf,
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
                "boardcraft_jlc_export",
                "JLCPCB assembly files (gerbers.zip, bom_jlc.csv, cpl_jlc.csv) after fabrication_bom passed. Fails, listing every problem, when a part lacks LCSC/MPN, a connector lacks a signed mating record, or the optional MakerCraft manifest disagrees with the board",
                json!({
                    "type": "object",
                    "properties": {
                        "project_id": pid.clone(),
                        "manifest": { "type": "string", "description": "path to a MakerCraft assembly TOML (optional)" }
                    },
                    "required": ["project_id"]
                }),
            ),
            tool_schema(
                "boardcraft_run_spice_tran",
                "Run bspice tran and check sim_limits over the settled window; the only step that can pass the simulation gate",
                json!({
                    "type": "object",
                    "properties": { "project_id": pid.clone() },
                    "required": ["project_id"]
                }),
            ),
            tool_schema(
                "boardcraft_run_spice_validate",
                "Run bspice validate on the imported circuit; error diagnostics fail the simulation gate",
                json!({
                    "type": "object",
                    "properties": { "project_id": pid.clone() },
                    "required": ["project_id"]
                }),
            ),
            tool_schema(
                "boardcraft_gate_history",
                "Past gate results of a project, newest first, each with the fingerprints of the files it was computed from",
                json!({
                    "type": "object",
                    "properties": {
                        "project_id": pid.clone(),
                        "gate": { "type": "string", "description": "Optional gate id, e.g. layout_drc" },
                        "limit": { "type": "integer", "minimum": 1, "maximum": 500 }
                    },
                    "required": ["project_id"]
                }),
            ),
            tool_schema(
                "boardcraft_import_kicad",
                "Register a KiCad project from a .kicad_pro path under the MCP automation read root",
                json!({
                    "type": "object",
                    "properties": {
                        "project_id": pid.clone(),
                        "kicad_pro_path": { "type": "string", "description": "Absolute or read-root-relative path to .kicad_pro" },
                        "display_name": { "type": "string" },
                        "replace": { "type": "boolean", "description": "Replace an already registered id; discards its gates, limits and waivers. Default false: an existing id is refused." }
                    },
                    "required": ["project_id", "kicad_pro_path"]
                }),
            ),
            tool_schema(
                "boardcraft_kicad_mesh_health",
                "Probe the fleet kicad-mcp HTTP backend (default http://127.0.0.1:11016)",
                json!({ "type": "object", "properties": {} }),
            ),
            tool_schema(
                "boardcraft_kicad_mesh_call",
                "Delegate a sch_* or pcb_* tool to kicad-mcp REST control (confirm=true required)",
                json!({
                    "type": "object",
                    "properties": {
                        "tool_name": { "type": "string" },
                        "arguments": { "type": "object" },
                        "confirm": { "type": "boolean" }
                    },
                    "required": ["tool_name", "confirm"]
                }),
            ),
            tool_schema(
                "boardcraft_skill_read",
                "Read a bundled skill:// resource (omit name to list)",
                json!({
                    "type": "object",
                    "properties": {
                        "name": { "type": "string", "description": "Skill folder name, e.g. boardcraft-operator" }
                    }
                }),
            ),
            tool_schema(
                "boardcraft_set_sim_limits",
                "Replace the transient limits of a project. Each limit names a signal as bspice prints it (e.g. V(OUT)) with min and/or max. An earlier simulation pass is reset.",
                json!({
                    "type": "object",
                    "properties": {
                        "project_id": pid,
                        "limits": {
                            "type": "array",
                            "items": {
                                "type": "object",
                                "properties": {
                                    "probe": { "type": "string" },
                                    "min": { "type": ["number", "null"] },
                                    "max": { "type": ["number", "null"] },
                                    "unit": { "type": "string" }
                                },
                                "required": ["probe", "unit"]
                            }
                        },
                        "stop": { "type": "string", "description": "Transient stop time, e.g. 10m" }
                    },
                    "required": ["project_id", "limits"]
                }),
            ),
            tool_schema(
                "boardcraft_search_catalog",
                "Search ready-made board designs from KiCad demos, GitHub, Kitspace, OSHWHub, Open Hardware Directory, and GitLab",
                json!({
                    "type": "object",
                    "properties": {
                        "query": { "type": "string" },
                        "sources": { "type": "array", "items": { "type": "string" } },
                        "page": { "type": "integer" },
                        "page_size": { "type": "integer" }
                    },
                    "required": ["query"]
                }),
            ),
            tool_schema(
                "boardcraft_download_catalog",
                "Download one catalog hit into the local catalog folder; set import true to register a KiCad project when one is in the download",
                json!({
                    "type": "object",
                    "properties": {
                        "source": { "type": "string" },
                        "id": { "type": "string" },
                        "import": { "type": "boolean" },
                        "project_id": { "type": "string" },
                        "replace": { "type": "boolean" }
                    },
                    "required": ["source", "id"]
                }),
            ),
            tool_schema(
                "boardcraft_list_catalog_downloads",
                "List designs already saved in the local catalog folder",
                json!({ "type": "object", "properties": {} }),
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
            "boardcraft_jlc_export" => Command::JlcExport {
                project_id: project_id()?,
                // Like import, a manifest must lie under the automation read root.
                manifest: match args.get("manifest").and_then(|v| v.as_str()) {
                    Some(m) => Some(
                        boardcraft_core::paths::ensure_under(
                            &self.read_root,
                            std::path::Path::new(m),
                        )
                        .map_err(|e| e.to_string())?
                        .display()
                        .to_string(),
                    ),
                    None => None,
                },
            },
            "boardcraft_run_spice_tran" => Command::RunSpiceTran {
                project_id: project_id()?,
            },
            "boardcraft_run_spice_validate" => Command::RunSpiceValidate {
                project_id: project_id()?,
            },
            "boardcraft_gate_history" => Command::GateHistory {
                project_id: project_id()?,
                gate: args
                    .get("gate")
                    .and_then(Value::as_str)
                    .map(|s| s.to_string()),
                limit: args
                    .get("limit")
                    .and_then(Value::as_u64)
                    .map(|n| u32::try_from(n).unwrap_or(u32::MAX)),
            },
            "boardcraft_import_kicad" => {
                let path = args
                    .get("kicad_pro_path")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "kicad_pro_path required".to_string())?;
                Command::ImportKiCadProject {
                    project_id: project_id()?,
                    kicad_pro_path: path.to_string(),
                    display_name: args
                        .get("display_name")
                        .and_then(Value::as_str)
                        .map(|s| s.to_string()),
                    read_root: Some(self.read_root.display().to_string()),
                    replace: args
                        .get("replace")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                }
            }
            "boardcraft_set_sim_limits" => {
                let limits = args
                    .get("limits")
                    .cloned()
                    .ok_or_else(|| "limits required".to_string())?;
                let limits = serde_json::from_value(limits)
                    .map_err(|e| format!("limits must be an array of limits: {e}"))?;
                Command::SetSimLimits {
                    project_id: project_id()?,
                    limits,
                    stop: args
                        .get("stop")
                        .and_then(Value::as_str)
                        .map(|s| s.to_string()),
                }
            }
            "boardcraft_kicad_mesh_health" => Command::ProbeKicadMesh,
            "boardcraft_kicad_mesh_call" => {
                let tool_name = args
                    .get("tool_name")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "tool_name required".to_string())?
                    .to_string();
                let confirm = args
                    .get("confirm")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let arguments = args.get("arguments").cloned().unwrap_or_else(|| json!({}));
                Command::KicadMeshCall {
                    tool_name,
                    arguments,
                    confirm,
                }
            }
            "boardcraft_search_catalog" => {
                let query = args
                    .get("query")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "query required".to_string())?
                    .to_string();
                let sources = args
                    .get("sources")
                    .and_then(Value::as_array)
                    .map(|arr| {
                        arr.iter()
                            .filter_map(Value::as_str)
                            .map(str::to_string)
                            .collect()
                    })
                    .unwrap_or_default();
                Command::SearchCatalog {
                    query,
                    sources,
                    page: args.get("page").and_then(Value::as_u64).map(|n| n as u32),
                    page_size: args
                        .get("page_size")
                        .and_then(Value::as_u64)
                        .map(|n| n as u32),
                }
            }
            "boardcraft_download_catalog" => Command::DownloadCatalog {
                source: args
                    .get("source")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "source required".to_string())?
                    .to_string(),
                id: args
                    .get("id")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "id required".to_string())?
                    .to_string(),
                import: args.get("import").and_then(Value::as_bool).unwrap_or(false),
                project_id: args
                    .get("project_id")
                    .and_then(Value::as_str)
                    .map(str::to_string),
                replace: args
                    .get("replace")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            },
            "boardcraft_list_catalog_downloads" => Command::ListCatalogDownloads,
            "boardcraft_skill_read" => {
                let name = args.get("name").and_then(Value::as_str).unwrap_or("");
                if name.is_empty() {
                    let items: Vec<Value> = boardcraft_core::skills::skills_list()
                        .iter()
                        .map(|s| {
                            json!({
                                "name": s.name,
                                "description": s.description,
                                "uri": format!("skill://{}/SKILL.md", s.name),
                            })
                        })
                        .collect();
                    return Ok(json!({ "skills": items }));
                }
                return boardcraft_core::skills::skill_by_name(name)
                    .map(|s| {
                        json!({
                            "name": s.name,
                            "description": s.description,
                            "uri": format!("skill://{}/SKILL.md", s.name),
                            "content": s.skill_md,
                        })
                    })
                    .ok_or_else(|| format!("unknown skill: {name}"));
            }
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
            let Some(read_root) = cli.automation_read_root else {
                eprintln!("mcp requires --automation-read-root and --automation-write-root");
                std::process::exit(2);
            };
            let Some(write_root) = cli.automation_write_root else {
                eprintln!("mcp requires --automation-read-root and --automation-write-root");
                std::process::exit(2);
            };
            std::env::set_var(
                "BOARDCRAFT_AUTOMATION_READ_ROOT",
                read_root.display().to_string(),
            );
            std::env::set_var(
                "BOARDCRAFT_AUTOMATION_WRITE_ROOT",
                write_root.display().to_string(),
            );
            let mut host = Host { store, read_root };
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
        SubCmd::RunErc { project_id } => {
            print_json(dispatch(&store, Command::RunErc { project_id }))
        }
        SubCmd::RunSpiceImport { project_id } => {
            print_json(dispatch(&store, Command::RunSpiceImport { project_id }))
        }
        SubCmd::Tier1 { project_id } => print_json(dispatch(
            &store,
            Command::RunTier1Walkthrough { project_id },
        )),
        SubCmd::Tier2 { project_id } => print_json(dispatch(
            &store,
            Command::RunTier2Walkthrough { project_id },
        )),
        SubCmd::RunSpiceTran { project_id } => {
            print_json(dispatch(&store, Command::RunSpiceTran { project_id }))
        }
        SubCmd::RunDrc { project_id } => {
            print_json(dispatch(&store, Command::RunDrc { project_id }))
        }
        SubCmd::RunGerbers { project_id } => {
            print_json(dispatch(&store, Command::RunGerbers { project_id }))
        }
        SubCmd::JlcExport {
            project_id,
            manifest,
        } => print_json(dispatch(
            &store,
            Command::JlcExport {
                project_id,
                manifest,
            },
        )),
        SubCmd::RunSpiceValidate { project_id } => {
            print_json(dispatch(&store, Command::RunSpiceValidate { project_id }))
        }
        SubCmd::GateHistory {
            project_id,
            gate,
            limit,
        } => print_json(dispatch(
            &store,
            Command::GateHistory {
                project_id,
                gate,
                limit,
            },
        )),
        SubCmd::WaiveGate {
            project_id,
            gate,
            reason,
        } => print_json(dispatch(
            &store,
            Command::WaiveGate {
                project_id,
                gate,
                reason,
            },
        )),
        SubCmd::ImportKiCad {
            project_id,
            kicad_pro,
            display_name,
            replace,
        } => {
            let read_root = cli
                .automation_read_root
                .as_ref()
                .map(|p| p.display().to_string())
                .or_else(|| std::env::var("BOARDCRAFT_REPO_ROOT").ok());
            print_json(dispatch(
                &store,
                Command::ImportKiCadProject {
                    project_id,
                    kicad_pro_path: kicad_pro.display().to_string(),
                    display_name,
                    read_root,
                    replace,
                },
            ))
        }
        SubCmd::SetSimLimits {
            project_id,
            limits,
            stop,
        } => match parse_limits(&limits) {
            Ok(limits) => print_json(dispatch(
                &store,
                Command::SetSimLimits {
                    project_id,
                    limits,
                    stop,
                },
            )),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(2);
            }
        },
        SubCmd::SearchCatalog {
            query,
            sources,
            page,
            page_size,
        } => {
            let sources = sources
                .unwrap_or_default()
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect();
            print_json(dispatch(
                &store,
                Command::SearchCatalog {
                    query,
                    sources,
                    page: Some(page),
                    page_size: Some(page_size),
                },
            ))
        }
        SubCmd::DownloadCatalog {
            source,
            id,
            import,
            project_id,
            replace,
        } => print_json(dispatch(
            &store,
            Command::DownloadCatalog {
                source,
                id,
                import,
                project_id,
                replace,
            },
        )),
        SubCmd::ListCatalogDownloads => print_json(dispatch(&store, Command::ListCatalogDownloads)),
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
