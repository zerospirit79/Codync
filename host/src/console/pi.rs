//! pi-watch inside Codync: read pi's own task folders and session files, and start, continue
//! or stop a phase through the same `pi-start` / `pi-stop` scripts the TUI uses.
//!
//! Everything here reads what `pi-watch`, `pi-log` and `pisession.py` read: `PROGRESS.md`,
//! `phase*.md`, `.pi_runs`, `*.out` and `~/.pi/agent/sessions`. Nothing here starts a model by
//! itself. A phase runs only when someone presses a button.

use crate::agent::bot::Cmd;
use crate::hub::Hub;
use crate::store::BotConfig;
use anyhow::{Context, Result, anyhow, bail};
use chrono::{DateTime, Local};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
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
    let runs = read_runs(path);
    let latest = sessions.last();
    let summary = latest.and_then(|s| read_session(s)).map(|s| summary(&s, pids.is_empty()));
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
    let current = latest.map(|p| runs.phase_of.get(&session_id(p)).cloned().unwrap_or_default()).unwrap_or_default();
    // pi-watch orders tasks by the newest session (or the folder itself), not the folder alone.
    let mtime = sessions.iter().filter_map(|p| mtime_of(p)).chain(mtime_of(path)).max().unwrap_or_default();
    Some(json!({
        "name": path.file_name().and_then(|n| n.to_str()).unwrap_or_default(),
        "path": path.display().to_string(),
        "status": status,
        "pids": pids,
        "exit": exit,
        "errors": errors,
        "sessions": sessions.len(),
        "sessionList": sessions.iter().map(|p| json!({
            "id": session_id(p),
            "at": mtime_of(p),
        })).collect::<Vec<_>>(),
        "latestSession": latest.map(|p| p.display().to_string()),
        "latestSessionId": latest.map(|p| session_id(p)),
        "latestSessionAt": latest.and_then(|p| mtime_of(p)),
        "phases": phases,
        "accepted": accepted,
        "current": current,
        "phaseStarts": runs.starts.iter().map(|(at, phase)| json!({ "at": at, "phase": phase })).collect::<Vec<_>>(),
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

/// A phase file name as pi-watch names it: `phaseC-fix1.md` -> `C-fix1`. A launch recorded
/// with the whole path (some controllers call `pi-start` that way) keeps only the file name.
fn phase_ref_name(name: &str) -> String {
    let name = Path::new(name).file_name().and_then(|n| n.to_str()).unwrap_or(name);
    let name = name.strip_suffix(".md").unwrap_or(name);
    name.strip_prefix("phase").unwrap_or(name).to_owned()
}

/// Phase names in the order pi-watch shows them: `C2` before `C10`.
fn phase_names(path: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(path) else { return Vec::new() };
    let mut names: Vec<String> = entries
        .flatten()
        .filter_map(|e| e.file_name().to_str().map(str::to_owned))
        .filter(|n| n.starts_with("phase") && n.ends_with(".md"))
        .map(|n| phase_ref_name(&n))
        .collect();
    names.sort_by(|a, b| natural_key(a).cmp(&natural_key(b)));
    names
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    Number(u64),
    Text(String),
}

/// The sort key pi-watch's `natural_key` builds: digits compare as numbers.
fn natural_key(name: &str) -> Vec<Part> {
    let mut parts = Vec::new();
    let mut run = String::new();
    let mut digits = None;
    for ch in name.chars() {
        let is_digit = ch.is_ascii_digit();
        if digits.is_some_and(|d| d != is_digit) {
            parts.push(part(&run, digits.unwrap_or_default()));
            run.clear();
        }
        digits = Some(is_digit);
        run.push(ch);
    }
    if let Some(is_digit) = digits {
        parts.push(part(&run, is_digit));
    }
    parts
}

fn part(run: &str, digits: bool) -> Part {
    if digits { Part::Number(run.parse().unwrap_or_default()) } else { Part::Text(run.to_owned()) }
}

fn progress_info(path: &Path) -> (Vec<String>, String) {
    let text = std::fs::read_to_string(path.join("PROGRESS.md")).unwrap_or_default();
    let mut accepted = accepted_phases(&text);
    accepted.sort();
    accepted.dedup();
    (accepted, tail_chars(&text, 1600))
}

/// `phase C1 принята` / `фаза B принята` -> `C1` / `B`, with pi-watch's own regex rules:
/// the word, optional spaces, one ASCII token, spaces, then `принята`; `phaseC не принята`
/// is not accepted.
fn accepted_phases(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for marker in ["phase", "фаза"] {
        let mut rest = text;
        while let Some(at) = rest.find(marker) {
            let after_marker = &rest[at + marker.len()..];
            let trimmed = after_marker.trim_start();
            let token: String = trimmed.chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
            let after_token = &trimmed[token.len()..];
            let spaced = after_token.starts_with(|c: char| c.is_whitespace());
            let accepted = !token.is_empty()
                && spaced
                && after_token.trim_start().starts_with("принята")
                && after_token.trim_start()["принята".len()..].chars().next().map_or(true, |c| !(c.is_alphanumeric() || c == '_'));
            if accepted {
                found.push(token);
            }
            rest = after_marker;
        }
    }
    found
}

/// `.pi_runs`: the phase each session started from, and when every launch began.
#[derive(Default)]
struct Runs {
    /// session id -> the phase it started from (the first entry wins, as in pi-watch).
    phase_of: HashMap<String, String>,
    /// (epoch, phase) of every launch, oldest first.
    starts: Vec<(i64, String)>,
}

fn read_runs(path: &Path) -> Runs {
    let mut runs = Runs::default();
    let Ok(text) = std::fs::read_to_string(path.join(".pi_runs")) else { return runs };
    for line in text.lines() {
        let mut parts = line.split('\t');
        let Some(at) = parts.next() else { continue };
        let Some(file) = parts.next() else { continue };
        let Some(session) = parts.next() else { continue };
        let phase = phase_ref_name(file);
        runs.phase_of.entry(session.to_owned()).or_insert_with(|| phase.clone());
        if let Ok(when) = DateTime::parse_from_rfc3339(at.trim()) {
            runs.starts.push((when.timestamp(), phase));
        }
    }
    runs.starts.sort();
    runs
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
        let tail = tail_chars(&text, 600);
        if let Some(at) = tail.rfind("PI-EXIT=") {
            let code: String = tail[at + 8..].chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(code) = code.parse() {
                return Some(code);
            }
        }
    }
    None
}

fn tail_chars(text: &str, limit: usize) -> String {
    let skip = text.chars().count().saturating_sub(limit);
    text.chars().skip(skip).collect()
}

/// One parsed session: the events pi-log prints, plus the counters pi-watch keeps.
#[derive(Default)]
struct Session {
    events: Vec<Value>,
    /// The command a call repeated, for loop detection (empty for other events).
    keys: Vec<String>,
    count: u64,
    calls: u64,
    errors: u64,
    tokens: u64,
    stop: Option<String>,
    started: Option<i64>,
}

fn read_session(path: &Path) -> Option<Session> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut session = Session::default();
    let mut number = 0;
    for line in text.lines() {
        let Ok(event) = serde_json::from_str::<Value>(line) else { continue };
        if event["type"] != "message" {
            continue;
        }
        number += 1;
        let at = event["timestamp"].as_str().unwrap_or_default();
        let time = DateTime::parse_from_rfc3339(at).map(|d| d.timestamp()).ok();
        let ts = time.map(clock_of).unwrap_or_else(|| at.get(11..19).unwrap_or_default().to_owned());
        if session.started.is_none() {
            session.started = time;
        }
        let message = &event["message"];
        let role = message["role"].as_str().unwrap_or_default();
        if role == "assistant" {
            session.stop = message["stopReason"].as_str().map(str::to_owned);
            session.tokens += message["usage"]["totalTokens"].as_u64().unwrap_or_default();
        }
        let content = message["content"].as_array().map(Vec::as_slice).unwrap_or_default();
        if role == "toolResult" {
            let text = content.iter().filter(|c| c["type"] == "text").filter_map(|c| c["text"].as_str()).collect::<Vec<_>>().join(" ");
            let rc = exit_code(&text);
            let error = message["isError"] == true;
            if error || rc.is_some_and(|code| code != 0) {
                session.errors += 1;
            }
            session.events.push(json!({
                "n": number, "at": at, "time": time, "ts": ts, "kind": "result",
                "name": message["toolName"], "text": clip(&text, 900), "error": error, "rc": rc,
            }));
            session.keys.push(String::new());
            continue;
        }
        for part in content {
            match part["type"].as_str() {
                Some("text") if !part["text"].as_str().unwrap_or_default().trim().is_empty() => {
                    session.events.push(json!({
                        "n": number, "at": at, "time": time, "ts": ts, "kind": role,
                        "text": clip(part["text"].as_str().unwrap_or_default(), 900),
                    }));
                    session.keys.push(String::new());
                }
                Some("toolCall") => {
                    let name = part["name"].as_str().unwrap_or_default();
                    let args = &part["arguments"];
                    let what = args["command"].as_str().or_else(|| args["path"].as_str()).map(str::to_owned).unwrap_or_else(|| args.to_string());
                    session.events.push(json!({
                        "n": number, "at": at, "time": time, "ts": ts, "kind": "call",
                        "name": name, "text": clip(&what, 900),
                    }));
                    session.keys.push(format!("{name}{args}"));
                    session.calls += 1;
                }
                _ => {}
            }
        }
    }
    session.count = number;
    Some(session)
}

fn clock_of(epoch: i64) -> String {
    DateTime::from_timestamp(epoch, 0).map(|when| when.with_timezone(&Local).format("%H:%M:%S").to_string()).unwrap_or_default()
}

/// The last `EXIT=3` / `exit code: 3` in a tool result, as pisession.py reads it.
fn exit_code(text: &str) -> Option<i64> {
    let mut best: Option<(usize, i64)> = None;
    for marker in ["SCRIPT-EXIT", "EXIT", "exit code", "Exit code"] {
        let mut from = 0;
        while let Some(at) = text[from..].find(marker) {
            let pos = from + at;
            let after = &text[pos + marker.len()..];
            if after.starts_with(['=', ':', ' ']) {
                let digits: String = after.trim_start_matches(&['=', ':', ' '][..]).chars().take_while(|c| c.is_ascii_digit()).collect();
                if let Ok(code) = digits.parse::<i64>() {
                    if best.is_none_or(|(seen, _)| pos > seen) {
                        best = Some((pos, code));
                    }
                }
            }
            from = pos + marker.len();
        }
    }
    best.map(|(_, code)| code)
}

/// Calls that pi-watch treats as polling rather than as work.
const WAITING: &[&str] = &[
    "stand_wait",
    "stand_ui_wait",
    "stand_ui_read",
    "stand_status",
    "stand_screenshot",
    "stand_console_read",
    "device_wait",
    "task_get",
    "sleep",
    "watch",
];

/// pi-watch's loop signal: one call repeated many times in a row (polling repeats are allowed
/// longer).
fn loop_signal(session: &Session) -> Option<Value> {
    let calls: Vec<usize> = (0..session.events.len()).filter(|i| session.events[*i]["kind"] == "call").collect();
    let mut best_count = 1usize;
    let mut best: Option<usize> = None;
    let mut streak = 1usize;
    for pair in calls.windows(2) {
        streak = if session.keys[pair[0]] == session.keys[pair[1]] { streak + 1 } else { 1 };
        if streak > best_count {
            best_count = streak;
            best = Some(pair[1]);
        }
    }
    let event = &session.events[best?];
    let text = event["text"].as_str().unwrap_or_default();
    let waiting = WAITING.iter().any(|word| has_word(text, word));
    if best_count < if waiting { 40 } else { 8 } {
        return None;
    }
    Some(json!({
        "kind": if waiting { "waiting" } else { "repeat" },
        "count": best_count,
        "n": event["n"],
        "text": text,
    }))
}

fn has_word(text: &str, word: &str) -> bool {
    let lower = text.to_lowercase();
    lower.match_indices(word).any(|(at, _)| {
        let before = lower[..at].chars().next_back();
        let after = lower[at + word.len()..].chars().next();
        !before.is_some_and(|c| c.is_alphanumeric() || c == '_') && !after.is_some_and(|c| c.is_alphanumeric() || c == '_')
    })
}

fn summary(session: &Session, finished: bool) -> Value {
    json!({
        "messages": session.count,
        "calls": session.calls,
        "errors": session.errors,
        "tokens": session.tokens,
        "stop": session.stop,
        "startedAt": session.started,
        "startedTs": session.started.map(clock_of),
        "last": session.events.last(),
        "loop": loop_signal(session),
        "finished": finished,
    })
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
    let read = read_session(&path).context("this pi session can't be read")?;
    let from = read.events.len().saturating_sub(limit);
    Ok(json!({
        "session": session_id(&path),
        "path": path.display().to_string(),
        "events": &read.events[from..],
        "total": read.events.len(),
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
    let path = codync_agent::backends::which(name).or_else(|| crate::service::home().join(".local/bin").join(name).is_file().then(|| crate::service::home().join(".local/bin").join(name))).with_context(|| format!("{name} isn't installed on this computer"))?;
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

/// The prompt a pi task's bot starts with: read what pi left, say where the task stands, and go on from there.
fn opening_prompt(dir: &Path) -> String {
    format!(
        "Ты продолжаешь задачу pi в каталоге {dir}.\n\
         1. Прочитай PROGRESS.md целиком: этапы, что уже сделано и что дальше.\n\
         2. Посмотри файлы фаз phase*.md и самый свежий *.out: в нём последний PI-EXIT и хвост вывода.\n\
         3. Коротко перескажи состояние: какие фазы приняты, на чём остановились, что осталось.\n\
         4. Продолжи работу с этого места по PROGRESS.md. Не начинай заново и не переделывай уже принятые фазы. \
         Команды и правки выполняй в этом каталоге. Остановись и спроси, только если без ответа пользователя дальше нельзя.",
        dir = dir.display()
    )
}

/// The bot already working on `dir`, if any: one task never gets two.
fn bound_bot(hub: &Hub, dir: &Path) -> Result<Option<String>> {
    for row in hub.store.bots()? {
        if !row.deleted && row.config.pi_task.as_deref().is_some_and(|task| Path::new(task) == dir) {
            return Ok(Some(row.config.id));
        }
    }
    Ok(None)
}

/// `consolePiAdopt`: takes a pi task into a bot whose agent works in the task's folder, and starts it with the
/// task's own PROGRESS.md. pi is the backend when this computer can run it; OpenCode reads the same files otherwise.
pub fn adopt(hub: &Arc<Hub>, task_path: &str) -> Result<Value> {
    let dir = checked_task(task_path)?;
    if let Some(bot) = bound_bot(hub, &dir)? {
        return Ok(json!({ "botId": bot, "existing": true }));
    }
    let found = task(&dir).ok_or_else(|| anyhow!("this folder isn't a pi task: no PROGRESS.md, phase files or pi sessions"))?;
    let name = found["name"].as_str().filter(|n| !n.is_empty()).unwrap_or("task");
    let pi = codync_agent::backends::list().iter().any(|agent| agent["id"] == "pi" && agent["available"] == true);
    let backend = if pi { "pi" } else { "opencode" };
    let cfg: BotConfig = serde_json::from_value(json!({
        "id": "",
        "name": format!("pi · {name}"),
        "description": "Continues a pi task from its PROGRESS.md in its own folder.",
        "backend": backend,
        // The task folder is the bot's project, and the folder its agent's session opens in.
        "cwd": dir,
        "sessionCwd": dir,
        "piTask": dir,
        "connectors": [],
        "skills": [],
        "offeredToNetwork": false,
        "reachableByAssistants": false,
    }))
    .context("a pi task's bot")?;
    let bot = hub.create_bot(cfg)?;
    let bot_id = bot["id"].as_str().ok_or_else(|| anyhow!("the new bot has no id"))?.to_owned();
    if let Err(error) = hub.send_cmd(&bot_id, Cmd::Prompt { text: opening_prompt(&dir), call: None }) {
        tracing::warn!(bot = %bot_id, error = format!("{error:#}"), "couldn't start the pi task's bot");
    }
    Ok(json!({ "botId": bot_id, "existing": false }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_phase_file_named_by_pi_reads_as_the_phase() {
        assert_eq!(phase_ref_name("phaseC-fix1.md"), "C-fix1");
        assert_eq!(phase_ref_name("phaseA.md"), "A");
        assert_eq!(phase_ref_name("report.md"), "report");
        assert_eq!(phase_ref_name("/home/u/compat/1/phaseA.md"), "A");
    }

    #[test]
    fn the_session_directory_names_the_folder() {
        let dir = session_dir(Path::new("/home/u/compat/1"));
        assert!(dir.to_string_lossy().ends_with("--home-u-compat-1--"));
    }

    #[test]
    fn phase_names_sort_naturally() {
        let mut names = ["C10", "C2", "Deps", "A"];
        names.sort_by(|a, b| natural_key(a).cmp(&natural_key(b)));
        assert_eq!(names, ["A", "C2", "C10", "Deps"]);
    }

    #[test]
    fn accepted_phases_follow_the_word() {
        let text = "КОНТРОЛЬ | phaseDeps принята | ok\nphaseC не принята\nphaseA принята (fix4)\nфаза B принята\nnothing";
        let mut found = accepted_phases(text);
        found.sort();
        assert_eq!(found, ["A", "B", "Deps"]);
    }

    #[test]
    fn an_exit_code_is_read_beside_its_word() {
        assert_eq!(exit_code("SCRIPT-EXIT=0 done"), Some(0));
        assert_eq!(exit_code("exit code: 3"), Some(3));
        assert_eq!(exit_code("EXIT=0 then SCRIPT-EXIT=2"), Some(2));
        assert_eq!(exit_code("nothing"), None);
    }

    fn repeated_calls(times: usize, key: &str, text: &str) -> Session {
        let mut session = Session::default();
        for n in 1..=times {
            session.events.push(json!({ "n": n, "kind": "call", "text": text }));
            session.keys.push(key.to_owned());
        }
        session
    }

    #[test]
    fn a_call_repeated_eight_times_is_a_loop() {
        let looped = loop_signal(&repeated_calls(8, "bash ls", "ls -la")).expect("a loop");
        assert_eq!(looped["kind"], "repeat");
        assert_eq!(looped["count"], 8);
        assert!(loop_signal(&repeated_calls(7, "bash ls", "ls -la")).is_none());
    }

    #[test]
    fn polling_repeats_are_allowed_longer_than_work() {
        let polling = loop_signal(&repeated_calls(40, "stand_wait {}", "stand_wait {}")).expect("a waiting loop");
        assert_eq!(polling["kind"], "waiting");
        assert!(loop_signal(&repeated_calls(20, "stand_wait {}", "stand_wait {}")).is_none());
    }

    #[test]
    fn text_is_clipped_to_one_line() {
        assert_eq!(clip("a\n b", 10), "a b");
        assert!(clip(&"x".repeat(20), 5).ends_with('…'));
    }
}
