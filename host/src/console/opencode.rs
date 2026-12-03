//! Adopting a session an OpenCode already has: the console lists what its database holds (read-only) and turns one
//! into a bot whose ACP session is that same session, so the conversation goes on in Codync. Nothing here writes to
//! OpenCode's database: the bot's own agent does that when it continues the session, as OpenCode would.

use crate::agent::bot::Cmd;
use crate::hub::Hub;
use crate::store::BotConfig;
use anyhow::{Context, Result, anyhow, bail};
use rusqlite::{Connection, OpenFlags, OptionalExtension};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

/// How many recent sessions the picker offers.
const LIMIT: i64 = 100;

/// One session OpenCode saved, as the picker shows it.
struct Session {
    id: String,
    title: String,
    directory: String,
    updated: i64,
    messages: i64,
}

/// OpenCode's data folder: `XDG_DATA_HOME`, else `~/.local/share`, as OpenCode itself keeps it.
fn data_root() -> Option<PathBuf> {
    if let Some(xdg) = std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(xdg));
    }
    std::env::var_os("HOME").filter(|v| !v.is_empty()).map(|home| PathBuf::from(home).join(".local/share"))
}

/// [`data_root`]'s database file.
fn database_path() -> Option<PathBuf> {
    data_root().map(|root| root.join("opencode").join("opencode.db"))
}

/// The database, opened read-only: adopting never changes what OpenCode saved.
fn open() -> Result<Option<Connection>> {
    let Some(path) = database_path() else { return Ok(None) };
    if !path.is_file() {
        return Ok(None);
    }
    // Only the sessions of the user running this host: this computer's owner.
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let uid = std::fs::metadata(&path).map(|m| m.uid()).unwrap_or(u32::MAX);
        let mine = unsafe { libc::geteuid() };
        if uid != mine {
            bail!("{} is not this user's OpenCode database", path.display());
        }
    }
    let con = Connection::open_with_flags(
        &path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .with_context(|| format!("opening {}", path.display()))?;
    // OpenCode writes as it works: a short wait is enough for a read, and a busy one is better than a failure.
    con.busy_timeout(Duration::from_millis(1500))?;
    Ok(Some(con))
}

fn has_sessions(con: &Connection) -> Result<bool> {
    let found: Option<String> = con
        .query_row("SELECT name FROM sqlite_master WHERE type = 'table' AND name = 'session_v2'", [], |r| r.get(0))
        .optional()?;
    Ok(found.is_some())
}

