// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import {createHash} from 'node:crypto'
import {readFileSync} from 'node:fs'
import {fileURLToPath} from 'node:url'

process.chdir(fileURLToPath(new URL('.', import.meta.url)))
for (const line of readFileSync('SHA256SUMS','utf8').trim().split('\n')) {
  const [sha, path] = line.split('  ')
  assert.equal(createHash('sha256').update(readFileSync(path)).digest('hex'), sha, path)
}
const auth = '51d06e5c5b088424c51a6205eeede1a33054fd752a101cad0d545f32e01da33d'
const cost = vm => vm.instructions + vm.syscall_cycles
function split(g) {
  const [parent, ...external] = g.generations
  assert.equal(parent.bytes,g.elf_bytes)
  const local = cost(parent)
  const verifier = external.reduce((sum, vm) => {
    assert.equal(vm.sha256,auth)
    return sum + cost(vm)
  }, 0)
  const overhead = g.group_cycles - local - verifier
  assert(Number.isSafeInteger(overhead) && overhead >= 0)
  return [g.group_cycles,local,verifier,overhead]
}
const identity = g => g.generations.slice(1).map(({instructions,syscall_cycles,...rest}) => rest)
const increases = []
const parentIncreases = []
for (const [suite,count,expected] of [
  ['funding',12,[25219,-120,25555,-216]],
  ['commitments',40,[-130332,-334,-129278,-720]]
]) {
  const [control,candidate] = ['control','candidate'].map(a => JSON.parse(readFileSync(a+'/'+suite+'.json')))
  assert.equal(control.length,count)
  assert.equal(candidate.length,count)
  assert.equal(new Set(control.map(row=>row.case)).size,count)
  const totals = [0,0,0,0]
  const maxima = [control,candidate].map(rows=>Math.max(...rows.map(x=>x.cellscript.generations[0].stack_bytes)))
  for (const [i,row] of control.entries()) {
    const other = candidate[i]
    assert.equal(row.case,other.case)
    assert.deepEqual(row.upstream,other.upstream)
    const a=row.cellscript, b=other.cellscript
    assert.equal(a.exit===0,row.upstream.exit===0)
    assert.equal(a.exit,b.exit)
    assert.equal(a.tx_bytes,b.tx_bytes)
    assert.equal(a.elf_bytes-b.elf_bytes,72)
    assert.deepEqual(identity(a),identity(b))
    const [x,y]=[a,b].map(g=>g.generations[0])
    assert.notEqual(x.sha256,y.sha256)
    assert(x.stack_bytes>=y.stack_bytes && x.touched_bytes>=y.touched_bytes)
    const before=split(a)
    const delta=split(b).map((v,k)=>v-before[k])
    delta.forEach((v,k)=>totals[k]+=v)
    const [group,parent,external,residual]=delta
    assert.equal(group,parent+external+residual)
    assert.equal(residual,-18)
    if (external!==0) assert.notEqual(a.signing_digest,b.signing_digest)
    if (parent>0) parentIncreases.push(row.case)
    if (group>0) {
      assert(external>0)
      assert.notEqual(a.witness_digest,b.witness_digest)
      increases.push(row.case)
      console.log(row.case, {group,parent,external,residual})
    }
  }
  assert.deepEqual(totals,expected)
  console.log(suite,{count, maxima,totals})
}
assert.deepEqual(increases,['WrongDomain','FullSha','Expired','KeepFirst','KeepMiddle','HtlcToken','WrongKey'])
assert.deepEqual(parentIncreases,['Expired','BothHtlcs','KeepMiddle','ReceivedExpiry','HtlcAndParty','WrongKey'])
