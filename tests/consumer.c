#include "originai.h"
#include <assert.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

_Static_assert(sizeof(OriginAIResultV1) == 52, "ABI layout");
_Static_assert(offsetof(OriginAIResultV1, state_hash) == 20, "hash offset");
int main(void) {
    assert(originai_abi_version() == ORIGINAI_ABI_VERSION);
    OriginAIResultV1 r = originai_simulate_v1(12345, 365, 0, 0, 0);
    assert(r.status == ORIGINAI_OK && r.living == 5 && r.day == 365);
    char hash[65];
    for (size_t i = 0; i < sizeof r.state_hash; ++i)
        snprintf(hash + 2*i, 3, "%02x", (unsigned)r.state_hash[i]);
    assert(strcmp(hash, "11096ee2957d05f7434e73ce435a28c0f2d9d1dfba023a434b83ca735b83cb11") == 0);
    r = originai_simulate_v1(UINT64_MAX, 1, 1, 1, ORIGINAI_REST);
    assert(r.status == ORIGINAI_OK && r.refused == 1 && r.accepted == 0);
    r = originai_simulate_v1(1, 1, 1, 1, ORIGINAI_GATHER);
    assert(r.status == ORIGINAI_OK && r.accepted == 1 && r.refused == 0);
    r = originai_simulate_v1(0, 1, 1, 6, ORIGINAI_GATHER);
    assert(r.status == ORIGINAI_INVALID);
    puts("C ABI v1 passed");
}
