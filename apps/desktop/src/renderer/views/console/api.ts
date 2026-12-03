/** One call to this computer's own host; the console is local-only on the host side. */
export async function consoleCall<T>(method: string, body: unknown = {}, timeoutMs = 30_000): Promise<T> {
  const { local } = await window.codync.host.snapshot()
  if (!local) throw new Error('The Codync host is not running on this computer.')
  return window.codync.host.call(local.baseURL, local.token, method, body, timeoutMs) as Promise<T>
}

/** A shell-quoted argument for the command a terminal runs. */
export function shellQuote(value: string): string {
  return `'${value.replaceAll("'", "'\\''")}'`
}

/** "3m ago", "just now": the console shows when a process or session started. */
export function ago(seconds: number | null | undefined): string {
  if (!seconds) return ''
  const delta = Math.max(0, Date.now() / 1000 - seconds)
  if (delta < 60) return 'just now'
  if (delta < 3600) return `${Math.floor(delta / 60)}m ago`
  if (delta < 86400) return `${Math.floor(delta / 3600)}h ago`
  return `${Math.floor(delta / 86400)}d ago`
}

export function clock(seconds: number | null | undefined): string {
  if (!seconds) return ''
  return new Date(seconds * 1000).toLocaleString(undefined, { dateStyle: 'short', timeStyle: 'short' })
}
