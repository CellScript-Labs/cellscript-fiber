//! Deterministic Script-group measurements. Only the Type and auxiliary
//! timestamp input use a placeholder. The exact upstream auth child executes.
use super::*;
use ckb_testtool::ckb_hash::blake2b_256 as hash;
use secp256k1::{Message, Secp256k1, SecretKey};

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
enum Path {
    First,
    Subsequent,
    Remote,
    HighToken,
    BadToken,
    Saturating,
    WrongType,
    BadCapacity,
    BadSuccessor,
    WrongKey,
    BadMarker,
    NoRecord,
    BadIndex,
    BadFlag,
    BadState,
    UnsupportedFeature,
    Early,
    Absolute,
    AbsentAuth,
    BadStateAndSignature,
    LegacyBlake,
    FullSha,
    FullBlake,
    BadPreimage,
    Expired,
    BeforeExpiry,
    FractionTooSoon,
    BothHtlcs,
    KeepFirst,
    KeepLast,
    KeepMiddle,
    ReceivedExpiry,
    TruncatedFullHash,
    HtlcAndParty,
    HtlcToken,
    DropFeature,
    Revoke,
    EqualVersion,
    OlderVersion,
    WrongRevokeKey,
}
use Path::*;

const CAP: u64 = 100_000_000_000;
const EPOCH: u64 = (0xa0 << 56) | (1000 << 40);
const TIME: u64 = (0x40 << 56) | 1_800_000_000;

fn pubhash(key: &SecretKey) -> [u8; 20] {
    hash(key.public_key(&Secp256k1::new()).serialize())[..20].try_into().unwrap()
}
fn payment(key: &SecretKey, amount: u128) -> Vec<u8> {
    [pubhash(key).as_slice(), &amount.to_le_bytes()].concat()
}
fn unlock(key: &SecretKey, tag: u8, msg: [u8; 32], preimage: &[u8]) -> Vec<u8> {
    let (id, bytes) = Secp256k1::new().sign_ecdsa_recoverable(&Message::from_digest(msg), key).serialize_compact();
    let mut out = vec![tag, u8::from(!preimage.is_empty())];
    out.extend(bytes);
    out.push(i32::from(id) as u8);
    out.extend(preimage);
    out
}

