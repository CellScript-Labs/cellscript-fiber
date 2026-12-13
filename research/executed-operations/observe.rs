// SPDX-License-Identifier: MIT
//! Observe the parent VM only. Leave the ordinary verifier and syscall handlers intact.
use ckb_vm::{
    CoreMachine, Error, Memory,
    registers::{A0, A1, A2, A3, A4, RA},
};
use serde_json::{Value, json};
use std::cell::RefCell;

#[derive(Default)]
struct Probe {
    sites: Vec<Value>,
    return_to: Option<(u64, u64)>,
    events: Vec<Value>,
}

thread_local! {
    static PROBE: RefCell<Probe> = RefCell::new(Probe::default());
}

pub fn begin(sites: &[Value]) {
    assert!(!sites.is_empty());
    PROBE.with(|cell| *cell.borrow_mut() = Probe { sites: sites.to_vec(), ..Default::default() });
}

pub fn finish() -> Vec<Value> {
    PROBE.with(|cell| {
        let probe = cell.take();
        assert!(probe.return_to.is_none(), "incomplete hash call");
        probe.events
    })
}

fn vector(machine: &mut impl CoreMachine<REG = u64>, ptr: u64, width: u64) -> Result<Vec<u8>, Error> {
    let len = machine.memory_mut().load64(&ptr.checked_sub(8).unwrap())?;
    assert!(len <= 256 / width);
    if len == 0 {
        return Ok(Vec::new());
    }
    Ok(machine.memory_mut().load_bytes(ptr, len * width)?.to_vec())
}

pub fn step(machine: &mut impl CoreMachine<REG = u64>, pc: u64) -> Result<(), Error> {
    PROBE.with(|cell| {
        let mut probe = cell.borrow_mut();
        if let Some((ret, out)) = probe.return_to
            && pc == ret
        {
            assert_eq!(machine.registers()[A0], 0);
            let bytes = machine.memory_mut().load_bytes(out, 32)?;
            probe.events.last_mut().unwrap()["digest"] = json!(super::hex0x(&bytes));
            probe.return_to = None;
        }
        let Some(call) = probe.sites.iter().find(|v| v["pc"] == pc) else { return Ok(()) };
        assert!(probe.return_to.is_none() && probe.events.is_empty(), "unexpected repeated or nested operation");
        let regs = machine.registers();
        let ret = regs[RA];
        // The lowering block uniquely owns this call edge. RA points into that block.
        assert!(ret > call["caller"]["start"].as_u64().unwrap() && ret <= call["caller"]["end"].as_u64().unwrap());
        let mut event = json!({"index":call["index"], "pc":pc, "return":ret,"kind":call["site"]["kind"]});
        let out = if call["site"]["kind"] == "packed" {
            let [offsets, lengths, prefix, suffix, out] = [regs[A0], regs[A1], regs[A2], regs[A3], regs[A4]];
            for (field, ptr) in [("offsets", offsets), ("lengths", lengths)] {
                let bytes = vector(machine, ptr, 8)?;
                event[field] = json!(bytes.chunks_exact(8).map(|b| u64::from_le_bytes(b.try_into().unwrap())).collect::<Vec<_>>());
            }
            event["prefix"] = json!(super::hex0x(&vector(machine, prefix, 1)?));
            event["suffix"] = json!(super::hex0x(&vector(machine, suffix, 1)?));
            out
        } else {
            assert_eq!(call["site"]["kind"], "raw-without-cell-deps");
            regs[A3]
        };
        probe.events.push(event);
        probe.return_to = Some((ret, out));
        Ok(())
    })
}
