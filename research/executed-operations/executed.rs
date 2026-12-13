// SPDX-License-Identifier: MIT
//! Compare the VM trace to independently derived transaction fields and two wallet records.
use super::*;
use crate::{cost_trace, observe};
use ckb_testtool::ckb_script::ScriptGroupType;
use sha2::{Digest, Sha256};

fn read(file: impl AsRef<Path>) -> Result<Value> {
    Ok(serde_json::from_slice(&fs::read(file)?)?)
}

fn one(rows: &Value, select: impl Fn(&Value) -> bool) -> Result<&Value> {
    let mut matches = rows.as_array().context("rows")?.iter().filter(|v| select(v));
    let row = matches.next().context("row missing")?;
    ensure!(matches.next().is_none());
    Ok(row)
}

fn check_packed(tx: &packed::Transaction, lock: &packed::Script, call: &Value) -> Result<()> {
    let raw = tx.as_reader().raw();
    let output = raw.outputs().get(0).context("first output")?;
    let data = raw.outputs_data().get(0).context("first data")?;
    let suffix = [&lock.args().raw_data()[..28], &tx.witnesses().get(0).context("first witness")?.raw_data()[17..25]].concat();
    let starts = [output.as_slice(), data.as_slice()].map(|s| s.as_ptr() as usize - tx.as_slice().as_ptr() as usize);
    ensure!(call["offsets"] == json!(starts));
    ensure!(call["lengths"] == json!([output.as_slice().len(), data.as_slice().len()]));
    ensure!(call["prefix"] == "0x" && call["suffix"] == hex0x(&suffix));
    ensure!(call["digest"] == ckb_hash_hex(&[output.as_slice(), data.as_slice(), &suffix].concat()));
    Ok(())
}

