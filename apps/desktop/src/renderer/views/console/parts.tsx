import type { ReactNode } from 'react'
import { Icon } from '../../components/Icon'
import { Spinner } from '../../components/Controls'
import { HStack } from '../../components/Stack'
import { Text } from '../../components/Text'

export function ConsoleError({ error }: { error: string | null }) {
  if (!error) return null
  return (
    <div className="console-error" role="alert">
      <Icon name="exclamationmark.triangle" size={13} />
      <Text size="caption">{error}</Text>
    </div>
  )
}

export function ConsoleLoading({ label = 'Reading this computer…' }: { label?: string }) {
  return (
    <HStack gap={8} className="console-loading">
      <Spinner />
      <Text size="callout" tone="secondary">{label}</Text>
    </HStack>
  )
}

export function ConsoleEmpty({ icon, title, message }: { icon: string; title: string; message?: string }) {
  return (
    <div className="console-empty">
      <Icon name={icon} size={26} weight="light" color="var(--tertiary)" />
      <Text as="div" size="body" weight="medium">{title}</Text>
      {message ? <Text as="div" size="caption" tone="secondary">{message}</Text> : null}
    </div>
  )
}

export function Badge({ tone = 'neutral', children }: { tone?: 'neutral' | 'green' | 'red' | 'orange' | 'blue'; children: ReactNode }) {
  return <span className={`console-badge ${tone}`}>{children}</span>
}

export function statusTone(status: string): 'neutral' | 'green' | 'red' | 'orange' | 'blue' {
  switch (status) {
    case 'running': return 'green'
    case 'failed': return 'red'
    case 'attention': return 'orange'
    case 'done': return 'blue'
    default: return 'neutral'
  }
}

export function statusLabel(status: string): string {
  switch (status) {
    case 'running': return 'Running'
    case 'failed': return 'Exited with an error'
    case 'attention': return 'Needs a look'
    case 'done': return 'Finished'
    default: return 'Not started'
  }
}
