use std::process::{Command, Stdio};

use crate::model::{CommandSpec, ExecResult};

pub trait ProcessRunner {
    fn run_streaming(&self, spec: &CommandSpec) -> Result<i32, String>;
    fn run_captured(&self, spec: &CommandSpec) -> Result<ExecResult, String>;
}

pub struct SystemRunner;

impl ProcessRunner for SystemRunner {
    fn run_streaming(&self, spec: &CommandSpec) -> Result<i32, String> {
        println!("> {}", spec.display_line());
        let status = Command::new(&spec.program)
            .args(&spec.args)
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()
            .map_err(|e| format!("Failed to spawn {}: {e}", spec.program))?;
        Ok(status.code().unwrap_or(1))
    }

    fn run_captured(&self, spec: &CommandSpec) -> Result<ExecResult, String> {
        let output = Command::new(&spec.program)
            .args(&spec.args)
            .output()
            .map_err(|e| format!("Failed to spawn {}: {e}", spec.program))?;
        Ok(ExecResult {
            exit_code: output.status.code().unwrap_or(1),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }
}
