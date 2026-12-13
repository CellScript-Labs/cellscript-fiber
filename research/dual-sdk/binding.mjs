// SPDX-License-Identifier: MIT
// Run inside the disposable source archive with Node 22.
import {strict as assert} from 'node:assert'
import {createHash} from 'node:crypto'
import {readFileSync} from 'node:fs'

const sha = bytes => createHash('sha256').update(bytes).digest('hex')
const digest = data => sha(JSON.stringify(data, (_, v) =>
  v && typeof v === 'object' && !Array.isArray(v)
    ? Object.fromEntries(Object.entries(v).sort(([a],[b]) => a < b ? -1 : a > b ? 1 : 0)) : v))
const manifest = JSON.parse(readFileSync('research/authoring-v16/entries.json'))
for (const [id, root, elf] of [
  [
    "funding-unlock",
    "target/mixed-review/funding",
    "lock.elf"
  ],
  [
    "commitment-unlock",
    "target/mixed-review/commitment",
    "lock.elf"
  ]
]) {
  const entry = manifest.find(item => item.entry === id)
  assert(entry)
  const {kind, name, after} = entry
  const bytes = readFileSync(root + '/' + elf)
  assert.equal(bytes.length, after.bytes)
  assert.equal(sha(bytes), after.sha)
  for (const file of ['metadata.json', 'ordinary.json']) {
    const meta = JSON.parse(readFileSync(root + '/' + file))
    assert.equal(meta.metadata_schema_version, 81)
    assert.equal(meta.public_interface.version, 9)
    const selected = meta[kind + 's'].filter(value => value.name === name)
    assert.equal(selected.length, 1)
    assert.equal(digest(selected[0].effects), after.facts)
    assert.equal(meta.runtime.proof_plan.length, after.plans)
    assert.equal(digest(meta.runtime.proof_plan), after.plan)
    assert.equal(meta.runtime.proof_plan_soundness.issue_count, 0)
    assert.deepEqual(meta.runtime.fail_closed_runtime_features ?? [], [])
  }
  console.log(id, after.plans, 'checked plan records, exact ELF and effects in both modes')
}