#[test]
fn executed_operations() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    for trial in ["one", "two"] {
        let dir = root.join("research/typed-signing").join(trial);
        let signed = read(dir.join("signed.json"))?;
        let ctx = verified_context(signed.clone())?;
        let channel = &signed["cellscript"];
        let sites = read(dir.join("sites.json"))?;
        let bound = read(root.join(format!("research/lock-bindings/{trial}.json")))?;
        let mut rows = Vec::new();
        let mut measure = |label: &str, raw: &Value, expected: i8, cycles: Option<&Value>| -> Result<()> {
            let tx = packed_tx(raw)?;
            let inputs = tx.raw().inputs();
            ensure!(inputs.len() == 1);
            let lock = ctx.get_cell(&inputs.get(0).unwrap().previous_output()).context("resolved input")?.0.lock();
            let hash = hex0x(lock.code_hash().as_slice());
            let program = one_program(&signed, &hash)?;
            let pkg = if program == 3 { "funding" } else { "commitment" };
            let manifest = read(root.join(format!("target/artifacts/{pkg}.elf.calls.json")))?;
            ensure!(hash == format!("0x{}", manifest["artifact_hash"].as_str().context("hash")?));
            let mapped = manifest["mapped"].as_array().context("call map")?;
            observe::begin(mapped);
            let trace = cost_trace::measure(&ctx, &tx.clone().into_view(), &lock, ScriptGroupType::Lock, CEILING);
            let calls = observe::finish();
            ensure!(trace.status == "measured" && trace.exit_code == Some(expected), "{label}: {:?}", trace.unavailable_reason);
            let total = trace.authoritative_cycles.context("group cycles")?;
            ensure!(trace.stepped_cycles == Some(total));
            let vm = &trace.vms[0];
            ensure!((vm.vm_id, vm.generation) == (0, 0));
            ensure!(signed["sha256"][program] == format!("0x{}", vm.program_sha256));
            let auth = matches!(expected, 0 | 110);
            ensure!(trace.vms.len() == 1 + usize::from(auth));
            if auth {
                ensure!(signed["sha256"][0] == format!("0x{}", trace.vms[1].program_sha256));
            }
            let packed_hash = ckb_hash_hex(tx.as_slice());
            let tx_hash = hex0x(tx.calc_tx_hash().as_slice());
            if let Some(node) = cycles {
                ensure!(*node == format!("0x{total:x}"));
                let [call] = calls.as_slice() else { bail!("expected one completed hash call") };
                let site = one(&sites, |r| r["step"] == label && r["arm"] == "cellscript")?;
                ensure!(site["artifact"] == manifest["artifact_hash"] && site["packed"] == packed_hash);
                ensure!(site["lock"] == ckb_hash_hex(lock.as_slice()) && site["pkg"] == pkg);
                let index = call["index"].as_u64().context("index")? as usize;
                ensure!(site["site"] == mapped[index]["site"] && site["index"] == index && site["digest"] == call["digest"]);
                let request = one(&bound, |r| r["step"] == label)?;
                ensure!(request["transaction"] == tx_hash && request["sha256"] == hex::encode(Sha256::digest(tx.as_slice())));
                ensure!(request["bindings"].as_array().context("bindings")?.len() == 2);
                for mode in ["developer", "architect"] {
                    let checked = one(&request["bindings"], |r| r["mode"] == mode)?;
                    ensure!(checked["digest"] == call["digest"] && checked["operation"] == site["descriptor"]);
                }
            } else {
                ensure!(calls.len() == usize::from(label == "funding signature"));
            }
            for call in &calls {
                if call["kind"] == "packed" {
                    ensure!(label == "revoked");
                    check_packed(&tx, &lock, call)?;
                } else {
                    ensure!(label != "revoked" && call["digest"] == hex0x(&message(raw)?));
                }
            }
            for map in mapped {
                let pc = map["pc"].as_u64().context("pc")?;
                ensure!(vm.pcs.get(&pc).map_or(0, |c| c.attempts) == calls.iter().filter(|v| v["pc"] == pc).count() as u64);
            }
            rows.push(json!({"label":label,"lock":ckb_hash_hex(lock.as_slice()),"program":vm.program_sha256,
                "transaction":tx_hash,"packed":packed_hash,"calls":calls,"exit":expected,"cycles":total,
                "instructions":vm.instructions.values().sum::<u64>(),"parent_instruction_cycles":vm.pcs.values().map(|p|p.instruction_cycles).sum::<u64>(),
                "parent_sync_cycles":vm.pcs.values().map(|p|p.synchronous_syscall_cycles).sum::<u64>(),
                "syscalls":vm.syscalls,"parent_stack_bytes":vm.observed_stack_bytes,"scheduler_and_loading":trace.scheduler_and_loading_cycles,
                "child_instruction_and_sync_cycles":trace.vms.iter().skip(1).flat_map(|v|v.pcs.values()).map(|p|p.instruction_cycles+p.synchronous_syscall_cycles).sum::<u64>()}));
            Ok(())
        };
        for step in ["funded", "second", "reordered", "partial", "close", "revoked"] {
            let row = &channel[step];
            let node = if step == "reordered" { &row["result"]["cycles"] } else { &row["cycles"] };
            measure(step, &row["tx"], 0, Some(node))?;
        }
        for row in channel["rejected"].as_array().context("controls")? {
            let result = &row["result"];
            measure(
                result["label"].as_str().context("label")?,
                &row["tx"],
                i8::try_from(result["expected"]["error_code"].as_i64().context("code")?)?,
                None,
            )?;
        }
        ensure!(rows.len() == 14);
        fs::write(root.join(format!("target/{trial}.json")), serde_json::to_string_pretty(&rows)? + "\n")?;
    }
    Ok(())
}

fn one_program(record: &Value, hash: &str) -> Result<usize> {
    match (record["code_hashes"][3] == hash, record["code_hashes"][4] == hash) {
        (true, false) => Ok(3),
        (false, true) => Ok(4),
        _ => bail!("missing or ambiguous translated Lock"),
    }
}
