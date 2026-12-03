import { useCallback, useEffect, useRef, useState } from 'react'
import { errorText } from '../../lib/error-text'

/** Loads `load` now and every `ms`, keeping the last good answer while a refresh runs. */
export function usePoll<T>(load: () => Promise<T>, ms: number): { data: T | null; error: string | null; reload: () => void } {
  const [data, setData] = useState<T | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [tick, setTick] = useState(0)
  const latest = useRef(load)
  latest.current = load
  const reload = useCallback(() => setTick((n) => n + 1), [])
  useEffect(() => {
    let live = true
    const run = () => latest.current().then(
      (value) => { if (live) { setData(value); setError(null) } },
      (reason: unknown) => { if (live) setError(errorText(reason)) },
    )
    void run()
    const id = setInterval(run, ms)
    return () => { live = false; clearInterval(id) }
  }, [ms, tick])
  return { data, error, reload }
}
