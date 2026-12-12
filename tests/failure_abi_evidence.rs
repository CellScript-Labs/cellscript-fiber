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
            let before = original["cellscript"]["exit"].as_i64().unwrap();
            assert_eq!(control["cellscript"]["exit"], before);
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
