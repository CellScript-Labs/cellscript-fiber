// SPDX-License-Identifier: MIT
// Extract unambiguous machine call edges from independently admitted artifacts.
import {readFileSync,writeFileSync} from 'node:fs';
import {strict as assert} from 'node:assert';
const read = p => JSON.parse(readFileSync(p));
const one = xs => { assert.equal(xs.length,1); return xs[0] };
const symbols = new Map([
    ['raw-without-cell-deps','__ckb_raw_transaction_hash_without_cell_deps'],
    ['packed','__ckb_transaction_blake2b_gather'],
]);
for(const pkg of ['funding','commitment']) {
    const path = 'target/artifacts/'+pkg+'.elf';
    const meta = read(path+'.meta.json');
    const {artifact_hash,entries,blocks,edges} = read(path+'.lowering.json');
    assert.equal(artifact_hash,meta.artifact_hash);
    const sites = meta.runtime.signing_transcripts;
    assert.equal(sites.length,pkg==='funding'?1:2);
    const mapped = sites.map((site,index) => {
        const symbol = symbols.get(site.kind);
        assert.ok(symbol);
        const runtime = one(entries.filter(e=>e.name===symbol && e.kind==='runtime'));
        const block = one(blocks.filter(b=>b.id===runtime.entry_block));
        assert.equal(block.owner_entry,runtime.id);
        assert.equal(block.machine_label,symbol);
        const edge = one(edges.filter(e=>e.to===block.id && e.kind==='call'));
        const caller = one(blocks.filter(b=>b.id===edge.from));
        assert.equal(caller.owner_entry,site.entry);
        assert.equal(caller.lowering_block_id,site.block);
        assert.ok(caller.reachable && block.reachable);
        assert.equal(site.operation,0);
        return {index,site,pc:block.range.start,caller:caller.range};
    });
    assert.equal(new Set(mapped.map(m=>m.pc)).size,mapped.length);
    writeFileSync(path+'.calls.json',JSON.stringify({artifact_hash,mapped},null,2)+'\n');
}
