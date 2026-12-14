// SPDX-License-Identifier: MIT
// Link an admitted transcript to the runtime call in one Fiber Lock ELF.
import assert from 'node:assert/strict'
import {readFileSync, writeFileSync} from 'node:fs'
const read = path => JSON.parse(readFileSync(path))
const one = values => { assert.equal(values.length, 1); return values[0] }
const symbols = new Map([
  ['raw-without-cell-deps', '__ckb_raw_transaction_hash_without_cell_deps'],
  ['packed', '__ckb_transaction_blake2b_gather'],
])

function locate(image, site, index) {
  const {entries, blocks, edges, typed_semantics} = image
  const symbol = symbols.get(site.kind)
  assert.ok(symbol)
  const entry = one(typed_semantics.entries.filter(e => e.id === site.entry))
  const owner = one(entry.blocks.filter(b => b.id === site.block))
  const op = one(owner.operations.filter(item => item.index === site.operation))
  assert.equal(op.opcode, 'call')
  assert.equal(op.call.target, symbol)
  assert.equal(op.call.contract, 'versioned-runtime-helper')
  assert.deepEqual(op.destinations, [site.digest])
  const operands = site.kind === 'packed' ? [site.offsets, site.lengths, site.prefix, site.suffix] : []
  assert.deepEqual(op.operands.map(value => value.local), operands)

  const runtime = one(entries.filter(e => e.name === symbol && e.kind === 'runtime'))
  const get = id => one(blocks.filter(b => b.id === id))
  const block = get(runtime.entry_block)
  assert.equal(block.owner_entry, runtime.id)
  assert.equal(block.machine_label, symbol)
  assert.ok(block.reachable)
  const edge = one(edges.filter(e => e.to === block.id && e.kind === 'call'))
  const caller = get(edge.from)
  // The final machine fragment need not carry the source block number.
  // Require one predecessor at each split, all inside this helper.
  const seen = new Set()
  let current = caller
  for (;;) {
    assert.ok(!seen.has(current.id))
    seen.add(current.id)
    assert.ok(current.reachable)
    assert.equal(current.owner_entry, site.entry)
    if (current.lowering_block_id !== null) break
    const pred = one(edges.filter(e => e.to === current.id))
    assert.ok(['conditional-taken', 'conditional-fallthrough'].includes(pred.kind))
    current = get(pred.from)
  }
  assert.equal(current.lowering_block_id, site.block)
  assert.match(current.typed_block_hash, /^[0-9a-f]{64}$/)
  return {index, site, pc: block.range.start, caller: caller.range, path: [...seen]}
}

for (const pkg of ['funding', 'commitment']) {
  const path = 'target/artifacts/' + pkg + '.elf'
  const meta = read(path + '.meta.json')
  const image = read(path + '.lowering.json')
  const {artifact_hash} = image
  assert.equal(artifact_hash, meta.artifact_hash)
  assert.equal(image.typed_semantics_hash, meta.typed_semantics_hash)
  const sites = meta.runtime.signing_transcripts
  assert.equal(sites.length, pkg === 'funding' ? 1 : 2)
  const mapped = sites.map((site, index) => locate(image, site, index))
  assert.equal(new Set(mapped.map(m => m.pc)).size, mapped.length)
  for (const {site, index, path: chain} of mapped) {
    assert.throws(() => locate(image, {...site, operation: site.operation + 1}, index))
    assert.throws(() => locate(image, {...site, digest: site.digest + 1}, index))
    if (site.kind !== 'packed') continue
    assert.ok(chain.length > 1)
    assert.throws(() => locate(image, {...site, lengths: site.offsets}, index))
    const edge = image.edges.find(e => e.to === chain[0])
    const duplicate = {...image, edges: [...image.edges, edge]}
    assert.throws(() => locate(duplicate, site, index))
    for (const change of [{owner_entry: 'helper:other'}, {lowering_block_id: site.block + 1}, {reachable: false}]) {
      const blocks = image.blocks.map(b => b.id === chain[1] ? {...b, ...change} : b)
      assert.throws(() => locate({...image, blocks}, site, index))
    }
  }
  writeFileSync(path + '.calls.json', JSON.stringify({artifact_hash, mapped}, null, 2) + '\n')
}
