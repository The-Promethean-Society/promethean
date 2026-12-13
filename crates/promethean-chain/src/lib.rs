#![no_std]
extern crate alloc;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub type Hash32 = [u8; 32];
pub type DidCommitment = Hash32;
pub type LocaleCommitment = Hash32;
pub const MAX_MMR_PROOF_BYTES: usize = 4096;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct MmrSpine { pub leaf_count: u64, pub peaks: Vec<Hash32> }

impl MmrSpine {
    pub fn new() -> Self { Self { leaf_count: 0, peaks: Vec::new() } }
    pub fn append(&mut self, leaf: Hash32) -> Hash32 {
        let (mut cur, mut n) = (leaf, self.leaf_count);
        while (n & 1) == 1 {
            if let Some(l) = self.peaks.pop() {
                let mut h = Sha256::new();
                h.update(b"PROM_MMR_NODE_V1"); h.update(l); h.update(cur);
                cur = h.finalize().into();
            }
            n >>= 1;
        }
        self.peaks.push(cur); self.leaf_count += 1; self.root()
    }
    pub fn root(&self) -> Hash32 {
        let mut h = Sha256::new();
        h.update(b"PROM_MMR_ROOT_V1"); h.update(self.leaf_count.to_le_bytes());
        for p in &self.peaks { h.update(p); }
        h.finalize().into()
    }
    pub fn serialized_size(&self) -> usize { postcard::to_allocvec(self).map(|v| v.len()).unwrap_or(usize::MAX) }
}

pub fn compute_equal_daily_reward(mint: u128, dids: u64) -> (u128, u128) {
    if dids == 0 { (0, mint) } else { (mint / dids as u128, mint % dids as u128) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mmr_under_4kb() {
        let mut mmr = MmrSpine::new();
        for i in 0..10_000u64 { let mut l = [0u8; 32]; l[..8].copy_from_slice(&i.to_le_bytes()); mmr.append(l); }
        assert!(mmr.serialized_size() < MAX_MMR_PROOF_BYTES);
    }
}
