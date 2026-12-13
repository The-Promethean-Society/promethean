#![no_std]
extern crate alloc;
use alloc::{collections::BTreeMap, vec::Vec};
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use promethean_chain::{DidCommitment, Hash32, LocaleCommitment};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LivenessLease {
    pub did_commitment: DidCommitment, pub locale_commitment: LocaleCommitment,
    pub enclave_pubkey: [u8; 32], pub ephemeral_vrf_pubkey: [u8; 32],
    pub issued_tick: u64, pub expiry_tick: u64, pub signature: Vec<u8>,
}
impl LivenessLease {
    pub fn payload(&self) -> [u8; 32] {
        let mut h = Sha256::new();
        h.update(b"PROM_LEASE_V1"); h.update(self.did_commitment); h.update(self.locale_commitment);
        h.update(self.enclave_pubkey); h.update(self.ephemeral_vrf_pubkey);
        h.update(self.issued_tick.to_le_bytes()); h.update(self.expiry_tick.to_le_bytes());
        h.finalize().into()
    }
    pub fn is_valid_at(&self, tick: u64) -> bool {
        if tick < self.issued_tick || tick > self.expiry_tick { return false; }
        let Ok(vk) = VerifyingKey::from_bytes(&self.enclave_pubkey) else { return false };
        let Ok(sb) = <[u8; 64]>::try_from(self.signature.as_slice()) else { return false };
        vk.verify(&self.payload(), &Signature::from_bytes(&sb)).is_ok()
    }
}
pub fn select_locale_winners(leases: &[LivenessLease], tick: u64, beacon: &Hash32, shards: u32) -> BTreeMap<LocaleCommitment, (DidCommitment, u32)> {
    let mut out: BTreeMap<LocaleCommitment, (DidCommitment, u32, Hash32)> = BTreeMap::new();
    for l in leases {
        if !l.is_valid_at(tick) { continue; }
        let mut h = Sha256::new(); h.update(b"PROM_VRF_V1"); h.update(l.ephemeral_vrf_pubkey); h.update(tick.to_le_bytes()); h.update(beacon);
        let vrf: Hash32 = h.finalize().into();
        if (u16::from_le_bytes([vrf[4], vrf[5]]) % 10_000) < 2000 { continue; }
        let shard = if shards == 0 { 0 } else { u32::from_le_bytes([vrf[0], vrf[1], vrf[2], vrf[3]]) % shards };
        match out.get(&l.locale_commitment) {
            Some((_, _, best)) if *best <= vrf => {}
            _ => { out.insert(l.locale_commitment, (l.did_commitment, shard, vrf)); }
        }
    }
    out.into_iter().map(|(k, (d, s, _))| (k, (d, s))).collect()
}
