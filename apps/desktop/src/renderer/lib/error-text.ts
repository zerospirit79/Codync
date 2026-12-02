/**
 * The readable text of a failure, whatever crossed the IPC bridge: an `Error`, a plain
 * `{message}` or `{error}` object (the host's JSON body), a string, or anything else.
 */
export function errorText(reason: unknown): string {
  if (typeof reason === 'string') return reason
  if (reason instanceof Error) return reason.message || reason.name
  if (reason && typeof reason === 'object') {
    const record = reason as Record<string, unknown>
    for (const key of ['error', 'message'] as const) {
      const value = record[key]
      if (typeof value === 'string' && value.trim()) return value
      if (value && typeof value === 'object') {
        const nested = errorText(value)
        if (nested) return nested
      }
    }
    try {
      const json = JSON.stringify(reason)
      if (json && json !== '{}') return json
      // eslint-disable-next-line no-restricted-syntax -- a circular object has no JSON form; String handles it below
    } catch {}
  }
  return String(reason)
}
