import { useMemo, useState } from 'react'
import { Button } from '../../components/Controls'
import { ModalHeader, Sheet } from '../../components/Overlay'
import { Spacer, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { analytics } from '../../store/analytics'
import { useTr } from '../../lib/use-language'
import { errorText } from '../../lib/error-text'
import { ago, consoleCall } from './api'
import { Badge, ConsoleEmpty, ConsoleError, ConsoleLoading } from './parts'
import type {
  ConsoleAdoptedSession,
  ConsoleOpencodeSession,
  ConsoleOpencodeSessions,
  ConsoleProcess,
  ConsoleProcesses,
} from './types'
import { usePoll } from './use-poll'

type Filter = 'agents' | 'all'

/** Whether this process is an OpenCode that may hold sessions worth adopting. */
function isOpencode(p: ConsoleProcess): boolean {
  return p.kind === 'agent' && `${p.comm} ${p.command}`.toLowerCase().includes('opencode')
}

/** Third-party processes on this computer: agent CLIs, TUI sessions, terminals and the rest. */
export function ProcessesPane({ onOpenBot }: { onOpenBot?: (botId: string) => void }) {
  const tr = useTr()
  const { data, error, reload } = usePoll(() => consoleCall<ConsoleProcesses>('consoleProcesses', {}, 20_000), 3000)
  const [filter, setFilter] = useState<Filter>('agents')
  const [query, setQuery] = useState('')
  const [busy, setBusy] = useState<number | null>(null)
  const [failure, setFailure] = useState<string | null>(null)
  // The OpenCode process whose sessions are being picked, the sessions read for it, and the adoption under way.
  const [adopting, setAdopting] = useState<ConsoleProcess | null>(null)
  const [sessions, setSessions] = useState<ConsoleOpencodeSession[] | null>(null)
  const [sessionQuery, setSessionQuery] = useState('')
  const [adoptError, setAdoptError] = useState<string | null>(null)
  const [adoptBusy, setAdoptBusy] = useState<string | null>(null)

  const agentRoots = useMemo(() => {
    const roots = new Set<number>()
    for (const p of data?.processes ?? []) if (p.kind === 'agent' || p.kind === 'terminal') roots.add(p.pid)
    return roots
  }, [data])
  const shown = useMemo(() => {
    if (!data) return []
    const text = query.trim().toLowerCase()
    return data.processes.filter((p) => {
      const watched = p.kind !== 'other' || (p.root !== p.pid && agentRoots.has(p.root))
      if (filter === 'agents' && !watched) return false
      if (!text) return true
      return `${p.comm} ${p.command} ${p.cwd ?? ''} ${p.pid}`.toLowerCase().includes(text)
    }).slice(0, 400)
  }, [agentRoots, data, filter, query])

  // Sessions in this process's folder first: a TUI is usually showing one of them.
  // Every hook stays above the early returns: a hook after them changes the hook count
  // between the loading render and the loaded one, which React rejects (#310).
  const picked = useMemo(() => {
    const text = sessionQuery.trim().toLowerCase()
    const here = (s: ConsoleOpencodeSession) => adopting?.cwd != null && s.cwd === adopting.cwd
    return (sessions ?? [])
      .filter((s) => !text || `${s.title} ${s.cwd}`.toLowerCase().includes(text))
      .sort((a, b) => Number(here(b)) - Number(here(a)) || b.updatedAt - a.updatedAt)
  }, [adopting, sessionQuery, sessions])

  if (!data) return <ConsoleLoading label="Reading processes…" />
  if (!data.supported) return <ConsoleEmpty icon="desktopcomputer" title="This computer doesn't expose its process list" message={data.error} />

  const stop = async (p: ConsoleProcess) => {
    setBusy(p.pid)
    setFailure(null)
    try {
      analytics.track({ event: 'agent_console_action', action: 'agent_stopped' })
      await consoleCall('consoleStopProcess', { pid: p.pid })
      reload()
    } catch (reason) {
      setFailure(errorText(reason))
    } finally {
      setBusy(null)
    }
  }

  const pickSession = async (p: ConsoleProcess) => {
    setAdopting(p)
    setSessions(null)
    setSessionQuery('')
    setAdoptError(null)
    try {
      const answer = await consoleCall<ConsoleOpencodeSessions>('consoleOpencodeSessions', {}, 30_000)
      setSessions(answer.sessions)
    } catch (reason) {
      setSessions([])
      setAdoptError(errorText(reason))
    }
  }

  const adopt = async (session: ConsoleOpencodeSession) => {
    setAdoptBusy(session.id)
    setAdoptError(null)
    try {
      analytics.track({ event: 'agent_console_action', action: 'session_adopted' })
      const { botId } = await consoleCall<ConsoleAdoptedSession>('consoleAdoptSession', { session: session.id }, 60_000)
      setAdopting(null)
      setSessions(null)
      onOpenBot?.(botId)
    } catch (reason) {
      setAdoptError(errorText(reason))
    } finally {
      setAdoptBusy(null)
    }
  }

  return (
    <VStack align="stretch" gap={0} className="console-pane">
      <div className="console-toolbar">
        <div className="console-filter" role="group" aria-label="Which processes">
          <button className={filter === 'agents' ? 'on' : ''} onClick={() => setFilter('agents')}>{tr('Agents & terminals')}</button>
          <button className={filter === 'all' ? 'on' : ''} onClick={() => setFilter('all')}>{tr('Everything')}</button>
        </div>
        <input className="console-input grow" value={query} onChange={(e) => setQuery(e.target.value)} placeholder={tr('Filter by name, command, folder or pid')} spellCheck={false} aria-label="Filter processes" />
        <Text size="caption" tone="secondary">{shown.length} {tr('shown')}</Text>
      </div>
      <ConsoleError error={error ?? failure} />
      <div className="console-scroll">
        {shown.length === 0 ? <ConsoleEmpty icon="magnifyingglass" title={tr('Nothing matches')} message={tr('Try Everything, or clear the filter.')} /> : null}
        {shown.map((p) => (
          <div className="console-process" key={p.pid} data-kind={p.kind}>
            <div className="console-process-head">
              <Badge tone={p.kind === 'agent' ? 'green' : p.kind === 'terminal' ? 'blue' : p.kind === 'codync' ? 'orange' : 'neutral'}>{p.kind}</Badge>
              <Text weight="medium" truncate>{p.comm}</Text>
              <span className="console-mono console-pid">pid {p.pid}</span>
              <Spacer />
              <Text size="caption" tone="secondary">{ago(p.started)}</Text>
              {isOpencode(p) ? (
                <Button kind="secondary" disabled={busy !== null} title={tr('Continue one of its sessions as a bot')} onClick={() => void pickSession(p)}>{tr('Adopt')}</Button>
              ) : null}
              <Button kind="secondary" disabled={busy !== null || !p.cwd} title={p.cwd ?? ''} onClick={() => { analytics.track({ event: 'agent_console_action', action: 'terminal_opened' }); void consoleCall('consoleOpenTerminal', { cwd: p.cwd, title: `${p.comm} · ${p.cwd}` }) }}>Terminal</Button>
              {p.kind === 'agent' || p.kind === 'other' || p.kind === 'terminal' ? (
                <Button kind="secondary" disabled={busy !== null} onClick={() => void stop(p)}>{busy === p.pid ? 'Stopping…' : 'Stop'}</Button>
              ) : null}
            </div>
            <div className="console-process-meta">
              <span className="console-mono truncate" title={p.cwd ?? ''}>{p.cwd ?? tr('no folder')}</span>
              <span className="console-mono truncate" title={p.command}>{p.command || p.comm}</span>
            </div>
          </div>
        ))}
      </div>
      <Sheet open={adopting !== null} onClose={() => setAdopting(null)} width={720} maxHeight="82vh">
        <div className="console-pane">
          <ModalHeader
            icon="arrow.down.circle"
            title={tr('Adopt an OpenCode session')}
            subtitle={tr('Continue a session this computer already has, as a bot in Codync.')}
          />
          <div className="console-toolbar">
            <input
              className="console-input grow"
              value={sessionQuery}
              onChange={(e) => setSessionQuery(e.target.value)}
              placeholder={tr('Filter sessions by title or folder')}
              spellCheck={false}
              aria-label={tr('Filter sessions')}
            />
            <Text size="caption" tone="secondary">{picked.length} {tr('shown')}</Text>
          </div>
          <ConsoleError error={adoptError} />
          <div className="console-scroll">
            {sessions === null ? <ConsoleLoading label="Reading OpenCode sessions…" /> : null}
            {sessions !== null && picked.length === 0 ? (
              <ConsoleEmpty icon="tray" title={tr('No sessions match')} message={tr('OpenCode has no sessions here yet, or the filter hides them.')} />
            ) : null}
            {picked.map((s) => (
              <div className="console-process" key={s.id}>
                <div className="console-process-head">
                  <Badge tone={s.cwd === adopting?.cwd ? 'green' : 'neutral'}>{s.cwd === adopting?.cwd ? tr('this folder') : tr('session')}</Badge>
                  <Text weight="medium" truncate>{s.title}</Text>
                  <Spacer />
                  <Text size="caption" tone="secondary">{s.messages} {tr('messages')} · {ago(s.updatedAt / 1000)}</Text>
                  <Button disabled={adoptBusy !== null} onClick={() => void adopt(s)}>
                    {adoptBusy === s.id ? tr('Adopting…') : tr('Adopt')}
                  </Button>
                </div>
                <div className="console-process-meta">
                  <span className="console-mono truncate" title={s.cwd}>{s.cwd}</span>
                </div>
              </div>
            ))}
          </div>
        </div>
      </Sheet>
    </VStack>
  )
}
