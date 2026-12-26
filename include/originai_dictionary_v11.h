#ifndef ORIGINAI_DICTIONARY_V11_H
#define ORIGINAI_DICTIONARY_V11_H
#include "originai_v10.h"
#ifdef __cplusplus
extern "C" {
#endif

/* Persistence format 11 (OAI11D) carries exact spatial-10 state. Existing v10
 * handles/world ABI and canonical JSON hash stay unchanged. Original OAI10Z
 * save/load and checkpoint slot names continue independently. */
#define ORIGINAI_DICTIONARY_FORMAT_V11 11u
typedef struct {
    uint64_t raw_bytes,compressed_bytes,container_bytes;
    uint32_t result;
} OriginAIDictionaryPreflightV11;
/* result 0 fits, 1 raw limit, 2 compressed limit, 3 other capacity, 4 encoding
 * failure; metrics are filled only when result0. The function itself returns
 * usual v10 status code for invalid handles/pointers. Exact raw count separate. */
uint32_t originai_v10_dictionary_format_v11(void);
uint32_t originai_v10_dictionary_raw_bytes_v11(OriginAIWorldV10*,uint64_t*);
uint32_t originai_v10_dictionary_preflight_v11(OriginAIWorldV10*,OriginAIDictionaryPreflightV11*);
uint32_t originai_v10_dictionary_save_v11(OriginAIWorldV10*,uint8_t*,uint32_t,uint32_t*);
uint32_t originai_v10_dictionary_load_v11(const uint8_t*,uint32_t,OriginAIWorldV10**);
/* Existing report layout/status 13..17; dictionary slots
 * checkpoint-a.oai11d/checkpoint-b.oai11d are independent of plain v9/v10.
 * Caller supplies pre-created durable private directory and no concurrent
 * outside mutation. Status16 means rename succeeded, durability uncertain.
 */
uint32_t originai_v10_dictionary_checkpoint_save_v11(OriginAIWorldV10*,const uint8_t*,uint32_t,OriginAICheckpointReportV10*);
uint32_t originai_v10_dictionary_checkpoint_load_v11(const uint8_t*,uint32_t,OriginAIWorldV10**,OriginAICheckpointReportV10*);
uint32_t originai_v10_dictionary_checkpoint_inspect_v11(const uint8_t*,uint32_t,OriginAICheckpointReportV10*);
#ifdef __cplusplus
}
#endif
#endif
