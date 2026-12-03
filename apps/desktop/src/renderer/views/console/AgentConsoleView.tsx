import { useState } from 'react'
import { TabChoice } from '../../components/Controls'
import { ModalHeader } from '../../components/Overlay'
import { VStack } from '../../components/Stack'
import { useScreenViewed } from '../../store/analytics'
import { useTr } from '../../lib/use-language'
import { AgentsPane } from './AgentsPane'
import { PiPane } from './PiPane'
import { ProcessesPane } from './ProcessesPane'
import { RestorePane } from './RestorePane'
import './console.css'

type Tab = 'agents' | 'processes' | 'pi' | 'restore'

const tabs: { id: Tab; label: string }[] = [
  { id: 'agents', label: 'Agents' },
  { id: 'processes', label: 'Processes' },
  { id: 'pi', label: 'pi tasks' },
  { id: 'restore', label: 'Restore' },
]

/** The agent console: what this machine has, what runs, pi-watch, and sign-in restore. */
export function AgentConsoleView({ onOpenBot }: { onOpenBot?: (botId: string) => void }) {
  const tr = useTr()
  const [tab, setTab] = useState<Tab>('agents')
  useScreenViewed('agent_console')
  return (
    <VStack align="stretch" gap={0} className="agent-console">
      <ModalHeader
        icon="terminal"
        title={tr('Agent console')}
        subtitle={tr('Agents, third-party processes and pi-watch on this computer')}
      />
      <div className="console-tabs">
        <TabChoice label="Agent console sections" selection={tab} options={tabs} onChange={setTab} />
      </div>
      {tab === 'agents' ? <AgentsPane /> : null}
      {tab === 'processes' ? <ProcessesPane onOpenBot={onOpenBot} /> : null}
      {tab === 'pi' ? <PiPane onOpenBot={onOpenBot} /> : null}
      {tab === 'restore' ? <RestorePane /> : null}
    </VStack>
  )
}
