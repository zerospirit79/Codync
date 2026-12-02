import { useEffect, useState } from 'react'
import { Button, ChoicePicker } from '../../components/Controls'
import { HStack, Spacer, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { analytics } from '../../store/analytics'
import { useTr } from '../../lib/use-language'
import { ago, consoleCall } from './api'
import { Badge, ConsoleEmpty, ConsoleError, ConsoleLoading, statusLabel, statusTone } from './parts'
import type { PiLog, PiTask, PiWatch } from './types'
import { usePoll } from './use-poll'

/** pi-watch in the window: task folders, session feed, phases and start/continue/stop. */
export function PiPane() {
  const tr = useTr()
  const { data, error, reload } = usePoll(() => consoleCall<PiWatch>('consolePiWatch', {}, 20_000), 5000)
  const [selected, setSelected] = useState<string | null>(null)
  const [log, setLog] = useState<PiLog | null>(null)
  const [logError, setLogError] = useState<string | null>(null)
  const [phase, setPhase] = useState('')
  const [message, setMessage] = useState('')
  const [busy, setBusy] = useState<string | null>(null)
  const [failure, setFailure] = useState<string | null>(null)
  const [tick, setTick] = useState(0)

  const tasks = data?.tasks ?? []
  const task: PiTask | undefined = tasks.find((t) => t.path === selected) ?? tasks[0]

  useEffect(() => {
    if (!task) {
      setSelected(null)
      setLog(null)
      return
    }
    if (task.path !== selected) setSelected(task.path)
    if (!task.phases.includes(phase)) setPhase(task.phases[0] ?? '')
  }, [phase, selected, task])

  useEffect(() => {
    if (!task) return
    let live = true
    setLogError(null)
    consoleCall<PiLog>('consolePiLog', { task: task.path, session: task.latestSessionId, limit: 120 }, 20_000).then(
      (value) => { if (live) setLog(value) },
      (reason: unknown) => { if (live) setLogError(reason instanceof Error ? reason.message : String(reason)) },
    )
    return () => { live = false }
  }, [task?.path, task?.latestSessionId, tick])

  if (!data) return <ConsoleLoading label="Reading pi task folders…" />

  const refresh = () => {
    reload()
    setTick((n) => n + 1)
  }
  const act = async (action: string) => {
    if (!task) return
    setBusy(action)
    setFailure(null)
    analytics.track({ event: 'agent_console_action', action: action === 'start' ? 'pi_started' : action === 'stop' ? 'pi_stopped' : 'pi_continued' })
    try {
      await consoleCall('consolePiAction', {
        task: task.path,
        action,
        phase: action === 'start' ? `${phase}.md` : undefined,
        session: action === 'continue' ? task.latestSessionId : undefined,
        message: action === 'continue' ? message : undefined,
      }, 60_000)
      if (action === 'continue') setMessage('')
      refresh()
    } catch (reason) {
      setFailure(reason instanceof Error ? reason.message : String(reason))
    } finally {
      setBusy(null)
    }
  }

  if (tasks.length === 0) {
    return <ConsoleEmpty icon="terminal" title={tr('No pi tasks found')} message={data.roots.length ? `Looked in ${data.roots.join(', ')}. A task folder has PROGRESS.md, phase*.md or pi sessions.` : 'No ~/compat or ~/poligon folder on this computer.'} />
  }

  return (
    <VStack align="stretch" gap={0} className="console-pane pi-pane">
      <div className="console-toolbar">
        <Text size="caption" tone="secondary">{tasks.length} {tr('task folders in')} {data.roots.join(', ') || tr('no roots')}</Text>
        <Spacer />
        <Button kind="secondary" onClick={refresh}>Refresh</Button>
      </div>
      <ConsoleError error={error ?? failure} />
      <div className="pi-split">
        <div className="pi-list">
          {tasks.map((t) => (
            <button key={t.path} className={`pi-task ${t.path === task?.path ? 'selected' : ''}`} onClick={() => setSelected(t.path)}>
              <span className={`pi-dot ${t.status}`} aria-hidden />
              <span className="grow">
                <span className="pi-task-name">{t.name}</span>
                <span className="pi-task-meta">{t.current ? `phase ${t.current}` : statusLabel(t.status)} · {ago(t.latestSessionAt ?? t.mtime)}</span>
              </span>
              {t.pids.length ? <Badge tone="green">pi</Badge> : t.errors ? <Badge tone="orange">{t.errors}</Badge> : null}
            </button>
          ))}
        </div>
        <div className="pi-detail">
          {task ? (
            <>
              <HStack gap={8} align="center">
                <Text as="h3" size="title3" weight="semibold" truncate>{task.name}</Text>
                <Badge tone={statusTone(task.status)}>{tr(statusLabel(task.status))}</Badge>
                {task.pids.length ? <span className="console-mono">pid {task.pids.join(', ')}</span> : null}
                <Spacer />
                <Button kind="secondary" onClick={() => void consoleCall('consoleOpenTerminal', { cwd: task.path, title: task.name })}>Terminal</Button>
                {task.pids.length ? <Button kind="secondary" disabled={busy !== null} onClick={() => void act('stop')}>Stop pi</Button> : null}
              </HStack>
              <Text as="div" size="caption" tone="secondary" className="console-mono truncate">{task.path}</Text>
              <div className="pi-stats">
                <span>{task.sessions} sessions</span>
                <span>{task.errors} tool errors</span>
                <span>{task.exit == null ? 'no exit code' : `last exit ${task.exit}`}</span>
                <span>{task.accepted.length} phases accepted</span>
              </div>
              <div className="pi-actions">
                <ChoicePicker
                  selection={phase}
                  options={task.phases.map((p) => ({ id: p, label: p }))}
                  onChange={setPhase}
                  fits
                />
                <Button disabled={busy !== null || !phase} onClick={() => void act('start')}>{busy === 'start' ? 'Starting…' : 'Start phase'}</Button>
                <input className="console-input grow" value={message} onChange={(e) => setMessage(e.target.value)} placeholder={tr('Message to continue the session')} aria-label="Message to continue the session" />
                <Button kind="secondary" disabled={busy !== null || !message || !task.latestSessionId} onClick={() => void act('continue')}>Continue</Button>
              </div>
              <div className="pi-columns">
                <div className="pi-feed">
                  <div className="console-section-title">{tr('Session feed')} {log ? <span>#{log.total}</span> : null}</div>
                  <ConsoleError error={logError} />
                  {log?.events.map((e) => (
                    <div className={`pi-event ${e.kind}`} key={`${log.session}-${e.n}-${e.kind}-${e.text.slice(0, 12)}`}>
                      <span className="console-mono pi-event-n">#{e.n}</span>
                      <div>
                        <span className="pi-event-kind">{e.kind === 'result' ? (e.error ? 'error' : 'result') : e.kind}{e.name ? ` · ${e.name}` : ''}</span>
                        <div className="console-mono pi-event-text">{e.text}</div>
                      </div>
                    </div>
                  ))}
                  {log && log.events.length === 0 ? <Text size="caption" tone="secondary">The session has no readable events yet.</Text> : null}
                </div>
                <div className="pi-progress">
                  <div className="console-section-title">{tr('PROGRESS.md')}</div>
                  <pre className="console-pre">{task.progress || 'No PROGRESS.md in this task.'}</pre>
                </div>
              </div>
            </>
          ) : null}
        </div>
      </div>
    </VStack>
  )
}
