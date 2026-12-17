#![no_std]
extern crate alloc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetError {
    MicroShardOverflow,
    Encode(&'static str),
    Decode(&'static str),
}

impl core::fmt::Display for NetError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::MicroShardOverflow => write!(f, "micro-shard exceeds 250 keys"),
            Self::Encode(msg) => write!(f, "wire encoding failed: {msg}"),
            Self::Decode(msg) => write!(f, "wire decoding failed: {msg}"),
        }
    }
}

impl core::error::Error for NetError {}
use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use promethean_chain::{DidCommitment, Hash32, LocaleCommitment};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const MAX_KEYS_PER_MICRO_SHARD: usize = 250;
pub const BLOOM_FILTER_BYTES: usize = 256;
pub const DEFAULT_MAX_COOLDOWN_TICKS: u64 = 120;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LivenessLease {
    pub did_commitment: DidCommitment,
    pub locale_commitment: LocaleCommitment,
    pub enclave_pubkey: [u8; 32],
    pub ephemeral_vrf_pubkey: [u8; 32],
    pub issued_tick: u64,
    pub expiry_tick: u64,
    pub signature: Vec<u8>,
}
impl LivenessLease {
    pub fn payload(&self) -> [u8; 32] {
        let mut h = Sha256::new();
        h.update(b"PROM_LEASE_V1");
        h.update(self.did_commitment);
        h.update(self.locale_commitment);
        h.update(self.enclave_pubkey);
        h.update(self.ephemeral_vrf_pubkey);
        h.update(self.issued_tick.to_le_bytes());
        h.update(self.expiry_tick.to_le_bytes());
        h.finalize().into()
    }
    pub fn is_valid_at(&self, tick: u64) -> bool {
        if tick < self.issued_tick || tick > self.expiry_tick {
            return false;
        }
        let Ok(vk) = VerifyingKey::from_bytes(&self.enclave_pubkey) else {
            return false;
        };
        let Ok(sb) = <[u8; 64]>::try_from(self.signature.as_slice()) else {
            return false;
        };
        vk.verify(&self.payload(), &Signature::from_bytes(&sb))
            .is_ok()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MicroShardHeader {
    pub shard_id: u32,
    pub key_count: u16,
    pub bloom_256: Vec<u8>,
    pub state_root: Hash32,
}

impl MicroShardHeader {
    pub fn from_keys(shard_id: u32, keys: &[Hash32], state_root: Hash32) -> Result<Self, NetError> {
        if keys.len() > MAX_KEYS_PER_MICRO_SHARD {
            return Err(NetError::MicroShardOverflow);
        }
        let mut bloom = alloc::vec![0u8; BLOOM_FILTER_BYTES];
        for k in keys {
            let b1 = (u16::from_le_bytes([k[0], k[1]]) as usize) % (BLOOM_FILTER_BYTES * 8);
            let b2 = (u16::from_le_bytes([k[2], k[3]]) as usize) % (BLOOM_FILTER_BYTES * 8);
            bloom[b1 / 8] |= 1 << (b1 % 8);
            bloom[b2 / 8] |= 1 << (b2 % 8);
        }
        Ok(Self {
            shard_id,
            key_count: keys.len() as u16,
            bloom_256: bloom,
            state_root,
        })
    }
}

pub fn compute_clamped_cooldown(local_devices: u32, t_max: u64) -> u64 {
    if local_devices <= 1 {
        1
    } else {
        (local_devices as u64 - 1).min(t_max)
    }
}

pub fn select_locale_winners(
    leases: &[LivenessLease],
    tick: u64,
    beacon: &Hash32,
    shards: u32,
) -> BTreeMap<LocaleCommitment, (DidCommitment, u32)> {
    let mut out: BTreeMap<LocaleCommitment, (DidCommitment, u32, Hash32)> = BTreeMap::new();
    for l in leases {
        if !l.is_valid_at(tick) {
            continue;
        }
        let mut h = Sha256::new();
        h.update(b"PROM_VRF_V1");
        h.update(l.ephemeral_vrf_pubkey);
        h.update(tick.to_le_bytes());
        h.update(beacon);
        let vrf: Hash32 = h.finalize().into();
        if (u16::from_le_bytes([vrf[4], vrf[5]]) % 10_000) < 2000 {
            continue;
        }
        let shard = if shards == 0 {
            0
        } else {
            u32::from_le_bytes([vrf[0], vrf[1], vrf[2], vrf[3]]) % shards
        };
        match out.get(&l.locale_commitment) {
            Some((_, _, best)) if *best <= vrf => {}
            _ => {
                out.insert(l.locale_commitment, (l.did_commitment, shard, vrf));
            }
        }
    }
    out.into_iter().map(|(k, (d, s, _))| (k, (d, s))).collect()
}

#[derive(Debug, Default, Clone)]
pub struct DailyPulseLedger {
    pub qualifying_dids: BTreeSet<DidCommitment>,
}
impl DailyPulseLedger {
    pub fn record_tick_winners(
        &mut self,
        winners: &BTreeMap<LocaleCommitment, (DidCommitment, u32)>,
    ) {
        for (did, _) in winners.values() {
            self.qualifying_dids.insert(*did);
        }
    }
    pub fn drain_for_issuance(&mut self) -> Vec<DidCommitment> {
        let out: Vec<_> = self.qualifying_dids.iter().copied().collect();
        self.qualifying_dids.clear();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn micro_shard_and_cooldown_invariants() {
        assert_eq!(
            compute_clamped_cooldown(5000, DEFAULT_MAX_COOLDOWN_TICKS),
            120
        );
        let keys: Vec<Hash32> = (0..250u8).map(|i| [i; 32]).collect();
        let hdr = MicroShardHeader::from_keys(1, &keys, [0xAA; 32]).unwrap();
        assert_eq!(hdr.bloom_256.len(), 256);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MicroShardCommit {
    pub tick: u64,
    pub header: MicroShardHeader,
    pub proposer_did: DidCommitment,
    pub locale_commitment: LocaleCommitment,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum NetworkFrame {
    GossipLease(LivenessLease),
    CommitShard(MicroShardCommit),
    CheckpointRoot {
        tick: u64,
        leaf_count: u64,
        mmr_root: Hash32,
    },
}

impl NetworkFrame {
    pub fn encode(&self) -> Result<Vec<u8>, NetError> {
        postcard::to_allocvec(self).map_err(|_| NetError::Encode("frame encode failed"))
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, NetError> {
        postcard::from_bytes(bytes).map_err(|_| NetError::Decode("frame decode failed"))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct QuorumAttestation {
    pub lease: LivenessLease,
    pub commit_signature: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct QuorumMicroShardCommit {
    pub commit: MicroShardCommit,
    pub attestations: Vec<QuorumAttestation>,
}

impl QuorumMicroShardCommit {
    pub fn commit_digest(&self) -> [u8; 32] {
        let bytes = postcard::to_allocvec(&self.commit).unwrap_or_default();
        Sha256::digest(&bytes).into()
    }

    pub fn verify_quorum(&self, min_distinct_locales: usize) -> bool {
        let digest = self.commit_digest();
        let mut seen_locales = BTreeSet::new();
        for att in &self.attestations {
            if !att.lease.is_valid_at(self.commit.tick) {
                continue;
            }
            let Ok(vk) = VerifyingKey::from_bytes(&att.lease.enclave_pubkey) else {
                continue;
            };
            let Ok(sb) = <[u8; 64]>::try_from(att.commit_signature.as_slice()) else {
                continue;
            };
            if vk.verify(&digest, &Signature::from_bytes(&sb)).is_ok() {
                seen_locales.insert(att.lease.locale_commitment);
            }
        }
        seen_locales.len() >= min_distinct_locales
    }
}
