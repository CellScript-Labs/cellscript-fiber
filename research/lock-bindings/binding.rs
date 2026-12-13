// SPDX-License-Identifier: MIT
use super::*;
use cellscript_ckb_adapter::{
    ProtocolBundleLiveCellObservation, ProtocolBundleMaterializationEvidence,
    signing::{
        SigningTranscript,
        coverage::{Field, LockInput, Profile, WitnessRange},
    },
};
use ckb_types::core::TransactionView;

fn expected(file: &str, stage: &str) -> Value {
    let dir = std::env::var("TRIAL").unwrap();
    let list: Vec<Value> = serde_json::from_slice(&fs::read(format!("{dir}/{file}.json")).unwrap()).unwrap();
    let mut rows = list.into_iter().filter(|row| row["arm"] == "cellscript" && row["step"] == stage);
    let one = rows.next().unwrap();
    assert!(rows.next().is_none());
    one
}

fn offset(bytes: &[u8], base: usize, i: usize) -> usize {
    let start = base + 4 * (i + 1);
    base + u32::from_le_bytes(bytes[start..start + 4].try_into().unwrap()) as usize
}

pub(super) fn check(
    work: &Path,
    stage: &str,
    parent: &packed::Transaction,
    index: usize,
    tx: &TransactionView,
    roles: [(&str, &ProtocolBundleMaterializationEvidence, &str); 2],
) -> Value {
    let reference = expected("sites", stage);
    let resolved = expected("coverage", stage);
    let raw = tx.data();
    let packed = raw.as_slice();
    let point = raw.raw().inputs().get(0).unwrap().previous_output();
    assert_eq!(parent.calc_tx_hash(), point.tx_hash());
    assert_eq!(index, u32::from_le_bytes(point.index().as_slice().try_into().unwrap()) as usize);
    let cells = [ProtocolBundleLiveCellObservation {
        out_point: point,
        output: parent.raw().outputs().get(index).unwrap(),
        data: parent.raw().outputs_data().get(index).unwrap().raw_data(),
    }];
    let script = cells[0].output.lock();
    let revoke = stage == "revoked";
    let site_index = usize::from(matches!(stage, "partial" | "close"));
    assert_eq!(reference["index"], site_index);
    let mut bindings = vec![];
    let load = |mode: &str| fs::read(work.join(format!("{mode}-sdk/cellscript-builder-manifest.json"))).unwrap();
    for (mode, ev, trusted) in roles {
        let other = if mode == "developer" { "architect" } else { "developer" };
        assert!(ev.signing_sites(trusted, "lock", &load(other)).is_err());
        let sites = ev.signing_sites(trusted, "lock", &load(mode)).unwrap();
        assert_eq!(serde_json::to_value(&sites.sites()[site_index]).unwrap(), reference["site"]);
        assert!(sites.review_lock(usize::MAX, tx, ev, &cells, LockInput::RawWithoutCellDeps).is_err());
        let review = if revoke {
            assert!(sites.review_lock(site_index, tx, ev, &cells, LockInput::RawWithoutCellDeps).is_err());
            let begin = offset(packed, 0, 0);
            let first = |column| offset(packed, offset(packed, begin, column), 0);
            let output = raw.raw().outputs().get(0).unwrap();
            let data = raw.raw().outputs_data().get(0).unwrap();
            let suffix = [&script.args().raw_data()[..28], &raw.witnesses().get(0).unwrap().raw_data()[17..25]].concat();
            let mut arguments: SigningTranscript = serde_json::from_value(json!({
                "mode":{"kind":"blake2b256","personalization":b"ckb-default-hash".to_vec()},
                "prefix":[],"suffix":suffix,"parts":[
                    {"frame":"raw","span":{"offset":first(4),"length":output.as_slice().len()}},
                    {"frame":"raw","span":{"offset":first(5),"length":data.as_slice().len()}}
                ]
            }))
            .unwrap();
            let fields = vec![
                Field::Output { index: 0 },
                Field::OutputData { index: 0 },
                Field::LockArgs { offset: 0, length: 28 },
                Field::WitnessRange { range: WitnessRange { slot: 0, offset: 17, length: 8 } },
            ];
            let call = |index, arguments: &SigningTranscript, fields: Vec<Field>| {
                let profile = Profile::ResolvedFields { personalization: *b"ckb-default-hash", fields };
                sites.review_lock(index, tx, ev, &cells, LockInput::Packed { profile, arguments })
            };
            assert!(call(1, &arguments, fields.clone()).is_err());
            let reviewed = call(site_index, &arguments, fields.clone()).unwrap();
            let mut reversed = fields.clone();
            reversed.swap(0, 1);
            assert!(call(site_index, &arguments, reversed).is_err());
            arguments.suffix[35] ^= 1;
            assert!(call(site_index, &arguments, fields).is_err());
            reviewed
        } else {
            let mut stale = cells.clone();
            stale[0].data = ckb_types::bytes::Bytes::from_static(b"different");
            assert!(sites.review_lock(site_index, tx, ev, &stale, LockInput::RawWithoutCellDeps).is_err());
            sites.review_lock(site_index, tx, ev, &cells, LockInput::RawWithoutCellDeps).unwrap()
        };
        let message = &review.resolved.message;
        assert_eq!(reference["descriptor"], review.operation_descriptor);
        assert_eq!(reference["digest"], format!("0x{}", hex::encode(message.digest)));
        assert_eq!(reference["packed"], format!("0x{}", message.packed_hash));
        assert_eq!(reference["lock"], format!("0x{}", message.coverage.lock_hash));
        assert_eq!(resolved["descriptor"], message.descriptor);
        assert_eq!(resolved["updates"], serde_json::to_value(&message.coverage.updates).unwrap());
        // Bundle identity includes local source provenance. Reconstruct each
        // complete binding from its own bundle hash and the same signed data.
        let operation: cellscript_artifact_checker::transcript::Operation = serde_json::from_value(reference["site"].clone()).unwrap();
        let compute = |bundle: &str| {
            use cellscript_artifact_checker::canonical_hash;
            let resolved = canonical_hash(
                "cellscript-bundle-lock-review-v1",
                &(
                    bundle,
                    ev.artifact_assurance,
                    &ev.network_chain_id,
                    &ev.network_genesis_hash,
                    &message.packed_hash,
                    &message.descriptor,
                    message.digest,
                ),
            )
            .unwrap();
            canonical_hash(
                "cellscript-bundle-lock-operation-v1",
                &(resolved, "lock", site_index, &operation, &reference["descriptor"]),
            )
            .unwrap()
        };
        assert_eq!(compute(trusted), review.binding);
        let archive: Vec<Value> = serde_json::from_slice(&fs::read(std::env::var("ARCHIVE").unwrap()).unwrap()).unwrap();
        let row = archive.iter().find(|r| r["step"] == stage).unwrap();
        let prior = row["bindings"].as_array().unwrap().iter().find(|v| v["mode"] == mode).unwrap();
        let id = prior["bundle"].as_str().unwrap();
        assert_eq!(hex::decode(id).unwrap().len(), 32);
        assert_eq!(compute(id), prior["binding"]);
        bindings.push(json!({"mode":mode,"bundle":trusted,"binding":review.binding,
            "operation":review.operation_descriptor,"coverage":message.descriptor,"digest":reference["digest"]}));
    }
    assert_ne!(bindings[0]["binding"], bindings[1]["binding"]);
    assert_ne!(bindings[0]["bundle"], bindings[1]["bundle"]);
    json!(bindings)
}
