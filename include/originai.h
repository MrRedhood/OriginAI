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
#ifdef __cplusplus
}
#endif
#endif
