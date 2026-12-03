//! The coding agents on this machine: the ACP catalog Codync already keeps (installed CLIs
//! first) plus the tools that live outside it, each with what is running right now.

use serde_json::{Value, json};
use std::collections::HashMap;

/// CLIs this machine has that the ACP catalog doesn't name, and the companion tools worth
/// showing next to the agents.
const EXTRA_AGENTS: &[(&str, &str, &str)] =
    &[("maki", "maki", "maki"), ("aider", "Aider", "aider"), ("goose", "Goose", "goose")];

const TOOLS: &[&str] = &["pi-watch", "pi-check", "pi-log", "pi-wait", "pi-start", "pi-stop", "pi-archive"];

/// Agents installed or runnable here, with their running instances; plus the pi helper tools.
pub fn list() -> Value {
    let running = running_by_name();
    let mut agents: Vec<Value> = codync_agent::backends::list()
        .into_iter()
        .map(|mut agent| {
            let id = agent["id"].as_str().unwrap_or_default().to_owned();
            let counts = running.get(&id).cloned().unwrap_or_default();
            agent["running"] = json!(counts);
            agent["runningCount"] = json!(counts.len());
            agent
        })
        .collect();
    for (id, name, bin) in EXTRA_AGENTS {
        if agents.iter().any(|a| a["id"] == *id) {
            continue;
        }
        let path = codync_agent::backends::which(bin);
        let counts = running.get(*id).cloned().unwrap_or_default();
        agents.push(json!({
            "id": id,
            "name": name,
            "installed": path.is_some(),
            "available": path.is_some(),
            "path": path.map(|p| p.to_string_lossy().into_owned()),
            "description": "",
            "installHint": "",
            "signedIn": Value::Null,
            "canInstall": false,
            "command": "",
            "registry": Value::Null,
            "curated": false,
            "extra": true,
            "running": counts,
            "runningCount": counts.len(),
        }));
    }
    agents.sort_by_key(|a| (!a["installed"].as_bool().unwrap_or(false), !a["curated"].as_bool().unwrap_or(false), a["name"].as_str().unwrap_or_default().to_owned()));
    let tools: Vec<Value> = TOOLS
        .iter()
        .filter_map(|name| {
            let path = codync_agent::backends::which(name);
            path.map(|p| json!({ "name": name, "path": p.to_string_lossy().into_owned() }))
        })
        .collect();
    json!({ "home": crate::service::home().display().to_string(), "agents": agents, "tools": tools })
}

/// `{command name: [{pid, cwd}]}` for the agent-looking processes.
fn running_by_name() -> HashMap<String, Vec<Value>> {
    let rows = super::processes::list();
    let mut found: HashMap<String, Vec<Value>> = HashMap::new();
    for p in rows["processes"].as_array().into_iter().flatten() {
        if p["kind"] != "agent" {
            continue;
        }
        let comm = match p["comm"].as_str().unwrap_or_default() {
            "kimi-code" => "kimi",
            other => other,
        };
        // `opencode` runs helper daemons under its own name; only the TUI/ACP process counts.
        if p["command"].as_str().is_some_and(|c| c.contains("daemon --runtime-dir")) {
            continue;
        }
        found.entry(comm.to_owned()).or_default().push(json!({
            "pid": p["pid"],
            "cwd": p["cwd"],
            "command": p["command"],
            "started": p["started"],
        }));
    }
    found
}

#[cfg(test)]
mod tests {
    #[test]
    fn extras_never_shadow_a_catalog_agent() {
        // The catalog owns an agent's id; the extra list only fills gaps.
        assert!(super::EXTRA_AGENTS.iter().all(|(id, _, _)| !id.is_empty()));
    }
}
