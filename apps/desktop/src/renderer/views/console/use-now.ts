import { useEffect, useState } from 'react'

/** The current time in seconds, refreshed so a running phase's timer moves without a poll. */
export function useNow(intervalMs: number): number {
  const [now, setNow] = useState(() => Date.now() / 1000)
  useEffect(() => {
    setNow(Date.now() / 1000)
    const id = setInterval(() => setNow(Date.now() / 1000), intervalMs)
    return () => clearInterval(id)
  }, [intervalMs])
  return now
}