/// The sessions the picker lists: top-level ones, newest first, with the messages a person wrote or read.
fn read_sessions(con: &Connection, limit: i64) -> Result<Vec<Session>> {
    let mut st = con.prepare(
        "SELECT s.id, COALESCE(NULLIF(TRIM(s.title), ''), s.slug), s.directory, s.time_updated,
                (SELECT COUNT(*) FROM session_message m
                  WHERE m.session_id = s.id AND m.type IN ('user', 'assistant'))
         FROM session_v2 s
         WHERE s.parent_id IS NULL AND (s.time_archived IS NULL OR s.time_archived = 0)
         ORDER BY s.time_updated DESC
         LIMIT ?1",
    )?;
    let rows = st.query_map([limit], |r| {
        Ok(Session {
            id: r.get(0)?,
            title: r.get(1)?,
            directory: r.get(2)?,
            updated: r.get(3)?,
            messages: r.get(4)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

fn session_row(s: &Session) -> Value {
    json!({
        "id": s.id,
        "title": s.title,
        "cwd": s.directory,
        "updatedAt": s.updated,
        "messages": s.messages,
    })
}

/// `consoleOpencodeSessions`: the sessions OpenCode saved on this computer, newest first. Read-only.
pub fn sessions() -> Result<Value> {
    let Some(con) = open()? else { return Ok(json!({ "sessions": [] })) };
    if !has_sessions(&con)? {
        bail!("This OpenCode database has no sessions table: sessions are listed for OpenCode 2.");
    }
    let list = read_sessions(&con, LIMIT)?;
    Ok(json!({ "sessions": list.iter().map(session_row).collect::<Vec<_>>() }))
}

/// The session `id`, if OpenCode saved one.
fn session(con: &Connection, id: &str) -> Result<Option<Session>> {
    let found = con
        .query_row(
            "SELECT s.id, COALESCE(NULLIF(TRIM(s.title), ''), s.slug), s.directory, s.time_updated,
                    (SELECT COUNT(*) FROM session_message m
                      WHERE m.session_id = s.id AND m.type IN ('user', 'assistant'))
             FROM session_v2 s WHERE s.id = ?1",
            [id],
            |r| {
                Ok(Session {
                    id: r.get(0)?,
                    title: r.get(1)?,
                    directory: r.get(2)?,
                    updated: r.get(3)?,
                    messages: r.get(4)?,
                })
            },
        )
        .optional()?;
    Ok(found)
}

/// "OpenCode · <folder>": the bot an adopted session becomes.
fn bot_name(directory: &str) -> String {
    let folder = Path::new(directory).file_name().and_then(|n| n.to_str()).filter(|n| !n.is_empty());
    match folder {
        Some(folder) => format!("OpenCode · {folder}"),
        None => "OpenCode".to_owned(),
    }
}

/// `consoleAdoptSession`: makes the bot that continues OpenCode's session `id` and opens that session in it. A
/// session already bound to a bot opens that bot instead of making a second one.
pub fn adopt(hub: &Arc<Hub>, id: &str) -> Result<Value> {
    if let Some(existing) = hub.store.bot_by_session(id)? {
        return Ok(json!({ "botId": existing.config.id, "existing": true }));
    }
    let Some(con) = open()? else { bail!("OpenCode's database wasn't found on this computer") };
    if !has_sessions(&con)? {
        bail!("This OpenCode database has no sessions table: adopting works with OpenCode 2.");
    }
    let found = session(&con, id)?.ok_or_else(|| anyhow!("no OpenCode session {id}"))?;
    if !Path::new(&found.directory).is_absolute() || !Path::new(&found.directory).is_dir() {
        bail!("the session's folder doesn't exist: {}", found.directory);
    }
    // A session is continued where it was: its folder is the session's, not the bot's own, so the agent opens the
    // session in place. It starts local to this computer until the user offers it to the network or cloud assistants.
    let cfg: BotConfig = serde_json::from_value(json!({
        "id": "",
        "name": bot_name(&found.directory),
        "description": format!("Continues the OpenCode session “{}” in its folder.", found.title),
        "backend": "opencode",
        "sessionCwd": found.directory,
        "connectors": [],
        "skills": [],
        "offeredToNetwork": false,
        "reachableByAssistants": false,
    }))
    .context("an adopted session's bot")?;
    let bot = hub.create_adopted_bot(cfg, id)?;
    let bot_id = bot["id"].as_str().ok_or_else(|| anyhow!("the new bot has no id"))?.to_owned();
    // Open the session now, so the first message only prompts the agent that already holds it.
    if let Err(error) = hub.send_cmd(&bot_id, Cmd::Warm) {
        tracing::warn!(bot = %bot_id, error = format!("{error:#}"), "couldn't ask the adopted bot to open its session");
    }
    Ok(json!({ "botId": bot_id, "existing": false }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn database() -> Connection {
        let con = Connection::open_in_memory().expect("in-memory database");
        con.execute_batch(
            "CREATE TABLE session_v2 (
                id TEXT PRIMARY KEY, parent_id TEXT, slug TEXT NOT NULL, directory TEXT NOT NULL,
                title TEXT, time_updated INTEGER NOT NULL, time_archived INTEGER);
             CREATE TABLE session_message (session_id TEXT NOT NULL, type TEXT NOT NULL, seq INTEGER NOT NULL);",
        )
        .expect("schema");
        for (id, parent, slug, title, updated, archived) in [
            ("s-new", None, "new", Some("Work on the parser"), 3_000i64, None),
            ("s-old", None, "old", None, 1_000, None),
            ("s-archived", None, "archived", Some("Kept away"), 2_000, Some(1)),
            ("s-child", Some("s-new"), "child", Some("A subagent"), 2_500, None),
        ] {
            con.execute(
                "INSERT INTO session_v2(id, parent_id, slug, directory, title, time_updated, time_archived)
                 VALUES(?1, ?2, ?3, '/tmp/project', ?4, ?5, ?6)",
                rusqlite::params![id, parent, slug, title, updated, archived],
            )
            .expect("session");
        }
        for (session, kind) in [
            ("s-new", "user"),
            ("s-new", "assistant"),
            ("s-new", "system"),
            ("s-old", "assistant"),
            ("s-archived", "user"),
            ("s-child", "user"),
        ] {
            con.execute(
                "INSERT INTO session_message(session_id, type, seq) VALUES(?1, ?2, 0)",
                rusqlite::params![session, kind],
            )
            .expect("message");
        }
        con
    }

    #[test]
    fn the_picker_lists_top_level_sessions_newest_first_with_their_messages() {
        let con = database();
        let list = read_sessions(&con, 10).expect("sessions");
        let rows: Vec<(String, String, i64)> =
            list.iter().map(|s| (s.id.clone(), s.title.clone(), s.messages)).collect();
        assert_eq!(
            rows,
            vec![
                ("s-new".into(), "Work on the parser".into(), 2),
                ("s-old".into(), "old".into(), 1),
            ],
            "a child session and an archived one stay out, and system messages aren't messages"
        );
    }

    #[test]
    fn an_adopted_session_names_its_bot_after_its_folder() {
        assert_eq!(bot_name("/home/user/projects/kalc"), "OpenCode · kalc");
        assert_eq!(bot_name("/"), "OpenCode");
    }
}
