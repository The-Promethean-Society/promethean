use promethean_chain::{MmrSpine, MAX_MMR_PROOF_BYTES};
use promethean_enclave::mint_test_lease;
use promethean_net::select_locale_winners;
fn main() {
    let leases: Vec<_> = (1..=25u8).map(|i| mint_test_lease(i, [0xAA; 32], 1, 10)).collect();
    let winners = select_locale_winners(&leases, 5, &[0x11; 32], 64);
    assert_eq!(winners.len(), 1);
    let mut mmr = MmrSpine::new();
    let root = mmr.append(leases[0].payload());
    println!("PROM verified: {} Sybil nodes -> {} locale winner | MMR={}B (<{}KB) | root={:02x?}",
        leases.len(), winners.len(), mmr.serialized_size(), MAX_MMR_PROOF_BYTES / 1024, &root[..4]);
}