fn measure(elf: &[u8], auth: &[u8], case: Path, accept: bool) -> Value {
    let mut ctx = Context::new_with_deterministic_rng();
    let code = ctx.deploy_cell(Bytes::copy_from_slice(elf));
    let child = ctx.deploy_cell(Bytes::copy_from_slice(auth));
    let aux = ctx.deploy_cell(ALWAYS_SUCCESS.clone());
    let receiver = ctx.build_script(&aux, Bytes::new()).unwrap();
    let remote = SecretKey::from_byte_array(&[0x12; 32]).unwrap();
    let local = SecretKey::from_byte_array(&[0x34; 32]).unwrap();
    let revoke = SecretKey::from_byte_array(&[0x56; 32]).unwrap().keypair(&Secp256k1::new());
    let x = revoke.x_only_public_key().0.serialize();
    let penalty = matches!(case, Revoke | EqualVersion | OlderVersion | WrongRevokeKey);
    let htlc = matches!(
        case,
        LegacyBlake
            | FullSha
            | FullBlake
            | BadPreimage
            | Expired
            | BeforeExpiry
            | FractionTooSoon
            | BothHtlcs
            | KeepFirst
            | KeepLast
            | KeepMiddle
            | ReceivedExpiry
            | TruncatedFullHash
            | HtlcAndParty
            | HtlcToken
            | DropFeature
    );
    let expiry = matches!(case, Expired | BeforeExpiry | ReceivedExpiry);
    let token = matches!(case, HighToken | BadToken | HtlcToken);
    let wide = if token { 1u128 << 100 } else { 0 };
    let amount = wide * 3 + u128::from(CAP);
    let share = wide + 40_000_000_000;
    let preimage = [0x58u8; 32];
    let mut state = vec![match case {
        BothHtlcs | KeepFirst | KeepLast => 2,
        KeepMiddle => 3,
        _ => u8::from(htlc),
    }];
    let keep = match case {
        KeepFirst => Some(0),
        KeepLast | KeepMiddle => Some(1),
        _ => None,
    };
    let width = if case == LegacyBlake { 20 } else { 32 };
    let mut removed = 0;
    for index in 0..state[0] {
        let sha = case == FullSha;
        let received = sha || index == 1 || case == ReceivedExpiry;
        state.push((u8::from(sha) << 1) | u8::from(received));
        let part = wide + 10_000_000_000 + u128::from(index);
        state.extend(part.to_le_bytes());
        removed += part;
        let digest = if sha { <[u8; 32]>::from(Sha256::digest(preimage)) } else { hash(preimage) };
        state.extend(&digest[..width]);
        if case == TruncatedFullHash {
            *state.last_mut().unwrap() ^= 1;
        }
        state.extend(pubhash(&remote));
        state.extend(pubhash(&local));
        state.extend(TIME.to_le_bytes());
    }
    let a = payment(&remote, share);
    let b = payment(&local, if case == Saturating { u128::MAX } else { amount - removed - share });
    state.extend(&a);
    if case == Subsequent {
        state.extend([0; 36]);
    } else {
        state.extend(&b);
    }
    let mut args = hash(x)[..20].to_vec();
    args.extend((EPOCH | 3).to_le_bytes());
    args.extend(42u64.to_be_bytes());
    args.extend(&hash(&state)[..20]);
    args.push(u8::from(case == Subsequent));
    if width == 32 {
        args.push(if case == UnsupportedFeature { 2 } else { 1 });
    }
    let lock = ctx.build_script(&code, Bytes::copy_from_slice(&args)).unwrap();
    let mut next = vec![u8::from(keep.is_some())];
    if let Some(index) = keep {
        let offset = 1 + 97 * index;
        next.extend(&state[offset..offset + 97]);
        removed -= 10_000_000_000 + index as u128;
    }
    let take_remote = matches!(case, Remote | Subsequent);
    let take_local = (!take_remote && !htlc) || case == HtlcAndParty;
    next.extend(if take_remote { vec![0; 36] } else { a });
    next.extend(if take_local { vec![0; 36] } else { b });
    let mut successor = args.clone();
    successor[36..56].copy_from_slice(&hash(next)[..20]);
    successor[56] = 1;
    if case == BadSuccessor {
        successor[36] ^= 1;
    }
    if case == DropFeature {
        successor.pop();
    }
    let after = if penalty || matches!(case, Subsequent | Saturating) {
        receiver.clone()
    } else {
        ctx.build_script(&code, successor.into()).unwrap()
    };
    let remainder = if take_remote {
        amount - share
    } else if take_local {
        share
    } else {
        amount - removed
    };
    let out_cap = if token || penalty || case == Subsequent || case == Saturating { CAP } else { remainder as u64 }
        - u64::from(case == BadCapacity);
    let mut builder = TransactionBuilder::default();
    let mut deps = vec![code];
    if case != AbsentAuth {
        deps.push(child);
    }
    if token || expiry || case == WrongType {
        deps.push(aux);
    }
    for dep in deps {
        builder = builder.cell_dep(packed::CellDep::new_builder().out_point(dep).build());
    }
    let delay = match case {
        Early => EPOCH | 2,
        Absolute => (EPOCH | 3) & !(1 << 63),
        Subsequent => 0,
        FractionTooSoon => EPOCH | (999 << 24),
        _ if expiry => EPOCH | 2,
        _ if htlc && case != HtlcAndParty => EPOCH | 1,
        _ => EPOCH | 3,
    };
    let input =
        packed::CellOutput::new_builder().lock(lock.clone()).capacity(CAP).type_(token.then(|| receiver.clone()).pack()).build();
    let prev = packed::OutPoint::new([0x37u8; 32].pack(), 0);
    ctx.create_cell_with_out_point(
        prev.clone(),
        input,
        if token { Bytes::from(amount.to_le_bytes().to_vec()) } else { Bytes::new() },
    );
    builder = builder.input(packed::CellInput::new_builder().previous_output(prev).since(delay).build());
    if expiry {
        let prev = packed::OutPoint::new([0x38u8; 32].pack(), 0);
        ctx.create_cell_with_out_point(
            prev.clone(),
            packed::CellOutput::new_builder().lock(receiver.clone()).capacity(CAP).build(),
            Bytes::new(),
        );
        builder = builder
            .input(packed::CellInput::new_builder().previous_output(prev).since(TIME - u64::from(case == BeforeExpiry)).build());
    }
    let output = packed::CellOutput::new_builder()
        .lock(after)
        .capacity(out_cap)
        .type_((token || case == WrongType).then_some(receiver).pack())
        .build();
    let data = if token {
        (remainder + u128::from(case == BadToken)).to_le_bytes().to_vec()
    } else if penalty {
        b"pay".to_vec()
    } else {
        vec![]
    };
    let tx = builder.output(output).output_data(Bytes::from(data).pack()).build();
    let raw = tx.data().raw();
    let mut w = 16u32.to_le_bytes().repeat(4);
    let msg;
    if penalty {
        let version = match case {
            OlderVersion => 41u64,
            EqualVersion => 42,
            _ => 43,
        }
        .to_be_bytes();
        msg = hash(
            [raw.outputs().get(0).unwrap().as_slice(), raw.outputs_data().get(0).unwrap().as_slice(), &args[..28], &version]
                .concat(),
        );
        let signer = if case == WrongRevokeKey { local.keypair(&Secp256k1::new()) } else { revoke };
        let sig = Secp256k1::new().sign_schnorr_no_aux_rand(&msg, &signer);
        w.push(0);
        w.extend(version);
        w.extend(x);
        w.extend(sig.as_byte_array());
    } else {
        msg = hash(raw.as_builder().cell_deps(packed::CellDepVec::default()).build().as_slice());
        w.push(if matches!(case, BothHtlcs | HtlcAndParty | KeepMiddle) { 2 } else { 1 });
        w.extend(&state);
        if htlc {
            let key = if (expiry && case != ReceivedExpiry) || case == FullSha || case == KeepFirst { &local } else { &remote };
            w.extend(unlock(key, u8::from(case == KeepFirst), msg, if expiry { &[] } else { &preimage }));
            if case == KeepMiddle {
                w.extend(unlock(&remote, 2, msg, &preimage));
            }
            if case == BothHtlcs {
                w.extend(unlock(&local, 1, msg, &preimage));
            }
        }
        if take_remote {
            w.extend(unlock(&remote, 254, msg, &[]));
        }
        if take_local && case != NoRecord {
            let signer = if matches!(case, WrongKey | BadStateAndSignature) { &remote } else { &local };
            w.extend(unlock(signer, 255, msg, &[]));
        }
        match case {
            BadState | BadStateAndSignature => w[19] ^= 1,
            BadMarker => w[0] ^= 1,
            BadIndex => w[90] = 0,
            BadFlag => w[91] = 3,
            BadPreimage => *w.last_mut().unwrap() ^= 1,
            _ => {}
        }
    }
    let tx = tx.as_advanced_builder().witness(Bytes::from(w).pack()).build();
    let budget = 100_000_000;
    let result = ctx.verify_tx(&tx, budget);
    assert_eq!(result.is_ok(), accept, "{case:?} {result:?}");
    let trace = cost_trace::measure(&ctx, &tx, &lock, ScriptGroupType::Lock, budget);
    assert_eq!(trace.status, "measured", "{:?}", trace.unavailable_reason);
    assert_eq!(trace.exit_code == Some(0), accept);
    let mut generations = vec![];
    for vm in &trace.vms {
        let program = if vm.vm_id == 0 { elf } else { auth };
        assert_eq!(vm.program_sha256, hex::encode(Sha256::digest(program)));
        assert_eq!(vm.generation, 0);
        generations.push(json!({"id":vm.vm_id,"vm_version":vm.vm_version,"isa":vm.isa,"generation":vm.generation,"sha256":vm.program_sha256,"bytes":program.len(),
            "stack_bytes":vm.observed_stack_bytes,"touched_bytes":vm.touched_guest_page_bytes}));
    }
    assert_eq!(
        generations.len(),
        match case {
            BothHtlcs | HtlcAndParty | KeepMiddle => 3,
            WrongKey | WrongRevokeKey => 2,
            _ => 1 + usize::from(accept),
        }
    );
    json!({"exit":trace.exit_code,"group_cycles":trace.authoritative_cycles,"generations":generations,
        "signing_digest":hex::encode(msg),"script_hash":hex::encode(lock.calc_script_hash().as_slice()),
        "witness_digest":hex::encode(Sha256::digest(tx.data().witnesses().as_slice())),"tx_bytes":tx.data().as_slice().len(),
        "elf_bytes":elf.len(),"code_cell_shannons":(elf.len() as u64+61)*100_000_000})
}

