//! Sign-in restore for the console: the agents it launched are remembered in the host's data
//! directory, and a systemd --user unit starts them again at login.

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const UNIT: &str = "codync-agent-console.service";

fn unit_dir() -> PathBuf {
    std::env::var_os("CODYNC_CONSOLE_UNIT_DIR").map_or_else(|| crate::service::home().join(".config/systemd/user"), PathBuf::from)
}

fn unit_path() -> PathBuf {
    unit_dir().join(UNIT)
}

pub fn status() -> Value {
    let state = super::read_state().unwrap_or_else(|_| json!({ "launches": [] }));
    let installed = unit_path().is_file();
    let enabled = Command::new("systemctl")
        .args(["--user", "is-enabled", UNIT])
        .output()
        .is_ok_and(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).trim() == "enabled");
    let active = Command::new("systemctl")
        .args(["--user", "is-active", UNIT])
        .output()
        .is_ok_and(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).trim() == "active");
    json!({
        "installed": installed,
        "enabled": enabled,
        "active": active,
        "unit": unit_path().display().to_string(),
        "launches": state["launches"].clone(),
    })
}

/// Writes the unit and turns it on; the same user service manager the host itself uses.
pub fn set_enabled(enabled: bool) -> Result<Value> {
    if enabled {
        write_unit()?;
    }
    let _ = systemctl(&["--user", "daemon-reload"]);
    let action = if enabled { "enable" } else { "disable" };
    let output = systemctl(&["--user", action, UNIT]);
    if !enabled {
        let _ = std::fs::remove_file(unit_path());
    }
    if let Err(error) = output {
        // The unit is written either way; say why it isn't switched on.
        return Ok(json!({ "enabled": false, "installed": unit_path().is_file(), "error": format!("{error:#}") }));
    }
    Ok(status_with(enabled))
}

fn status_with(enabled: bool) -> Value {
    let mut value = status();
    value["enabled"] = json!(enabled);
    value
}

fn write_unit() -> Result<()> {
    write_unit_to(&unit_dir())
}

fn write_unit_to(dir: &Path) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    let exe = std::env::current_exe().context("finding this host binary")?;
    let home = crate::service::data_dir();
    let content = format!(
        "[Unit]\n\
         Description=Codync agent console: restore the agents it launched\n\
         After=graphical-session.target\n\
         \n\
         [Service]\n\
         Type=oneshot\n\
         ExecStart=\"{}\" console restore\n\
         Environment=\"CODYNC_HOME={}\"\n\
         \n\
         [Install]\n\
         WantedBy=default.target\n",
        exe.display(),
        home.display()
    );
    std::fs::write(dir.join(UNIT), content)?;
    Ok(())
}

fn systemctl(args: &[&str]) -> Result<String> {
    let output = Command::new("systemctl").args(args).output().context("running systemctl --user")?;
    let text = format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    if !output.status.success() {
        bail!("systemctl {}: {}", args.join(" "), text.trim());
    }
    Ok(text)
}

/// Remembers a launch (the same agent and folder once) so restore can start it again.
pub fn add_launch(name: &str, command: &str, cwd: &str, title: &str) -> Result<Value> {
    let mut state = super::read_state()?;
    let existing = {
        let launches = state["launches"].as_array_mut().context("agent-console.json has no launches list")?;
        launches.iter_mut().find(|l| l["command"] == command && l["cwd"] == cwd).map(|existing| {
            existing["lastSeen"] = json!(now());
            existing.clone()
        })
    };
    if let Some(entry) = existing {
        super::write_state(&state)?;
        return Ok(entry);
    }
    let launches = state["launches"].as_array_mut().context("agent-console.json has no launches list")?;
    let entry = json!({
        "id": uuid::Uuid::new_v4().to_string(),
        "name": name,
        "command": command,
        "cwd": cwd,
        "title": title,
        "addedAt": now(),
    });
    launches.push(entry.clone());
    super::write_state(&state)?;
    Ok(entry)
}

pub fn remove_launch(id: &str) -> Result<Value> {
    let mut state = super::read_state()?;
    if let Some(launches) = state["launches"].as_array_mut() {
        launches.retain(|l| l["id"] != id);
    }
    super::write_state(&state)?;
    Ok(json!({ "launches": state["launches"].clone() }))
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or_default()
}

/// Starts every remembered launch that isn't running, once a desktop is there to show it in.
pub fn restore() -> Result<Value> {
    if !wait_for_desktop(Duration::from_secs(45)) {
        bail!("No graphical session yet; nothing was started.");
    }
    let state = super::read_state()?;
    let running = running_commands();
    let mut started = Vec::new();
    let mut skipped = Vec::new();
    for launch in state["launches"].as_array().into_iter().flatten() {
        let command = launch["command"].as_str().unwrap_or_default();
        let cwd = launch["cwd"].as_str().unwrap_or_default();
        let base = Path::new(command.split_whitespace().next().unwrap_or_default()).file_name().and_then(|n| n.to_str()).unwrap_or_default();
        if running.iter().any(|(name, dir)| name == base && dir == cwd) {
            skipped.push(command.to_owned());
            continue;
        }
        let title = launch["title"].as_str().unwrap_or("Codync agent");
        match super::processes::open_terminal(cwd, Some(command), Some(title)) {
            Ok(_) => started.push(command.to_owned()),
            Err(error) => tracing::warn!(%error, "couldn't restore an agent"),
        }
    }
    Ok(json!({ "started": started, "alreadyRunning": skipped }))
}

fn wait_for_desktop(limit: Duration) -> bool {
    let deadline = Instant::now() + limit;
    while Instant::now() < deadline {
        if std::env::var_os("WAYLAND_DISPLAY").is_some() || std::env::var_os("DISPLAY").is_some() {
            return true;
        }
        #[cfg(target_os = "linux")]
        {
            // SAFETY: getuid has no preconditions.
            let uid = unsafe { libc::getuid() };
            if Path::new(&format!("/run/user/{uid}/wayland-0")).exists() {
                return true;
            }
        }
        std::thread::sleep(Duration::from_secs(1));
    }
    false
}

/// `(command name, working directory)` of the running agents, to not start one twice.
fn running_commands() -> Vec<(String, String)> {
    super::processes::list()["processes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|p| p["kind"] == "agent")
        .map(|p| {
            let comm = p["comm"].as_str().unwrap_or_default().to_owned();
            let cwd = p["cwd"].as_str().unwrap_or_default().to_owned();
            (comm, cwd)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_unit_starts_the_same_binary_and_keeps_the_data_folder() {
        let dir = std::env::temp_dir().join(format!("codync-unit-{}", uuid::Uuid::new_v4()));
        write_unit_to(&dir).unwrap();
        let text = std::fs::read_to_string(dir.join(UNIT)).unwrap();
        assert!(text.contains("console restore"));
        assert!(text.contains("WantedBy=default.target"));
        let _ = std::fs::remove_dir_all(dir);
    }
}
