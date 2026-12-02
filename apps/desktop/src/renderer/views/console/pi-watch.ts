import type { PiTask } from './types'

/** What pi-watch shows above the feed: the phases accepted, where pi is, how long and how much left. */
export interface PhaseStats {
  total: number
  done: number
  left: number
  current: string
  /** Seconds the current phase has been running (or took, for a task that stopped). */
  elapsed: number
  /** Seconds to the end at the pace of the accepted phases, or 0 when there is no pace yet. */
  eta: number
}

/**
 * Phase progress the way `pi-watch` computes it: accepted phases come from PROGRESS.md, and a
 * phase lasts from its start in `.pi_runs` to the next start. A task that is not running ends
 * its last phase at its last activity instead of "now", so a finished task shows what it took
 * rather than a timer that keeps counting.
 */
export function phaseStats(task: PiTask, now: number, live: boolean): PhaseStats {
  const starts = task.phaseStarts ?? []
  const end = live ? now : Math.max(task.latestSessionAt ?? 0, task.mtime)
  const durations = new Map<string, number>()
  for (let i = 0; i < starts.length; i++) {
    const until = i + 1 < starts.length ? starts[i + 1].at : Math.max(end, starts[i].at)
    durations.set(starts[i].phase, Math.max(0, until - starts[i].at))
  }
  const accepted = new Set(task.accepted)
  const done = task.phases.filter((phase) => accepted.has(phase)).length
  const past = [...accepted].map((phase) => durations.get(phase)).filter((seconds): seconds is number => seconds !== undefined)
  const pace = past.length ? past.reduce((sum, seconds) => sum + seconds, 0) / past.length : 0
  return {
    total: task.phases.length,
    done,
    left: task.phases.length - done,
    current: task.current,
    elapsed: task.current ? durations.get(task.current) ?? 0 : 0,
    eta: pace * (task.phases.length - done),
  }
}

/** "12s", "5m", "1h03m": a span the way pi-watch writes it. */
export function fmtDuration(seconds: number): string {
  const whole = Math.max(0, Math.round(seconds))
  if (whole < 60) return `${whole}s`
  if (whole < 3600) return `${Math.floor(whole / 60)}m`
  return `${Math.floor(whole / 3600)}h${String(Math.floor(whole / 60) % 60).padStart(2, '0')}m`
}

/** "3:12" / "1:03:12": the running timer pi-watch keeps in its status bar. */
export function fmtSpan(seconds: number): string {
  const whole = Math.max(0, Math.round(seconds))
  const hours = Math.floor(whole / 3600)
  const minutes = Math.floor(whole / 60) % 60
  const rest = whole % 60
  return hours ? `${hours}:${String(minutes).padStart(2, '0')}:${String(rest).padStart(2, '0')}` : `${minutes}:${String(rest).padStart(2, '0')}`
}

/** "10:14:32" in the reader's own time zone, as pi-watch prints event times. */
export function clockOf(epoch: number): string {
  return new Date(epoch * 1000).toLocaleTimeString(undefined, { hour: '2-digit', minute: '2-digit', second: '2-digit' })
}

/** Where a session sits in the task's session list, 1-based; 0 when it isn't there. */
export function sessionPosition(task: PiTask, id: string | null | undefined): number {
  const index = (task.sessionList ?? []).findIndex((session) => session.id === id)
  return index < 0 ? 0 : index + 1
}
