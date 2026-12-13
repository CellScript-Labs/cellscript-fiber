// SPDX-License-Identifier: MIT
// Reconcile parent and verifier work without assigning a change of signing
// message to the cost of a source guard.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
const read = file => JSON.parse(readFileSync(file, 'utf8'))
const auth = '51d06e5c5b088424c51a6205eeede1a33054fd752a101cad0d545f32e01da33d'
const charged = vm => vm.instructions + vm.syscall_cycles
function cost(group) {
  const [parent, ...rest] = group.generations
  const verifier = rest.reduce((v, child) => {
    assert.equal(child.sha256, auth)
    return v + charged(child)
  }, 0)
  const residual = group.group_cycles - charged(parent) - verifier
  assert.ok(Number.isSafeInteger(residual) && residual >= 0)
  return [group.group_cycles, charged(parent), verifier, residual]
}
const saved = read('docs/signed.json')
for (const [family, index, count, restored, delta] of [
  ['funding', 3, 12, 4, [-10396, 144, -10588, 48]],
  ['commitments', 4, 40, 22, [16310, 8260, 7330, 720]]
]) {
  const control = read('research/function-frames/candidate/' + family + '.json')
  const mapped = read('target/' + family + '.json')
  assert.equal(control.length, count)
  assert.equal(mapped.length, count)
  const totals = [0, 0, 0, 0]
  let corrections = 0
  for (const [i, row] of mapped.entries()) {
    const previous = control[i]
    assert.equal(row.case, previous.case)
    assert.deepEqual(row.upstream, previous.upstream)
    const a = previous.cellscript
    const b = row.cellscript
    assert.equal(b.exit, row.upstream.exit)
    assert.equal(b.exit === 0, a.exit === 0)
    assert.equal(b.tx_bytes, a.tx_bytes)
    if (b.exit !== a.exit) corrections++
    assert.equal('0x' + b.generations[0].sha256, saved.sha256[index])
    assert.equal(b.generations[0].stack_bytes, a.generations[0].stack_bytes)
    const before = cost(a)
    cost(b).forEach((v, j) => { totals[j] += v - before[j] })
  }
  assert.equal(corrections, restored)
  assert.deepEqual(totals, delta)
  console.log(family, {count, corrections, totals})
}
const signed = read('target/signed-groups.json')
const exits = [0, 0, 0, 0, 0, 0, 7, 110, 6, 15, 19, 18, 23, 6, 19, 14, 17, 23]
assert.deepEqual(signed.original.map(r => r.label), signed.cellscript.map(r => r.label))
for (const rows of [signed.original, signed.cellscript]) {
  assert.deepEqual(rows.map(r => r.exit), exits)
  assert.equal(rows[0].witness_hash, rows[2].witness_hash)
  assert.notEqual(rows[0].tx_hash, rows[2].tx_hash)
  for (const row of rows) {
    const charged = row.vms.reduce((v, vm) => v + vm.instruction_cycles + vm.synchronous_syscall_cycles, 0)
    assert.equal(charged + row.scheduler_and_loading_cycles, row.group_cycles)
    if (row.vms.length === 2) assert.equal(row.vms[1].sha256, auth)
  }
}
console.log('All 36 signed group observations reconcile, including both authorizations and early failures.')
