use promethean_chain::{AssetEnvelope, HolographicLedger, SubClusterCommitment, MAX_MMR_PROOF_BYTES};
use promethean_enclave::{mint_test_lease, EnclaveWitness, LocalPresenceSample, SoftwareEnclave};
use promethean_net::{select_locale_winners, DailyPulseLedger, MicroShardCommit, MicroShardHeader, NetworkFrame};

fn main() {
    let mut ledger = HolographicLedger::default();
    let mut pulses = DailyPulseLedger::default();

    // 1. Register Canonical Asset Envelope
    ledger.register_asset(AssetEnvelope {
        asset_id: [0x01; 32], supply_invariant: 1_000_000, controller_did: [0x02; 32],
        compliance_rule_hash: [0x03; 32], atomic_swap_hook: [0x04; 32],
    }).unwrap();

    // 2. Simulate 20 warehouse Sybils in cell 0xAA + 4 honest neighbors in cells 0xB1..0xB4
    let mut leases: Vec<_> = (1..=20u8).map(|i| mint_test_lease(i, [0xAA; 32], 1, 10)).collect();
    for c in 1..=4u8 {
        let enc = SoftwareEnclave::from_seed([c + 50; 32], [0x99; 32]);
        let s = LocalPresenceSample { biometric_unlocked: true, presence_score_bp: 8500, gnss_cell_token: &[c], rf_neighborhood_digest: &[c, c] };
        leases.push(enc.mint_liveness_lease(&s, [c + 80; 32], 1, 10).unwrap());
    }

    // 3. Execute VRF tick with single-locale clamping & commit winning micro-shards
    let winners = select_locale_winners(&leases, 5, &[0x77; 32], 64);
    pulses.record_tick_winners(&winners);
    for (idx, (locale, (did, shard_id))) in winners.iter().enumerate() {
        let hdr = MicroShardHeader::from_keys(*shard_id, &[[idx as u8; 32]], [0x55; 32]).unwrap();
        let frame = NetworkFrame::CommitShard(MicroShardCommit { tick: 5, header: hdr, proposer_did: *did, locale_commitment: *locale });
        let wire = frame.encode().unwrap();
        assert_eq!(NetworkFrame::decode(&wire).unwrap(), frame);
        ledger.spine.append(sha2_leaf(&wire));
    }

    // 4. Commit Holographic Sub-Cluster & settle equal 24h issuance
    ledger.commit_subcluster(SubClusterCommitment {
        cluster_id: [0xCC; 32], asset_id: [0x01; 32], locked_supply: 250_000,
        sub_mmr_root: [0xDD; 32], conservation_proof: [0xEE; 32], epoch: 1,
    }).unwrap();
    let active = pulses.drain_for_issuance();
    let per_human = ledger.settle_daily_issuance(10_000, &active);

    println!("PROM End-to-End Simulation Complete:");
    println!("  Total leases submitted : {} (20 Sybil in 1 locale + 4 distinct locales)", leases.len());
    println!("  Locale winners elected : {} (<= 5 max possible)", winners.len());
    println!("  Equal 24h PROM / human : {} atomic units (rollover={})", per_human, ledger.issuance_rollover);
    println!("  Global MMR spine       : {} leaves, {} bytes (< {} KB limit)", ledger.spine.leaf_count, ledger.spine.serialized_size(), MAX_MMR_PROOF_BYTES / 1024);
}

fn sha2_leaf(data: &[u8]) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    Sha256::digest(data).into()
}
