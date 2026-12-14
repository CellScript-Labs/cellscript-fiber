// SPDX-License-Identifier: MIT
//! Bind the actual Fiber Locks and preserve the channel witnesses and external ckb-auth dependency.
use cellscript::{
    package::{
        Lockfile, PackageManager, ResolutionOptions,
        frozen_interface::{EntrySelection, compile_module, compile_ordinary_module},
    },
    protocol_bundle::{
        check_compiled_protocol_bundle_file, check_protocol_bundle_file,
        recipe::{Recipe, RecipeRole},
    },
};
use cellscript_ckb_adapter::{materialize_compiled_protocol_bundle_report, materialize_protocol_bundle_report};
use ckb_types::{packed, prelude::*};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{fs, path::Path, process::Command};

fn hash(bytes: &[u8]) -> String {
    format!("0x{}", hex::encode(cellscript::ckb_blake2b256(bytes)))
}
fn decode(x: &Value) -> Vec<u8> {
    hex::decode(x.as_str().unwrap().strip_prefix("0x").unwrap()).unwrap()
}
fn number(x: &Value) -> u64 {
    u64::from_str_radix(x.as_str().unwrap().strip_prefix("0x").unwrap(), 16).unwrap()
}
fn point(x: &Value) -> Value {
    json!({"index":number(&x["index"]),"tx_hash":x["tx_hash"]})
}
fn write(path: &Path, data: &Value) {
    fs::write(path, serde_json::to_string_pretty(data).unwrap() + "\n").unwrap()
}
fn freeze(path: &Path, network: &Value, package: &str) {
    fs::create_dir_all(path.join("src")).unwrap();
    fs::copy(format!("{package}/src/main.cell"), path.join("src/main.cell")).unwrap();
    let genesis = network["genesis_hash"].as_str().unwrap();
    let manifest = fs::read_to_string(format!("{package}/Cell.toml")).unwrap();
    fs::write(
        path.join("Cell.toml"),
        format!("{manifest}\n[environments.dev]\nchain_id = \"ckb_integration_test\"\ngenesis_hash = \"{genesis}\"\n"),
    )
    .unwrap();
    let mut manager = PackageManager::new(path);
    let manifest = manager.read_manifest().unwrap();
    let options = ResolutionOptions { environment: Some("dev".into()), offline: true, ..Default::default() };
    manager.resolve_dependencies_with_options(&options).unwrap();
    let mut lock = Lockfile::new();
    lock.package.source_hash = Some(cellscript::package::registry::compute_source_hash(path).unwrap());
    lock.merge_resolution(&manager, &manifest, &options).unwrap();
    lock.write_to_root(path).unwrap();
}

fn main() {
    let saved: Value = serde_json::from_slice(&fs::read("docs/signed.json").unwrap()).unwrap();
    let network = json!({"chain_id":"ckb_integration_test","genesis_hash":saved["genesis"]});
    let auth = fs::read(".deps/fiber/deps/auth").unwrap();
    assert_eq!(hash(&auth), saved["code_hashes"][0]);
    assert_eq!(format!("0x{}", hex::encode(Sha256::digest(&auth))), saved["sha256"][0]);
    let mut records = Vec::new();
    for (package, code, steps) in
        [("funding", 3, ["funded", "second", "reordered"]), ("commitment", 4, ["partial", "close", "revoked"])]
    {
        let work = &Path::new("target/mixed-review").join(package);
        let items = compile(work, package, code, &network, &saved);
        for stage in steps {
            records.push(review(work, &saved, &network, &items, stage, code));
        }
    }
    assert_ne!(records[0]["transaction"], records[2]["transaction"]);
    assert_eq!(records[0]["witness_hash"], records[2]["witness_hash"]);
    assert_ne!(records[0]["sha256"], records[2]["sha256"]);
    write(Path::new("target/mixed-review/evidence.json"), &json!(records));
}

