// SPDX-License-Identifier: MIT
import {strict as assert} from 'node:assert'
import {readFileSync, writeFileSync} from 'node:fs'
import {pathToFileURL} from 'node:url'
import {resolve as path} from 'node:path'

const [dir, sdk, mode, base] = process.argv.slice(2)
const {pack, bytes, resolve} = await import(pathToFileURL(path(base,'wire.mjs')))
const read = file => JSON.parse(readFileSync(path(dir,file)))
const hex = data => '0x' + Buffer.from(data).toString('hex')
const saved = read('signed.json')
const oracle = read('oracle.json')
const prior = read(mode+'.json')
const results = []
const manifests = {}
for (const pkg of ['commitment','funding']) {
  const root = path(sdk,pkg+'-'+mode)
  const api = await import(pathToFileURL(path(root,'src/index.ts')))
  const manifest = JSON.parse(readFileSync(path(root,'cellscript-builder-manifest.json')))
  assert.equal(Boolean(manifest.verified_bundle_id), mode === 'independent')
  const sites = api.signingTranscripts
  assert.deepEqual(sites,manifest.signing_transcripts)
  assert.ok(sites.every(s=>s.entry===(s.kind==="packed" ? "helper:revoke" : "helper:validate")))
  assert.deepEqual(sites.map(site=>site.kind).sort(),pkg==='funding'
    ? ['raw-without-cell-deps'] : ['packed','raw-without-cell-deps'])
  manifests[pkg] = {artifact:manifest.artifact_hash,api,sites,
    raw:sites.findIndex(site=>site.kind==='raw-without-cell-deps'),
    packed:sites.findIndex(site=>site.kind==='packed')}
}

// Resolve both Molecule ranges and the dynamic suffix independently of
// the generated SDK. The first output-data item includes its u32 count.
function revocation(tx, input) {
  const packed = pack(tx)
  const offset = (data, base, index) => base + data.readUInt32LE(base+4+4*index)
  const raw = offset(packed,0,0)
  const output = offset(packed,offset(packed,raw,4),0)
  const data = offset(packed,offset(packed,raw,5),0)
  const script = offset(input.output,0,1)
  const args = offset(input.output,script,2) + 4
  const suffix = Buffer.concat([input.output.subarray(args,args+28),bytes(tx.witnesses[0]).subarray(17,25)])
  assert.equal(suffix.length,36)
  return {personalization:Buffer.from('ckb-default-hash'),prefix:Buffer.alloc(0),suffix,spans:[
    {offset:output,length:packed.readUInt32LE(output)},
    {offset:data,length:4+packed.readUInt32LE(data)}
  ]}
}

for (const [i,{arm,step,lock,digest,packed,group,next}] of oracle.entries()) {
  if (step==='opening') continue // Ordinary secp route checked in check.mjs.
  const channel = saved[arm]
  const {tx} = channel[step]
  const cells = resolve(tx,[saved.opening,...Object.values(channel)])
  const pkg = ['partial','close','revoked'].includes(step) ? 'commitment' : 'funding'
  const {api,sites,raw,packed:gather,artifact} = manifests[pkg]
  const checkRaw = (body,inputs=cells) => api.reviewRawTransactionSite(raw,pack(body),inputs,bytes(lock))
  const result = checkRaw(tx)
  assert.equal('0x'+result.packed_hash,packed)
  const stale = structuredClone(cells)
  stale[group].out_point[0] ^= 1
  assert.throws(()=>checkRaw(tx,stale))
  const altered = structuredClone(tx)
  altered.outputs_data[0] += '00'
  let review
  if (step==='revoked') {
    assert.notEqual(hex(result.digest),digest)
    const check = body => api.reviewPackedTranscript(gather,pack(body),revocation(body,cells[group]))
    assert.throws(()=>api.reviewRawTransactionSite(gather,pack(tx),cells,bytes(lock)))
    assert.throws(()=>api.reviewPackedTranscript(raw,pack(tx),revocation(tx,cells[group])))
    const signed = check(tx)
    assert.equal('0x'+signed.digest,digest)
    assert.notEqual(check(altered).digest,signed.digest)
    const later = structuredClone(tx)
    const witness = bytes(tx.witnesses[0])
    witness.writeBigUInt64BE(witness.readBigUInt64BE(17)+1n,17)
    later.witnesses[0] = hex(witness)
    assert.equal('0x'+check(later).digest,next)
    review = {index:gather,descriptor:signed.descriptorHash,reads:signed.reads,suffix:signed.suffix}
  } else {
    assert.equal(hex(result.digest),digest)
    assert.equal(result.descriptor,prior[i].descriptor)
    assert.deepEqual(result.coverage.updates,prior[i].updates)
    assert.notEqual(hex(checkRaw(altered).digest),digest)
    review = {index:raw,descriptor:result.descriptor}
  }
  results.push({arm,step,group,lock,digest,packed,pkg,artifact,site:sites[review.index],...review})
}
assert.equal(results.length,12)
assert.equal(results.filter(row=>row.site.kind==='packed').length,2)
writeFileSync(path(dir,'sites-'+mode+'.json'),JSON.stringify(results,null,2)+'\n')
console.log(mode,'10 raw and 2 packed signing operations match the independent reference')
