// SPDX-License-Identifier: MIT
//! Authorize the two materializations separately before requesting a single
//! protocol signature. Fresh and recorded proofs take the same path.
use super::*;
pub(super) use cellscript_ckb_adapter::signing::{
    Seal, SealField, SigningPlan, Writer,
    coverage::{Field, Profile, WitnessRange},
    raw_seal_schema,
};
use cellscript_ckb_adapter::{
    ProtocolBundleCellDepObservation as Dep, ProtocolBundleLiveCellObservation as Cell, ProtocolBundleReadyToSignEvidence as Prep,
    protocol_bundle_dependency_resolution_evidence, protocol_bundle_live_resolution_evidence, protocol_bundle_ready_to_sign_evidence,
    signing::{Authority, RequestTranscript, Response, Session, coverage::LockInput},
};
use ckb_types::core::TransactionView as Tx;

struct Guard<'a> {
    ctx: &'a Vm,
    prep: &'a Prep,
    tx: &'a Tx,
    writer: &'a Writer,
    digest: [u8; 32],
    participants: [PublicKey; 2],
    stage: &'a str,
}
impl Authority for Guard<'_> {
    fn authorize(&self, prep: &Prep, unsigned: &Tx, writers: &[Writer]) -> Result<()> {
        ensure!(
            prep == self.prep
                && unsigned.data().as_slice() == self.tx.data().as_slice()
                && writers == std::slice::from_ref(self.writer)
        );
        Ok(())
    }
    fn verify(&self, writer: &Writer, r: &Response, candidate: &Tx) -> Result<()> {
        ensure!(writer == self.writer && r.request.writer == 0 && r.request.message.digest()? == self.digest);
        let offset = writer.seal.offset as usize;
        let raw = candidate.witnesses().get(0).context("candidate witness")?.raw_data();
        let original = self.tx.witnesses().get(0).context("unsigned witness")?.raw_data();
        ensure!(raw.len() == original.len() && raw[..offset] == original[..offset] && raw[offset..] == r.seal);
        match self.stage {
            "partial" | "close" => recover(&r.seal, self.digest, self.participants[usize::from(self.stage == "close")]),
            _ => check_joint(&raw[offset - 32..], self.digest, &aggregate_key(self.participants)?),
        }
    }
    fn verify_final(&self, prep: &Prep, tx: &Tx) -> Result<()> {
        ensure!(self.prep == prep && tx.data().raw().as_slice() == self.tx.data().raw().as_slice());
        self.ctx.verify_tx(tx, CEILING)?;
        Ok(())
    }
}

fn cell(ctx: &Vm, out_point: packed::OutPoint) -> Result<Cell> {
    let (output, data) = ctx.get_cell(&out_point).context("unresolved outpoint")?;
    Ok(Cell { out_point, output, data })
}

