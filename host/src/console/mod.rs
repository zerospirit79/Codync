//! The agent console: what coding agents this machine has, what is running right now, the
//! pi task sessions, and the sign-in restore the console owns.
//!
//! It is a thin, read-mostly layer over the operating system: `/proc` on Linux, the ACP
//! harness catalog for the agent list, pi's own session files, and systemd --user units for
//! restore. The desktop app and later the Android client only render what these methods answer.

pub mod agents;
pub mod autostart;
pub mod opencode;
pub mod pi;
pub mod processes;

use anyhow::Result;
use serde_json::Value;

/// Where the console keeps what it launched (`CODYNC_HOME`, so a sandbox never touches the
/// user's real data directory).
pub fn state_file() -> std::path::PathBuf {
    crate::service::data_dir().join("agent-console.json")
}

pub fn read_state() -> Result<Value> {
    let path = state_file();
    match std::fs::read_to_string(&path) {
        Ok(text) => Ok(serde_json::from_str(&text).unwrap_or_else(|_| serde_json::json!({ "launches": [] }))),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(serde_json::json!({ "launches": [] })),
        Err(error) => Err(error.into()),
    }
}

pub fn write_state(state: &Value) -> Result<()> {
    let path = state_file();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, serde_json::to_vec_pretty(state)?)?;
    Ok(())
}
