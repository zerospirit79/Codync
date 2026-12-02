//! pi-watch inside Codync: read pi's own task folders and session files, and start, continue
//! or stop a phase through the same `pi-start` / `pi-stop` scripts the TUI uses.
//!
//! Nothing here starts a model by itself. A phase runs only when someone presses a button.

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// The folders pi-watch watches by default.
const DEFAULT_ROOTS: &[&str] = &["compat", "poligon"];

pub fn watch() -> Value {
    let roots = roots();
    let mut tasks = Vec::new();
    for root in &roots {
        tasks.extend(tasks_in(root));
    }
    tasks.sort_by_key(|t| std::cmp::Reverse(t["mtime"].as_i64().unwrap_or_default()));
    json!({ "roots": roots.iter().map(|r| r.display().to_string()).collect::<Vec<_>>(), "tasks": tasks })
}

fn roots() -> Vec<PathBuf> {
    if let Ok(value) = std::env::var("CODYNC_PI_ROOTS") {
        let roots: Vec<PathBuf> = value.split(':').filter(|s| !s.is_empty()).map(PathBuf::from).filter(|p| p.is_dir()).collect();
        if !roots.is_empty() {
            return roots;
        }
    }
    let home = crate::service::home();
    DEFAULT_ROOTS.iter().map(|name| home.join(name)).filter(|p| p.is_dir()).collect()
}

fn tasks_in(root: &Path) -> Vec<Value> {
    let Ok(entries) = std::fs::read_dir(root) else { return Vec::new() };
    entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| task(&e.path()))
        .collect()
}

fn task(path: &Path) -> Option<Value> {
    let has = |name: &str| path.join(name).exists();
    let sessions = sessions_for(path);
    let phases = phase_names(path);
    if !(has("PROGRESS.md") || has(".pi_runs") || !phases.is_empty() || !sessions.is_empty()) {
        return None;
    }
    let pids = pi_pids(path);
    let summary = sessions.last().and_then(|s| session_summary(s, pids.is_empty()));
    let errors = summary.as_ref().and_then(|s| s["errors"].as_u64()).unwrap_or(0);
    let exit = last_exit(path);
    let status = if !pids.is_empty() {
        "running"
    } else if exit.is_some_and(|code| code != 0) {
        "failed"
    } else if errors > 0 {
        "attention"
    } else if sessions.is_empty() {
        "idle"
    } else {
        "done"
    };
    let (accepted, progress) = progress_info(path);
    let latest = sessions.last();
    let mtime = std::fs::metadata(path).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs() as i64).unwrap_or_default();
    Some(json!({
        "name": path.file_name().and_then(|n| n.to_str()).unwrap_or_default(),
        "path": path.display().to_string(),
        "status": status,
        "pids": pids,
        "exit": exit,
        "errors": errors,
        "sessions": sessions.len(),
        "latestSession": latest.map(|p| p.display().to_string()),
        "latestSessionId": latest.map(|p| session_id(p)),
        "latestSessionAt": latest.and_then(|p| mtime_of(p)),
        "phases": phases,
        "accepted": accepted,
        "current": current_phase(path),
        "progress": progress,
        "summary": summary,
        "mtime": mtime,
    }))
}

fn mtime_of(path: &Path) -> Option<i64> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs() as i64)
}

/// pi's per-folder session directory: /home/u/compat/1 -> --home-u-compat-1--.
fn session_dir(cwd: &Path) -> PathBuf {
    let text = cwd.to_string_lossy();
    crate::service::home().join(".pi/agent/sessions").join(format!("--{}--", text.trim_matches('/').replace('/', "-")))
}

fn sessions_for(cwd: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(session_dir(cwd)) else { return Vec::new() };
    let mut files: Vec<(i64, PathBuf)> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "jsonl"))
        .map(|p| (mtime_of(&p).unwrap_or_default(), p))
        .collect();
    files.sort();
    files.into_iter().map(|(_, p)| p).collect()
}

fn session_id(path: &Path) -> String {
    path.file_stem().and_then(|n| n.to_str()).and_then(|n| n.rsplit('_').next()).unwrap_or_default().to_owned()
}

/// Running pi processes whose working directory is this task.
fn pi_pids(path: &Path) -> Vec<u32> {
    let Ok(entries) = std::fs::read_dir("/proc") else { return Vec::new() };
    let target = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    entries
        .flatten()
        .filter_map(|e| e.file_name().to_str().and_then(|n| n.parse::<u32>().ok()))
        .filter(|pid| {
            let Ok(dir) = std::fs::read_link(format!("/proc/{pid}/cwd")) else { return false };
            let comm = std::fs::read_to_string(format!("/proc/{pid}/comm")).unwrap_or_default();
            comm.trim() == "pi" && dir == target
        })
        .collect()
}

fn phase_names(path: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(path) else { return Vec::new() };
    let mut names: Vec<String> = entries
        .flatten()
        .filter_map(|e| e.file_name().to_str().map(str::to_owned))
        .filter(|n| n.starts_with("phase") && n.ends_with(".md"))
        .map(|n| n.trim_end_matches(".md").trim_start_matches("phase").to_owned())
        .collect();
    names.sort();
    names
}

