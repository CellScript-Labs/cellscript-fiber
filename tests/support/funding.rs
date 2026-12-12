use super::*;
use ckb_testtool::ckb_hash::blake2b_256;
use secp256k1::{Secp256k1, SecretKey};

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
enum FundingCase {
    Signed,
    AuthFirst,
    ExtraDep,
    TrailingArgs,
    ShiftedInput,
    DuplicateInput,
    BadPrefix,
    Short,
    Long,
    WrongSigner,
    WrongDomain,
    MissingAuth,
}

fn measure(elf: &[u8], auth: &[u8], case: FundingCase, accept: bool) -> Value {
    use FundingCase::*;
    let mut ctx = Context::new_with_deterministic_rng();
    let code = ctx.deploy_cell(Bytes::copy_from_slice(elf));
    let verifier = ctx.deploy_cell(Bytes::copy_from_slice(auth));
    let aux = ctx.deploy_cell(ALWAYS_SUCCESS.clone());
    let receiver = ctx.build_script(&aux, Bytes::new()).unwrap();
    let secp = Secp256k1::new();
    // Public test vectors only. No network wallet or funds.
    let pair = SecretKey::from_byte_array(&[0x42; 32]).unwrap().keypair(&secp);
    let public = pair.x_only_public_key().0.serialize();
    let mut args = blake2b_256(public)[..20].to_vec();
    if case == TrailingArgs {
        args.extend([0xa5, 0x51]);
    }
    let lock = ctx.build_script(&code, args.into()).unwrap();
    let deps = match case {
        AuthFirst => vec![verifier, code],
        ExtraDep | ShiftedInput => vec![code, aux, verifier],
        MissingAuth => vec![code],
        _ => vec![code, verifier],
    };
    let mut builder = TransactionBuilder::default();
    for dep in deps {
        builder = builder.cell_dep(packed::CellDep::new_builder().out_point(dep).build());
    }
    let inputs = match case {
        DuplicateInput => vec![lock.clone(), lock.clone()],
        ShiftedInput => vec![receiver.clone(), lock.clone()],
        _ => vec![lock.clone()],
    };
    for (i, input_lock) in inputs.into_iter().enumerate() {
        let cell = packed::CellOutput::new_builder().lock(input_lock).capacity(50_000_000_000u64).build();
        let prev = packed::OutPoint::new_builder().tx_hash([0x35u8; 32].pack()).index(i as u32).build();
        ctx.create_cell_with_out_point(prev.clone(), cell, Bytes::new());
        builder = builder.input(packed::CellInput::new_builder().previous_output(prev).build());
    }
    let output = packed::CellOutput::new_builder().lock(receiver).capacity(49_999_000_000u64).build();
    let tx = builder.output(output).output_data(Bytes::new().pack()).build();
    let raw = tx.data().raw();
    let message = if case == WrongDomain {
        blake2b_256(raw.as_slice())
    } else {
        blake2b_256(raw.as_builder().cell_deps(packed::CellDepVec::default()).build().as_slice())
    };
    let signer = if case == WrongSigner { SecretKey::from_byte_array(&[0x31; 32]).unwrap().keypair(&secp) } else { pair };
    let signature = secp.sign_schnorr_no_aux_rand(&message, &signer);
    let mut witness = [16u32.to_le_bytes(); 4].concat();
    witness.extend(public);
    witness.extend(signature.as_byte_array());
    match case {
        BadPrefix => witness[0] = 0,
        Short => {
            witness.pop();
        }
        Long => witness.push(0),
        _ => {}
    }
    let mut builder = tx.as_advanced_builder();
    if case == ShiftedInput {
        builder = builder.witness(Bytes::new().pack());
    }
    let tx = builder.witness(Bytes::from(witness).pack()).build();
    let max = 10_000_000;
    let result = ctx.verify_tx(&tx, max);
    assert_eq!(result.is_ok(), accept, "transaction {result:?}");
    let group = cost_trace::measure(&ctx, &tx, &lock, ScriptGroupType::Lock, max);
    assert_eq!(group.status, "measured", "{:?}", group.unavailable_reason);
    assert_eq!(group.exit_code == Some(0), accept);
    let delegated = accept || matches!(case, WrongSigner | WrongDomain);
    assert_eq!(group.vms.len(), if delegated { 2 } else { 1 });
    let mut generations = vec![];
    for (id, vm) in group.vms.iter().enumerate() {
        let program = if id == 0 { elf } else { auth };
        assert_eq!(vm.program_sha256, hex::encode(Sha256::digest(program)));
        assert_eq!(vm.generation, id as u64);
        generations.push(json!({"generation":id,"sha256":vm.program_sha256,"bytes":program.len(),
            "stack_bytes":vm.observed_stack_bytes,"touched_bytes":vm.touched_guest_page_bytes}));
    }
    json!({"exit":group.exit_code,"group_cycles":group.authoritative_cycles,"generations":generations,
        "signing_digest":hex::encode(message),"script_hash":hex::encode(lock.calc_script_hash().as_slice()),
        "witness_digest":hex::encode(Sha256::digest(tx.data().witnesses().as_slice())),"tx_bytes":tx.data().as_slice().len(),
        "elf_bytes":elf.len(),"code_cell_shannons":(elf.len() as u64+61)*100_000_000})
}