pub(crate) fn sign(
    deploy: &Value,
    parent: &Value,
    tx: &mut Value,
    stage: &str,
    participants: [PublicKey; 2],
    source: &str,
    sign_once: impl FnOnce([u8; 32]) -> Result<Vec<u8>>,
) -> Result<()> {
    let dir = Path::new(&std::env::var("RUN_DIR")?).join(source);
    let work = dir.join(stage);
    let mut ctx = Vm::new_with_deterministic_rng();
    insert(&mut ctx, deploy)?;
    insert(&mut ctx, parent)?;
    let owner = match stage {
        "partial" | "close" => ckb_hash(&participants[usize::from(stage == "close")].serialize()),
        _ => ckb_hash(&aggregate_key(participants)?),
    };
    let (unsigned, evidence, writer) = super::bundle::materialize(&work, deploy, parent, tx, stage, owner);
    let writers = vec![writer.clone()];
    let cells = [cell(&ctx, unsigned.inputs().get(0).context("input")?.previous_output())?];
    let live_cells = [(cells[0].output.clone(), cells[0].data.clone())];
    let script = cells[0].output.lock();
    let site_index = usize::from(matches!(stage, "partial" | "close"));
    let mut pending = Vec::new();
    for (mode, ev) in ["developer", "architect"].into_iter().zip(&evidence) {
        let live = protocol_bundle_live_resolution_evidence(&unsigned, ev, "ckb_integration_test", GENESIS, &live_cells)?;
        let deps = ev
            .code_cell_dep_expectations
            .iter()
            .map(|d| {
                let i = d.transaction_cell_dep_index;
                let point = unsigned.cell_deps().get(i as usize).context("code")?.out_point();
                Ok(Dep { transaction_cell_dep_index: i, root: cell(&ctx, point)?, dep_group_members: vec![] })
            })
            .collect::<Result<Vec<_>>>()?;
        let dependencies = protocol_bundle_dependency_resolution_evidence(&unsigned, ev, &live, &deps)?;
        let prep = protocol_bundle_ready_to_sign_evidence(&unsigned, ev, &live, &dependencies)?;
        let manifest = fs::read(work.join(format!("{mode}-sdk/cellscript-builder-manifest.json")))?;
        let sites = ev.signing_sites(&ev.bundle_hash, "lock", &manifest)?;
        let arguments;
        let input = if stage == "revoked" {
            arguments = super::preflight::checked::revocation(&unsigned.data(), &script)?;
            let SigningPlan::Lock { profile, .. } = &writer.transcript else { bail!("profile") };
            LockInput::Packed { profile: profile.clone(), arguments: &arguments }
        } else {
            LockInput::RawWithoutCellDeps
        };
        let review = sites.review_lock(site_index, &unsigned, ev, &cells, input)?;
        let message = review.resolved.message;
        let digest = message.digest;
        let probe = super::preflight::observe_hash(&ctx, tx, stage, digest, false)?;
        ensure!(probe["hash"]["digest"] == hex0x(&digest));
        let guard = Guard { ctx: &ctx, tx: &unsigned, prep: &prep, writer: &writer, digest, participants, stage };
        let start = || Session::with_inputs(&guard, &prep, &unsigned, &cells, writers.clone());
        ensure!(start()?.finish().is_err());
        let ready = start()?.ready()?;
        let [req] = ready.as_slice() else { bail!("one writer expected") };
        ensure!(req.message.digest()? == digest && req.descriptor == message.descriptor);
        let RequestTranscript::Lock(scope) = &req.transcript else { bail!("Lock scope") };
        ensure!(**scope == message.coverage);
        pending.push((prep, req.clone(), digest));
    }
    ensure!(pending.len() == 2 && pending[0].1.session != pending[1].1.session);
    ensure!(pending[0].1.transcript == pending[1].1.transcript && pending[0].1.message == pending[1].1.message);
    let digest = pending[0].2;
    let seal = sign_once(digest)?;
    let mut results = Vec::new();
    let mut checkpoints = Vec::new();
    for (prep, request, _) in &pending {
        let guard = Guard { ctx: &ctx, tx: &unsigned, prep, writer: &writer, digest, participants, stage };
        let start = || Session::with_inputs(&guard, prep, &unsigned, &cells, writers.clone());
        let mut session = start()?;
        let empty = session.checkpoint()?;
        let response = Response { request: request.clone(), seal: seal.clone() };
        let mut wrong = response.clone();
        wrong.seal[0] ^= 1;
        ensure!(session.submit(wrong).is_err());
        ensure!(session.checkpoint()?.bytes == empty.bytes);
        session.submit(response)?;
        let checkpoint = session.checkpoint()?;
        ensure!(start()?.resume(&empty.bytes, &checkpoint.commitment).is_err());
        let restored = start()?.resume(&checkpoint.bytes, &checkpoint.commitment)?;
        ensure!(restored.ready()?.is_empty());
        let candidate = restored.finish()?;
        ensure!(candidate.data().as_slice() == session.finish()?.data().as_slice());
        results.push(candidate);
        checkpoints.push(checkpoint);
    }
    for (i, (prep, _, _)) in pending.iter().enumerate() {
        let guard = Guard { ctx: &ctx, tx: &unsigned, prep, writer: &writer, digest, participants, stage };
        let other = &checkpoints[1 - i];
        ensure!(
            Session::with_inputs(&guard, prep, &unsigned, &cells, writers.clone())?.resume(&other.bytes, &other.commitment).is_err()
        );
    }
    ensure!(results[0].data().as_slice() == results[1].data().as_slice());
    let candidate = &results[0];
    let raw = candidate.witnesses().get(0).context("signed")?.raw_data();
    tx["witnesses"][0] = json!(hex0x(&raw));
    ensure!(packed_tx(tx)?.as_slice() == candidate.data().as_slice());
    let row = json!({"step":stage,"digest":hex0x(&digest),"descriptor":pending[0].1.descriptor,
        "schema":raw_seal_schema(0,&writers)?,"writer":writer,"unsigned":ckb_hash_hex(unsigned.data().as_slice()),
        "signed":ckb_hash_hex(candidate.data().as_slice()),"cycles":ctx.verify_tx(candidate,CEILING)?});
    fs::write(dir.join(format!("{stage}.json")), serde_json::to_string_pretty(&row)? + "\n")?;
    Ok(())
}
