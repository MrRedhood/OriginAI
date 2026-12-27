/* Deterministic ABI stress. Invalid operations must not mutate the world. */
#include "originai_v20.h"
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define REQUIRE(expr) do { if (!(expr)) { \
    fprintf(stderr, "ABI20 stress failed at line %d: %s\n", __LINE__, #expr); \
    exit(EXIT_FAILURE); \
} } while (0)

typedef OriginAIWorldV20 World;

static uint32_t draw(uint32_t *state) {
    *state = 1664525u * *state + 1013904223u;
    return *state;
}

static void same(World *a, World *b) {
    uint8_t left[64], right[64];
    REQUIRE(!originai_v20_hash(a, left));
    REQUIRE(!originai_v20_hash(b, right));
    REQUIRE(!memcmp(left, right, sizeof left));
}

static World *reload(World *w, uint32_t *state, unsigned *equivalent) {
    uint32_t n;
    REQUIRE(!originai_v20_save(w, ORIGINAI_V20_COMPACT, NULL, 0, &n) && n);
    uint8_t *bytes = malloc(n);
    REQUIRE(bytes && !originai_v20_save(w, ORIGINAI_V20_COMPACT, bytes, n, &n));
    World *copy = NULL;
    REQUIRE(!originai_v20_load(bytes, n, &copy));
    same(w, copy);
    if (state) {
        for (unsigned j = 0; j < 10; j++) {
            uint32_t offset = draw(state) % n;
            uint8_t original = bytes[offset];
            bytes[offset] ^= (uint8_t)(1u << (draw(state) % 8));
            World *out = NULL;
            uint32_t code = originai_v20_load(bytes, n, &out);
            if (code == ORIGINAI_V20_OK) {
                /* Distinct compressed bit patterns can decode identically.
                 * Accept them only when authoritative state is unchanged. */
                same(w, out);
                REQUIRE(!originai_v20_close(out));
                out = NULL;
                ++*equivalent;
            } else {
                REQUIRE(code != ORIGINAI_V20_INTERNAL && !out);
            }
            bytes[offset] = original;
            code = originai_v20_load(bytes, offset, &out);
            REQUIRE(code != ORIGINAI_V20_OK && code != ORIGINAI_V20_INTERNAL && !out);
        }
    }
    free(bytes);
    return copy;
}

int main(void) {
    uint32_t state = 5489;
    unsigned rejected = 0, accepted = 0, equivalent = 0;
    for (uint32_t seed = 1; seed <= 32; seed++) {
        World *w = NULL;
        uint64_t camp;
        REQUIRE(!originai_v20_create(seed, ORIGINAI_V20_CANONICAL, 5, &w));
        REQUIRE(!originai_v20_establish(w, 1, (const uint8_t *)"Bench", 5, &camp));
        REQUIRE(!originai_v20_gather(w, 1, ORIGINAI_V3_FOOD, 50));
        REQUIRE(!originai_v20_deposit(w, 1, camp, ORIGINAI_V3_FOOD, 50));
        REQUIRE(!originai_v20_set_waste_pressure(w, 1));
        REQUIRE(originai_v20_set_workers(w, 2) == ORIGINAI_V20_INVALID);
        for (unsigned j = 0; j < 100; j++) {
            uint32_t n = j % 4 == 0 ? UINT32_MAX : draw(&state) % 21;
            uint32_t item = draw(&state) % 8;
            uint8_t before[64], after[64];
            REQUIRE(!originai_v20_hash(w, before));
            uint32_t code;
            switch (j % 3) {
                case 0: code = originai_v20_gather(w, 1, item, n); break;
                case 1: code = originai_v20_withdraw(w, 1, camp, item, n); break;
                default: code = originai_v20_deposit(w, 1, camp, item, n);
            }
            if (code) {
                REQUIRE(code != ORIGINAI_V20_INTERNAL && !originai_v20_hash(w, after));
                REQUIRE(!memcmp(before, after, sizeof before));
                ++rejected;
            } else {
                ++accepted;
            }
        }
        OriginAIProgressV20 p;
        REQUIRE(!originai_v20_advance(w, 90, 1, &p));
        World *reference = reload(w, NULL, NULL);
        REQUIRE(!originai_v20_advance(reference, 0, UINT32_MAX, &p) && !p.core.pending_days);
        for (unsigned j = 0; j < 4; j++) {
            uint32_t budget = 1 + draw(&state) % 151;
            REQUIRE(!originai_v20_advance(w, 0, budget, &p) && p.core.work_used <= budget);
            World *copy = reload(w, &state, &equivalent);
            REQUIRE(!originai_v20_close(w));
            w = copy;
        }
        while (p.core.pending_days) {
            uint32_t budget = 1 + draw(&state) % 97;
            REQUIRE(!originai_v20_advance(w, 0, budget, &p));
            REQUIRE(p.core.work_used && p.core.work_used <= budget);
        }
        same(w, reference);
        REQUIRE(!originai_v20_close(reference) && !originai_v20_close(w));
    }
    REQUIRE(accepted && rejected);
    printf("{\"seeds\":32,\"accepted\":%u,\"rejected_unchanged\":%u,"
           "\"mutations\":2560,\"equivalent_decodings\":%u}\n",
           accepted, rejected, equivalent);
    return 0;
}
