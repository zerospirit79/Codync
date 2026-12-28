import { useEffect, useState } from 'react'
import { Button } from '../../components/Controls'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { errorText } from '../../lib/error-text'
import { consoleCall } from './api'
import { ConsoleError } from './parts'
import type { PiEvent, PiLog, PiTask } from './types'

/** pi-watch's feed: the session's calls and results, pageable by session and brief or full. */
export function PiFeed({ task, session, onSession, brief, onBrief, tick }: {
  task: PiTask
  /** The chosen session, or null for the newest. */
  session: string | null
  onSession: (id: string) => void
  brief: boolean
  onBrief: () => void
  tick: number
}) {
  const tr = useTr()
  const sessions = task.sessionList ?? []
  const current = session ?? task.latestSessionId
  const index = sessions.findIndex((entry) => entry.id === current)
  const shown = index >= 0 ? sessions[index] : null
  const [log, setLog] = useState<PiLog | null>(null)
  const [error, setError] = useState<string | null>(null)

  useEffect(() => {
    if (!shown) {
      setLog(null)
      return
    }
    let live = true
    setError(null)
    consoleCall<PiLog>('consolePiLog', { task: task.path, session: shown.id, limit: 160 }, 20_000).then(
      (value) => { if (live) setLog(value) },
      (reason: unknown) => { if (live) setError(errorText(reason)) },
    )
    return () => { live = false }
  }, [task.path, shown?.id, tick])

  const step = (offset: number) => {
    const next = sessions[index + offset]
    if (next) onSession(next.id)
  }

  return (
    <div className="pi-feed">
      <div className="console-section-title pi-feed-head">
        <span>{tr('Session feed')} {log ? <span>#{log.total}</span> : null}</span>
        <span className="pi-session-nav">
          <button type="button" className="pi-nav" onClick={() => step(-1)} disabled={index <= 0} aria-label={tr('Previous session')}>‹</button>
          <span className="console-mono pi-session-label">
            {sessions.length ? `${index + 1}/${sessions.length}${shown ? ` (${shown.id.slice(0, 8)})` : ''}` : ''}
          </span>
          <button type="button" className="pi-nav" onClick={() => step(1)} disabled={index < 0 || index >= sessions.length - 1} aria-label={tr('Next session')}>›</button>
          <Button kind="secondary" disabled={!shown} onClick={onBrief}>{brief ? tr('Full output') : tr('Brief log')}</Button>
        </span>
      </div>
      <ConsoleError error={error} />
      {shown && log?.events.map((event) => {
        const bad = event.error === true || (event.rc != null && event.rc !== 0)
        const body = brief && event.kind === 'result' && !bad ? '' : event.text
        return (
          <div className={`pi-event ${event.kind}${bad ? ' bad' : ''}`} key={`${log.session}-${event.n}-${event.kind}-${event.ts ?? ''}-${event.text.slice(0, 12)}`}>
            <span className="console-mono pi-event-n">#{event.n}</span>
            <span className="console-mono pi-event-time">{event.ts}</span>
            <div className="pi-event-body">
              <span className="pi-event-kind">{kindOf(event)}</span>
              {body ? <div className="console-mono pi-event-text">{body}</div> : null}
            </div>
          </div>
        )
      })}
      {!shown ? <Text size="caption" tone="secondary">{tr('This task has no pi sessions yet.')}</Text> : null}
      {shown && log && log.events.length === 0 ? <Text size="caption" tone="secondary">{tr('This session has no events yet.')}</Text> : null}
    </div>
  )
}

function kindOf(event: PiEvent): string {
  switch (event.kind) {
    case 'call': return event.name ? `CALL ${event.name}` : 'CALL'
    case 'result': return event.error ? 'RESULT ERROR' : event.rc != null ? `RESULT rc=${event.rc}` : 'RESULT ok'
    case 'user': return 'USER'
    default: return 'PI'
  }
}
