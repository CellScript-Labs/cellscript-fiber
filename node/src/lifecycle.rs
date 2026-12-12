//! Two funding cells, one partial settlement and one revocation per implementation.
use super::*;
pub const LOCAL: u64 = 600 * SHANNONS;
pub const REMOTE: u64 = UNIT - LOCAL;
pub const DELAY: u64 = (0xa0 << 56) | (1000 << 40) | (1 << 24);
pub const VERSION: u64 = 42;
pub fn state(p: [PublicKey; 2], paid: bool) -> Vec<u8> {
    let mut s = vec![0];
    for (participant, amount) in [(p[1], REMOTE), (p[0], LOCAL)] {
        s.extend(&ckb_hash(&participant.serialize())[..20]);
        s.extend((amount as u128).to_le_bytes());
    }
    if paid {
        s[37..].fill(0);
    }
    s
}
pub fn terms(x: &[u8; 32], state: &[u8], paid: bool) -> Vec<u8> {
    let mut args = ckb_hash(x)[..20].to_vec();
    args.extend(DELAY.to_le_bytes());
    args.extend(VERSION.to_be_bytes());
    args.extend(&ckb_hash(state)[..20]);
    args.extend([u8::from(paid), 1]);
    args
}
pub fn lock(code: &str, args: &[u8]) -> Value {
    json!({"code_hash":code,"hash_type":"data2","args":hex0x(args)})
}
pub fn flip(tx: &Value, at: usize) -> Result<Value> {
    let mut changed = tx.clone();
    let mut w = decode_hex(tx["witnesses"][0].as_str().context("witness")?)?;
    *w.get_mut(at).context("short witness")? ^= 1;
    changed["witnesses"][0] = json!(hex0x(&w));
    Ok(changed)
}
fn set_witness(tx: &mut Value, parts: &[&[u8]]) {
    let mut w = 16u32.to_le_bytes().repeat(4);
    w.extend(parts.concat());
    tx["witnesses"] = json!([hex0x(&w)]);
}
fn settle(tx: &mut Value, key: &SecretKey, state: &[u8], tag: u8) -> Result<()> {
    set_witness(tx, &[&[1], state, &[tag, 0], &ecdsa(key, digest(tx)?)]);
    Ok(())
}

pub fn run(
    net: &CkbDevnet,
    deployed: &str,
    opening: &Value,
    codes: &[String],
    keys: &[SecretKey; 2],
    translated: bool,
) -> Result<Value> {
    let start = if translated { 2 } else { 0 };
    let funding = &codes[start + 1];
    let commitment = &codes[start + 2];
    let build = |parent: &Value, idx: u64, outputs: Vec<Value>, code: usize| {
        let n = outputs.len();
        transaction(
            &[input(parent, idx)],
            outputs,
            vec!["0x".into(); n],
            vec![dep(deployed, code as u64), dep(deployed, 0)],
            vec![],
            vec![],
        )
    };
    let mut rejected = vec![];
    let mut reject = |name: &str, tx: Value, code: &str, exit: i64| -> Result<()> {
        let exit = if translated && exit != 110 { 5 } else { exit };
        let result = net.dry_run_rejects(&tx, name, Some("Inputs[0].Lock"), Some(code), Some(exit))?;
        rejected.push(json!({"tx":tx,"result":result}));
        Ok(())
    };
    let parties = public(keys);
    let aggregate = aggregate_key(parties)?;
    let initial = state(parties, false);
    let pending = state(parties, true);
    let args = terms(&aggregate, &initial, false);
    let channel = lock(commitment, &args);
    let successor = lock(commitment, &terms(&aggregate, &pending, true));
    let fund = |index| -> Result<Value> {
        let mut t = build(opening, index, vec![output(UNIT, &channel)], start + 1)?;
        let sig = musig(keys, digest(&t)?)?;
        set_witness(&mut t, &[&sig]);
        Ok(t)
    };
    let first = fund(start as u64)?;
    reject("funding header", flip(&first, 4)?, funding, 7)?;
    reject("funding signature", flip(&first, 64)?, funding, 110)?;
    let mut reordered = first.clone();
    reordered["cell_deps"].as_array_mut().context("deps")?.reverse();
    let order = json!({"result":net.dry_run(&reordered)?,"tx":reordered});
    let funded = commit(net, &first, "joint commitment A")?;
    let second = commit(net, &fund(start as u64 + 1)?, "joint commitment B")?;
    for _ in 0..4 {
        net.rpc("generate_block", vec![])?;
    }
    net.wait_tx_pool_tip("settlement maturity")?;

    let local = owner(&parties[0]);
    let remote = owner(&parties[1]);
    let mut split = build(&funded, 0, vec![output(REMOTE, &successor), output(LOCAL, &local)], start + 2)?;
    split["inputs"][0]["since"] = json!(format!("0x{DELAY:x}"));
    settle(&mut split, &keys[0], &initial, 255)?;
    let mut early = split.clone();
    early["inputs"][0]["since"] = json!("0x0");
    settle(&mut early, &keys[0], &initial, 255)?;
    reject("zero relative delay", early, commitment, 6)?;
    reject("settlement hash", flip(&split, 18)?, commitment, 15)?;
    let mut wrong = split.clone();
    wrong["outputs"][0]["lock"] = channel;
    settle(&mut wrong, &keys[0], &initial, 255)?;
    reject("stale successor", wrong, commitment, 19)?;
    let mut short = split.clone();
    short["outputs"][0]["capacity"] = json!(format!("0x{:x}", REMOTE - 1));
    settle(&mut short, &keys[0], &initial, 255)?;
    reject("short successor", short, commitment, 18)?;
    let partial = commit(net, &split, "settle local share")?;
    let mut finish = build(&partial, 0, vec![output(REMOTE, &remote)], start + 2)?;
    settle(&mut finish, &keys[1], &pending, 254)?;
    reject("final header", flip(&finish, 12)?, commitment, 14)?;
    let close = commit(net, &finish, "settle remote share")?;

    let mut revoke = build(&second, 0, vec![output(UNIT, &remote)], start + 2)?;
    revoke["outputs_data"][0] = json!(hex0x(b"settled"));
    let raw = packed_tx(&revoke)?.raw();
    let version = (VERSION + 1).to_be_bytes();
    let msg = ckb_hash(
        &[
            raw.outputs().get(0).context("output")?.as_slice(),
            raw.outputs_data().get(0).context("data")?.as_slice(),
            &args[..28],
            &version,
        ]
        .concat(),
    );
    set_witness(&mut revoke, &[&[0], &version, &musig(keys, msg)?]);
    let stale = flip_version(&revoke)?;
    reject("older version", stale, commitment, 17)?;
    let revoked = commit(net, &revoke, "revoke prior commitment")?;
    Ok(
        json!({"funded":funded,"second":second,"partial":partial,"close":close,"revoked":revoked,"reordered":order,"rejected":rejected}),
    )
}

pub fn flip_version(tx: &Value) -> Result<Value> {
    let mut changed = tx.clone();
    let mut w = decode_hex(tx["witnesses"][0].as_str().context("revocation")?)?;
    w[17..25].copy_from_slice(&(VERSION - 1).to_be_bytes());
    changed["witnesses"][0] = json!(hex0x(&w));
    Ok(changed)
}
