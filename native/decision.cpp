#include "decision.h"

extern "C" uint32_t originai_decide_v1(uint32_t reserve, uint32_t days_in_need,
    uint32_t initiative, uint32_t roll, uint32_t request) noexcept {
    if (reserve > 10 || days_in_need > 6 || initiative > 100 || roll > 99 || request > 2)
        return 0;
    // Survival takes precedence over any request.
    if (days_in_need != 0 || reserve < 5) return 1;
    if (reserve == 10) return 2;
    if (request == 2 && roll >= initiative / 2) return 2;
    const auto threshold = initiative + (request == 1 ? 10u : 0u);
    return roll < threshold ? 1u : 2u;
}
