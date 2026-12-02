//! What runs on this computer: the agent CLIs, their TUI sessions, terminals and everything
//! else the user started, read from `/proc` without asking any of them.

use anyhow::{Result, bail};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;

/// Command names that are a coding agent (the same names the ACP catalog looks for, plus the
/// tools this machine has outside it).
const AGENT_BINS: &[&str] = &[
    "opencode", "opencode-pty", "codex", "kimi", "kimi-code", "pi", "maki", "claude", "gemini",
    "qwen", "cursor-agent", "grok", "omp", "copilot", "droid", "amp", "kilo", "cline", "auggie",
    "vibe", "dsh", "kiro-cli", "devin", "qodercli", "codebuddy", "cbc", "mcode", "junie", "agy",
    "cortex", "pool", "aider", "goose", "crush",
];

const TERMINAL_BINS: &[&str] =
    &["ptyxis", "kgx", "gnome-terminal", "gnome-terminal-", "konsole", "xterm", "alacritty", "kitty", "foot", "wezterm", "tilix"];

const CODYNC_BINS: &[&str] = &["codync-host", "codync", "codync-screen", "cua-driver"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Agent,
    Terminal,
    Codync,
    Other,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Self::Agent => "agent",
            Self::Terminal => "terminal",
            Self::Codync => "codync",
            Self::Other => "other",
        }
    }

    fn rank(self) -> u8 {
        match self {
            Self::Agent => 0,
            Self::Terminal => 1,
            Self::Codync => 2,
            Self::Other => 3,
        }
    }
}

/// One process line the console shows.
struct Proc {
    pid: u32,
    ppid: u32,
    comm: String,
    command: String,
    cwd: Option<String>,
    tty: Option<String>,
    started: Option<i64>,
    kind: Kind,
    /// The nearest ancestor that is an agent or terminal (itself included).
    root: u32,
}

/// Every process of this user, the ones the console watches first.
pub fn list() -> Value {
    #[cfg(target_os = "linux")]
    {
        match scan() {
            Ok(mut procs) => {
                procs.sort_by_key(|p| (p.kind.rank(), p.pid));
                let rows: Vec<Value> = procs.iter().map(row).collect();
                json!({ "supported": true, "processes": rows })
            }
            Err(error) => json!({ "supported": true, "processes": [], "error": format!("{error:#}") }),
        }
    }
    #[cfg(target_os = "macos")]
    {
        list_macos()
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        json!({
            "supported": false,
            "processes": [],
            "error": "The process view reads the operating system's process list, so it works on Linux and macOS for now."
        })
    }
}

fn row(p: &Proc) -> Value {
    json!({
        "pid": p.pid,
        "ppid": p.ppid,
        "comm": p.comm,
        "command": p.command,
        "cwd": p.cwd,
        "tty": p.tty,
        "started": p.started,
        "kind": p.kind.name(),
        "root": p.root,
    })
}

#[cfg(target_os = "linux")]
fn scan() -> Result<Vec<Proc>> {
    let uid = std::fs::metadata("/proc/self")?.uid();
    let boot = boot_time().unwrap_or_default();
    let ticks = clock_ticks();
    let mut raw: Vec<Proc> = Vec::new();
    for entry in std::fs::read_dir("/proc")? {
        let Ok(entry) = entry else { continue };
        let Some(pid) = entry.file_name().to_str().and_then(|n| n.parse::<u32>().ok()) else { continue };
        if pid == std::process::id() || pid <= 1 {
            continue;
        }
        let dir = entry.path();
        let Ok(meta) = std::fs::metadata(&dir) else { continue };
        if meta.uid() != uid {
            continue;
        }
        let Ok(stat) = std::fs::read_to_string(dir.join("stat")) else { continue };
        let Some((comm, rest)) = stat_comm(&stat) else { continue };
        let fields: Vec<&str> = rest.split_whitespace().collect();
        let ppid = fields.get(1).and_then(|v| v.parse().ok()).unwrap_or(0);
        let start_ticks = fields.get(19).and_then(|v| v.parse::<i64>().ok());
        let started = start_ticks.map(|t| boot + t / ticks);
        let command = command_line(&dir);
        let base = base_name(command.split_whitespace().next().unwrap_or(&comm));
        let kind = classify(&base, &command);
        raw.push(Proc {
            pid,
            ppid,
            comm,
            command,
            cwd: std::fs::read_link(dir.join("cwd")).ok().map(|p| p.display().to_string()),
            tty: std::fs::read_link(dir.join("fd/0")).ok().and_then(|p| p.to_str().map(str::to_owned)).filter(|p| p.starts_with("/dev/pts") || p.starts_with("/dev/tty")),
            started,
            kind,
            root: pid,
        });
    }
    let parents: HashMap<u32, u32> = raw.iter().map(|p| (p.pid, p.ppid)).collect();
    let kinds: HashMap<u32, Kind> = raw.iter().map(|p| (p.pid, p.kind)).collect();
    for p in &mut raw {
        p.root = ancestor(p.pid, &parents, &kinds).unwrap_or(p.pid);
    }
    Ok(raw)
}

