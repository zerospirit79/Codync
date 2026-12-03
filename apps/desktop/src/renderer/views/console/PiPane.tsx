import { useEffect, useState } from 'react'
import { Button, ChoicePicker } from '../../components/Controls'
import { HStack, Spacer, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { analytics } from '../../store/analytics'
import { useTr } from '../../lib/use-language'
import { errorText } from '../../lib/error-text'
import { ago, consoleCall } from './api'
import { Badge, ConsoleEmpty, ConsoleError, ConsoleLoading, statusLabel, statusTone } from './parts'
import { PiFeed } from './PiFeed'
import { PiStatus } from './PiStatus'
import { fmtDuration, phaseStats } from './pi-watch'
import type { ConsolePiAdopted, PiTask, PiWatch } from './types'
import { useNow } from './use-now'
import { usePoll } from './use-poll'

/** pi-watch in the window: task folders, phases and timers, session feed, and start/continue/stop. */
export function PiPane({ onOpenBot }: { onOpenBot?: (botId: string) => void }) {
  const tr = useTr()
  const { data, error, reload } = usePoll(() => consoleCall<PiWatch>('consolePiWatch', {}, 20_000), 5000)
  const [selected, setSelected] = useState<string | null>(null)
  const [session, setSession] = useState<string | null>(null)
  const [brief, setBrief] = useState(true)
  const [phase, setPhase] = useState('')
  const [message, setMessage] = useState('')
  const [busy, setBusy] = useState<string | null>(null)
  const [adoptBusy, setAdoptBusy] = useState<string | null>(null)
  const [failure, setFailure] = useState<string | null>(null)
  const [tick, setTick] = useState(0)

  const tasks = data?.tasks ?? []
  const task: PiTask | undefined = tasks.find((t) => t.path === selected) ?? tasks[0]
  // A running phase's timer moves every second; a stopped task only needs an occasional refresh.
  const now = useNow(task?.pids.length ? 1000 : 60_000)

  useEffect(() => {
    if (!task) {
      setSelected(null)
      setSession(null)
      return
    }
    if (task.path !== selected) {
      setSelected(task.path)
      setSession(null)
    }
    if (!task.phases.includes(phase)) setPhase(task.phases[0] ?? '')
  }, [phase, selected, task])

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
      setFailure(errorText(reason))
    } finally {
      setBusy(null)
    }
  }

  const takeAsBot = async () => {
    if (!task) return
    setAdoptBusy(task.path)
    setFailure(null)
    analytics.track({ event: 'agent_console_action', action: 'pi_adopted' })
    try {
      const { botId } = await consoleCall<ConsolePiAdopted>('consolePiAdopt', { task: task.path }, 60_000)
      onOpenBot?.(botId)
    } catch (reason) {
      setFailure(errorText(reason))
    } finally {
      setAdoptBusy(null)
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
          {tasks.map((entry) => {
            const stats = phaseStats(entry, now, entry.pids.length > 0)
            return (
              <button key={entry.path} className={`pi-task ${entry.path === task?.path ? 'selected' : ''}`} onClick={() => setSelected(entry.path)}>
                <span className={`pi-dot ${entry.status}`} aria-hidden />
                <span className="grow">
                  <span className="pi-task-name">{entry.name}</span>
                  <span className="pi-task-meta">
                    {entry.current ? `phase ${entry.current}` : tr(statusLabel(entry.status))} · {ago(entry.latestSessionAt ?? entry.mtime)}
                  </span>
                </span>
                {entry.pids.length && stats.elapsed ? <span className="pi-task-elapsed console-mono">{fmtDuration(stats.elapsed)}</span> : null}
                {entry.phases.length ? <span className="pi-task-frac">{stats.done}/{stats.total}</span> : null}
                {entry.pids.length ? <Badge tone="green">pi</Badge> : entry.errors ? <Badge tone="orange">{entry.errors}</Badge> : null}
              </button>
            )
          })}
        </div>
        <div className="pi-detail">
          {task ? (
            <>
              <HStack gap={8} align="center">
                <Text as="h3" size="title3" weight="semibold" truncate>{task.name}</Text>
                <Badge tone={statusTone(task.status)}>{tr(statusLabel(task.status))}</Badge>
                {task.pids.length ? <span className="console-mono">pid {task.pids.join(', ')}</span> : null}
                <Spacer />
                <Button
                  disabled={busy !== null || adoptBusy !== null || task.pids.length > 0}
                  title={task.pids.length > 0 ? tr('Stop pi first to take the task into a bot') : tr('Continue this pi task as a bot')}
                  onClick={() => void takeAsBot()}
                >
                  {adoptBusy === task.path ? tr('Taking…') : tr('Take as a bot')}
                </Button>
                <Button kind="secondary" onClick={() => void consoleCall('consoleOpenTerminal', { cwd: task.path, title: task.name })}>Terminal</Button>
                {task.pids.length ? <Button kind="secondary" disabled={busy !== null} onClick={() => void act('stop')}>Stop pi</Button> : null}
              </HStack>
              <HStack gap={12} align="center">
                <Text as="span" size="caption" tone="secondary" className="console-mono truncate">{task.path}</Text>
                <Text as="span" size="caption" tone="secondary">{task.sessions} sessions · {task.exit == null ? 'no exit code' : `last exit ${task.exit}`}</Text>
              </HStack>
              <PiStatus task={task} now={now} />
              <div className="pi-actions">
                <ChoicePicker
                  selection={phase}
                  options={task.phases.map((p) => ({ id: p, label: p }))}
                  onChange={setPhase}
                  fits
                />
                <Button disabled={busy !== null || !phase} onClick={() => void act('start')}>{busy === 'start' ? 'Starting…' : 'Start phase'}</Button>
                <input className="console-input grow" value={message} onChange={(e) => setMessage(e.target.value)} placeholder={tr('Message to continue the session')} aria-label={tr('Message to continue the session')} />
                <Button kind="secondary" disabled={busy !== null || !message || !task.latestSessionId} onClick={() => void act('continue')}>Continue</Button>
              </div>
              <div className="pi-columns">
                <PiFeed
                  task={task}
                  session={session}
                  onSession={setSession}
                  brief={brief}
                  onBrief={() => setBrief((value) => !value)}
                  tick={tick}
                />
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