#[test]
fn compare_commitment_programs() {
    let original = std::fs::read("target/commitment-reference.elf").unwrap();
    let translated = std::fs::read("target/artifacts/commitment.elf").unwrap();
    let auth = std::fs::read(".deps/fiber/deps/auth").unwrap();
    assert_eq!(hex::encode(hash(&auth)), "24cbc0576afd0bb1e73871363d4724d5a09f428c16090a0f2cb71de6a4221372");
    let diagnostic = std::fs::read("target/artifacts/commitment-diagnostic.elf").unwrap();
    let mut rows = vec![];
    for (case, exit) in [
        (First, 0),
        (Subsequent, 0),
        (Remote, 0),
        (HighToken, 0),
        (BadToken, 21),
        (Saturating, 0),
        (WrongType, 20),
        (BadCapacity, 18),
        (BadSuccessor, 19),
        (BadMarker, 14),
        (NoRecord, 9),
        (BadIndex, 7),
        (BadFlag, 8),
        (BadState, 15),
        (UnsupportedFeature, 12),
        (Early, 6),
        (Absolute, 6),
        (AbsentAuth, 23),
        (BadStateAndSignature, 15),
        (LegacyBlake, 0),
        (FullSha, 0),
        (FullBlake, 0),
        (BadPreimage, 22),
        (Expired, 0),
        (BeforeExpiry, 11),
        (FractionTooSoon, 6),
        (BothHtlcs, 0),
        (KeepFirst, 0),
        (KeepLast, 0),
        (KeepMiddle, 0),
        (ReceivedExpiry, 0),
        (TruncatedFullHash, 22),
        (HtlcAndParty, 0),
        (HtlcToken, 0),
        (DropFeature, 19),
        (Revoke, 0),
        (EqualVersion, 0),
        (OlderVersion, 17),
        (WrongKey, 23),
        (WrongRevokeKey, 23),
    ] {
        eprintln!("{case:?}");
        let a = measure(&original, &auth, case, exit == 0);
        assert_eq!(a["exit"], exit);
        let b = measure(&translated, &auth, case, exit == 0);
        let translated_exit = if matches!(case, WrongKey | WrongRevokeKey) { 1 } else { exit };
        let d = measure(&diagnostic, &auth, case, exit == 0);
        assert_eq!(d["exit"], translated_exit);
        assert_eq!(b["exit"], if translated_exit <= 1 { translated_exit } else { 5 });
        assert_eq!(a["tx_bytes"], d["tx_bytes"]);
        assert_eq!(a["tx_bytes"], b["tx_bytes"]);
        let same = matches!(case, Subsequent | Saturating | Revoke | EqualVersion | OlderVersion | WrongRevokeKey);
        assert_eq!(a["signing_digest"] == b["signing_digest"], same);
        assert_eq!(a["signing_digest"] == d["signing_digest"], same);
        assert_eq!(a["witness_digest"] == b["witness_digest"], same || case == NoRecord);
        rows.push(json!({"case":case,"upstream":a,"cellscript":b,"diagnostic":d,"same_signing_digest":same}));
    }
    std::fs::write("target/commitments.json", serde_json::to_string_pretty(&rows).unwrap() + "\n").unwrap();
    assert_eq!(serde_json::from_str::<Value>(&std::fs::read_to_string("docs/commitments.json").unwrap()).unwrap(), json!(rows));
}
