#ifndef ORIGINAI_H
#define ORIGINAI_H
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
#define ORIGINAI_ABI_VERSION 1u
#define ORIGINAI_OK 0u
#define ORIGINAI_INVALID 1u
#define ORIGINAI_INTERNAL 2u
#define ORIGINAI_GATHER 1u
#define ORIGINAI_REST 2u
typedef struct {
    uint32_t status;
    uint32_t day;
    uint32_t living;
    uint32_t accepted;
    uint32_t refused;
    uint8_t state_hash[32];
} OriginAIResultV1;
uint32_t originai_abi_version(void);
/* Five founders. For no directive pass zeros for day, founder and action. */
OriginAIResultV1 originai_simulate_v1(uint64_t seed, uint32_t days,
    uint32_t directive_day, uint32_t founder, uint32_t action);
/* Additive session API. The legacy ABI probe continues to return 1.
 * Use fresh storage for init/load. Exclusive access only, never memcpy a live session.
 * Close exactly once after successful init/load. Buffers must be disjoint. */
#define ORIGINAI_SESSION_VERSION 2u
#define ORIGINAI_SAVE_CAPACITY 131072u
typedef union { uint64_t align; uint8_t bytes[1024]; } OriginAISessionV2;
typedef struct {
    uint32_t status, day, advanced, pending, living, written;
    uint8_t state_hash[32];
} OriginAIResultV2;
OriginAIResultV2 originai_init_v2(OriginAISessionV2 *, uint64_t seed);
OriginAIResultV2 originai_order_v2(OriginAISessionV2 *, uint32_t day, uint32_t founder, uint32_t action);
OriginAIResultV2 originai_advance_v2(OriginAISessionV2 *, uint32_t additional_days, uint32_t budget);
OriginAIResultV2 originai_save_v2(OriginAISessionV2 *, uint8_t *buffer, uint32_t capacity);
OriginAIResultV2 originai_load_v2(OriginAISessionV2 *, const uint8_t *buffer, uint32_t length);
uint32_t originai_close_v2(OriginAISessionV2 *);
#ifdef __cplusplus
}
#endif
#endif