#[test]
fn compare_funding_programs() {
    use FundingCase::*;
    let result = cellscript::compile_path_with_executable_surface_policy(
        "funding",
        cellscript::CompileOptions {
            target: Some("riscv64-elf".into()),
            target_profile: Some("ckb".into()),
            ..Default::default()
        },
        Some(cellscript::CompileEntryScope::Lock("unlock".into())),
        cellscript::ExecutableSurfacePolicy::DenyFailClosed,
    )
    .unwrap();
    result.validate().unwrap();
    let translated = cellscript::strip_vm_abi_trailer(&result.artifact_bytes);
    let original = std::fs::read("target/upstream.elf").unwrap();
    let auth = std::fs::read(".deps/fiber/deps/auth").unwrap();
    assert_eq!(hex::encode(Sha256::digest(&auth)), "51d06e5c5b088424c51a6205eeede1a33054fd752a101cad0d545f32e01da33d");
    let runtime = serde_json::to_value(&result.metadata.runtime).unwrap();
    let external = runtime["trusted_external_verifiers"].as_array().unwrap();
    assert_eq!(external.len(), 1);
    assert_eq!(external[0]["code_hash"], hex::encode(blake2b_256(&auth)));
    assert_eq!(external[0]["scope"], "helper:validate");
    assert_eq!(external[0]["compiler_proves_internal_semantics"], false);
    assert_eq!(external[0]["adapter"], "hex4-v1");
    let access = runtime["ckb_runtime_accesses"].as_array().unwrap().iter().find(|r| r["syscall"] == "EXEC").unwrap();
    assert_eq!(access["provenance"]["index"]["kind"], "dynamic");
    assert_eq!(access["provenance"]["index"]["binding"], "selected");
    assert_eq!(translated, std::fs::read("target/artifacts/funding.elf").unwrap());
    let diagnostic = std::fs::read("target/artifacts/funding-diagnostic.elf").unwrap();
    let mut rows = vec![];
    for (case, exit) in [
        (Signed, 0),
        (AuthFirst, 0),
        (ExtraDep, 0),
        (TrailingArgs, 0),
        (ShiftedInput, 0),
        (DuplicateInput, 5),
        (BadPrefix, 7),
        (Short, 6),
        (Long, 6),
        (WrongSigner, 110),
        (WrongDomain, 110),
        (MissingAuth, 8),
    ] {
        eprintln!("{case:?}");
        let a = measure(&original, &auth, case, exit == 0);
        assert_eq!(a["exit"], exit);
        let b = measure(translated, &auth, case, exit == 0);
        let d = measure(&diagnostic, &auth, case, exit == 0);
        assert_eq!(d["exit"], exit);
        let native_exit = if matches!(exit, 6..=8) { 5 } else { exit };
        assert_eq!(b["exit"], native_exit);
        assert_eq!(a["tx_bytes"], d["tx_bytes"]);
        if case != WrongDomain {
            assert_eq!(a["signing_digest"], d["signing_digest"]);
            assert_eq!(a["witness_digest"], d["witness_digest"]);
        }
        assert_eq!(a["tx_bytes"], b["tx_bytes"]);
        if case != WrongDomain {
            assert_eq!(a["signing_digest"], b["signing_digest"]);
            assert_eq!(a["witness_digest"], b["witness_digest"]);
        }
        rows.push(json!({"case":case,"upstream":a,"cellscript":b,"diagnostic":d}));
    }
    std::fs::write("target/funding.json", serde_json::to_string_pretty(&rows).unwrap() + "\n").unwrap();
    assert_eq!(serde_json::from_str::<Value>(&std::fs::read_to_string("docs/funding.json").unwrap()).unwrap(), json!(rows));
}
