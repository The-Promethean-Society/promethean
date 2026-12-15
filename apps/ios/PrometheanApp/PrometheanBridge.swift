import Foundation
@_silgen_name("prom_hydrate_state")
func prom_hydrate_state(_ seed: UInt8, _ baseBp: UInt16, _ sybils: UInt32, _ watchOn: UInt8, _ glassesOn: UInt8) -> PrometheanStatePacket

public struct PrometheanStatePacket {
    public var chain_height: UInt64; public var state_elements: UInt32; public var parity_equilibrium_bp: UInt16
    public var effective_presence_bp: UInt16; public var locale_winners: UInt16; public var sybils_clamped: UInt16
    public var mmr_bytes: UInt32; public var daily_prom_issuance: UInt64; public var uvt_envelope: UInt64
    public var watch_coupled: UInt8; public var glasses_coupled: UInt8
    public var unit_root_prefix: (UInt8,UInt8,UInt8,UInt8,UInt8,UInt8,UInt8,UInt8)
}