/// The nearest agent or terminal at or above `pid`.
#[cfg(target_os = "linux")]
fn ancestor(pid: u32, parents: &HashMap<u32, u32>, kinds: &HashMap<u32, Kind>) -> Option<u32> {
    let mut at = pid;
    for _ in 0..16 {
        if matches!(kinds.get(&at), Some(Kind::Agent | Kind::Terminal)) {
            return Some(at);
        }
        match parents.get(&at) {
            Some(&next) if next > 1 && next != at => at = next,
            _ => return None,
        }
    }
    None
}

fn stat_comm(stat: &str) -> Option<(String, &str)> {
    let open = stat.find('(')?;
    let close = stat.rfind(')')?;
    Some((stat[open + 1..close].to_owned(), stat.get(close + 1..)?.trim_start()))
}

fn command_line(dir: &Path) -> String {
    let Ok(bytes) = std::fs::read(dir.join("cmdline")) else { return String::new() };
    let text = String::from_utf8_lossy(&bytes);
    text.split('\0').filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ")
}

fn base_name(path: &str) -> String {
    Path::new(path).file_name().and_then(|n| n.to_str()).unwrap_or(path).to_owned()
}

fn classify(base: &str, command: &str) -> Kind {
    if TERMINAL_BINS.contains(&base) || command.contains("gnome-terminal") {
        Kind::Terminal
    } else if CODYNC_BINS.contains(&base) {
        Kind::Codync
    } else if AGENT_BINS.contains(&base) {
        Kind::Agent
    } else {
        Kind::Other
    }
}

#[cfg(target_os = "linux")]
fn boot_time() -> Option<i64> {
    let stat = std::fs::read_to_string("/proc/stat").ok()?;
    stat.lines().find_map(|line| line.strip_prefix("btime ")).and_then(|v| v.trim().parse().ok())
}

#[cfg(target_os = "linux")]
fn clock_ticks() -> i64 {
    // SAFETY: sysconf has no preconditions; a failure means the conventional 100 Hz.
    let value = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
    if value > 0 { value as i64 } else { 100 }
}

/// Stops a process the console is allowed to stop: this user's own, and never this host.
pub fn stop(pid: u32) -> Result<Value> {
    #[cfg(unix)]
    {
        if pid <= 1 || pid == std::process::id() {
            bail!("That process can't be stopped from here.");
        }
        #[cfg(target_os = "linux")]
        {
            let Some(owner) = std::fs::metadata(format!("/proc/{pid}")).ok().map(|m| m.uid()) else {
                bail!("Process {pid} is already gone.");
            };
            let uid = std::fs::metadata("/proc/self")?.uid();
            if owner != uid {
                bail!("Process {pid} belongs to another user.");
            }
        }
        // SAFETY: the pid was checked above; a signal never makes this process invalid.
        if unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) } != 0 {
            bail!("Couldn't signal process {pid}.");
        }
        let deadline = Instant::now() + Duration::from_secs(3);
        while Instant::now() < deadline {
            if !Path::new(&format!("/proc/{pid}")).exists() {
                return Ok(json!({ "pid": pid, "stopped": true }));
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        // SAFETY: as above; the process is this user's and still running.
        unsafe { libc::kill(pid as libc::pid_t, libc::SIGKILL) };
        Ok(json!({ "pid": pid, "stopped": true, "forced": true }))
    }
    #[cfg(not(unix))]
    {
        let _ = pid;
        bail!("Stopping a process works on Linux and macOS for now.")
    }
}