fn progress_info(path: &Path) -> (Vec<String>, String) {
    let text = std::fs::read_to_string(path.join("PROGRESS.md")).unwrap_or_default();
    let mut accepted = Vec::new();
    for line in text.lines() {
        if line.contains("принята") || line.to_lowercase().contains("accepted") {
            if let Some(name) = phase_token(line) {
                accepted.push(name);
            }
        }
    }
    let tail: String = text.chars().rev().take(1600).collect::<String>().chars().rev().collect();
    (accepted, tail)
}

/// "фаза A принята" / "phase C1 accepted" -> "A" / "C1".
fn phase_token(line: &str) -> Option<String> {
    let lower = line.to_lowercase();
    for marker in ["фаза", "phase"] {
        if let Some(at) = lower.find(marker) {
            let rest = line.get(at + marker.len()..).unwrap_or_default().trim_start_matches([' ', ':', '-']);
            let token: String = rest.chars().take_while(|c| c.is_alphanumeric()).collect();
            if !token.is_empty() {
                return Some(token);
            }
        }
    }
    None
}

fn current_phase(path: &Path) -> String {
    let Ok(text) = std::fs::read_to_string(path.join(".pi_runs")) else { return String::new() };
    text.lines()
        .filter_map(|line| {
            let mut parts = line.split('\t');
            let _time = parts.next()?;
            let phase = parts.next()?;
            Some(phase.trim_end_matches(".md").trim_start_matches("phase").to_owned())
        })
        .next_back()
        .unwrap_or_default()
}

/// PI-EXIT of the newest *.out pi-start wrote.
fn last_exit(path: &Path) -> Option<i64> {
    let Ok(entries) = std::fs::read_dir(path) else { return None };
    let mut outs: Vec<(i64, PathBuf)> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "out"))
        .map(|p| (mtime_of(&p).unwrap_or_default(), p))
        .collect();
    outs.sort();
    for (_, out) in outs.iter().rev() {
        let text = std::fs::read_to_string(out).unwrap_or_default();
        let tail: String = text.chars().rev().take(600).collect::<String>().chars().rev().collect();
        if let Some(at) = tail.rfind("PI-EXIT=") {
            let code: String = tail[at + 8..].chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(code) = code.parse() {
                return Some(code);
            }
        }
    }
    None
}

/// The newest events of one session, summarized for the panel (the full log is `log`).
fn session_summary(path: &Path, finished: bool) -> Option<Value> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut count = 0u64;
    let mut errors = 0u64;
    let mut tokens = 0u64;
    let mut stop: Option<String> = None;
    let mut last: Option<Value> = None;
    for line in text.lines() {
        let Ok(event) = serde_json::from_str::<Value>(line) else { continue };
        if event["type"] != "message" {
            continue;
        }
        count += 1;
        let message = &event["message"];
        let role = message["role"].as_str().unwrap_or_default();
        if role == "assistant" {
            stop = message["stopReason"].as_str().map(str::to_owned);
            tokens += message["usage"]["totalTokens"].as_u64().unwrap_or_default();
        }
        if role == "toolResult" && message["isError"] == true {
            errors += 1;
        }
        if let Some(content) = message["content"].as_array() {
            for part in content {
                match part["type"].as_str() {
                    Some("text") if !part["text"].as_str().unwrap_or_default().trim().is_empty() => {
                        last = Some(json!({ "kind": role, "text": clip(part["text"].as_str().unwrap_or_default(), 600), "at": event["timestamp"] }));
                    }
                    Some("toolCall") => {
                        let args = &part["arguments"];
                        let what = args["command"].as_str().or_else(|| args["path"].as_str()).map(str::to_owned).unwrap_or_else(|| args.to_string());
                        last = Some(json!({ "kind": "call", "name": part["name"], "text": clip(&what, 600), "at": event["timestamp"] }));
                    }
                    _ => {}
                }
            }
        }
    }
    Some(json!({
        "messages": count,
        "errors": errors,
        "tokens": tokens,
        "stop": stop,
        "last": last,
        "finished": finished,
    }))
}

fn clip(text: &str, limit: usize) -> String {
    let clean = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if clean.chars().count() <= limit {
        clean
    } else {
        let cut: String = clean.chars().take(limit).collect();
        format!("{cut}…")
    }
}

