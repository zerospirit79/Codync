import { useEffect, useState } from 'react'
import { Button, Switch } from '../../components/Controls'
import { AgentIcon } from '../../components/AgentIcon'
import { HStack, Spacer, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { analytics } from '../../store/analytics'
import { useTr } from '../../lib/use-language'
import { errorText } from '../../lib/error-text'
import { shellQuote, consoleCall } from './api'
import { Badge, ConsoleEmpty, ConsoleError, ConsoleLoading } from './parts'
import type { ConsoleAgents } from './types'
import { usePoll } from './use-poll'

/** Every agent CLI on this machine, what is running, and the pi helpers that aren't agents. */
export function AgentsPane() {
  const tr = useTr()
  const { data, error, reload } = usePoll(() => consoleCall<ConsoleAgents>('consoleAgents', {}, 60_000), 5000)
  const [cwd, setCwd] = useState('')
  const [restore, setRestore] = useState(true)
  const [busy, setBusy] = useState<string | null>(null)
  const [failure, setFailure] = useState<string | null>(null)
  const home = (data as (ConsoleAgents & { home?: string }) | null)?.home ?? ''

  useEffect(() => {
    if (!cwd && home) setCwd(home)
  }, [cwd, home])

  if (!data) return <ConsoleLoading label="Finding the agents on this computer…" />
  const installed = data.agents.filter((a) => a.installed)
  const available = data.agents.filter((a) => !a.installed)
  const run = async (label: string, work: () => Promise<unknown>) => {
    setBusy(label)
    setFailure(null)
    try {
      await work()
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
        <Text size="caption" tone="secondary">{tr('Folder for new agents')}</Text>
        <input className="console-input grow" value={cwd} onChange={(e) => setCwd(e.target.value)} spellCheck={false} aria-label={tr('Folder for new agents')} />
        <Switch on={restore} onChange={setRestore}>{tr('Restore at sign-in')}</Switch>
      </div>
      <ConsoleError error={error ?? failure} />
      <div className="console-scroll">
        <div className="console-section-title">{tr('Installed agents')} <span>{installed.length}</span></div>
        {installed.length === 0 ? <ConsoleEmpty icon="terminal" title={tr('No agent CLI found')} message={tr('Install one, then refresh.')} /> : null}
        {installed.map((agent) => {
          const running = agent.running ?? []
          const command = agent.path ? shellQuote(agent.path) : agent.id
          return (
            <div className="console-card" key={agent.id} data-agent={agent.id}>
              <HStack gap={10} align="center">
                <span className="console-agent-icon"><AgentIcon registry={agent.registry ?? agent.id} size={22} /></span>
                <VStack align="stretch" gap={1} className="grow">
                  <HStack gap={8}>
                    <Text weight="semibold">{agent.name}</Text>
                    {running.length ? <Badge tone="green">{running.length} {tr('running')}</Badge> : null}
                    {agent.extra ? <Badge>outside the catalog</Badge> : null}
                  </HStack>
                  <Text size="caption" tone="secondary" truncate>{agent.path ?? agent.id}</Text>
                </VStack>
                <Spacer />
                {running.length ? (
                  <Button kind="secondary" disabled={busy !== null} onClick={() => void run(agent.id, async () => {
                    analytics.track({ event: 'agent_console_action', action: 'agent_stopped' })
                    for (const p of running) await consoleCall('consoleStopProcess', { pid: p.pid })
                  })}>Stop</Button>
                ) : null}
                <Button disabled={busy !== null || !cwd} onClick={() => void run(agent.id, () => {
                  analytics.track({ event: 'agent_console_action', action: 'agent_started' })
                  return consoleCall('consoleStartAgent', { name: agent.name, command, cwd, title: agent.name, restore })
                })}>{busy === agent.id ? 'Starting…' : 'Open terminal'}</Button>
              </HStack>
              {running.map((p) => (
                <div className="console-subrow" key={p.pid}>
                  <span className="console-mono">pid {p.pid}</span>
                  <span className="console-mono truncate">{p.cwd ?? 'unknown folder'}</span>
                </div>
              ))}
            </div>
          )
        })}
        <div className="console-section-title">{tr('Agent tools')} <span>{data.tools.length}</span></div>
        {data.tools.length === 0 ? <ConsoleEmpty icon="wrench.and.screwdriver" title={tr('No pi helper scripts found')} message={tr('pi-watch and its companions appear here when they are on PATH.')} /> : null}
        {data.tools.map((tool) => (
          <div className="console-card compact" key={tool.name}>
            <HStack gap={10}>
              <span className="console-agent-icon"><AgentIcon size={20} /></span>
              <VStack align="stretch" gap={1} className="grow">
                <Text weight="medium">{tool.name}</Text>
                <Text size="caption" tone="secondary" truncate>{tool.path}</Text>
              </VStack>
              <Button kind="secondary" disabled={busy !== null || !cwd} onClick={() => void run(tool.name, () => {
                analytics.track({ event: 'agent_console_action', action: 'terminal_opened' })
                return consoleCall('consoleOpenTerminal', { cwd, command: shellQuote(tool.path), title: tool.name })
              })}>Open</Button>
            </HStack>
          </div>
        ))}
        {available.length ? (
          <Text as="div" size="caption" tone="secondary" className="console-note">
            {available.length} more agents are in Codync's catalog and can be installed from Extensions.
          </Text>
        ) : null}
      </div>
    </VStack>
  )
}
