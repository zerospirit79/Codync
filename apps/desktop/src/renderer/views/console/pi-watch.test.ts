import assert from 'node:assert/strict'
import { test } from 'node:test'
import { fmtDuration, fmtSpan, phaseStats, sessionPosition } from './pi-watch.ts'
import type { PiTask } from './types.ts'

function task(overrides: Partial<PiTask>): PiTask {
  return {
    name: 'task',
    path: '/home/you/compat/1',
    status: 'running',
    pids: [],
    errors: 0,
    sessions: 0,
    phases: [],
    accepted: [],
    current: '',
    progress: '',
    mtime: 0,
    ...overrides,
  }
}

test('phase progress follows pi-watch: accepted phases, the current one and the pace', () => {
  const stats = phaseStats(task({
    phases: ['A', 'B', 'C'],
    accepted: ['A'],
    current: 'B',
    phaseStarts: [{ at: 1000, phase: 'A' }, { at: 1600, phase: 'B' }],
  }), 1900, true)
  assert.deepEqual(stats, { total: 3, done: 1, left: 2, current: 'B', elapsed: 300, eta: 1200 })
})

test('a stopped task ends its last phase at its last activity, not at now', () => {
  const stats = phaseStats(task({
    phases: ['A', 'B'],
    accepted: ['A'],
    current: 'B',
    phaseStarts: [{ at: 1000, phase: 'A' }, { at: 1600, phase: 'B' }],
    latestSessionAt: 1800,
    mtime: 1700,
  }), 9000, false)
  assert.equal(stats.elapsed, 200)
})

test('a task without phases has nothing to show', () => {
  assert.deepEqual(phaseStats(task({}), 9000, false), { total: 0, done: 0, left: 0, current: '', elapsed: 0, eta: 0 })
})

test('durations read as pi-watch writes them', () => {
  assert.equal(fmtDuration(45), '45s')
  assert.equal(fmtDuration(300), '5m')
  assert.equal(fmtDuration(3900), '1h05m')
  assert.equal(fmtSpan(192), '3:12')
  assert.equal(fmtSpan(3792), '1:03:12')
})

test('a session is placed in the task list by id', () => {
  const entry = task({ sessionList: [{ id: 'one' }, { id: 'two' }] })
  assert.equal(sessionPosition(entry, 'two'), 2)
  assert.equal(sessionPosition(entry, 'missing'), 0)
})
