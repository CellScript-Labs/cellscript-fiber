//! Ephemeral signing keys and two independent nonce seeds for every MuSig2 session.
use super::*;
use ckb_types::bytes::Bytes;
use musig2::{BinaryEncoding, CompactSignature, FirstRound, KeyAggContext, PartialSignature, SecNonceSpices};

pub fn packed_tx(tx: &Value) -> Result<packed::Transaction> {
    Ok(serde_json::from_value::<ckb_jsonrpc_types::Transaction>(tx.clone())?.into())
}
pub fn digest(tx: &Value) -> Result<[u8; 32]> {
    Ok(ckb_hash(packed_tx(tx)?.raw().as_builder().cell_deps(packed::CellDepVec::default()).build().as_slice()))
}
pub fn aggregate_key(keys: [PublicKey; 2]) -> Result<[u8; 32]> {
    let p: PublicKey = KeyAggContext::new(keys)?.aggregated_pubkey();
    Ok(p.x_only_public_key().0.serialize())
}

pub fn musig(keys: &[SecretKey; 2], msg: [u8; 32]) -> Result<Vec<u8>> {
    let ctx = KeyAggContext::new(public(keys))?;
    let participant = |i: usize| -> Result<_> {
        let mut seed = [0u8; 32];
        getrandom::fill(&mut seed)?;
        let salt = SecNonceSpices::new().with_seckey(keys[i]).with_message(&msg);
        Ok(FirstRound::new(ctx.clone(), seed, i, salt)?)
    };
    let (mut a, mut b) = (participant(0)?, participant(1)?);
    a.receive_nonce(1, b.our_public_nonce())?;
    b.receive_nonce(0, a.our_public_nonce())?;
    let mut left = a.finalize(keys[0], &msg)?;
    let mut right = b.finalize(keys[1], &msg)?;
    let l: PartialSignature = left.our_signature();
    let r: PartialSignature = right.our_signature();
    left.receive_signature(1, r)?;
    right.receive_signature(0, l)?;
    let sig: CompactSignature = left.finalize()?;
    let check: CompactSignature = right.finalize()?;
    ensure!(sig == check);
    let mut data = aggregate_key(public(keys))?.to_vec();
    data.extend(sig.to_bytes());
    Ok(data)
}

pub fn ecdsa(key: &SecretKey, digest: [u8; 32]) -> Vec<u8> {
    let (id, mut_sig) = Secp256k1::new().sign_ecdsa_recoverable(&Message::from_digest(digest), key).serialize_compact();
    let mut bytes = mut_sig.to_vec();
    bytes.push(id.to_i32() as u8);
    bytes
}

fn witness(signature: &[u8]) -> Vec<u8> {
    packed::WitnessArgs::new_builder().lock(Some(Bytes::copy_from_slice(signature)).pack()).build().as_slice().to_vec()
}

// Each signed transaction has one secp input in its group and no extra witnesses.
pub fn sign(tx: &mut Value, index: usize, key: &SecretKey) -> Result<()> {
    let rpc: ckb_jsonrpc_types::Transaction = serde_json::from_value(tx.clone())?;
    ensure!(rpc.inputs.len() == rpc.witnesses.len() && index < rpc.inputs.len());
    let packed: packed::Transaction = rpc.into();
    let empty = witness(&[0; 65]);
    let mut preimage = packed.calc_tx_hash().as_slice().to_vec();
    preimage.extend((empty.len() as u64).to_le_bytes());
    preimage.extend(empty);
    let message = Message::from_digest(ckb_hash(&preimage));
    let (id, bytes) = Secp256k1::new().sign_ecdsa_recoverable(&message, key).serialize_compact();
    let mut sig = bytes.to_vec();
    sig.push(id.to_i32() as u8);
    tx["witnesses"][index] = json!(hex0x(&witness(&sig)));
    Ok(())
}
