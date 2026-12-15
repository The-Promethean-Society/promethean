package org.lvhllc.promethean
object PrometheanFfi {
    init { System.loadLibrary("promethean_ffi") }
    external fun simulateCompanionTick(seed: Byte, baseBp: Short, sybils: Int, watchOn: Byte, glassesOn: Byte): Long
    external fun verifyMmrBytes(bytes: ByteArray): Int
}
