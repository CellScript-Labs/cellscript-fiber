//! Exact Script replay of both sides using their actual deployed code and outpoints.
use super::*;
use crate::lifecycle::*;
use ckb_testtool::ckb_hash::blake2b_256;
use ckb_testtool::context::Context as Vm;
use ckb_types::bytes::Bytes;
use secp256k1::{
    XOnlyPublicKey,
    ecdsa::{RecoverableSignature, RecoveryId},
    schnorr,
};

const CEILING: u64 = 100_000_000;
const BASE: &str = "0xf45444cf5da12e571a468cb521b52ba1e0b79adfb1ca7b42ab925b0c5dc6fc7e";
const GENESIS: &str = "0xb1308c5915db1ae2ed1511f83daf95224bbdef11e226d7054b5720b9efee90d5";

fn insert(ctx: &mut Vm, receipt: &Value) -> Result<()> {
    let tx = packed_tx(&receipt["tx"])?;
    ensure!(receipt["status"]["status"] == "committed");
    let hash = tx.calc_tx_hash();
    ensure!(receipt["tx_hash"] == hex0x(hash.as_slice()));
    let raw = tx.raw();
    for (i, output) in raw.outputs().into_iter().enumerate() {
        let out = packed::OutPoint::new(hash.clone(), i as u32);
        ensure!(ctx.get_cell(&out).is_none());
        ctx.create_cell_with_out_point(out, output, raw.outputs_data().get(i).context("cell data")?.raw_data());
    }
    Ok(())
}

fn accept(ctx: &Vm, tx: &packed::Transaction, cycles: &Value) -> Result<()> {
    let expected = u64::from_str_radix(cycles.as_str().context("missing cycles")?.trim_start_matches("0x"), 16)?;
    let measured = ctx.verify_tx(&tx.clone().into_view(), CEILING)?;
    ensure!(measured == expected, "observed {measured}, recorded {expected}");
    Ok(())
}

fn recover(bytes: &[u8], hash: [u8; 32], pk: PublicKey) -> Result<()> {
    ensure!(bytes.len() == 65);
    let sig = RecoverableSignature::from_compact(&bytes[..64], RecoveryId::from_i32(bytes[64] as i32)?)?;
    ensure!(Secp256k1::new().recover_ecdsa(&Message::from_digest(hash), &sig)? == pk);
    Ok(())
}

fn signed(tx: &Value, index: usize) -> Result<Vec<u8>> {
    decode_hex(tx["witnesses"][index].as_str().context("witness")?)
}
fn check_joint(bytes: &[u8], hash: [u8; 32], key: &[u8; 32]) -> Result<()> {
    ensure!(bytes.len() == 96 && bytes[..32] == key[..]);
    Ok(Secp256k1::new().verify_schnorr(
        &schnorr::Signature::from_slice(&bytes[32..])?,
        &Message::from_digest(hash),
        &XOnlyPublicKey::from_slice(key)?,
    )?)
}
fn message(tx: &Value) -> Result<[u8; 32]> {
    let raw = packed_tx(tx)?.raw().as_builder().cell_deps(packed::CellDepVec::default()).build();
    Ok(blake2b_256(raw.as_slice()))
}
fn check_settlement(tx: &Value, script: &[u8], tag: u8, pk: PublicKey) -> Result<()> {
    let witness = signed(tx, 0)?;
    let prefix = [16u32.to_le_bytes().repeat(4), vec![1], script.to_vec(), vec![tag, 0]].concat();
    ensure!(witness.starts_with(&prefix));
    recover(&witness[prefix.len()..], message(tx)?, pk)
}
fn compare_raw(tx: &Value, expected: &Value, n: usize) -> Result<()> {
    ensure!(tx["witnesses"].as_array().context("witnesses")?.len() == n);
    let mut clone = tx.clone();
    clone["witnesses"] = json!([]);
    ensure!(clone == *expected, "transaction differs from fixture");
    Ok(())
}
fn verify_open(ctx: &mut Vm, saved: &Value, codes: &[String], keys: [PublicKey; 2]) -> Result<()> {
    let deploy = &saved["deployment"];
    let open = &saved["opening"];
    let tx = &open["tx"];
    let x = aggregate_key(keys)?;
    let outputs = [1, 1, 3, 3].map(|i| output(UNIT, &funding(&codes[i], &x)));
    let expected = transaction(
        &[input(deploy, 5), input(deploy, 6)],
        outputs.to_vec(),
        vec!["0x".into(); 4],
        vec![dep(BASE, 1), dep(BASE, 3)],
        vec![],
        vec![],
    )?;
    compare_raw(tx, &expected, 2)?;
    let p = packed_tx(tx)?;
    for (i, pk) in keys.iter().enumerate() {
        ensure!(deploy["tx"]["outputs"][5 + i] == output(2 * UNIT, &owner(pk)) && deploy["tx"]["outputs_data"][5 + i] == "0x");
        let witness = packed::WitnessArgs::from_slice(&signed(tx, i)?)?;
        let signature = witness.lock().to_opt().context("opening signature")?.raw_data();
        let empty = witness.as_builder().lock(Some(Bytes::from(vec![0; 65])).pack()).build();
        let hash =
            blake2b_256([p.calc_tx_hash().as_slice(), &(empty.as_slice().len() as u64).to_le_bytes(), empty.as_slice()].concat());
        recover(&signature, hash, *pk)?;
    }
    accept(ctx, &p, &open["cycles"])?;
    insert(ctx, open)
}

