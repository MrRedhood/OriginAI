#pragma once
#include <stdint.h>

// V1 values are copied. 0 means invalid, 1 gather, 2 rest.
extern "C" uint32_t originai_decide_v1(uint32_t reserve, uint32_t days_in_need,
    uint32_t initiative, uint32_t roll, uint32_t request) noexcept;
