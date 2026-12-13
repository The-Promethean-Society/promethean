# Promethean Holographic Blockchain (`PROM`)

Host-blind, deterministic settlement fabric governed by `ADR-002`:
- **`crates/promethean-chain`**: Pure `no_std` `< 4 KB` Merkle Mountain Range (`MMR`) spine, Canonical Asset Envelopes, single-hop atomic swaps, and flat 24h equal issuance.
- **`crates/promethean-net`**: Host-blind P2P gossip codec, Ristretto/SHA-256 VRF shard assignment, single-locale (`1`-vote-per-Spatial-Cell) clamping, density cooldown ceiling, and committee quorum verification.
- **`crates/promethean-enclave`**: Hardware witness boundary (`Secure Enclave` / `StrongBox` / `TPM 2.0`) emitting `LivenessLease`s with zero raw telemetry egress.
- **`crates/promethean-wasm` & `crates/promethean-ffi`**: Zero-install `wasm32` browser light auditor and C-ABI bindings for iOS App Store, Android Play Store / `.apk`, and desktop installers.
