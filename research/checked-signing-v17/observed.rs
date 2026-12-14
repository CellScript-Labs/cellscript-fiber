// SPDX-License-Identifier: MIT
//! Bind each wallet decision to one checked call in the parent Lock.
use super::*;
use crate::cost_trace;
use cellscript_artifact_checker::{
    CKB_HASH_PERSONALIZATION,
    code_origin::SuppliedInputCell,
    transcript::{
        Span,
        execution::{Expected, Program},
        message::{Frame, Mode, Part, SigningTranscript},
    },
};
use ckb_testtool::ckb_script::ScriptGroupType;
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
        parts.push(Part {
            frame: Frame::Raw,
            span: Span { offset: offset.try_into()?, length: bytes.len().try_into()? },
        });
    }
    Ok(SigningTranscript {
        mode: Mode::Blake2b256 { personalization: CKB_HASH_PERSONALIZATION.to_vec() },
        parts,
        prefix: vec![],
        suffix: [args.get(..28).context("args")?, witness.get(17..25).context("number")?].concat(),
    })
}
fn blank(tx: &Value, name: &str) -> Result<Value> {
    let mut tx = tx.clone();
    let mut bytes = signed(&tx, 0)?;
    let size = if matches!(name, "partial" | "close") { 65 } else { 64 };
    let start = bytes.len().checked_sub(size).context("missing seal")?;
    bytes[start..].fill(0);
    tx["witnesses"][0] = json!(hex0x(&bytes));
    Ok(tx)
}

pub(super) fn check(
    root: &Path,
    ctx: &Vm,
    name: &str,
    raw: &Value,
    operation: &Value,
    target: &Value,
    total: u64,
) -> Result<Value> {
    let pkg = operation["pkg"].as_str().context("package")?;
    let site = operation["index"].as_u64().context("index")? as usize;
    let loaded = fs::read(root.join(format!("target/artifacts/{pkg}.elf")))?;
    let loaded = loaded.as_slice();
    let read = |s: &str| fs::read(root.join(format!("target/artifacts/{pkg}.elf.{s}.json")));
    let (_, program) =
        Program::admit(loaded, &read("meta")?, &read("lowering")?, &read("sourcemap")?, &Default::default())?;
    let program = Arc::new(program);
    let location = program.locations().get(site).context("caller")?;
    ensure!(location.entry == target["pc"] && location.resume == target["return"]);
    ensure!(program.artifact_hash() == operation["artifact"]);
    let empty = blank(raw, name)?;
    let bad = flip(&empty, 4)?;
    let mut evidence = json!({});
    for (stage, item) in [("malformed", &bad), ("blank", &empty), ("signed", raw)] {
        let packed = packed_tx(item)?;
        let tx = &packed;
        let previous = tx.raw().inputs().get(0).context("input")?.previous_output();
        let (output, data) = ctx.get_cell(&previous).context("resolved input")?;
        let lock = output.lock();
        let supplied =
            [SuppliedInputCell { out_point: previous.as_slice().try_into()?, output: output.as_slice(), data: &data }];
        let transcript;
        let expectation = if name == "revoked" {
            transcript = revocation(tx, &lock)?;
            Expected::Packed { site, transcript: &transcript }
        } else {
            Expected::RawWithoutCellDeps { site, lock_hash: lock.calc_script_hash().unpack(), supplied: &supplied }
        };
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
        let result =
            Rc::into_inner(shared).context("live observer")?.into_inner().finish(tx.as_slice(), &[expectation]);
        ensure!(trace.status == "measured" && trace.authoritative_cycles.is_some());
        ensure!(trace.authoritative_cycles == trace.stepped_cycles);
        let vm = trace.vms.first().context("no parent")?;
        ensure!((vm.vm_id, vm.generation) == (0, 0));
        ensure!(sha256_hex(loaded) == format!("0x{}", vm.program_sha256));
        let exit = trace.exit_code.context("exit")?;
        let attempts =
            program.locations().iter().map(|loc| vm.pcs.get(&loc.entry).map_or(0, |x| x.attempts)).sum::<u64>();
        let mut row = json!({"exit":exit,"cycles":trace.authoritative_cycles,
            "packed":ckb_hash_hex(tx.as_slice()),"attempts":attempts});
        if stage == "malformed" {
            ensure!(attempts == 0 && result.is_err());
            let header_error = match pkg {
                "funding" => 7,
                "commitment" => 14,
                _ => bail!("unrecognized package"),
            };
            ensure!(exit == header_error && trace.vms.len() == 1, "{name} exit {exit}, vms {}", trace.vms.len());
        } else {
            ensure!(attempts == 1 && trace.vms.len() == 2);
            ensure!(
                format!("0x{}", trace.vms[1].program_sha256)
                    == sha256_hex(&fs::read(root.join(".deps/fiber/deps/auth"))?)
            );
            let review = result?;
            let [call] = review.calls.as_slice() else { bail!("wrong call count") };
            ensure!(call.site == site && hex0x(&call.digest) == operation["digest"]);
            ensure!(hex0x(&review.packed_hash) == row["packed"]);
            ensure!(review.artifact_hash == operation["artifact"]);
            if stage == "signed" {
                ensure!(exit == 0 && trace.authoritative_cycles == Some(total));
                ensure!(row["packed"] == operation["packed"]);
            } else {
                let expected = if pkg == "funding" { 110 } else { 23 };
                ensure!(exit == expected && row["packed"] != operation["packed"]);
            }
            row["signing"] = json!({"digest":hex0x(&call.digest),"site":call.site,"descriptor":call.descriptor,
                "entry":location.entry,"resume":location.resume,"reads":call.transaction_reads,"bytes":call.transaction_bytes});
        }
        evidence[stage] = row;
    }
    ensure!(evidence["blank"]["signing"] == evidence["signed"]["signing"]);
    Ok(evidence)
}
