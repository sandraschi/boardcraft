use crate::manifest::{BoardProject, GateId, GateRecord, InputHash};
use crate::{BoardError, Result};
use rusqlite::{params, Connection};
use serde::Serialize;
use std::path::Path;
use std::sync::Mutex;

pub const EMBEDDED_DEMO_SEEDS: &[&str] = &[
    include_str!("../../../seed/demo_project.json"),
    include_str!("../../../seed/demo_pcb_project.json"),
    include_str!("../../../seed/saschirob_pdu_project.json"),
    include_str!("../../../seed/demo_pic_project.json"),
    include_str!("../../../seed/demo_coldfire_project.json"),
];

/// One past gate result. History is append-only; the project blob holds the latest record.
#[derive(Debug, Clone, Serialize)]
pub struct HistoryEntry {
    pub id: i64,
    pub project_id: String,
    pub gate: String,
    pub status: String,
    pub message: String,
    pub ran_at: Option<String>,
    pub log_path: Option<String>,
    pub inputs: Vec<InputHash>,
}

pub struct BoardStore {
    conn: Mutex<Connection>,
}

impl BoardStore {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON;")?;
        let store = Self {
            conn: Mutex::new(conn),
        };
        store.init_schema()?;
        if store.list_projects()?.is_empty() {
            let _ = store.load_embedded_demo()?;
        }
        Ok(store)
    }

    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        let store = Self {
            conn: Mutex::new(conn),
        };
        store.init_schema()?;
        Ok(store)
    }

    fn lock_conn(&self) -> Result<std::sync::MutexGuard<'_, Connection>> {
        self.conn
            .lock()
            .map_err(|_| BoardError::InvalidInput("database mutex poisoned".into()))
    }

    fn init_schema(&self) -> Result<()> {
        let conn = self.lock_conn()?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS projects (
                id TEXT PRIMARY KEY,
                display_name TEXT NOT NULL,
                root_path TEXT NOT NULL,
                json_blob TEXT NOT NULL,
                is_demo INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS gate_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                project_id TEXT NOT NULL,
                gate TEXT NOT NULL,
                status TEXT NOT NULL,
                message TEXT NOT NULL,
                ran_at TEXT,
                log_path TEXT,
                inputs_json TEXT NOT NULL DEFAULT '[]'
            );
            CREATE INDEX IF NOT EXISTS gate_history_project
                ON gate_history (project_id, id);",
        )?;
        Ok(())
    }

    pub fn list_projects(&self) -> Result<Vec<BoardProject>> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare("SELECT json_blob FROM projects ORDER BY display_name")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
        let mut out = Vec::new();
        for row in rows {
            let json: String = row?;
            let p: BoardProject = serde_json::from_str(&json)?;
            out.push(p);
        }
        Ok(out)
    }

    pub fn get_project(&self, id: &str) -> Result<BoardProject> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare("SELECT json_blob FROM projects WHERE id = ?1")?;
        let json: String = stmt.query_row(params![id], |row| row.get(0)).map_err(|e| {
            if let rusqlite::Error::QueryReturnedNoRows = e {
                BoardError::NotFound(id.to_string())
            } else {
                BoardError::Db(e)
            }
        })?;
        Ok(serde_json::from_str(&json)?)
    }

    pub fn upsert_project(&self, project: &BoardProject) -> Result<()> {
        let json = serde_json::to_string(project)?;
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO projects (id, display_name, root_path, json_blob, is_demo)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(id) DO UPDATE SET
               display_name = excluded.display_name,
               root_path = excluded.root_path,
               json_blob = excluded.json_blob,
               is_demo = excluded.is_demo",
            params![
                project.id,
                project.display_name,
                project.root_path,
                json,
                if project.is_demo { 1 } else { 0 },
            ],
        )?;
        Ok(())
    }

    pub fn load_embedded_demo(&self) -> Result<BoardProject> {
        let mut first: Option<BoardProject> = None;
        for json in EMBEDDED_DEMO_SEEDS {
            let mut project: BoardProject = serde_json::from_str(json)?;
            project.toolchain = crate::adapters::probe_toolchain()?;
            self.upsert_project(&project)?;
            if first.is_none() {
                first = Some(project);
            }
        }
        first.ok_or_else(|| BoardError::InvalidInput("no embedded demo seed".into()))
    }

    pub fn clear_demo_projects(&self) -> Result<u64> {
        let conn = self.lock_conn()?;
        conn.execute(
            "DELETE FROM gate_history WHERE project_id IN
               (SELECT id FROM projects WHERE is_demo = 1)",
            [],
        )?;
        let n = conn.execute("DELETE FROM projects WHERE is_demo = 1", [])?;
        Ok(n as u64)
    }

    /// Append one gate result to the history of a project.
    pub fn append_history(
        &self,
        project_id: &str,
        gate: GateId,
        record: &GateRecord,
    ) -> Result<()> {
        let inputs_json = serde_json::to_string(&record.inputs)?;
        let ran_at = record.ran_at.map(|t| t.to_rfc3339());
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO gate_history
               (project_id, gate, status, message, ran_at, log_path, inputs_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                project_id,
                gate.as_str(),
                record.status.as_str(),
                record.message,
                ran_at,
                record.log_path,
                inputs_json,
            ],
        )?;
        Ok(())
    }

    /// Past gate results of a project, newest first. `gate` narrows to one gate.
    pub fn list_history(
        &self,
        project_id: &str,
        gate: Option<GateId>,
        limit: u32,
    ) -> Result<Vec<HistoryEntry>> {
        let conn = self.lock_conn()?;
        let gate_filter = gate.map(|g| g.as_str().to_string());
        let mut stmt = conn.prepare(
            "SELECT id, project_id, gate, status, message, ran_at, log_path, inputs_json
               FROM gate_history
              WHERE project_id = ?1 AND (?2 IS NULL OR gate = ?2)
              ORDER BY id DESC
              LIMIT ?3",
        )?;
        let rows = stmt.query_map(params![project_id, gate_filter, limit], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, Option<String>>(5)?,
                row.get::<_, Option<String>>(6)?,
                row.get::<_, String>(7)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (id, project_id, gate, status, message, ran_at, log_path, inputs_json) = row?;
            out.push(HistoryEntry {
                id,
                project_id,
                gate,
                status,
                message,
                ran_at,
                log_path,
                inputs: serde_json::from_str(&inputs_json)?,
            });
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_roundtrip() -> std::result::Result<(), Box<dyn std::error::Error>> {
        let store = BoardStore::open_in_memory()?;
        let demo = store.load_embedded_demo()?;
        let again = store.get_project(&demo.id)?;
        assert_eq!(again.display_name, demo.display_name);
        // A freshly loaded demo carries no gate result at all.
        assert!(again.gates.is_empty());
        Ok(())
    }
}
