use promethean_chain::{MmrSpine, MAX_MMR_PROOF_BYTES};
use promethean_enclave::{mint_test_lease, EnclaveWitness, LocalPresenceSample, SoftwareEnclave};
use promethean_net::{select_locale_winners, NetworkFrame};

#[no_mangle]
pub extern "C" fn prom_validate_wire_frame(ptr: *const u8, len: usize) -> i32 {
    if ptr.is_null() || len == 0 || len > 8192 { return -1; }
    let bytes = unsafe { core::slice::from_raw_parts(ptr, len) };
    if NetworkFrame::decode(bytes).is_ok() { 1 } else { 0 }
}

#[no_mangle]
pub extern "C" fn prom_verify_mmr_bytes(ptr: *const u8, len: usize) -> i32 {
    if ptr.is_null() || len == 0 || len >= MAX_MMR_PROOF_BYTES { return -1; }
    let bytes = unsafe { core::slice::from_raw_parts(ptr, len) };
    match postcard::from_bytes::<MmrSpine>(bytes) {
        Ok(spine) if spine.serialized_size() < MAX_MMR_PROOF_BYTES => spine.leaf_count as i32,
        _ => -2,
    }
}

#[no_mangle]
pub extern "C" fn prom_simulate_pulse_tick(seed: u8, presence_bp: u16, sybil_neighbors: u32) -> u64 {
    let enc = SoftwareEnclave::from_seed([seed; 32], [0x99; 32]);
    let sample = LocalPresenceSample {
        biometric_unlocked: true,
        presence_score_bp: presence_bp,
        gnss_cell_token: b"cell-jax-fl-01",
        rf_neighborhood_digest: b"rf-mesh-local",
    };
    let mut leases: Vec<_> = (1..=sybil_neighbors.min(100) as u8)
        .map(|i| mint_test_lease(i, [0xAA; 32], 1, 10))
        .collect();
    if let Some(own) = enc.mint_liveness_lease(&sample, [seed.wrapping_add(11); 32], 1, 10) {
        leases.push(own);
    }
    let winners = select_locale_winners(&leases, 5, &[0x77; 32], 64);
    let mut mmr = MmrSpine::new();
    for (did, _) in winners.values() {
        mmr.append(*did);
    }
    ((winners.len() as u64) << 32) | (mmr.serialized_size() as u64 & 0xFFFF_FFFF)
}

/// Packed u64: [63..48]=effective_bp, [47..32]=winners, [31..0]=mmr_bytes.
#[no_mangle]
pub extern "C" fn prom_simulate_companion_tick(seed: u8, base_bp: u16, sybils: u32, watch_on: u8, glasses_on: u8) -> u64 {
    use promethean_enclave::{effective_presence_bp, CompanionModality, CompanionWitness};
    let mut comps = Vec::new();
    if watch_on != 0 { comps.push(CompanionWitness { modality: CompanionModality::WristWatch, on_body_detected: true, proximity_rtt_ns: 45 }); }
    if glasses_on != 0 { comps.push(CompanionWitness { modality: CompanionModality::SmartGlassesHud, on_body_detected: true, proximity_rtt_ns: 35 }); }
    let eff_bp = effective_presence_bp(base_bp, &comps);
    let packed = prom_simulate_pulse_tick(seed, eff_bp, sybils);
    let winners = (packed >> 32) & 0xFFFF;
    let mmr_bytes = packed & 0xFFFF_FFFF;
    ((eff_bp as u64) << 48) | (winners << 32) | mmr_bytes
}
