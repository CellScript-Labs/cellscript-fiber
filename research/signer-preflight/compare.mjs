// SPDX-License-Identifier: MIT
import {strict as assert} from 'node:assert'
import {readFileSync} from 'node:fs'
import {join} from 'node:path'
const [dir,mode] = process.argv.slice(2)
const read = file => JSON.parse(readFileSync(join(dir,file+'.json'),'utf8'))
const before = read('before'), after = read('after'), sites = read('sites-'+mode)
const signed = read('signed')
assert.deepEqual(before.map(r=>r.step),['funded','second','partial','close','revoked'])
assert.equal(after.length,5)
assert.deepEqual(before.map(r=>r.exit),[110,110,1,1,1])
assert.deepEqual(before.map(r=>r.hash.index),[0,0,1,1,0])
for (const [i,row] of before.entries()) {
    const sealed = after[i]
    const owners = sites.filter(s=>s.arm==='cellscript' && s.step===row.step)
    assert.equal(owners.length,1)
    const [site] = owners
    assert.equal(row.step,sealed.step)
    assert.equal(row.transaction,sealed.transaction)
    assert.notEqual(row.packed,sealed.packed)
    assert.equal(row.lock,site.lock)
    assert.deepEqual(row.hash,sealed.hash)
    assert.equal(row.hash.digest,site.digest)
    assert.equal(row.hash.index,site.index)
    assert.equal(row.hash.kind,site.site.kind)
    assert.equal(sealed.packed,site.packed)
    assert.equal(sealed.exit,0)
    assert.equal(row.transaction,signed.cellscript[row.step].tx_hash)
    assert.equal('0x'+sealed.cycles.toString(16),signed.cellscript[row.step].cycles)
}
console.log(mode,'matched all five preflight paths to signed executions and wallet selections')
