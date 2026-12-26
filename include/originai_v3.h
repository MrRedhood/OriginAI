#ifndef ORIGINAI_V3_H
#define ORIGINAI_V3_H
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif

/* Versioned opaque Rust world; one exclusive owner. Never copy, inspect, share
 * concurrently, double-close, or pass a stale/forged handle. Create/load write
 * fresh handle storage only on success. All other outputs are caller-owned and
 * disjoint. No API returns a pointer into the Rust world. Names are UTF-8 bytes
 * with explicit length; not necessarily NUL terminated. The hash is 64 ASCII
 * hexadecimal bytes, not NUL terminated. Status 0 is success. */
typedef struct OriginAIWorldV3 OriginAIWorldV3;
enum {
    ORIGINAI_V3_OK=0, ORIGINAI_V3_INVALID=1, ORIGINAI_V3_INTERNAL=2,
    ORIGINAI_V3_BUSY=3, ORIGINAI_V3_CAPACITY=4, ORIGINAI_V3_NO_ROUTE=5,
    ORIGINAI_V3_INSUFFICIENT=6, ORIGINAI_V3_UNRESOLVED_CANON=7, ORIGINAI_V3_BAD_SAVE=8
};
enum { ORIGINAI_V3_CANONICAL=0, ORIGINAI_V3_SYNTHETIC=1 };
enum { ORIGINAI_V3_FOOD=0, ORIGINAI_V3_WATER=1, ORIGINAI_V3_WOOD=2,
       ORIGINAI_V3_STONE=3, ORIGINAI_V3_FIBER=4, ORIGINAI_V3_MEDICINE=5 };
enum { ORIGINAI_V3_HUMAN=1, ORIGINAI_V3_SYNTHETIC_OTHER=2 };
enum { ORIGINAI_V3_ALIVE=1, ORIGINAI_V3_DEAD=2, ORIGINAI_V3_GUARDIAN=3, ORIGINAI_V3_RETIRED=4 };
enum { ORIGINAI_V3_SHELTER=1, ORIGINAI_V3_STORAGE=2 };
typedef struct {
    uint64_t next_entity_id;
    uint32_t total_records, living_entities, living_humans, detailed, local, game_over;
} OriginAIPopulationV3;
typedef struct {
    uint64_t id;
    uint32_t species_kind, species_detail, life, age_years;
    int32_t x,y;
    uint32_t has_destination;
    int32_t destination_x,destination_y;
    uint32_t health,fatigue,lod,skill,name_len;
    uint32_t inventory[6];
    uint8_t name_utf8[80];
} OriginAIEntityV3;
typedef struct {
    int32_t x,y;
    uint32_t terrain,travel_cost; /* terrain 1..9; cost 0 is impassable */
    uint64_t capacity[6],available[6];
} OriginAIChunkV3;
typedef struct {
    int32_t temperature_deci_c;
    uint32_t rainfall_mm,wind_kmh,drought,storm,heat_exposure,cold_exposure;
} OriginAIWeatherV3;
typedef struct {
    uint32_t completed_day,actor_steps,work_used,pending_days,in_progress_day,loaded_chunks,modified_chunks;
} OriginAIProgressV3;
typedef struct {
    uint64_t id;
    int32_t x,y;
    uint32_t member_count,capacity,shelter,storage,project_kind,project_work,project_required,name_len;
    uint32_t stock[6];
    uint8_t name_utf8[80];
} OriginAISettlementV3;

