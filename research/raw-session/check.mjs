// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import {existsSync, readFileSync, writeFileSync} from 'node:fs'
import {resolve} from 'node:path'
import {pathToFileURL} from 'node:url'
const [dir, sdk, mode] = process.argv.slice(2)
const read = name => JSON.parse(readFileSync(resolve(dir, name + '.json')))
const before = read('before')
const after = read('after')
const saved = read('signed')
const reviews = read(mode).filter(r => r.arm === 'cellscript')
const hex = bytes => '0x' + Buffer.from(bytes).toString('hex')
const rows = []
for (const [i, step] of ['funded', 'second', 'partial', 'close', 'revoked'].entries()) {
    const funding = i < 2
    const pkg = funding ? 'funding' : 'commitment'
    const {reviewSigningMessage} = await import(pathToFileURL(resolve(sdk, pkg + '-' + mode, 'src/index.ts')))
    const hash = data => hex(reviewSigningMessage(Uint8Array.from(data), {
        mode: {kind: 'blake2b256', personalization: [...Buffer.from('ckb-default-hash')]},
        parts: [{frame: 'raw', span: {offset: 0, length: data.length}}], prefix: [], suffix: []
    }).message.digest)
    const row = read('replay/' + step)
    if (existsSync(resolve(dir, 'live'))) assert.deepEqual(row, read('live/' + step))
    const {owner, verifier, policy, seal, executable} = row.writer
    const {artifact, schema_hash, signing_domain, commitment} = seal.field
    const offset = funding ? 48 : step === 'revoked' ? 57 : 92
    const width = offset === 92 ? 65 : 64
    const layout = funding ? 'prefix-pubkey-schnorr' : step === 'revoked' ?
        'prefix-revocation-schnorr' : 'prefix-settlement-recoverable'
    assert.equal(signing_domain, funding ? 'funding-no-cell-deps' : step === 'revoked' ? 'revocation' : 'settlement')
    assert.equal(schema_hash, hash(Buffer.from(layout)))
    assert.equal(artifact, 'lock')
    assert.equal(hex(policy), before[i].lock)
    assert.equal(hex(verifier), saved.code_hashes[0])
    assert.equal(hex(executable), saved.code_hashes[funding ? 3 : 4])
    const witness = Buffer.from(saved.cellscript[step].tx.witnesses[0].slice(2), 'hex')
    assert.equal(witness.length, offset + width)
    assert.equal(commitment, hash(witness.fill(0, offset)))
    const expected = {
        field: {kind: 'raw', artifact, schema_hash, signing_domain, commitment},
        slot: 0, offset, placeholder: width, minimum: width, maximum: width
    }
    assert.deepEqual(seal, expected)
    const schema = slot => hash(Buffer.from('cellscript-raw-seal-layout-v1\0' +
        JSON.stringify([0, [[0, owner, verifier, policy, slot]]])))
    assert.equal(row.schema, schema(expected))
    assert.notEqual(row.schema, schema({...expected, offset: offset - 1}))
    const [review] = reviews.filter(r => r.step === step)
    assert.equal(row.descriptor, review.descriptor)
    assert.equal(row.step, step)
    assert.equal(row.digest, review.digest)
    assert.equal(row.unsigned, before[i].packed)
    assert.equal(row.signed, after[i].packed)
    assert.equal(row.cycles, after[i].cycles)
    assert.equal(row.cycles, Number(saved.cellscript[step].cycles))
    rows.push(row)
}
writeFileSync(resolve(dir, 'sessions-' + mode + '.json'), JSON.stringify(rows, null, 2) + '\n')
console.log(mode, 'five exact raw reservations and signed transactions verified')
