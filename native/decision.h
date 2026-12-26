#pragma once
#include <stdint.h>

// V1 values are copied. 0 means invalid, 1 gather, 2 rest.
extern "C" uint32_t originai_decide_v1(uint32_t reserve, uint32_t days_in_need,
    uint32_t initiative, uint32_t roll, uint32_t request) noexcept;

// All fields travel by value. Percentages are in [0,100].
struct ContextV2 {
    uint8_t traits[12], mood[10];
    uint8_t food, water, fatigue, danger, orchard, spring, failed_food, failed_water;
    uint8_t social, rejection, shelter, skill, previous, tenure, directive, partner, noise, purpose;
};
struct ChoiceV2 { int32_t winner, score, alternative, margin, purpose; };
extern "C" ChoiceV2 originai_plan_v2(ContextV2 input) noexcept;