uint32_t originai_v3_version(void);
uint32_t originai_v3_create(uint64_t seed,uint32_t mode,uint32_t count,OriginAIWorldV3 **out);
uint32_t originai_v3_close(OriginAIWorldV3 *world);
uint32_t originai_v3_population(OriginAIWorldV3 *world,OriginAIPopulationV3 *out);
uint32_t originai_v3_entity(OriginAIWorldV3 *world,uint64_t id,OriginAIEntityV3 *out);
uint32_t originai_v3_advance(OriginAIWorldV3 *world,uint32_t days,uint32_t budget,OriginAIProgressV3 *out);
uint32_t originai_v3_chunk(OriginAIWorldV3 *world,int32_t chunk_x,int32_t chunk_y,OriginAIChunkV3 *out);
uint32_t originai_v3_weather(OriginAIWorldV3 *world,int32_t cell_x,int32_t cell_y,uint32_t day,OriginAIWeatherV3 *out);
uint32_t originai_v3_spawn_synthetic(OriginAIWorldV3 *world,uint32_t kind,uint32_t detail,uint32_t age,int32_t x,int32_t y,uint64_t *out);
uint32_t originai_v3_retire_synthetic(OriginAIWorldV3 *world,uint64_t id);
uint32_t originai_v3_destination(OriginAIWorldV3 *world,uint64_t id,int32_t x,int32_t y);
uint32_t originai_v3_gather(OriginAIWorldV3 *world,uint64_t id,uint32_t resource,uint32_t amount);
uint32_t originai_v3_transfer(OriginAIWorldV3 *world,uint64_t from,uint64_t to,uint32_t resource,uint32_t amount);
uint32_t originai_v3_establish(OriginAIWorldV3 *world,uint64_t actor,const uint8_t *name,uint32_t name_len,uint64_t *out);
uint32_t originai_v3_invite(OriginAIWorldV3 *world,uint64_t settlement,uint64_t actor,uint32_t *accepted);
uint32_t originai_v3_settlement(OriginAIWorldV3 *world,uint64_t id,OriginAISettlementV3 *out);
uint32_t originai_v3_deposit(OriginAIWorldV3 *world,uint64_t actor,uint64_t settlement,uint32_t resource,uint32_t amount);
uint32_t originai_v3_withdraw(OriginAIWorldV3 *world,uint64_t actor,uint64_t settlement,uint32_t resource,uint32_t amount);
uint32_t originai_v3_propose_structure(OriginAIWorldV3 *world,uint64_t actor,uint64_t settlement,uint32_t kind);
uint32_t originai_v3_lod(OriginAIWorldV3 *world,uint32_t enabled,int32_t x,int32_t y,uint32_t radius);
uint32_t originai_v3_hash(OriginAIWorldV3 *world,uint8_t out[64]);
/* Query length: buffer=NULL,capacity=0,non-null out_len. Too-small capacity
 * returns CAPACITY, writes required length and leaves buffer unmodified. */
uint32_t originai_v3_save(OriginAIWorldV3 *world,uint8_t *buffer,uint32_t capacity,uint32_t *out_len);
uint32_t originai_v3_load(const uint8_t *bytes,uint32_t len,OriginAIWorldV3 **out);
typedef struct {
    uint32_t health,injury,illness,day,hunger_damage,thirst_damage,exposure_damage,injury_damage,illness_damage,
             new_injury,new_illness,injury_recovered,illness_recovered,health_recovered,medicine_used;
} OriginAIHealthV3;
typedef struct {
    uint64_t learned_from_id; /* 0 means observed directly */
    int32_t x,y;
    uint32_t kind,value,confidence,first_day,last_day; /* kind:1 terrain,2 resource */
} OriginAIKnowledgeV3;
typedef struct {
    uint32_t source_version,spatial_version;
    uint64_t carried_resource_units;
    uint8_t source_hash[64],spatial_hash[64];
} OriginAIMigrationV3;
#define ORIGINAI_V3_MIGRATION_BLOCKED 9u
uint32_t originai_v3_health(OriginAIWorldV3 *world,uint64_t id,OriginAIHealthV3 *out);
uint32_t originai_v3_knowledge_count(OriginAIWorldV3 *world,uint64_t id,uint32_t *out);
uint32_t originai_v3_knowledge(OriginAIWorldV3 *world,uint64_t id,uint32_t index,OriginAIKnowledgeV3 *out);
uint32_t originai_v3_migrate_arrival(const uint8_t *bytes,uint32_t len,OriginAIWorldV3 **out,OriginAIMigrationV3 *receipt);


/* Insert before #ifdef __cplusplus closing block in include/originai_v3.h.
 * OK means assessed; inspect reply to distinguish acceptance from refusal.
 * present=0 indicates no prior offer, with all other fields zero.
 * Malformed args and busy state leave caller output unchanged.
 * Low-level destination remains only for already accepted routes. */
enum {
    ORIGINAI_V3_TRAVEL_ACCEPTED=1, ORIGINAI_V3_TRAVEL_REFUSED_HEALTH=2,
    ORIGINAI_V3_TRAVEL_REFUSED_SCARCITY=3, ORIGINAI_V3_TRAVEL_REFUSED_WEATHER=4,
    ORIGINAI_V3_TRAVEL_REFUSED_PREFERENCE=5, ORIGINAI_V3_TRAVEL_REFUSED_NO_ROUTE=6
};
typedef struct {
    uint32_t present, day;
    int32_t x,y;
    uint32_t reply;
} OriginAITravelDecisionV3;
uint32_t originai_v3_offer_destination(OriginAIWorldV3 *world,uint64_t actor,int32_t x,int32_t y,OriginAITravelDecisionV3 *out);
uint32_t originai_v3_travel_decision(OriginAIWorldV3 *world,uint64_t actor,OriginAITravelDecisionV3 *out);


#ifdef __cplusplus
}
#endif
#endif
