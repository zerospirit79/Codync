/** What the host's agent-console methods answer (host/src/api/console.rs). */

export interface RunningAgent {
  pid: number
  cwd?: string | null
  command?: string
  started?: number | null
}

export interface ConsoleAgent {
  id: string
  name: string
  installed?: boolean
  available?: boolean
  path?: string | null
  command?: string
  description?: string
  registry?: string | null
  curated?: boolean
  extra?: boolean
  running?: RunningAgent[]
  runningCount?: number
}

export interface ConsoleTool {
  name: string
  path: string
}

export interface ConsoleAgents {
  agents: ConsoleAgent[]
  tools: ConsoleTool[]
  home?: string
}

export type ProcessKind = 'agent' | 'terminal' | 'codync' | 'other'

export interface ConsoleProcess {
  pid: number
  ppid: number
  comm: string
  command: string
  cwd?: string | null
  tty?: string | null
  started?: number | null
  kind: ProcessKind
  root: number
}

export interface ConsoleProcesses {
  supported: boolean
  processes: ConsoleProcess[]
  error?: string
}

/** A session OpenCode saved on this computer, for `consoleOpencodeSessions`. */
export interface ConsoleOpencodeSession {
  id: string
  title: string
  cwd: string
  /** Milliseconds since the epoch, as OpenCode stores it. */
  updatedAt: number
  messages: number
}

export interface ConsoleOpencodeSessions {
  sessions: ConsoleOpencodeSession[]
}

/** What `consoleAdoptSession` made: the bot continuing that session, or the one already bound to it. */
export interface ConsoleAdoptedSession {
  botId: string
  existing: boolean
}

export interface PiLast {
  n?: number
  kind: string
  name?: string
  text: string
  at?: string
  ts?: string
  time?: number | null
  rc?: number | null
  error?: boolean
}

export interface PiLoop {
  kind: 'waiting' | 'repeat'
  count: number
  n: number
  text: string
}

export interface PiSummary {
  messages: number
  calls?: number
  errors: number
  tokens: number
  stop?: string | null
  startedAt?: number | null
  startedTs?: string | null
  last?: PiLast | null
  loop?: PiLoop | null
  finished?: boolean
}

/** One launch of a phase, from `.pi_runs`: when it started and which phase it was. */
export interface PiPhaseStart {
  at: number
  phase: string
}

export interface PiSessionRef {
  id: string
  at?: number | null
}

export interface PiTask {
  name: string
  path: string
  status: 'running' | 'failed' | 'attention' | 'done' | 'idle'
  pids: number[]
  exit?: number | null
  errors: number
  sessions: number
  sessionList?: PiSessionRef[]
  latestSession?: string | null
  latestSessionId?: string | null
  latestSessionAt?: number | null
  phases: string[]
  accepted: string[]
  current: string
  phaseStarts?: PiPhaseStart[]
  progress: string
  summary?: PiSummary | null
  mtime: number
}

export interface PiWatch {
  roots: string[]
  tasks: PiTask[]
}

/** What `consolePiAdopt` made: the bot continuing that task, or the one already bound to it. */
export interface ConsolePiAdopted {
  botId: string
  existing: boolean
}

export interface PiEvent {
  n: number
  at?: string
  ts?: string
  time?: number | null
  kind: string
  name?: string
  text: string
  error?: boolean
  rc?: number | null
}

export interface PiLog {
  session: string
  path: string
  events: PiEvent[]
  total: number
}

export interface ConsoleLaunch {
  id: string
  name: string
  command: string
  cwd: string
  title: string
  addedAt: number
  lastSeen?: number
}

export interface ConsoleAutostart {
  installed: boolean
  enabled: boolean
  active: boolean
  unit: string
  launches: ConsoleLaunch[]
  error?: string
}
