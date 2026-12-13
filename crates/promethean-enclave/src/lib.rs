use ed25519_dalek::{Signer, SigningKey};
use promethean_chain::{DidCommitment, LocaleCommitment};
use promethean_net::LivenessLease;
use sha2::{Digest, Sha256};

pub fn mint_test_lease(seed: u8, locale: LocaleCommitment, issued: u64, ttl: u64) -> LivenessLease {
    let sk = SigningKey::from_bytes(&[seed; 32]);
    let mut did = [0u8; 32]; did[0] = seed;
    let mut l = LivenessLease {
        did_commitment: did, locale_commitment: locale, enclave_pubkey: sk.verifying_key().to_bytes(),
        ephemeral_vrf_pubkey: [seed.wrapping_add(99); 32], issued_tick: issued, expiry_tick: issued + ttl, signature: Vec::new(),
    };
    l.signature = sk.sign(&l.payload()).to_bytes().to_vec();
    l
}
