use camino::Utf8Path;
use cellscript::CompileOptions;
use cellscript_artifact_checker::{CheckerBudgets, check_bundle};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::fs;

fn main() {
    for name in ["main", "funding", "commitment", "funding-diagnostic", "commitment-diagnostic"] {
        let package = name.trim_end_matches("-diagnostic");
        let src = if name == "main" { "src/main.cell".to_owned() } else { name.to_owned() };
        let file = Utf8Path::new("target/artifacts").join(format!("{name}.elf"));
        let opts = CompileOptions { target: Some("riscv64-elf".into()), target_profile: Some("ckb".into()), ..Default::default() };
        let program = if name != "main" {
            cellscript::compile_path_with_executable_surface_policy(
                package,
                opts,
                Some(if name == package {
                    cellscript::CompileEntryScope::Lock("unlock".into())
                } else {
                    cellscript::CompileEntryScope::Action("diagnostic".into())
                }),
                cellscript::ExecutableSurfacePolicy::DenyFailClosed,
            )
        } else {
            cellscript::compile_file_with_entry_action(src.as_str(), opts, "verify")
        }
        .unwrap_or_else(|e| panic!("{src}: {e:?}"));
        if name != "main" {
            let meta = serde_json::to_value(&program.metadata).unwrap();
            let (list, role, entry) = if name == package { ("locks", "lock", "unlock") } else { ("actions", "type", "diagnostic") };
            let selected = &meta[list][0];
            assert_eq!(selected["name"], entry);
            assert_eq!(selected["ckb_script_group"]["group_kind"], role);
            let effects = &selected["effects"];
            let (process, reads, count, helpers) = if package == "funding" {
                (json!(["exec"]), 6, 35, vec!["helper:validate"])
            } else {
                (json!(["spawn", "wait"]), 16, 147, vec!["helper:authenticate", "helper:revoke"])
            };
            assert_eq!(effects["process_ops"], process);
            assert_eq!(effects["context_reads"].as_array().unwrap().len(), reads);
            assert_eq!(effects["lifecycle_ops"], json!([]));
            let runtime = &meta["runtime"];
            assert_eq!(runtime["proof_plan"].as_array().unwrap().len(), count);
            let plan = runtime["proof_plan"].as_array().unwrap();
            assert!(plan.iter().all(|record| record["on_chain_checked"] == true && record["codegen_coverage_status"] == "covered"));
            let has_feature = |key: &str| plan.iter().any(|record| record["feature"] == key);
            assert!(has_feature("source-cell-dep:CellDep#$for_index"));
            let (operation, selected): (_, &[&str]) = if package == "funding" {
                ("exec-process-replacement", &["$selected"])
            } else {
                ("spawn-wait-checked", &["$call_tmp", "$selected"])
            };
            assert!(!has_feature(&format!("{operation}:CellDep#0")));
            for dep in selected {
                assert!(has_feature(&format!("source-cell-dep:CellDep#{dep}")));
                assert!(has_feature(&format!("cell-data-hash-require:SourceView#{dep}")));
                assert!(has_feature(&format!("{operation}:CellDep#{dep}")));
            }
            let external = runtime["trusted_external_verifiers"].as_array().unwrap();
            assert_eq!(external.len(), helpers.len());
            for scope in helpers {
                let verifier = external.iter().find(|record| record["scope"] == scope).unwrap();
                assert_eq!(verifier["compiler_proves_internal_semantics"], false);
                assert_eq!(verifier["code_hash"], "24cbc0576afd0bb1e73871363d4724d5a09f428c16090a0f2cb71de6a4221372");
                assert_eq!(verifier["adapter"], "hex4-v1");
            }
        }
        program.write_to_path(&file).unwrap();
        let meta = program.default_metadata_path(&file);
        program.write_metadata_to_path(&meta).unwrap();
        let (record, map) = program.write_verified_artifact_sidecars(&file).unwrap().unwrap();
        let report = check_bundle(
            &fs::read(&file).unwrap(),
            &fs::read(meta).unwrap(),
            &fs::read(record).unwrap(),
            &fs::read(map).unwrap(),
            &CheckerBudgets::default(),
        )
        .unwrap();
        assert!(!report.semantic_equivalence_claimed);
        let strict = cellscript::proof_plan::soundness::check_metadata(&program.metadata, true);
        println!(
            "{name}   bytes={}   sha256={}   proof_records={}   strict_issues={}",
            program.artifact_bytes.len(),
            hex::encode(Sha256::digest(&program.artifact_bytes)),
            program.metadata.runtime.proof_plan.len(),
            strict.issue_count
        );
        assert_eq!(strict.issue_count, 0, "{name} strict issues: {:?}", strict.issues);
    }
}
