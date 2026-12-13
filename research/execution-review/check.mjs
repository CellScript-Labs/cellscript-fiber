// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {join} from 'node:path'
const [dir, mode] = process.argv.slice(2)
const read = name => JSON.parse(readFileSync(join(dir, name + '.json')))
const checked = read('vm')
const sites = read('sites-' + mode).filter(r => r.arm === 'cellscript')
assert.equal(Object.keys(checked).length, 10)
const callers = new Set()
for (const [file, stage] of [['before', 'blank'], ['after', 'signed']]) {
    const rows = read(file)
    assert.deepEqual(rows.map(r => r.step), ['funded', 'second', 'partial', 'close', 'revoked'])
    for (const r of rows) {
        const [wallet] = sites.filter(w => w.step === r.step)
        const actual = checked[r.step + '-' + stage]
        assert.deepEqual(actual, {
            artifact: wallet.artifact,
            site: wallet.index,
            digest: wallet.digest,
            descriptor: wallet.descriptor,
            entry: r.hash.pc,
            resume: r.hash.return,
            packed: r.packed,
            cycles: r.cycles,
            exit: r.exit,
        })
        callers.add([actual.artifact, actual.entry, actual.resume].join('/'))
    }
}
assert.equal(callers.size, 3)
console.log(mode, 'matched ten VM records to three admitted Lock call locations')