fn verify_leg(ctx: &mut Vm, saved: &Value, codes: &[String], keys: [PublicKey; 2], translated: bool) -> Result<()> {
    let (run, start) = if translated { (&saved["cellscript"], 2) } else { (&saved["original"], 0) };
    let deployed = committed_transaction_hash(&saved["deployment"])?;
    let x = aggregate_key(keys)?;
    let first = state(keys, false);
    let last = state(keys, true);
    let args = terms(&x, &first, false);
    let initial = lock(&codes[start + 2], &args);
    let next = lock(&codes[start + 2], &terms(&x, &last, true));
    let remote = owner(&keys[1]);
    let local = owner(&keys[0]);
    let open = &saved["opening"];
    let steps = [
        ("funded", open, start, vec![output(UNIT, &initial)]),
        ("second", open, start + 1, vec![output(UNIT, &initial)]),
        ("partial", &run["funded"], 0, vec![output(REMOTE, &next), output(LOCAL, &local)]),
        ("close", &run["partial"], 0, vec![output(REMOTE, &remote)]),
        ("revoked", &run["second"], 0, vec![output(UNIT, &remote)]),
    ];
    for (name, prev, index, outputs) in steps {
        let receipt = &run[name];
        let tx = &receipt["tx"];
        let p = packed_tx(tx)?;
        let is_funding = matches!(name, "funded" | "second");
        let code = start + if is_funding { 1 } else { 2 };
        let data = if name == "revoked" { vec![hex0x(b"settled")] } else { vec!["0x".into(); outputs.len()] };
        let mut expected = transaction(
            &[input(prev, index as u64)],
            outputs,
            data,
            vec![dep(deployed, code as u64), dep(deployed, 0)],
            vec![],
            vec![],
        )?;
        if name == "partial" {
            expected["inputs"][0]["since"] = json!(format!("0x{DELAY:x}"));
        }
        compare_raw(tx, &expected, 1)?;
        let w = signed(tx, 0)?;
        ensure!(w.starts_with(&16u32.to_le_bytes().repeat(4)));
        match name {
            "funded" | "second" => check_joint(&w[16..], message(tx)?, &x)?,
            "partial" => check_settlement(tx, &first, 255, keys[0])?,
            "close" => check_settlement(tx, &last, 254, keys[1])?,
            "revoked" => {
                let version = (VERSION + 1).to_be_bytes();
                ensure!(w.len() == 121 && w[16] == 0 && w[17..25] == version);
                let output = p.raw().outputs().get(0).context("output")?;
                let data = p.raw().outputs_data().get(0).context("data")?.raw_data();
                let msg = blake2b_256([output.as_slice(), &(data.len() as u32).to_le_bytes(), &data, &args[..28], &version].concat());
                check_joint(&w[25..], msg, &x)?;
            }
            _ => unreachable!(),
        }
        accept(ctx, &p, &receipt["cycles"])?;
        insert(ctx, receipt)?;
    }
    let mut reordered = run["funded"]["tx"].clone();
    reordered["cell_deps"].as_array_mut().context("deps")?.reverse();
    ensure!(run["reordered"]["tx"] == reordered);
    accept(ctx, &packed_tx(&reordered)?, &run["reordered"]["result"]["cycles"])?;

    let controls = run["rejected"].as_array().context("negative checks")?;
    let cases = [
        ("funding header", "funded", 7),
        ("funding signature", "funded", 110),
        ("zero relative delay", "partial", 6),
        ("settlement hash", "partial", 15),
        ("stale successor", "partial", 19),
        ("short successor", "partial", 18),
        ("final header", "close", 14),
        ("older version", "revoked", 17),
    ];
    ensure!(controls.len() == cases.len());
    for (i, (label, step, exit)) in cases.into_iter().enumerate() {
        let exit = if translated && i != 1 { 5 } else { exit };
        let row = &controls[i];
        let result = &row["result"];
        let code = &codes[start + if i < 2 { 1 } else { 2 }];
        let source = "Inputs[0].Lock";
        ensure!(result["matched_expected"] == true && result["status"] == "rejected" && result["label"] == label);
        ensure!(result["expected"] == json!({"source":source,"data_hash":code,"error_code":exit}));
        let tx = &row["tx"];
        let mut reference = run[step]["tx"].clone();
        match i {
            0 => reference = flip(&reference, 4)?,
            1 => reference = flip(&reference, 64)?,
            2 => reference["inputs"][0]["since"] = json!("0x0"),
            3 => reference = flip(&reference, 18)?,
            4 => reference["outputs"][0]["lock"] = initial.clone(),
            5 => reference["outputs"][0]["capacity"] = json!(format!("0x{:x}", REMOTE - 1)),
            6 => reference = flip(&reference, 12)?,
            7 => reference = flip_version(&reference)?,
            _ => unreachable!(),
        }
        if matches!(i, 2 | 4 | 5) {
            check_settlement(tx, &first, 255, keys[0])?;
            reference["witnesses"] = tx["witnesses"].clone();
        }
        ensure!(reference == *tx);
        let err = ctx.verify_tx(&packed_tx(tx)?.into_view(), CEILING).expect_err("control accepted").to_string();
        for reason in [err.as_str(), result["reason"].as_str().context("reason")?] {
            ensure!(
                reason.contains(source) && reason.contains(&code[2..]) && reason.contains(&format!("error code {exit} ")),
                "{reason}"
            );
        }
    }
    Ok(())
}
fn replay(mut saved: Value) -> Result<()> {
    ensure!(saved["revision"] == include_str!("../ckb.rev").trim() && saved["cellbase"] == BASE && saved["genesis"] == GENESIS);
    ensure!(saved["ckb"].as_str().is_some_and(|v| v.starts_with("ckb 0.207.0 (f7fa443 ")));
    ensure!(decode_hex(saved["binary_sha256"].as_str().context("binary hash")?)?.len() == 32);
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let files = load_files(root)?;
    let codes: Vec<_> = files.iter().map(|f| ckb_hash_hex(f)).collect();
    ensure!(saved["files"] == json!(FILES) && saved["code_hashes"] == json!(codes));
    for (i, file) in files.iter().enumerate() {
        ensure!(saved["sha256"][i] == sha256_hex(file));
        let setup = &mut saved["deployment"]["tx"];
        ensure!(setup["outputs"][i] == output((file.len() as u64 + 100) * SHANNONS, &always_success_lock("0x")));
        ensure!(setup["outputs_data"][i].is_null());
        setup["outputs_data"][i] = json!(hex0x(file));
    }

    let mut ctx = Vm::new_with_deterministic_rng();
    let genesis = packed::Byte32::from_slice(&decode_hex(BASE)?)?;
    for (i, name) in [(1, "secp256k1_blake160_sighash_all"), (3, "secp256k1_data")] {
        let bytes = ckb_system_scripts::BUNDLED_CELL.get(&format!("specs/cells/{name}"))?.into_owned();
        if i == 1 {
            ensure!(ckb_hash_hex(&bytes) == SECP);
        }
        ctx.create_cell_with_out_point(packed::OutPoint::new(genesis.clone(), i), packed::CellOutput::default(), Bytes::from(bytes));
    }
    insert(&mut ctx, &saved["deployment"])?;
    let mut participants = Vec::new();
    for key in saved["participants"].as_array().context("participants")? {
        participants.push(PublicKey::from_slice(&decode_hex(key.as_str().context("key")?)?)?);
    }
    let keys: [PublicKey; 2] = participants.try_into().map_err(|_| anyhow::anyhow!("two participants required"))?;
    ensure!(keys[0] != keys[1]);
    verify_open(&mut ctx, &saved, &codes, keys)?;
    for translated in [false, true] {
        verify_leg(&mut ctx, &saved, &codes, keys, translated)?;
    }
    Ok(())
}
#[test]
fn replay_signed_steps_and_controls() -> Result<()> {
    replay(serde_json::from_str(include_str!("../../docs/signed.json"))?)
}

#[test]
#[ignore = "requires receipts from scripts/node.sh"]
fn replay_fresh_chain() -> Result<()> {
    let file = Path::new(&std::env::var("RUN_DIR")?).join("signed.json");
    replay(serde_json::from_slice(&fs::read(file)?)?)
}

#[test]
fn evidence_changes_are_rejected() -> Result<()> {
    let saved: Value = serde_json::from_str(include_str!("../../docs/signed.json"))?;

    let mut wrong = saved.clone();
    wrong["cellscript"]["funded"]["tx"]["witnesses"] = saved["original"]["funded"]["tx"]["witnesses"].clone();
    ensure!(replay(wrong).is_err());
    let mut exit = saved.clone();
    exit["original"]["rejected"][4]["result"]["expected"]["error_code"] = json!(18);
    ensure!(replay(exit).is_err());
    let mut altered = saved;
    altered["cellscript"]["close"]["cycles"] = json!("0x1");
    ensure!(replay(altered).is_err());
    Ok(())
}
