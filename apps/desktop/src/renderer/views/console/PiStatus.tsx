import { useTr } from '../../lib/use-language'
import { fmtDuration, fmtSpan, phaseStats } from './pi-watch'
import type { PiTask } from './types'

/** The "now" block of pi-watch: phases and the bar, what pi is doing, and the session counters. */
export function PiStatus({ task, now }: { task: PiTask; now: number }) {
  const tr = useTr()
  const live = task.pids.length > 0
  const stats = phaseStats(task, now, live)
  const summary = task.summary
  const last = summary?.last
  const loop = summary?.loop
  const running = live && summary?.startedAt ? now - summary.startedAt : 0
  return (
    <div className="pi-watch">
      {stats.total > 0 ? (
        <div className="pi-phases">
          <div className="pi-phases-head">
            <span className="pi-label">{tr('Phases')} <b>{stats.done}/{stats.total}</b></span>
            <div className="pi-phase-track" role="progressbar" aria-valuemin={0} aria-valuemax={stats.total} aria-valuenow={stats.done}>
              <div className="pi-phase-fill" style={{ width: `${(stats.done / stats.total) * 100}%` }} />
            </div>
            <span className="pi-muted">{stats.left} {tr('left')}</span>
            {stats.current ? <span className="pi-label">{tr('current')} <b>{stats.current}</b></span> : null}
            {stats.elapsed ? <span className="pi-muted">{tr(live ? 'elapsed' : 'took')} {fmtDuration(stats.elapsed)}</span> : null}
            {live && stats.eta ? <span className="pi-muted">~{fmtDuration(stats.eta)} {tr('to the end')}</span> : null}
          </div>
          <div className="pi-chips">
            {task.phases.map((phase) => {
              const state = task.accepted.includes(phase) ? 'done' : phase === stats.current ? 'current' : 'todo'
              return (
                <span key={phase} className={`pi-chip ${state}`}>
                  {phase}{state === 'done' ? ' ✓' : state === 'current' ? ' ●' : ''}
                </span>
              )
            })}
          </div>
        </div>
      ) : null}
      <div className="pi-state">
        <span className={`pi-state-dot ${live ? 'live' : ''}`} aria-hidden />
        <span>{tr(live ? 'pi is running' : 'pi is not running')}</span>
        {running ? <span className="console-mono pi-strong">{fmtSpan(running)}</span> : null}
        {running && summary?.startedTs ? <span className="pi-muted">{tr('since')} {summary.startedTs}</span> : null}
        {!live && last?.ts ? <span className="pi-muted">{tr('last event')} {last.ts}</span> : null}
        {!live && !last?.ts ? <span className="pi-muted">{tr('pi has not run in this session')}</span> : null}
      </div>
      {live && last ? (
        <div className="pi-doing">
          {last.kind === 'call' ? (
            <>
              <span className="pi-muted">{tr('running now')}</span>
              <span className="console-mono pi-strong">{last.name ? `${last.name} ` : ''}{clip(last.text)}</span>
              {last.time ? <span className="console-mono">{fmtSpan(now - last.time)}</span> : null}
            </>
          ) : (
            <>
              <span className="pi-muted">{tr('thinking')}</span>
              <span className="console-mono">#{last.n} ({last.kind})</span>
              {last.time ? <span className="console-mono">{fmtSpan(now - last.time)}</span> : null}
            </>
          )}
        </div>
      ) : null}
      <div className="pi-counters">
        <span>{tr('calls')} <b>{summary?.calls ?? 0}</b></span>
        <span>{tr('errors')} <b className={summary?.errors ? 'pi-bad' : ''}>{summary?.errors ?? 0}</b></span>
        <span>{tr('tokens')} <b>{tokensLabel(summary?.tokens ?? 0)}</b></span>
        {summary?.stop ? <span className="pi-muted">stop={summary.stop}</span> : null}
      </div>
      {loop ? (
        <div className="pi-loop" role="status">
          {tr(loop.kind === 'waiting' ? 'A waiting call repeats — pi may be stuck.' : 'One call repeats — pi may be stuck.')}
          <span className="console-mono"> ×{loop.count} · #{loop.n}</span>
        </div>
      ) : null}
    </div>
  )
}

function clip(text: string): string {
  return text.length > 110 ? `${text.slice(0, 110)}…` : text
}

/** pi-watch's "токенов 45k": thousands while the session is long, the number itself while short. */
function tokensLabel(tokens: number): string {
  return tokens >= 1000 ? `${Math.round(tokens / 1000)}k` : String(tokens)
}
