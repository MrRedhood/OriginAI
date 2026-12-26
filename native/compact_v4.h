#pragma once
#include <stdint.h>
struct CompactStepV4 { uint32_t consumed, produced, status; };
extern "C" void* originai_compact_v4_create(uint32_t mode) noexcept;
extern "C" void originai_compact_v4_destroy(void* context) noexcept;
extern "C" CompactStepV4 originai_compact_v4_step(void* context,
    const uint8_t* input,uint32_t input_len,uint8_t* output,uint32_t output_len,
    uint32_t finish) noexcept;