fn compile(work: &Path, package: &str, code: usize, network: &Value, saved: &Value) -> Vec<Value> {
    let pkg = work.join("package");
    freeze(&pkg, network, package);
    let path = pkg.canonicalize().unwrap();
    let root = camino::Utf8Path::from_path(&path).unwrap();
    let entry = EntrySelection::Lock("unlock".into());
    let module = compile_ordinary_module(root, "dev", Default::default(), entry.clone()).unwrap();
    let independent = compile_module(root, "dev", Default::default(), entry).unwrap();
    let [elf, metadata, record, map] = independent.bundle();
    assert_eq!(elf, fs::read(format!("target/artifacts/{package}.elf")).unwrap());
    assert_eq!(hash(elf), saved["code_hashes"][code]);
    assert_eq!(module.artifact(), elf);
    assert_eq!(format!("0x{}", hex::encode(Sha256::digest(elf))), saved["sha256"][code]);
    fs::write(work.join("lock.elf"), elf).unwrap();
    fs::write(work.join("metadata.json"), metadata).unwrap();
    fs::write(work.join("record.json"), record).unwrap();
    fs::write(work.join("map.json"), map).unwrap();
    write(&work.join("ordinary.json"), &serde_json::to_value(module.metadata()).unwrap());
    let meta = serde_json::to_value(module.metadata()).unwrap();
    let expected = if code == 3 { json!(["exec"]) } else { json!(["spawn", "wait"]) };
    assert_eq!(meta["locks"][0]["effects"]["process_ops"], expected);
    let verifiers = meta["runtime"]["trusted_external_verifiers"].as_array().unwrap();
    assert_eq!(verifiers.len(), code - 2);
    for v in verifiers {
        assert_eq!(v["compiler_proves_internal_semantics"], false);
        assert_eq!(format!("0x{}", v["code_hash"].as_str().unwrap()), saved["code_hashes"][0]);
    }
    let strict = cellscript::proof_plan::soundness::check_metadata(module.metadata(), true);
    assert_eq!(strict.issue_count, 0, "{strict:?}");
    let mut descriptors = vec![];
    for (name, file) in [("developer", "ordinary.json"), ("architect", "metadata.json")] {
        let status = Command::new(std::env::var("SDK_CLI").unwrap())
            .current_dir(work)
            .args(["gen-builder", "--metadata", file, "--target", "typescript", "--output", &format!("{name}-sdk")])
            .status()
            .unwrap();
        assert!(status.success());
        let mut item = json!({"id":"lock","package_coordinate":module.package_coordinate(),"lock_node_id":module.lock_node_identity(),
            "entry":{"kind":"lock","name":"unlock"},"script_role":"lock",
            "files":{"artifact":"lock.elf","metadata":file,"builder_manifest":format!("{name}-sdk/cellscript-builder-manifest.json")},
            "deployment":{"network":network,"artifact_hash":hex::encode(cellscript::ckb_blake2b256(elf)),"script":null,
            "code_cell_dep":{"out_point":{"tx_hash":null,"index":code},"dep_type":"code"}}});
        if name == "developer" {
            item["compiled_source"] = json!({"package":"package","environment":"dev"});
        } else {
            item["files"]["lowering_record"] = json!("record.json");
            item["files"]["source_map"] = json!("map.json");
        }
        descriptors.push(item);
    }
    descriptors
}

fn cell(tx: &Value, i: usize) -> Value {
    let out = &tx["outputs"][i];
    let data = &tx["outputs_data"][i];
    let packed: packed::CellOutput = serde_json::from_value::<ckb_jsonrpc_types::CellOutput>(out.clone()).unwrap().into();
    let commitment = hash(&[packed.as_slice(), &decode(data)].concat());
    json!({"cell_commitment":commitment,"capacity":number(&out["capacity"]),"lock":out["lock"],"type":out["type"],"data":data})
}

