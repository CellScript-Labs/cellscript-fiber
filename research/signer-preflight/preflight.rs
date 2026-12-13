// SPDX-License-Identifier: MIT
//! Check the actual Lock call before signing on the isolated development chain.
use super::*;
use crate::{cost_trace, observe};
use ckb_testtool::ckb_script::ScriptGroupType;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn observe_hash(ctx: &Vm, tx: &Value, name: &str, expected: [u8; 32], sealed: bool) -> Result<Value> {
    let packed = packed_tx(tx)?;
    let inputs = packed.raw().inputs();
    ensure!(inputs.len() == 1);
    let lock = ctx.get_cell(&inputs.get(0).unwrap().previous_output()).context("input")?.0.lock();
    let funding = matches!(name, "funded" | "second");
    let pkg = if funding { "funding" } else { "commitment" };
    let file = root().join(format!("target/artifacts/{pkg}.elf.calls.json"));
    let map: Value = serde_json::from_slice(&fs::read(file)?)?;
    let hash = hex0x(lock.code_hash().as_slice());
    ensure!(hash == format!("0x{}", map["artifact_hash"].as_str().context("program")?));
    let calls = map["mapped"].as_array().context("map")?;
    let files = load_files(root())?;
    let inspect = |tx: &Value| -> Result<_> {
        observe::begin(calls);
        let trace = cost_trace::measure(ctx, &packed_tx(tx)?.into_view(), &lock, ScriptGroupType::Lock, CEILING);
        let events = observe::finish();
        ensure!(
            trace.status == "measured"
                && trace.authoritative_cycles.is_some()
                && trace.authoritative_cycles == trace.stepped_cycles
        );
        let vm = trace.vms.first().context("parent")?;
        ensure!(vm.vm_id == 0 && vm.generation == 0);
        ensure!(sha256_hex(&files[if funding { 3 } else { 4 }]) == format!("0x{}", vm.program_sha256));
        for mapped in calls {
            let pc = mapped["pc"].as_u64().context("operation")?;
            ensure!(vm.pcs.get(&pc).map_or(0, |c| c.attempts) == events.iter().filter(|c| c["pc"] == pc).count() as u64);
        }
        Ok((trace, events))
    };
    if !sealed {
        let (negative, none) = inspect(&flip(tx, 4)?)?;
        ensure!(none.is_empty() && negative.exit_code == Some(5) && negative.vms.len() == 1);
    }
    let (trace, events) = inspect(tx)?;
    ensure!(trace.vms.len() == 2 && sha256_hex(&files[0]) == format!("0x{}", trace.vms[1].program_sha256));
    let exit = trace.exit_code.context("exit")?;
    ensure!((exit == 0) == sealed, "unexpected {name} result {exit}");
    let [event] = events.as_slice() else { bail!("ambiguous operation") };
    ensure!(event["digest"] == hex0x(&expected));
    if name == "revoked" {
        ensure!(event["kind"] == "packed" && event["index"] == 0);
        super::executed::check_packed(&packed, &lock, event)?;
    } else {
        ensure!(event["kind"] == "raw-without-cell-deps" && event["index"] == usize::from(!funding));
        ensure!(expected == message(tx)?);
    }
    Ok(json!({"step":name,"hash":event,"lock":ckb_hash_hex(lock.as_slice()),"transaction":hex0x(packed.calc_tx_hash().as_slice()),
        "packed":ckb_hash_hex(packed.as_slice()),"cycles":trace.authoritative_cycles,"exit":exit}))
}

pub(crate) fn before(deploy: &Value, parent: &Value, tx: &Value, name: &str, digest: [u8; 32]) -> Result<()> {
    let mut ctx = Vm::default();
    insert(&mut ctx, deploy)?;
    insert(&mut ctx, parent)?;
    ensure!(blank(tx, name)? == *tx);
    let row = observe_hash(&ctx, tx, name, digest, false)?;
    let file = Path::new(&std::env::var("RUN_DIR")?).join("before.json");
    let mut rows: Vec<Value> = if file.exists() { serde_json::from_slice(&fs::read(&file)?)? } else { vec![] };
    rows.push(row);
    fs::write(file, serde_json::to_string_pretty(&rows)? + "\n")?;
    Ok(())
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

#[test]
#[ignore = "needs an isolated CKB node"]
fn fresh() -> Result<()> {
    std::env::set_current_dir(root())?;
    crate::main()
}

#[test]
#[ignore = "needs a recorded trial"]
fn replay_probes() -> Result<()> {
    let dir = Path::new(&std::env::var("RUN_DIR")?).to_owned();
    let saved: Value = serde_json::from_slice(&fs::read(dir.join("signed.json"))?)?;
    let rows: Vec<Value> = serde_json::from_slice(&fs::read(dir.join("before.json"))?)?;
    ensure!(rows.len() == 5);
    let ctx = verified_context(saved.clone())?;
    let mut executed = Vec::new();
    for (name, row) in ["funded", "second", "partial", "close", "revoked"].into_iter().zip(rows) {
        let item = &saved["cellscript"][name];
        let tx = &item["tx"];
        let digest = decode_hex(row["hash"]["digest"].as_str().context("hash")?)?.try_into().unwrap();
        ensure!(observe_hash(&ctx, &blank(tx, name)?, name, digest, false)? == row);
        let signed = observe_hash(&ctx, tx, name, digest, true)?;
        ensure!(signed["transaction"] == row["transaction"] && signed["packed"] != row["packed"]);
        ensure!(signed["hash"] == row["hash"] && signed["lock"] == row["lock"]);
        ensure!(item["cycles"] == format!("0x{:x}", signed["cycles"].as_u64().context("cycles")?));
        executed.push(signed);
    }
    fs::write(dir.join("after.json"), serde_json::to_string_pretty(&executed)? + "\n")?;
    Ok(())
}
