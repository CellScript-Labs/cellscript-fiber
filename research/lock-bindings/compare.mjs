// SPDX-License-Identifier: MIT
import {strict as assert} from 'node:assert'
import {readFileSync} from 'node:fs'

function comparable(file) {
  const rows = JSON.parse(readFileSync(file, 'utf8'))
  assert.deepEqual(rows.map(r=>r.step),['funded','second','reordered','partial','close','revoked'])
  const roles = rows.flatMap(r=>r.bindings)
  assert.equal(new Set(roles.map(r=>r.bundle)).size,12)
  assert.equal(new Set(roles.map(r=>r.binding)).size,12)
  for(const r of rows) {
    assert.deepEqual(r.bindings.map(b=>b.mode),['developer','architect'])
    for(const b of r.bindings) {
      // Both values are verified against their own checkout in binding.rs.
      for (const key of ['binding','bundle']) {
        assert.match(b[key],/^[a-f0-9]{64}$/)
        delete b[key]
      }
      assert.equal(b.coverage===b.operation,r.step!=='revoked')
    }
  }
  assert.deepEqual(rows[0].bindings,rows[2].bindings)
  return rows
}
assert.deepEqual(comparable(process.argv[2]),comparable(process.argv[3]))
console.log('Six signed transaction candidates reproduced in both modes with separate checkout bindings')