fn review(work: &Path, saved: &Value, network: &Value, items: &[Value], stage: &str, code: usize) -> Value {
    let leg = &saved["cellscript"];
    let receipt = &leg[stage];
    let tx = &receipt["tx"];
    let original: packed::Transaction = serde_json::from_value::<ckb_jsonrpc_types::Transaction>(tx.clone()).unwrap().into();
    let id = format!("0x{}", hex::encode(original.calc_tx_hash().as_slice()));
    if stage == "reordered" {
        let mut reversed = leg["funded"]["tx"].clone();
        reversed["cell_deps"].as_array_mut().unwrap().reverse();
        assert_eq!(*tx, reversed);
        assert!(number(&receipt["result"]["cycles"]) > 0);
    } else {
        assert_eq!(receipt["status"]["status"], "committed");
        assert_eq!(receipt["tx_hash"], id);
    }
    let (parent, index, domain, layout, bytes) = match stage {
        "funded" | "reordered" => (&saved["opening"], 2, "funding-no-cell-deps", "prefix-pubkey-schnorr", 112),
        "second" => (&saved["opening"], 3, "funding-no-cell-deps", "prefix-pubkey-schnorr", 112),
        "partial" => (&leg["funded"], 0, "settlement", "prefix-settlement-recoverable", 157),
        "close" => (&leg["partial"], 0, "settlement", "prefix-settlement-recoverable", 157),
        "revoked" => (&leg["second"], 0, "revocation", "prefix-revocation-schnorr", 121),
        _ => unreachable!(),
    };
    let parent_tx: packed::Transaction =
        serde_json::from_value::<ckb_jsonrpc_types::Transaction>(parent["tx"].clone()).unwrap().into();
    assert_eq!(parent["status"]["status"], "committed");
    assert_eq!(parent_tx.calc_tx_hash().as_slice(), decode(&parent["tx_hash"]));
    assert_eq!(original.raw().inputs().len(), 1);
    let prev = point(&tx["inputs"][0]["previous_output"]);
    assert_eq!(prev["tx_hash"], parent["tx_hash"]);
    assert_eq!(prev["index"], index);
    let mut input = cell(&parent["tx"], index);
    let since = number(&tx["inputs"][0]["since"]);
    assert_eq!(since, if stage == "partial" { 0xa003_e800_0100_0000 } else { 0 });
    input["since"] = json!(since);
    input["out_point"] = prev;
    let script = input["lock"].clone();
    assert_eq!(script["code_hash"], saved["code_hashes"][code]);
    assert_eq!(script["hash_type"], "data2");
    let ins = vec!["channel"];
    let inputs = vec![input];
    let outs = if stage == "partial" { vec!["successor", "payout"] } else { vec!["destination"] };
    let outputs: Vec<_> = (0..original.raw().outputs().len()).map(|i| cell(tx, i)).collect();
    let deps: Vec<_> = tx["cell_deps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| json!({"out_point":point(&d["out_point"]),"dep_type":d["dep_type"]}))
        .collect();
    assert_eq!(deps.len(), 2);
    let auth = usize::from(stage != "reordered");
    for (dep, idx) in [(&deps[auth], 0), (&deps[1 - auth], code)] {
        assert_eq!(dep["out_point"]["index"], idx);
        assert_eq!(dep["out_point"]["tx_hash"], saved["deployment"]["tx_hash"]);
        assert_eq!(dep["dep_type"], "code");
    }
    let recipe = json!({"roots":[stage],"actions":{(stage):{"inputs":ins,"outputs":outs,
        "entry":{"entry":items[0]["entry"],"location":"input","port":"channel","script_role":"lock","script":script}}}});
    let plan = serde_json::from_value::<Recipe>(recipe.clone()).unwrap().plan().unwrap();
    let roles = |ports: &Vec<&str>, cells: &Vec<Value>| {
        assert_eq!(ports.len(), cells.len());
        ports.iter().zip(cells).map(|(port, v)| (RecipeRole::new(stage, *port), v.clone())).collect()
    };
    let inputs = plan.bind_inputs(roles(&ins, &inputs)).unwrap();
    let outputs = plan.bind_outputs(roles(&outs, &outputs)).unwrap();
    assert_eq!(original.witnesses().len(), 1);
    let raw = original.witnesses().get(0).unwrap().raw_data();
    assert_eq!(raw.len(), bytes);
    assert_eq!(raw[..16], 16u32.to_le_bytes().repeat(4));
    let abi = hash(layout.as_bytes());
    let digest = hash(&raw);
    let slots = json!([{"raw":{"bytes":tx["witnesses"][0],"schema_hash":abi,"commitment":digest}}]);
    let claims = json!([{"name":"channel-message","artifact":"lock","field":"raw","index":0,"ownership":"exclusive-write",
        "abi":abi,"value_commitment":digest,"signing_domain":domain}]);
    let mut data = json!({"schema":"cellscript-protocol-bundle-input-v1","network":network,
        "transaction":{"version":0,"inputs":inputs,"outputs":outputs,"cell_deps":deps,"header_deps":[],"witnesses":slots,
            "fee_policy_hash":hash(b"no-fee"),"change_policy_hash":hash(b"exact-outputs")},
        "roles":[{"name":"active","artifact":"lock","location":"input","index":0,"ownership":"shared-read","expected_lock":script}],
        "witnesses":claims});
    for (mode, item) in ["developer", "architect"].into_iter().zip(items) {
        let mut bound = item.clone();
        bound["deployment"]["script"] = script.clone();
        bound["deployment"]["code_cell_dep"]["out_point"]["tx_hash"] = saved["deployment"]["tx_hash"].clone();
        data["artifacts"] = json!([bound]);
        write(&work.join(format!("{stage}-{mode}.json")), &data);
        for index in 0..ins.len() {
            let mut changed = data.clone();
            let raw = &mut changed["transaction"]["witnesses"][index]["raw"]["bytes"];
            *raw = json!(format!("{}00", raw.as_str().unwrap()));
            let probe = work.join("changed.json");
            write(&probe, &changed);
            let error = if mode == "developer" {
                check_compiled_protocol_bundle_file(&probe).err().unwrap()
            } else {
                check_protocol_bundle_file(&probe).err().unwrap()
            };
            assert!(error.message.contains(&format!("witness[{index}].raw_bytes does not match")), "{error:?}");
        }
    }
    let developer = check_compiled_protocol_bundle_file(&work.join(format!("{stage}-developer.json"))).unwrap();
    let architect = check_protocol_bundle_file(&work.join(format!("{stage}-architect.json"))).unwrap();
    assert_eq!(developer.status, "ok", "{:?}", developer.conflicts);
    assert_eq!(architect.status, "ok", "{:?}", architect.conflicts);
    plan.check_compiled_projection(&developer.bundle).unwrap();
    plan.check_bundle(&architect.bundle).unwrap();
    let dev = serde_json::to_vec(&developer).unwrap();
    let arch = serde_json::to_vec(&architect).unwrap();
    assert!(materialize_protocol_bundle_report(&dev).is_err());
    assert!(materialize_compiled_protocol_bundle_report(&dev, &architect.bundle_hash).is_err());
    let (a, da) = materialize_compiled_protocol_bundle_report(&dev, &developer.bundle_hash).unwrap();
    let (b, db) = materialize_protocol_bundle_report(&arch).unwrap();
    assert_eq!(a.data().as_slice(), original.as_slice());
    assert_eq!(b.data().as_slice(), original.as_slice());
    assert_eq!(da.fee_shannons, 0);
    assert_eq!(db.fee_shannons, 0);
    assert_eq!(da.raw_transaction_hash, id);
    assert_eq!(db.raw_transaction_hash, id);
    let mut wrong = recipe.clone();
    wrong["actions"][stage]["entry"]["script"]["code_hash"] = saved["code_hashes"][if code == 3 { 1 } else { 2 }].clone();
    let incorrect = serde_json::from_value::<Recipe>(wrong).unwrap().plan().unwrap();
    assert!(incorrect.check_compiled_projection(&developer.bundle).is_err());
    assert!(incorrect.check_bundle(&architect.bundle).is_err());
    json!({"step":stage,"transaction":id,"bytes":original.as_slice().len(),"sha256":hex::encode(Sha256::digest(original.as_slice())),
        "recipe":recipe,"developer":da.artifact_assurance,"architect":db.artifact_assurance,"witness_bytes":bytes,"witness_hash":digest,
        "since":tx["inputs"][0]["since"],"auth_dep_index":auth,"signing_domain":domain,"stale_commitment_rejected":true,
        "wrong_script_rejected":true,"compiler_artifacts":1})
}
