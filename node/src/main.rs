//! Disposable, local-only replay. Never opens a wallet or a remote RPC endpoint.
use anyhow::{Context, Result, bail, ensure};
use cellscript_tools::ckb_devnet::*;
use ckb_types::{packed, prelude::*};
use secp256k1::{Message, Secp256k1, SecretKey};
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command, thread, time::Duration};

mod chain;

mod lifecycle;
#[cfg(test)]
mod receipts;
mod signing;
use chain::*;
use secp256k1::PublicKey;
use signing::*;

const FILES: [&str; 5] = [
    ".deps/fiber/deps/auth",
    "target/upstream.elf",
    "target/commitment-reference.elf",
    "target/artifacts/funding.elf",
    "target/artifacts/commitment.elf",
];
const AUTH: &str = "0x24cbc0576afd0bb1e73871363d4724d5a09f428c16090a0f2cb71de6a4221372";
const UNIT: u64 = 1000 * SHANNONS;
const SECP: &str = "0x709f3fda12f561cfacf92273c57a98fede188a3f1a59b1f888d113f9cce08649";

fn key() -> Result<SecretKey> {
    let mut buf = [0; 32];
    getrandom::fill(&mut buf)?;
    Ok(SecretKey::from_slice(&buf)?)
}
fn public(keys: &[SecretKey; 2]) -> [PublicKey; 2] {
    keys.map(|k| k.public_key(&Secp256k1::new()))
}
fn owner(pk: &PublicKey) -> Value {
    json!({"code_hash":SECP,"hash_type":"data","args":hex0x(&ckb_hash(&pk.serialize())[..20])})
}
fn dep(hash: &str, index: u64) -> Value {
    json!({"out_point":out_point(hash,index),"dep_type":"code"})
}
fn funding(code: &str, xonly: &[u8; 32]) -> Value {
    json!({"code_hash":code,"hash_type":"data2","args":hex0x(&ckb_hash(xonly)[..20])})
}
fn load_files(root: &Path) -> Result<Vec<Vec<u8>>> {
    let files = FILES.iter().map(|file| fs::read(root.join(file))).collect::<std::io::Result<Vec<_>>>()?;
    ensure!(ckb_hash_hex(&files[0]) == AUTH);
    Ok(files)
}

fn deploy(net: &mut CkbDevnet, base: &str, files: &[Vec<u8>], keys: &[SecretKey; 2]) -> Result<Value> {
    let mut outputs = vec![];
    let mut data = vec![];
    let mut capacity = 0;
    let miner = always_success_lock("0x");
    for code in files {
        let cap = (code.len() as u64 + 100) * SHANNONS;
        outputs.push(output(cap, &miner));
        data.push(hex0x(code));
        capacity += cap;
    }

    for pk in public(keys) {
        outputs.push(output(2 * UNIT, &owner(&pk)));
        capacity += 2 * UNIT;
        data.push("0x".into());
    }
    let funding = net.collect_spendable(capacity + UNIT)?;
    let inputs = funding_cells(&funding);
    outputs.push(output(funding["total_capacity"].as_u64().context("total")? - capacity, &miner));
    data.push("0x".into());
    let setup = transaction(inputs, outputs, data, vec![always_success_dep(base)], vec!["0x".into(); inputs.len()], vec![])?;
    commit(net, &setup, "deploy and fund both legs")
}

fn main() -> Result<()> {
    let repo = Path::new(".deps/ckb").canonicalize()?;
    let binary = Path::new(&std::env::var("CKB_BIN")?).canonicalize()?;
    let version = String::from_utf8(Command::new(&binary).arg("--version").output()?.stdout)?;
    let revision = include_str!("../ckb.rev").trim();
    ensure!(version.starts_with(&format!("ckb 0.207.0 ({} ", &revision[..7])), "unexpected CKB version {version}");
    let dir = fs::canonicalize(std::env::var("RUN_DIR")?)?;
    let files = load_files(Path::new("."))?;
    let mut net = CkbDevnet::new(repo, binary.clone(), dir.clone())?;
    net.start()?;
    let genesis = net.get_block_by_number(0)?;
    let cellbase = &genesis["transactions"][0];
    let base = cellbase["hash"].as_str().context("genesis cellbase hash")?;

    ensure!(ckb_hash_hex(&decode_hex(cellbase["outputs_data"][1].as_str().context("secp")?)?) == SECP);
    let keys = [key()?, key()?];
    let participants = public(&keys);
    ensure!(participants[0] != participants[1]);
    let aggregate = aggregate_key(participants)?;
    let mut deployment = deploy(&mut net, base, &files, &keys)?;
    let codes: Vec<_> = files.iter().map(|f| ckb_hash_hex(f)).collect();
    let outputs = [1, 1, 3, 3].map(|i| output(UNIT, &funding(&codes[i], &aggregate)));
    let mut tx = transaction(
        &[input(&deployment, 5), input(&deployment, 6)],
        outputs.to_vec(),
        vec!["0x".into(); 4],
        vec![dep(base, 1), dep(base, 3)],
        vec!["0x".into(); 2],
        vec![],
    )?;
    for (i, k) in keys.iter().enumerate() {
        sign(&mut tx, i, k)?;
    }
    let opening = commit(&net, &tx, "joint channel opening")?;
    let deployed = committed_transaction_hash(&deployment)?;
    let rust = lifecycle::run(&net, deployed, &opening, &codes, &keys, false)?;
    let translated = lifecycle::run(&net, deployed, &opening, &codes, &keys, true)?;
    // Restore these five code cells from their pins during offline replay.
    for i in 0..FILES.len() {
        deployment["tx"]["outputs_data"][i] = Value::Null;
    }
    let report = json!({"revision":revision,"ckb":version.trim(),"binary_sha256":sha256_hex(&fs::read(binary)?),
        "genesis":genesis["header"]["hash"],"cellbase":base,"participants":participants.map(|p|hex0x(&p.serialize())),"opening":opening,
        "files":FILES,"code_hashes":codes,"sha256":files.iter().map(|f|sha256_hex(f)).collect::<Vec<_>>(),
        "deployment":deployment,"original":rust,"cellscript":translated});
    fs::write(dir.join("signed.json"), serde_json::to_string_pretty(&report)? + "\n")?;
    Ok(())
}
