// SPDX-License-Identifier: MIT
//! Replay each accepted and rejected signed spend with the script scheduler.
use super::*;
use ckb_testtool::ckb_script::ScriptGroupType;

fn measure(
    ctx: &Vm,
    saved: &Value,
    label: &str,
    tx: &Value,
    code: usize,
    exit: i8,
    node_cycles: Option<&Value>,
) -> Result<Value> {
    let tx = packed_tx(tx)?;
    let inputs = tx.raw().inputs();
    ensure!(inputs.len() == 1);
    let input = ctx.get_cell(&inputs.get(0).unwrap().previous_output()).context("resolved input")?.0;
    ensure!(hex0x(input.lock().code_hash().as_slice()) == saved["code_hashes"][code]);
    let trace = cost_trace::measure(ctx, &tx.clone().into_view(), &input.lock(), ScriptGroupType::Lock, CEILING);
    ensure!(trace.status == "measured" && trace.exit_code == Some(exit), "{label} {:?}", trace.unavailable_reason);
    let cycles = trace.authoritative_cycles.context("measured cycles")?;
    ensure!(trace.stepped_cycles == Some(cycles));
    if let Some(node) = node_cycles {
        ensure!(*node == format!("0x{cycles:x}"));
    }
    let funding = matches!(code, 1 | 3);
    let called = matches!(exit, 0 | 23 | 110);
    ensure!(trace.vms.len() == 1 + usize::from(called), "{label} unexpected verifier count");
    let mut vms = vec![];
    for (i, vm) in trace.vms.iter().enumerate() {
        let program = if i == 0 { code } else { 0 };
        ensure!(saved["sha256"][program] == format!("0x{}", vm.program_sha256));
        let (id, generation) = if funding { (0, i as u64) } else { (i as u64, 0) };
        ensure!((vm.vm_id, vm.generation) == (id, generation));
        let instructions = vm.pcs.values().map(|p| p.instruction_cycles).sum::<u64>();
        let synchronous = vm.pcs.values().map(|p| p.synchronous_syscall_cycles).sum::<u64>();
        vms.push(json!({"id":id,"generation":generation,"sha256":vm.program_sha256,"version":vm.vm_version,
            "instruction_cycles":instructions,"synchronous_syscall_cycles":synchronous,"syscalls":vm.syscalls,
            "stack_bytes":vm.observed_stack_bytes,"touched_bytes":vm.touched_guest_page_bytes}));
    }
    Ok(json!({"label":label,"exit":exit,"tx_hash":hex0x(tx.calc_tx_hash().as_slice()),
        "witness_hash":hex0x(&blake2b_256(tx.witnesses().as_slice())),"group_cycles":cycles,
        "scheduler_and_loading_cycles":trace.scheduler_and_loading_cycles,"vms":vms}))
}

#[test]
fn signed_group_costs() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let saved: Value = serde_json::from_slice(&fs::read(root.join("docs/signed.json"))?)?;
    let ctx = verified_context(saved.clone())?;
    let mut report = json!({});
    for (name, first) in [("original", 1), ("cellscript", 3)] {
        let channel = &saved[name];
        let mut rows = vec![];
        for step in ["funded", "second", "reordered", "partial", "close", "revoked"] {
            let code = first + usize::from(matches!(step, "partial" | "close" | "revoked"));
            let receipt = &channel[step];
            let cycles = if step == "reordered" { &receipt["result"]["cycles"] } else { &receipt["cycles"] };
            rows.push(measure(&ctx, &saved, step, &receipt["tx"], code, 0, Some(cycles))?);
        }
        for row in channel["rejected"].as_array().context("controls")? {
            let label = row["result"]["label"].as_str().context("label")?;
            let code = first + usize::from(!label.starts_with("funding "));
            let exit = i8::try_from(row["result"]["expected"]["error_code"].as_i64().context("exit")?)?;
            rows.push(measure(&ctx, &saved, label, &row["tx"], code, exit, None)?);
        }
        ensure!(rows.len() == 18);
        report[name] = json!(rows);
    }
    fs::write(root.join("target/signed-groups.json"), serde_json::to_string_pretty(&report)? + "\n")?;
    Ok(())
}
