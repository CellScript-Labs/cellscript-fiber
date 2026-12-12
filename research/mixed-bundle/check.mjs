// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'

const read = file => JSON.parse(readFileSync(file, 'utf8'))
const [option] = process.argv.slice(2)
assert.ok([undefined, '--records-only'].includes(option))
const saved = read('research/failure-abi/signed.json')
const evidence = read('research/mixed-bundle/evidence.json')
const channel = saved.cellscript
const reversed = structuredClone(channel.funded.tx)
reversed.cell_deps.reverse()
assert.deepEqual(reversed, channel.reordered.tx)
assert.notEqual(evidence[0].transaction, evidence[2].transaction)
assert.notEqual(evidence[0].sha256, evidence[2].sha256)
assert.equal(evidence[0].witness_hash, evidence[2].witness_hash)
assert.equal(evidence.length, 6)

for (const [i, [stage, size, len, family, domain]] of [
  ['funded', 453, 112, 'funding', 'funding-no-cell-deps'],
  ['second', 453, 112, 'funding', 'funding-no-cell-deps'],
  ['reordered', 453, 112, 'funding', 'funding-no-cell-deps'],
  ['partial', 607, 157, 'commitment', 'settlement'],
  ['close', 460, 157, 'commitment', 'settlement'],
  ['revoked', 431, 121, 'commitment', 'revocation']
].entries()) {
  const r = evidence[i]
  const {tx, result, tx_hash, status} = channel[stage]
  const code = family === 'funding' ? 3 : 4
  const auth = stage === 'reordered' ? 0 : 1
  assert.equal(r.step, stage)
  assert.equal(r.auth_dep_index, auth)
  assert.equal(r.signing_domain, domain)
  assert.equal(r.witness_bytes, len)
  assert.equal(tx.witnesses.length, 1)
  assert.equal((tx.witnesses[0].length - 2) / 2, len)
  assert.equal(r.bytes, size)
  assert.equal(r.since, tx.inputs[0].since)
  assert.equal(r.since, stage === 'partial' ? '0xa003e80001000000' : '0x0')
  assert.equal(r.compiler_artifacts, 1)
  assert.equal(r.developer, 'compiled-source')
  assert.equal(r.architect, 'independent')
  assert.equal(r.wrong_script_rejected, true)
  assert.equal(r.stale_commitment_rejected, true)
  assert.equal(r.recipe.actions[stage].entry.script.code_hash, saved.code_hashes[code])
  assert.equal(tx.cell_deps[auth].out_point.index, '0x0')
  assert.equal(tx.cell_deps[auth].out_point.tx_hash, saved.deployment.tx_hash)
  if (stage === 'reordered') {
    assert.ok(BigInt(result.cycles) > 0n)
  } else {
    assert.equal(status.status, 'committed')
    assert.equal(tx_hash, r.transaction)
  }
  if (option === '--records-only') continue
  const dir = `target/mixed-review/${family}`
  const meta = read(`${dir}/metadata.json`)
  assert.equal(meta.runtime.proof_plan.length, code === 3 ? 29 : 140)
  assert.equal(meta.metadata_schema_version, 80)
  if (family === 'funding') {
    const [access] = meta.runtime.ckb_runtime_accesses.filter(r => r.syscall === 'EXEC')
    assert.deepEqual(access.provenance.index, {kind:'dynamic', binding:'selected'})
    assert.ok(!Object.hasOwn(access, 'index'))
    assert.ok(meta.runtime.proof_plan.some(p => p.feature === 'exec-process-replacement:CellDep#$selected'))
  }
  const effects = meta.locks[0].effects
  assert.deepEqual(effects.process_ops, code === 3 ? ['exec'] : ['spawn','wait'])
  assert.equal(effects.context_reads.length, code === 3 ? 6 : 16)
  assert.ok(effects.context_reads.some(r => r.access === 'witness'))
  for (const mode of ['developer','architect']) {
    const sdk = await import(`../../${dir}/${mode}-sdk/src/index.ts`)
    assert.deepEqual(sdk.entryWitnessContracts.entries, [{kind: 'lock', name: 'unlock', params: []}])
    assert.equal(sdk.encodeLockEntryWitness('unlock', []).length, 0)
    assert.throws(() => sdk.encodeLockEntryWitness('unlock', [1]))
    const input = read(`${dir}/${stage}-${mode}.json`)
    assert.deepEqual(input.transaction.witnesses.map(w => w.raw.bytes), tx.witnesses)
    assert.deepEqual(input.transaction.cell_deps.map(d => d.out_point.index), tx.cell_deps.map(d => Number(d.out_point.index)))
    assert.deepEqual(input.artifacts[0].deployment.script, input.transaction.inputs[0].lock)
    assert.equal(input.artifacts[0].deployment.code_cell_dep.out_point.index, code)
    assert.equal(input.artifacts.length, 1)
  }
}
console.log(option ? 'Checked five signed spends and one dry-run control.' : 'Both generated SDKs require zero entry bytes. All six raw records and dependency orders agree.')
