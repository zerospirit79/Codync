# Agent console

The agent console is a prototype screen in the desktop app for working with the coding agents
on one computer: the installed CLIs, every process they left running, the pi task sessions, and
a systemd --user switch that starts remembered agents again at sign-in.

It is local-only: the host refuses every `console*` method to phones, because they read the
computer's process table and start terminals on it.

## What it shows

- **Agents** — the ACP catalog Codync already keeps (`hello.backends`: installed CLI first,
  then what can be installed), plus CLIs outside the catalog (`maki`, `aider`, `goose`), each
  with its path and running instances. Installed `pi` helper scripts (`pi-watch`, `pi-check`,
  `pi-log`, `pi-wait`, `pi-start`, `pi-stop`, `pi-archive`) open in a terminal from here.
- **Processes** — every process of the signed-in user, read from `/proc` on Linux: pid, parent,
  command, folder, start time, terminal and a kind (`agent`, `terminal`, `codync`, `other`).
  "Agents & terminals" keeps the agent CLIs and their descendants; "Everything" is the whole
  session. A row opens a terminal in its folder or asks it to stop (SIGTERM, then SIGKILL).
- **pi tasks** — the same task folders `pi-watch` watches (`~/compat`, `~/poligon`, or
  `CODYNC_PI_ROOTS`), read from what the scripts themselves read: `PROGRESS.md`, `phase*.md`,
  `.pi_runs`, `*.out` and `~/.pi/agent/sessions`. For the selected task it shows the phase bar
  pi-watch draws (accepted phases from `PROGRESS.md`, the current one from `.pi_runs`), how long
  the current phase has been running, the estimate to the end at the pace of the accepted phases,
  whether pi is running and since when, what it is running or thinking about now, and the session's
  calls, errors and tokens. The feed pages through the task's sessions (`pi-log`'s events with
  their times and exit codes) and switches between brief and full output. Start, continue and stop
  call the user's own `pi-start` and `pi-stop`; the console never launches a model by itself.
  **Take as a bot** makes a Codync bot for the selected task: it works in the task folder, is named
  `pi · <task>`, and its first turn reads `PROGRESS.md`, `phase*.md` and the newest `*.out` (the
  last `PI-EXIT`), says where the task stands and goes on from there. It uses the `pi` backend when
  this computer can run it, `opencode` otherwise. A task already taken opens its bot instead of
  making a second; the button waits while `pi` is running in that folder, so two agents never write
  it at once.
- **Processes → Adopt** on an OpenCode row lists the sessions in OpenCode's own database
  (read-only) and turns one into a bot that continues it: the same agent session, in its own
  folder, opened by `session/load` before the first message. A session already bound to a bot opens
  that bot.
- **Restore** — the systemd --user unit `codync-agent-console.service`, the launches remembered
  in `$CODYNC_HOME/agent-console.json`, and a one-shot "Restore now".

## Host API

All in `host/src/api/console.rs`; the work is in `host/src/console/`.

| Method | Body | Answer |
| --- | --- | --- |
| `consoleAgents` | — | `{ home, agents, tools }` |
| `consoleProcesses` | — | `{ supported, processes }` |
| `consolePiWatch` | — | `{ roots, tasks }` |
| `consolePiLog` | `{ task, session?, limit? }` | `{ session, events, total }` |
| `consolePiAction` | `{ task, action, phase?, session?, message? }` | `{ output }` / `{ stopped }` |
| `consolePiAdopt` | `{ task }` | `{ botId, existing }` |
| `consoleOpencodeSessions` | — | `{ sessions }` (id, title, cwd, updatedAt, messages) |
| `consoleAdoptSession` | `{ session }` | `{ botId, existing }` |
| `consoleOpenTerminal` | `{ cwd, command?, title? }` | `{ terminal, pid }` |
| `consoleStartAgent` | `{ name, command, cwd, title?, restore? }` | `{ terminal, pid }` |
| `consoleStopProcess` | `{ pid }` | `{ pid, stopped, forced? }` |
| `consoleAutostart` | — | `{ installed, enabled, active, unit, launches }` |
| `consoleSetAutostart` | `{ enabled }` | the same status |
| `consoleRemoveLaunch` | `{ id }` | `{ launches }` |
| `consoleRestoreNow` | — | `{ started, alreadyRunning }` |
| `consoleState` | — | `{ state, file }` |

## Restore

`consoleStartAgent` with `restore: true` appends `{ name, command, cwd, title }` to
`$CODYNC_HOME/agent-console.json`. `consoleSetAutostart { enabled: true }` writes
`~/.config/systemd/user/codync-agent-console.service`:

```ini
[Unit]
Description=Codync agent console: restore the agents it launched
After=graphical-session.target

[Service]
Type=oneshot
ExecStart="/path/to/codync-host" console restore
Environment="CODYNC_HOME=/home/you/.codync"

[Install]
WantedBy=default.target
```

then runs `systemctl --user daemon-reload` and `systemctl --user enable`. `codync-host console
restore` waits up to 45 s for a Wayland or X display, skips agents already running in the same
folder, and opens the rest through `ptyxis`, `kgx` or `xterm`. The host itself already starts at
login through `codync-host.service`; this second unit only adds the agents the console launched.

`CODYNC_CONSOLE_UNIT_DIR` points the unit somewhere else (tests and sandboxes).

## Running the prototype beside a working host

From a linked worktree:

```sh
cd apps/desktop
npm ci
npm run dev -- --cdp
```

The sandbox gets its own host, `~/.codync-dev-<worktree>`, port 19300–19399 and app data, so the
working host on 19222 and `~/.codync` stay untouched. `CODYNC_DEBUG_OPEN=console` opens the
console at launch. Playwright attaches to the sandbox (`e2e/console.spec.ts`).

## Limits of the prototype

- Linux is where `/proc` gives the full picture; macOS uses `ps` with fewer columns, Windows
  answers `supported: false`.
- The pi panel reads state, it does not render pi-watch's TUI: the Poligon stands box is not in
  it, and the `[ ]` session keys become the ‹ › buttons.
- pi-watch keeps counting the last phase up to now; the panel ends a stopped task's last phase at
  its last session activity, so a finished task does not show a timer running for days.
- A terminal needs the desktop session bus and display. A host started by systemd has them only
  after the unit fills in `XDG_RUNTIME_DIR`, `DBUS_SESSION_BUS_ADDRESS` and the Wayland display.
- The console does not wrap a terminal in the app: it opens the user's terminal emulator. Embedding
  a PTY (as Codync does for agent setup) is the next step if the agents should stay in one window.
- pi's own TUI is intentionally not started by this console or by its tests. Starting a phase
  needs `pi-start` and an existing phase file.
- A bot taken from a pi task or an OpenCode session gets a fresh Codync chat: the earlier
  conversation stays where it was (the task folder's `PROGRESS.md`, OpenCode's session), and only
  what the agent says from now on appears in Codync.
- iOS, Android and the terminal UI do not show the console yet. This is a prototype branch; the
  shared client work is the step after the desktop review.
