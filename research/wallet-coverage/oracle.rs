// SPDX-License-Identifier: MIT
// Included in the reference node driver's receipts module in a temporary tree.
#[test]
#[ignore = "requires a complete local chain receipt"]
fn export_wallet_checks() -> Result<()> {
    let dir = Path::new(&std::env::var("RUN_DIR")?).to_owned();
    let saved: Value = serde_json::from_slice(&fs::read(dir.join("signed.json"))?)?;
    // Verifies all actual signatures, group outcomes and exact CKB-VM cycles.
    replay(saved.clone())?;
    let mut rows = Vec::new();
    let deploy = &saved["deployment"]["tx"];
    let open = &saved["opening"]["tx"];
    let add = |tx: &Value, parent: &Value, index: usize| -> Result<Value> {
        let lock = packed_tx(parent)?.raw().outputs().get(index).context("cell")?.lock();
        Ok(json!({"lock":ckb_hash_hex(lock.as_slice()),"packed":ckb_hash_hex(packed_tx(tx)?.as_slice())}))
    };
    // Code bytes were compacted to null in the deployment receipt. Only
    // participant-owned funding outputs are read here.
    let mut full = deploy.clone();
    for (i, file) in load_files(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap())?.iter().enumerate() {
        full["outputs_data"][i] = json!(hex0x(file));
    }
    for index in 0..2 {
        let mut row = add(open, &full, index + 5)?;
        let w = packed::WitnessArgs::from_slice(&signed(open, index)?)?;
        let blank = w.as_builder().lock(Some(Bytes::from(vec![0; 65])).pack()).build();
        let digest = blake2b_256(
            [packed_tx(open)?.calc_tx_hash().as_slice(), &(blank.as_slice().len() as u64).to_le_bytes(), blank.as_slice()].concat(),
        );
        row["step"] = json!("opening");
        row["group"] = json!(index);
        row["digest"] = json!(hex0x(&digest));
        rows.push(row);
    }
    for (arm, start) in [("original", 0), ("cellscript", 2)] {
        let run = &saved[arm];
        for (step, parent, index) in [
            ("funded", open, start),
            ("reordered", open, start),
            ("second", open, start + 1),
            ("partial", &run["funded"]["tx"], 0),
            ("close", &run["partial"]["tx"], 0),
            ("revoked", &run["second"]["tx"], 0),
        ] {
            let tx = &run[step]["tx"];
            let mut row = add(tx, parent, index)?;
            row["arm"] = json!(arm);
            row["step"] = json!(step);
            row["group"] = json!(0);
            let digest = if step == "revoked" {
                let raw = packed_tx(tx)?.raw();
                let args = packed_tx(parent)?.raw().outputs().get(index).context("lock")?.lock().args().raw_data();
                let output = raw.outputs().get(0).context("output")?;
                let data = raw.outputs_data().get(0).context("output data")?;
                let calculate =
                    |version: u64| blake2b_256([output.as_slice(), data.as_slice(), &args[..28], &version.to_be_bytes()].concat());
                let witness = signed(tx, 0)?;
                let aggregate = witness[25..57].try_into()?;
                check_joint(&witness[25..], calculate(VERSION + 1), &aggregate)?;
                let next = calculate(VERSION + 2);
                ensure!(check_joint(&witness[25..], next, &aggregate).is_err());
                row["next"] = json!(hex0x(&next));
                calculate(VERSION + 1)
            } else {
                message(tx)?
            };
            row["digest"] = json!(hex0x(&digest));
            rows.push(row);
        }
    }
    fs::write(dir.join("oracle.json"), serde_json::to_string_pretty(&rows)? + "\n")?;
    Ok(())
}
