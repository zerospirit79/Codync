import { useMemo, useState } from 'react'
import { Button } from '../../components/Controls'
import { Spacer, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { analytics } from '../../store/analytics'
import { useTr } from '../../lib/use-language'
import { errorText } from '../../lib/error-text'
import { ago, consoleCall } from './api'
import { Badge, ConsoleEmpty, ConsoleError, ConsoleLoading } from './parts'
import type { ConsoleProcess, ConsoleProcesses } from './types'
import { usePoll } from './use-poll'

type Filter = 'agents' | 'all'

/** Third-party processes on this computer: agent CLIs, TUI sessions, terminals and the rest. */
export function ProcessesPane() {
  const tr = useTr()
  const { data, error, reload } = usePoll(() => consoleCall<ConsoleProcesses>('consoleProcesses', {}, 20_000), 3000)
  const [filter, setFilter] = useState<Filter>('agents')
  const [query, setQuery] = useState('')
  const [busy, setBusy] = useState<number | null>(null)
  const [failure, setFailure] = useState<string | null>(null)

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
    </VStack>
  )
}
