// SPDX-License-Identifier: MIT
//! Bind each wallet decision to one checked call in the parent Lock.
use super::*;
use cellscript_artifact_checker::{
    CKB_HASH_PERSONALIZATION,
    code_origin::SuppliedInputCell,
    transcript::{
        Span,
        execution::{Expected, Program},
        message::{Frame, Mode, Part, SigningTranscript},
    },
};
use ckb_vm::{CoreMachine, Memory};
use std::{cell::RefCell, rc::Rc, sync::Arc};

fn revocation(tx: &packed::Transaction, lock: &packed::Script) -> Result<SigningTranscript> {
    let raw = tx.as_reader().raw();
    let output = raw.outputs().get(0).context("output")?;
    let data = raw.outputs_data().get(0).context("data")?;
    let args = lock.args().raw_data();
    let witness = tx.witnesses().get(0).context("witness")?.raw_data();
    let mut parts = Vec::new();
    for bytes in [output.as_slice(), data.as_slice()] {
        let offset = (bytes.as_ptr() as usize).checked_sub(tx.as_slice().as_ptr() as usize).context("offset")?;
        parts.push(Part { frame: Frame::Raw, span: Span { offset: offset.try_into()?, length: bytes.len().try_into()? } });
    }
    Ok(SigningTranscript {
        mode: Mode::Blake2b256 { personalization: CKB_HASH_PERSONALIZATION.to_vec() },
        parts,
        prefix: vec![],
        suffix: [args.get(..28).context("args")?, witness.get(17..25).context("number")?].concat(),
    })
}

pub(super) fn measure(
    ctx: &Vm,
    tx: &packed::Transaction,
    name: &str,
    sealed: bool,
    digest: [u8; 32],
    files: &[Vec<u8>],
    malformed: bool,
) -> Result<cost_trace::ExecutionTrace> {
    let (pkg, loaded, site) = match name {
        "funded" | "second" => ("funding", &files[3], 0),
        "partial" | "close" => ("commitment", &files[4], 1),
        "revoked" => ("commitment", &files[4], 0),
        _ => bail!("unknown transition"),
    };
    let previous = tx.raw().inputs().get(0).context("input")?.previous_output();
    let (output, data) = ctx.get_cell(&previous).context("resolved input")?;
    let lock = output.lock();
    let supplied = [SuppliedInputCell { out_point: previous.as_slice().try_into()?, output: output.as_slice(), data: &data }];
    let transcript;
    let expectation = if name == "revoked" {
        transcript = revocation(tx, &lock)?;
        Expected::Packed { site, transcript: &transcript }
    } else {
        Expected::RawWithoutCellDeps { site, lock_hash: lock.calc_script_hash().unpack(), supplied: &supplied }
    };
    let read = |s: &str| fs::read(root().join(format!("target/artifacts/{pkg}-independent.elf.{s}.json")));
    let (_, program) = Program::admit(loaded, &read("meta")?, &read("lowering")?, &read("sourcemap")?, &Default::default())?;
    let program = Arc::new(program);
    let location = program.locations().get(site).context("caller")?;
    let shared = Rc::new(RefCell::new(program.capture(loaded, tx.as_slice(), 1)?));
    let probe = shared.clone();
    let trace = cost_trace::with_root_observer(
        Box::new(move |machine, pc| {
            let registers: [u64; 32] = machine.registers().try_into().unwrap();
            probe
                .borrow_mut()
                .step(pc, &registers, |address, target| {
                    let Ok(bytes) = machine.memory_mut().load_bytes(address, target.len() as u64) else {
                        return false;
                    };
                    target.copy_from_slice(&bytes);
                    true
                })
                .expect("bounded signing ABI");
        }),
        || cost_trace::measure(ctx, &tx.clone().into_view(), &lock, ScriptGroupType::Lock, CEILING),
    );
    let result = Rc::into_inner(shared).context("live observer")?.into_inner().finish(tx.as_slice(), &[expectation]);
    if malformed {
        ensure!(result.is_err(), "accepted an unexecuted signing operation");
        return Ok(trace);
    }
    let review = result?;
    let [call] = review.calls.as_slice() else { bail!("expected one signing operation") };
    ensure!(call.site == site && call.digest == digest && hex0x(&review.packed_hash) == ckb_hash_hex(tx.as_slice()));
    let row = json!({
        "site":site, "entry":location.entry, "resume":location.resume, "artifact":review.artifact_hash,
        "packed":hex0x(&review.packed_hash), "descriptor":call.descriptor, "digest":hex0x(&call.digest),
        "exit":trace.exit_code, "cycles":trace.authoritative_cycles,
    });
    let file = Path::new(&std::env::var("RUN_DIR")?).join("vm.json");
    let mut rows: Value = if file.exists() { serde_json::from_slice(&fs::read(&file)?)? } else { json!({}) };
    let key = format!("{name}-{}", if sealed { "signed" } else { "blank" });
    if let Some(first) = rows.get(&key) {
        ensure!(first == &row, "preflight changed on replay");
    } else {
        rows[key] = row;
        fs::write(file, serde_json::to_string_pretty(&rows)? + "\n")?;
    }
    Ok(trace)
}
