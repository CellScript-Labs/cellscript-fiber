//! Archived VM measurements only. Re-execution is owned by research/failure-abi/replay.sh.
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs;

fn rows(path: &str) -> Vec<Value> {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

#[test]
fn historical_inputs_and_original_programs_bind_every_mapped_exit() {
    let root = "research/failure-abi";
    let mut changed = 0;
    for (name, count, historical) in [("funding", 12, "docs/funding.json"), ("commitments", 40, "docs/commitments.json")] {
        let archived = rows(historical);
        let unannotated = rows(&format!("{root}/control/{name}.json"));
        let mapped = rows(&format!("{root}/candidate/{name}.json"));
        assert_eq!((archived.len(), unannotated.len(), mapped.len()), (count, count, count));
        for ((mut original, mut control), mut candidate) in archived.into_iter().zip(unannotated).zip(mapped) {
            let expected = original["upstream"]["exit"].as_i64().unwrap();
            let before = control["cellscript"]["exit"].as_i64().unwrap();
            assert_eq!(original["cellscript"]["exit"], expected);
            assert_eq!(candidate["cellscript"]["exit"], expected);
            assert_eq!(before == 0, expected == 0);
            if name != "rejection-order" && before != expected {
                changed += 1;
            }
            for row in [&mut original, &mut control, &mut candidate] {
                let result = row.as_object_mut().unwrap().remove("cellscript").unwrap();
                assert!(result["group_cycles"].as_u64().unwrap() > 0);
                assert_eq!(result["tx_bytes"], row["upstream"]["tx_bytes"]);
                row.as_object_mut().unwrap().remove("diagnostic");
            }
            assert_eq!(original, control);
            assert_eq!(original, candidate);
        }
    }
    assert_eq!(changed, 26);
    let sums = fs::read_to_string(format!("{root}/SHA256SUMS")).unwrap();
    let mut checked = 0;
    for line in sums.lines() {
        let (hash, file) = line.split_once("  ").unwrap();
        let bytes = fs::read(format!("{root}/{file}")).unwrap();
        assert_eq!(hex::encode(Sha256::digest(bytes)), hash, "{file}");
        checked += 1;
    }
    assert!(checked >= 10);
}

fn rejection_paths(value: &Value, out: &mut Vec<(String, String, i64)>) {
    if let Some(matched) = value.get("matched_expected") {
        assert_eq!(matched, true);
        let expected = &value["expected"];
        out.push((
            value["label"].as_str().unwrap().into(),
            expected["source"].as_str().unwrap().into(),
            expected["error_code"].as_i64().unwrap(),
        ));
    } else if let Some(map) = value.as_object() {
        for child in map.values() {
            rejection_paths(child, out);
        }
    } else if let Some(items) = value.as_array() {
        for child in items {
            rejection_paths(child, out);
        }
    }
}

#[test]
fn signed_controls_bind_mapped_programs_and_original_rejection_paths() {
    let root = "research/failure-abi";
    let read = |file: &str| -> Value { serde_json::from_slice(&fs::read(format!("{root}/{file}")).unwrap()).unwrap() };
    let receipts = read("signed.json");
    let report = read("report.json");
    assert_eq!(receipts["revision"], include_str!("../node/ckb.rev").trim());
    assert_eq!(report["compiler"], include_str!("../research/failure-abi/compiler.rev").trim());
    let mut original = Vec::new();
    let mut mapped = Vec::new();
    rejection_paths(&receipts["original"], &mut original);
    rejection_paths(&receipts["cellscript"], &mut mapped);
    assert_eq!(original.len(), 8);
    assert!(original.iter().all(|(_, _, exit)| *exit != 0));
    assert_eq!(original, mapped);
    for sample in report["samples"].as_array().unwrap() {
        let name = sample["name"].as_str().unwrap();
        let data = fs::read(format!("{root}/candidate/{name}.json")).unwrap();
        assert_eq!(sample["candidate_replay_sha256"], hex::encode(Sha256::digest(&data)));
        let rows: Vec<Value> = serde_json::from_slice(&data).unwrap();
        assert_eq!(sample["pairs"], rows.len());
        assert_eq!(sample["after_exit_differences"], 0);
        let expected = sample["mapped"]["elf_sha256"].as_str().unwrap();
        let signed = &receipts["sha256"][if name == "funding" { 3 } else { 4 }];
        assert_eq!(signed, &format!("0x{expected}"));
        for row in &rows {
            assert_eq!(row["cellscript"]["generations"][0]["sha256"], expected);
        }
    }
}
