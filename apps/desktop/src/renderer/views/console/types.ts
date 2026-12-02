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

export interface PiLast {
  kind: string
  name?: string
  text: string
  at?: string
}

export interface PiSummary {
  messages: number
  errors: number
  tokens: number
  stop?: string | null
  last?: PiLast | null
  finished?: boolean
}

export interface PiTask {
  name: string
  path: string
  status: 'running' | 'failed' | 'attention' | 'done' | 'idle'
  pids: number[]
  exit?: number | null
  errors: number
  sessions: number
  latestSession?: string | null
  latestSessionId?: string | null
  latestSessionAt?: number | null
  phases: string[]
  accepted: string[]
  current: string
  progress: string
  summary?: PiSummary | null
  mtime: number
}

export interface PiWatch {
  roots: string[]
  tasks: PiTask[]
}

export interface PiEvent {
  n: number
  at?: string
  kind: string
  name?: string
  text: string
  error?: boolean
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
