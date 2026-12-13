#ifndef PROMETHEAN_FFI_H
#define PROMETHEAN_FFI_H
#include <stddef.h>
#include <stdint.h>
int32_t prom_validate_wire_frame(const uint8_t *ptr, size_t len);
int32_t prom_verify_mmr_bytes(const uint8_t *ptr, size_t len);
uint64_t prom_simulate_pulse_tick(uint8_t seed, uint16_t presence_bp, uint32_t sybil_neighbors);
#endif