/// The last `limit` readable events of a task's session, for the feed.
pub fn log(task: &str, session: Option<&str>, limit: usize) -> Result<Value> {
    let dir = checked_task(task)?;
    let sessions = sessions_for(&dir);
    let path = match session {
        Some(id) => sessions.iter().find(|p| session_id(p) == id).cloned().context("that session isn't in this task")?,
        None => sessions.last().cloned().context("this task has no pi sessions yet")?,
    };
    let text = std::fs::read_to_string(&path)?;
    let mut events = Vec::new();
    let mut number = 0;
    for line in text.lines() {
        let Ok(event) = serde_json::from_str::<Value>(line) else { continue };
        if event["type"] != "message" {
            continue;
        }
        number += 1;
        let message = &event["message"];
        let role = message["role"].as_str().unwrap_or_default();
        if let Some(content) = message["content"].as_array() {
            for part in content {
                match part["type"].as_str() {
                    Some("text") if !part["text"].as_str().unwrap_or_default().trim().is_empty() => events.push(json!({
                        "n": number, "at": event["timestamp"], "kind": role, "text": clip(part["text"].as_str().unwrap_or_default(), 900)
                    })),
                    Some("toolCall") => events.push(json!({
                        "n": number, "at": event["timestamp"], "kind": "call", "name": part["name"],
                        "text": clip(&part["arguments"].to_string(), 900)
                    })),
                    _ => {}
                }
            }
            if role == "toolResult" {
                let text = content.iter().filter_map(|c| c["text"].as_str()).collect::<Vec<_>>().join(" ");
                events.push(json!({
                    "n": number, "at": event["timestamp"], "kind": "result", "name": message["toolName"],
                    "error": message["isError"] == true, "text": clip(&text, 900)
                }));
            }
        }
    }
    let from = events.len().saturating_sub(limit);
    Ok(json!({
        "session": session_id(&path),
        "path": path.display().to_string(),
        "events": &events[from..],
        "total": events.len(),
    }))
}

/// Runs pi through its own scripts: `start`, `continue` or `stop` a task.
pub fn action(task: &str, action: &str, phase: Option<&str>, session: Option<&str>, message: Option<&str>) -> Result<Value> {
    let dir = checked_task(task)?;
    match action {
        "stop" => {
            let pids = pi_pids(&dir);
            for pid in &pids {
                let _ = super::processes::stop(*pid);
            }
            Ok(json!({ "stopped": pids }))
        }
        "start" => {
            let phase = phase.context("`phase` is required to start a phase")?;
            let file = safe_child(&dir, phase)?;
            if !file.exists() {
                bail!("{} isn't in this task", file.display());
            }
            let output = run_script("pi-start", &["--bg", &dir.to_string_lossy(), &file.to_string_lossy()])?;
            Ok(json!({ "output": output }))
        }
        "continue" => {
            let sid = session.context("`session` is required to continue")?;
            if !sid.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
                bail!("That doesn't look like a pi session id.");
            }
            let text = message.context("`message` is required to continue")?;
            let dir = crate::service::data_dir().join("console");
            std::fs::create_dir_all(&dir)?;
            let file = dir.join(format!("pi-continue-{}.md", uuid::Uuid::new_v4()));
            std::fs::write(&file, format!("{text}\n"))?;
            let output = run_script("pi-start", &["--bg", &dir.to_string_lossy(), "--continue", sid, &file.to_string_lossy()]);
            let _ = std::fs::remove_file(&file);
            Ok(json!({ "output": output? }))
        }
        other => bail!("unknown pi action `{other}`"),
    }
}

fn run_script(name: &str, args: &[&str]) -> Result<String> {
    let path = crate::agent::backends::which(name).or_else(|| crate::service::home().join(".local/bin").join(name).is_file().then(|| crate::service::home().join(".local/bin").join(name))).with_context(|| format!("{name} isn't installed on this computer"))?;
    let output = std::process::Command::new(path).args(args).output().with_context(|| format!("running {name}"))?;
    let text = format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    if !output.status.success() {
        bail!("{name} failed: {}", clip(text.trim(), 400));
    }
    Ok(clip(text.trim(), 1000))
}

fn checked_task(task: &str) -> Result<PathBuf> {
    let path = std::fs::canonicalize(task).with_context(|| format!("{task} isn't a folder"))?;
    let roots = roots();
    let inside = roots.iter().any(|root| std::fs::canonicalize(root).is_ok_and(|r| path.starts_with(&r)));
    if !inside {
        bail!("That folder isn't one of the pi roots.");
    }
    Ok(path)
}

fn safe_child(dir: &Path, name: &str) -> Result<PathBuf> {
    let path = dir.join(name);
    let canonical = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
    if !canonical.starts_with(dir) {
        bail!("Only files inside the task can be used.");
    }
    Ok(canonical)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_phase_name_is_read_beside_the_word() {
        assert_eq!(phase_token("фаза C1 принята"), Some("C1".into()));
        assert_eq!(phase_token("phase B accepted"), Some("B".into()));
        assert_eq!(phase_token("nothing here"), None);
    }

    #[test]
    fn the_session_directory_names_the_folder() {
        let dir = session_dir(Path::new("/home/u/compat/1"));
        assert!(dir.to_string_lossy().ends_with("--home-u-compat-1--"));
    }

    #[test]
    fn text_is_clipped_to_one_line() {
        assert_eq!(clip("a\n b", 10), "a b");
        assert!(clip(&"x".repeat(20), 5).ends_with('…'));
    }
}
