use crate::{BoardError, Result};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

pub struct CmdRun {
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub log_path: PathBuf,
}

pub fn run_logged(program: &Path, args: &[&str], log_dir: &Path) -> Result<CmdRun> {
    std::fs::create_dir_all(log_dir)?;
    let safe_name = program
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("cmd");
    let log_path = log_dir.join(format!(
        "{}-{}.log",
        safe_name,
        chrono::Utc::now().format("%Y%m%d-%H%M%S")
    ));

    let output = Command::new(program)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| {
            BoardError::Toolchain(format!("failed to spawn {}: {e}", program.display()))
        })?;

    write_log(&log_path, program, args, &output)?;

    Ok(CmdRun {
        exit_code: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        log_path,
    })
}

fn write_log(path: &Path, program: &Path, args: &[&str], output: &Output) -> Result<()> {
    let mut body = format!(
        "cmd: {}\nargs: {:?}\nexit: {:?}\n\n--- stdout ---\n",
        program.display(),
        args,
        output.status.code()
    );
    body.push_str(&String::from_utf8_lossy(&output.stdout));
    body.push_str("\n--- stderr ---\n");
    body.push_str(&String::from_utf8_lossy(&output.stderr));
    std::fs::write(path, body)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_logged_echoes() {
        if cfg!(windows) {
            let dir = std::env::temp_dir().join("boardcraft-cmd-test");
            let run = run_logged(Path::new("cmd"), &["/C", "echo", "ok"], &dir);
            if let Ok(r) = run {
                assert!(r.stdout.contains("ok") || r.stderr.contains("ok"));
            }
        }
    }
}
