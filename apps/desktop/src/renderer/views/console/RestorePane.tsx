import { useState } from 'react'
import { Button, Switch } from '../../components/Controls'
import { Icon } from '../../components/Icon'
import { HStack, Spacer, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { analytics } from '../../store/analytics'
import { useTr } from '../../lib/use-language'
import { errorText } from '../../lib/error-text'
import { clock, consoleCall } from './api'
import { ConsoleEmpty, ConsoleError, ConsoleLoading } from './parts'
import type { ConsoleAutostart } from './types'
import { usePoll } from './use-poll'

/** systemd --user autostart: the agents launched with "Restore at sign-in" come back. */
export function RestorePane() {
  const tr = useTr()
  const { data, error, reload } = usePoll(() => consoleCall<ConsoleAutostart>('consoleAutostart'), 5000)
  const [busy, setBusy] = useState(false)
  const [failure, setFailure] = useState<string | null>(null)
  const [message, setMessage] = useState<string | null>(null)

  if (!data) return <ConsoleLoading label="Reading the sign-in service…" />

  const run = async (work: () => Promise<unknown>, done: string) => {
    setBusy(true)
    setFailure(null)
    setMessage(null)
    analytics.track({ event: 'agent_console_action', action: 'restore_changed' })
    try {
      await work()
      setMessage(done)
      reload()
    } catch (reason) {
      setFailure(errorText(reason))
    } finally {
      setBusy(false)
    }
  }

  return (
    <VStack align="stretch" gap={0} className="console-pane">
      <div className="console-toolbar">
        <Text size="caption" tone="secondary">{tr('systemd --user service on this computer')}</Text>
        <Spacer />
        <Button kind="secondary" onClick={() => void run(() => consoleCall('consoleSetAutostart', { enabled: !data.enabled }), data.enabled ? 'Autostart turned off.' : 'Autostart turned on.')}>
          {data.enabled ? 'Turn off' : 'Turn on'}
        </Button>
      </div>
      <ConsoleError error={error ?? failure} />
      {message ? <div className="console-ok"><Icon name="checkmark.circle" size={13} /><Text size="caption">{message}</Text></div> : null}
      <div className="console-scroll">
        <div className="console-card">
          <HStack gap={10}>
            <span className="console-agent-icon"><Icon name="power" size={20} /></span>
            <VStack align="stretch" gap={1} className="grow">
              <Switch on={data.enabled} onChange={(on) => void run(() => consoleCall('consoleSetAutostart', { enabled: on }), on ? 'Autostart turned on.' : 'Autostart turned off.')} disabled={busy}>
                {tr('Restore agents at sign-in')}
              </Switch>
              <Text size="caption" tone="secondary">
                {data.enabled ? tr('On: the service starts the agents below when you log in.') : tr('Off: nothing is started at sign-in.')}
              </Text>
            </VStack>
          </HStack>
          <div className="console-subrow">
            <span className="console-mono">{data.unit}</span>
            <span className={`console-badge ${data.enabled ? 'green' : 'neutral'}`}>{data.enabled ? 'enabled' : 'disabled'}</span>
          </div>
        </div>
        <div className="console-section-title">{tr('Remembered agents')} <span>{data.launches.length}</span></div>
        {data.launches.length === 0 ? (
          <ConsoleEmpty icon="arrow.clockwise" title={tr('Nothing is remembered yet')} message={tr('Open an agent with “Restore at sign-in” ticked and it appears here.')} />
        ) : null}
        {data.launches.map((launch) => (
          <div className="console-card compact" key={launch.id}>
            <HStack gap={10}>
              <span className="console-agent-icon"><Icon name="terminal" size={18} /></span>
              <VStack align="stretch" gap={1} className="grow">
                <Text weight="medium">{launch.name}</Text>
                <Text size="caption" tone="secondary" className="console-mono truncate">{launch.command} · {launch.cwd}</Text>
                <Text size="caption" tone="secondary">added {clock(launch.addedAt)}</Text>
              </VStack>
              <span className="console-badge neutral">remembered</span>
              <Button kind="secondary" disabled={busy} onClick={() => void run(() => consoleCall('consoleRemoveLaunch', { id: launch.id }), 'Removed.')}>Remove</Button>
            </HStack>
          </div>
        ))}
        <div className="console-card compact">
          <HStack gap={10}>
            <span className="console-agent-icon"><Icon name="arrow.clockwise" size={18} /></span>
            <VStack align="stretch" gap={1} className="grow">
              <Text weight="medium">{tr('Restore now')}</Text>
              <Text size="caption" tone="secondary">{tr("Starts the remembered agents that aren't running, the same way sign-in does.")}</Text>
            </VStack>
            <Button kind="secondary" disabled={busy || data.launches.length === 0} onClick={() => void run(() => {
              analytics.track({ event: 'agent_console_action', action: 'restore_now' })
              return consoleCall('consoleRestoreNow', {}, 60_000)
            }, 'Restore started.')}>Restore now</Button>
          </HStack>
        </div>
        <Text as="div" size="caption" tone="secondary" className="console-note">
          {tr('The Codync host itself already starts at login through its own unit (codync-host.service). This service only adds the agents launched from this console.')}
        </Text>
      </div>
    </VStack>
  )
}
