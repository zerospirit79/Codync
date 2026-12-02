//! Agent console methods: agents, processes, pi tasks and the sign-in restore. Everything that
//! starts, stops or shows a process belongs to this computer, so devices never reach it.

use super::devices::Caller;
use super::str_arg;
use crate::console;
use crate::hub::Hub;
use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::ops::ControlFlow;
use std::sync::Arc;

pub(super) async fn call(hub: &Arc<Hub>, _caller: &Caller, method: &str, b: Value) -> Result<ControlFlow<Value, Value>> {
    Ok(ControlFlow::Break(match method {
        "consoleAgents" => tokio::task::spawn_blocking(console::agents::list).await?,
        "consoleProcesses" => tokio::task::spawn_blocking(console::processes::list).await?,
        "consoleOpencodeSessions" => tokio::task::spawn_blocking(console::opencode::sessions).await??,
        "consoleAdoptSession" => {
            let session = str_arg(&b, "session")?.to_owned();
            let hub = hub.clone();
            tokio::task::spawn_blocking(move || console::opencode::adopt(&hub, &session)).await??
        }
        "consolePiWatch" => tokio::task::spawn_blocking(console::pi::watch).await?,
        "consolePiAdopt" => {
            let task = str_arg(&b, "task")?.to_owned();
            let hub = hub.clone();
            tokio::task::spawn_blocking(move || console::pi::adopt(&hub, &task)).await??
        }
        "consolePiLog" => {
            let task = str_arg(&b, "task")?.to_owned();
            let session = b["session"].as_str().map(str::to_owned);
            let limit = b["limit"].as_u64().unwrap_or(120).clamp(1, 500) as usize;
            tokio::task::spawn_blocking(move || console::pi::log(&task, session.as_deref(), limit)).await??
        }
        "consolePiAction" => {
            let task = str_arg(&b, "task")?.to_owned();
            let action = str_arg(&b, "action")?.to_owned();
            let phase = b["phase"].as_str().map(str::to_owned);
            let session = b["session"].as_str().map(str::to_owned);
            let message = b["message"].as_str().map(str::to_owned);
            tokio::task::spawn_blocking(move || console::pi::action(&task, &action, phase.as_deref(), session.as_deref(), message.as_deref())).await??
        }
        "consoleOpenTerminal" => {
            let cwd = str_arg(&b, "cwd")?.to_owned();
            let command = b["command"].as_str().unwrap_or_default().to_owned();
            let title = b["title"].as_str().unwrap_or("Codync").to_owned();
            tokio::task::spawn_blocking(move || console::processes::open_terminal(&cwd, (!command.is_empty()).then_some(command.as_str()), Some(&title))).await??
        }
        "consoleStartAgent" => {
            let name = str_arg(&b, "name")?.to_owned();
            let command = str_arg(&b, "command")?.to_owned();
            let cwd = str_arg(&b, "cwd")?.to_owned();
            let title = b["title"].as_str().unwrap_or(&name).to_owned();
            let restore = b["restore"].as_bool().unwrap_or(false);
            let started = tokio::task::spawn_blocking(move || {
                let opened = console::processes::open_terminal(&cwd, Some(&command), Some(&title))?;
                if restore {
                    console::autostart::add_launch(&name, &command, &cwd, &title)?;
                }
                Ok::<Value, anyhow::Error>(opened)
            })
            .await??;
            started
        }
        "consoleStopProcess" => {
            let pid = b["pid"].as_u64().context("`pid` is required")?;
            let pid = u32::try_from(pid).context("`pid` is out of range")?;
            tokio::task::spawn_blocking(move || console::processes::stop(pid)).await??
        }
        "consoleAutostart" => console::autostart::status(),
        "consoleSetAutostart" => {
            let enabled = b["enabled"].as_bool().context("`enabled` must be a boolean")?;
            tokio::task::spawn_blocking(move || console::autostart::set_enabled(enabled)).await??
        }
        "consoleRemoveLaunch" => {
            let id = str_arg(&b, "id")?.to_owned();
            tokio::task::spawn_blocking(move || console::autostart::remove_launch(&id)).await??
        }
        "consoleRestoreNow" => tokio::task::spawn_blocking(console::autostart::restore).await??,
        "consoleState" => json!({
            "state": console::read_state()?,
            "file": console::state_file().display().to_string(),
        }),
        _ => return Ok(ControlFlow::Continue(b)),
    }))
}
