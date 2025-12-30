import test from 'ava'

import { findProcessesByName, listProcesses, openProcess, plus100 } from '../index'

test('sync function from native code', (t) => {
  const fixture = 42
  t.is(plus100(fixture), fixture + 100)
})

test('listProcesses returns non-empty', (t) => {
  const processes = listProcesses()
  t.true(processes.length > 0)
})

test('findProcessesByName finds current node process', (t) => {
  const matches = findProcessesByName('node')
  t.true(matches.some((p) => p.pid === process.pid))
})

test('openProcess exposes pid and pointer width', (t) => {
  const ph = openProcess(process.pid)
  t.is(ph.pid, process.pid)
  t.true(ph.pointerWidth === 32 || ph.pointerWidth === 64)
})
