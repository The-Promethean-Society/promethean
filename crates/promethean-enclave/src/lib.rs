use ed25519_dalek::{Signer, SigningKey};
use promethean_chain::{DidCommitment, LocaleCommitment};
use promethean_net::LivenessLease;
use sha2::{Digest, Sha256};

pub const MIN_PRESENCE_SCORE_BP: u16 = 6500;

pub struct LocalPresenceSample<'a> {
    pub biometric_unlocked: bool,
    pub presence_score_bp: u16,
    pub gnss_cell_token: &'a [u8],
    pub rf_neighborhood_digest: &'a [u8],
}

pub trait EnclaveWitness {
    fn did_commitment(&self) -> DidCommitment;
    fn mint_liveness_lease(
        &self,
        sample: &LocalPresenceSample<'_>,
        vrf_pk: [u8; 32],
        issued: u64,
        ttl: u64,
    ) -> Option<LivenessLease>;
}

pub struct SoftwareEnclave {
    sk: SigningKey,
    did: DidCommitment,
    salt: [u8; 32],
}

impl SoftwareEnclave {
    pub fn from_seed(seed: [u8; 32], salt: [u8; 32]) -> Self {
        let sk = SigningKey::from_bytes(&seed);
        let mut h = Sha256::new();
        h.update(b"PROM_DID_V1");
        h.update(sk.verifying_key().to_bytes());
        Self {
            sk,
            did: h.finalize().into(),
            salt,
        }
    }
}

impl EnclaveWitness for SoftwareEnclave {
    fn did_commitment(&self) -> DidCommitment {
        self.did
    }
    fn mint_liveness_lease(
        &self,
        s: &LocalPresenceSample<'_>,
        vrf_pk: [u8; 32],
        issued: u64,
        ttl: u64,
    ) -> Option<LivenessLease> {
        if !s.biometric_unlocked || s.presence_score_bp < MIN_PRESENCE_SCORE_BP {
            return None;
        }
        let mut h = Sha256::new();
        h.update(b"PROM_LOCALE_V1");
        h.update(self.salt);
        h.update(s.gnss_cell_token);
        h.update(s.rf_neighborhood_digest);
        let mut l = LivenessLease {
            did_commitment: self.did,
            locale_commitment: h.finalize().into(),
            enclave_pubkey: self.sk.verifying_key().to_bytes(),
            ephemeral_vrf_pubkey: vrf_pk,
            issued_tick: issued,
            expiry_tick: issued.saturating_add(ttl),
            signature: Vec::new(),
        };
        l.signature = self.sk.sign(&l.payload()).to_bytes().to_vec();
        Some(l)
    }
}

pub fn mint_test_lease(seed: u8, locale: LocaleCommitment, issued: u64, ttl: u64) -> LivenessLease {
    let sk = SigningKey::from_bytes(&[seed; 32]);
    let mut did = [0u8; 32];
    did[0] = seed;
    let mut l = LivenessLease {
        did_commitment: did,
        locale_commitment: locale,
        enclave_pubkey: sk.verifying_key().to_bytes(),
        ephemeral_vrf_pubkey: [seed.wrapping_add(99); 32],
        issued_tick: issued,
        expiry_tick: issued + ttl,
        signature: Vec::new(),
    };
    l.signature = sk.sign(&l.payload()).to_bytes().to_vec();
    l
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompanionModality {
    WristWatch,
    SmartGlassesAudio,
    SmartGlassesHud,
}

pub struct CompanionWitness {
    pub modality: CompanionModality,
    pub on_body_detected: bool,
    pub proximity_rtt_ns: u32,
}

pub fn effective_presence_bp(base_bp: u16, companions: &[CompanionWitness]) -> u16 {
    let mut bonus: u16 = 0;
    for c in companions {
        if c.on_body_detected && c.proximity_rtt_ns <= 150 {
            bonus = bonus.saturating_add(match c.modality {
                CompanionModality::WristWatch => 650,
                CompanionModality::SmartGlassesAudio | CompanionModality::SmartGlassesHud => 500,
            });
        }
    }
    base_bp.saturating_add(bonus).min(10_000)
}
