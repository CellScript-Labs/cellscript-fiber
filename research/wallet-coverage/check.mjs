// SPDX-License-Identifier: MIT
import {strict as assert} from 'node:assert'
import {readFileSync, writeFileSync} from 'node:fs'
import {pathToFileURL} from 'node:url'
import {resolve as path} from 'node:path'
import {bytes, pack, resolve} from './wire.mjs'

const [dir, sdk, mode] = process.argv.slice(2)
const read = file => JSON.parse(readFileSync(path(dir,file)))
const hex = data => '0x' + Buffer.from(data).toString('hex')
const saved = read('signed.json')
const oracle = read('oracle.json')
assert.equal(oracle.length,14)
const personalization = [...Buffer.from('ckb-default-hash')]
const normalized = {kind:'resolved-fields',personalization,fields:[{kind:'raw-without-cell-deps'}]}
const revocation = {kind:'resolved-fields',personalization,fields:[
  {kind:'output',index:0},
  {kind:'output-data',index:0},
  {kind:'lock-args',offset:0,length:28},
  {kind:'witness-range',range:{slot:0,offset:17,length:8}}
]}
const results = []
const funding = new Map()
for (const {arm,step,lock,digest,packed,group,next} of oracle) {
  const channel = saved[arm]
  const wallet = step === 'opening'
  const revoke = step === 'revoked'
  const pkg = ['partial','close','revoked'].includes(step) ? 'commitment' : 'funding'
  const {reviewResolvedLockMessage:review} = await import(pathToFileURL(path(sdk, pkg+'-'+mode,'src/index.ts')))
  const {tx} = wallet ? saved.opening : channel[step]
  const cells = resolve(tx,[saved.deployment,saved.opening,...Object.values(channel ?? {})])
  const profile = wallet ? {kind:'secp-sighash'} : revoke ? revocation : normalized
  const check = (data, p = profile) => review(pack(data),cells,bytes(lock),p)
  const result = check(tx)
  const {descriptor, coverage} = result
  assert.equal('0x'+result.packed_hash,packed)
  assert.equal(hex(result.digest),digest)
  assert.deepEqual(coverage.group_inputs,[group])
  assert.deepEqual(coverage.omitted_slots,wallet ? [1-group] : revoke ? [] : [0])
  if (step === 'funded') funding.set(arm,result)
  if (step === 'reordered') {
    const first = funding.get(arm)
    assert.equal(descriptor,first.descriptor)
    assert.deepEqual(result.digest,first.digest)
    assert.notEqual(result.packed_hash,first.packed_hash)
  }
  const edited = structuredClone(tx)
  const w = bytes(tx.witnesses[group])
  w[w.length - 1] ^= 1
  edited.witnesses[group] = hex(w)
  const seal = check(edited)
  assert.equal(seal.descriptor, descriptor)
  assert.notEqual(seal.packed_hash, result.packed_hash)
  assert.equal(hex(seal.digest),digest)
  const other = structuredClone(tx)
  other.outputs_data[0] += '00'
  assert.notEqual(hex(check(other).digest),digest)
  if (revoke) {
    const later = structuredClone(tx)
    const head = bytes(tx.witnesses[0])
    head.writeBigUInt64BE(head.readBigUInt64BE(17) + 1n, 17)
    later.witnesses[0] = hex(head)
    assert.equal(hex(check(later).digest), next)
    assert.notEqual(next,digest)
    assert.notEqual(hex(check(tx,{...profile,fields:profile.fields.toReversed()}).digest),digest)
  }
  const stale = structuredClone(cells)
  stale[group].out_point[0] ^= 1
  assert.throws(() => review(pack(tx),stale,bytes(lock),profile))
  results.push({arm,step,group,descriptor,digest,packed,updates:coverage.updates})
}
assert.equal(funding.size,2)
assert.equal(results[0].digest,results[1].digest)
assert.notEqual(results[0].descriptor,results[1].descriptor)
writeFileSync(path(dir, mode+'.json'),JSON.stringify(results,null,2)+'\n')
console.log(mode,'14 signing requests including two dependency reorders and two revocations verified')