/// Opens the user's terminal in `cwd`, running `command` (else a login shell).
pub fn open_terminal(cwd: &str, command: Option<&str>, title: Option<&str>) -> Result<Value> {
    let dir = Path::new(cwd);
    if !dir.is_dir() {
        bail!("{cwd} is not a folder on this computer.");
    }
    let title = title.unwrap_or("Codync");
    let shell = command.unwrap_or("exec bash -l");
    let candidates: [(&str, Vec<&str>); 3] = [
        ("ptyxis", vec!["--new-window", "--working-directory", cwd, "--title", title, "--", "bash", "-lc", shell]),
        ("kgx", vec!["--working-directory", cwd, "--title", title, "--", "bash", "-lc", shell]),
        ("xterm", vec!["-T", title, "-e", "bash", "-lc", shell]),
    ];
    let mut last = String::new();
    for (bin, args) in candidates {
        let Some(path) = codync_agent::backends::which(bin) else { continue };
        let mut cmd = Command::new(path);
        cmd.args(&args).current_dir(dir).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        #[cfg(unix)]
        graphical_env(&mut cmd);
        match cmd.spawn() {
            Ok(child) => return Ok(json!({ "terminal": bin, "pid": child.id() })),
            Err(error) => last = format!("{bin}: {error}"),
        }
    }
    bail!("No terminal emulator could be started ({last}).")
}

/// A host started by systemd has no session variables; the terminal needs the session bus and
/// the Wayland or X display of the logged-in desktop.
#[cfg(unix)]
fn graphical_env(cmd: &mut Command) {
    let uid = {
        // SAFETY: getuid has no preconditions.
        unsafe { libc::getuid() }
    };
    let runtime = format!("/run/user/{uid}");
    let set = |cmd: &mut Command, key: &str, value: String| {
        if std::env::var_os(key).is_none() {
            cmd.env(key, value);
        }
    };
    set(cmd, "XDG_RUNTIME_DIR", runtime.clone());
    if std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_none() {
        set(cmd, "DBUS_SESSION_BUS_ADDRESS", format!("unix:path={runtime}/bus"));
    }
    if std::env::var_os("WAYLAND_DISPLAY").is_none() && std::env::var_os("DISPLAY").is_none() {
        if Path::new(&format!("{runtime}/wayland-0")).exists() {
            set(cmd, "WAYLAND_DISPLAY", "wayland-0".into());
        } else {
            set(cmd, "DISPLAY", ":0".into());
        }
    }
    if std::env::var_os("XDG_CURRENT_DESKTOP").is_none() {
        set(cmd, "XDG_CURRENT_DESKTOP", "GNOME".into());
    }
}

/// macOS: the same idea through `ps`, so the console isn't empty on a Mac check.
#[cfg(target_os = "macos")]
pub fn list_macos() -> Value {
    let output = Command::new("ps").args(["-axo", "pid=,ppid=,comm=,args="]).output();
    match output {
        Ok(out) => {
            let text = String::from_utf8_lossy(&out.stdout);
            let processes: Vec<Value> = text
                .lines()
                .filter_map(|line| {
                    let mut parts = line.trim().splitn(4, char::is_whitespace).filter(|s| !s.is_empty());
                    let pid: u32 = parts.next()?.parse().ok()?;
                    let ppid: u32 = parts.next()?.parse().ok()?;
                    let comm = parts.next()?.to_owned();
                    let command = parts.next().unwrap_or("").to_owned();
                    let kind = classify(&comm, &command);
                    Some(json!({ "pid": pid, "ppid": ppid, "comm": comm, "command": command, "kind": kind.name(), "root": pid }))
                })
                .collect();
            json!({ "supported": true, "processes": processes })
        }
        Err(error) => json!({ "supported": false, "processes": [], "error": format!("ps: {error}") }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_name_is_read_from_the_last_component() {
        assert_eq!(base_name("/usr/bin/opencode"), "opencode");
        assert_eq!(base_name("codex"), "codex");
    }

    #[test]
    fn known_tools_are_told_apart() {
        assert!(matches!(classify("opencode", "opencode"), Kind::Agent));
        assert!(matches!(classify("ptyxis", "ptyxis --new-window"), Kind::Terminal));
        assert!(matches!(classify("codync-host", "codync-host serve"), Kind::Codync));
        assert!(matches!(classify("bash", "bash -l"), Kind::Other));
    }

    #[test]
    fn stat_parsing_keeps_a_command_with_spaces() {
        let stat = "123 (pi worker) S 1 123 123 0 -1 4194560 1 0 0 0 0 0 0 0 20 0 1 0 999 0 0";
        let (comm, rest) = stat_comm(stat).unwrap();
        assert_eq!(comm, "pi worker");
        assert_eq!(rest.split_whitespace().next(), Some("S"));
    }
}
