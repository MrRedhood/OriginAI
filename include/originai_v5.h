#ifndef ORIGINAI_V5_H
#define ORIGINAI_V5_H
#include "originai_v4.h"
#ifdef __cplusplus
extern "C" {
#endif
/* Opaque v5 world; exclusive caller ownership, no internal pointers returned.
 * No API sets romantic choices, consent, conception, pregnancy or parentage.
 * Generic statuses 0..8 match v4; migration 9..12 match v4 categories.
 * All pregnancy/relationship events are abstract fictional simulation records. */
typedef struct OriginAIWorldV5 OriginAIWorldV5;
enum { ORIGINAI_V5_OK=0,ORIGINAI_V5_INVALID=1,ORIGINAI_V5_INTERNAL=2,ORIGINAI_V5_BUSY=3,ORIGINAI_V5_CAPACITY=4,
       ORIGINAI_V5_NO_ROUTE=5,ORIGINAI_V5_INSUFFICIENT=6,ORIGINAI_V5_UNRESOLVED_CANON=7,ORIGINAI_V5_BAD_SAVE=8,
       ORIGINAI_V5_NONSPATIAL_HISTORY=9,ORIGINAI_V5_UNSAFE_BOUNDARY=10,ORIGINAI_V5_ALREADY_MODERN=11,ORIGINAI_V5_NOT_CANONICAL=12 };
enum { ORIGINAI_V5_CANONICAL=0,ORIGINAI_V5_SYNTHETIC_REGION=1,ORIGINAI_V5_COMPACT=0,ORIGINAI_V5_JSON=1 };
enum { ORIGINAI_V5_INFANT=1,ORIGINAI_V5_YOUNG_CHILD,ORIGINAI_V5_CHILD,ORIGINAI_V5_ADOLESCENT,ORIGINAI_V5_ADULT,ORIGINAI_V5_ELDER };
enum { ORIGINAI_V5_GESTATIONAL=1,ORIGINAI_V5_DONOR=2,ORIGINAI_V5_ROLE_UNSPECIFIED=3 };
enum { ORIGINAI_V5_GATE_ELIGIBLE=1,ORIGINAI_V5_GATE_NOT_HUMAN,ORIGINAI_V5_GATE_NOT_ADULT,ORIGINAI_V5_GATE_NOT_LIVING,
       ORIGINAI_V5_GATE_CLOSE_KIN,ORIGINAI_V5_GATE_NOT_MUTUAL_LOVE,ORIGINAI_V5_GATE_NOT_SHARED_INTENT,ORIGINAI_V5_GATE_INCOMPATIBLE,
       ORIGINAI_V5_GATE_HEALTH_OR_NEEDS,ORIGINAI_V5_GATE_NOT_COLOCATED,ORIGINAI_V5_GATE_STALE_INTENT,ORIGINAI_V5_GATE_RECENT_COERCION };
enum { ORIGINAI_V5_PREGNANCY_ONGOING=1,ORIGINAI_V5_PREGNANCY_READY=2,ORIGINAI_V5_PREGNANCY_BORN=3,ORIGINAI_V5_PREGNANCY_LOST=4 };
enum { ORIGINAI_V5_EVENT_INTEREST=1,ORIGINAI_V5_EVENT_LOVE,ORIGINAI_V5_EVENT_PARENT_INTENT,ORIGINAI_V5_EVENT_GUARDIAN_ACCEPTED,
       ORIGINAI_V5_EVENT_GUARDIAN_REFUSED,ORIGINAI_V5_EVENT_CARE,ORIGINAI_V5_EVENT_COERCION_REFUSED,ORIGINAI_V5_EVENT_CONCEIVED,
       ORIGINAI_V5_EVENT_PREGNANCY_LOST,ORIGINAI_V5_EVENT_BIRTH,ORIGINAI_V5_EVENT_LIFE_ENDED,ORIGINAI_V5_EVENT_COMMITMENT };
typedef OriginAIPopulationV4 OriginAIPopulationV5;
typedef OriginAIEntityV4 OriginAIEntityV5;
typedef OriginAIChunkV4 OriginAIChunkV5;
typedef OriginAISettlementV4 OriginAISettlementV5;
typedef OriginAIExecutionV4 OriginAIExecutionV5;
typedef struct {
    uint64_t id,parents[2],guardians[2];
    uint32_t age,stage,role,romantic_drive,parenthood_drive,relationship_count,birth_present,birth_day,guardian_count,former_guardian_count;
} OriginAIHumanV5;
typedef struct {
    uint64_t peer;
    uint32_t meetings,attraction,affection,trust,first_contact,last_contact,choice,choice_day,parenthood,parenthood_day,mutual,commitment,commitment_day,mutual_commitment;
} OriginAIRomanceV5;
typedef struct {
    uint64_t id,gestator,donor,child;
    uint32_t present,status,conceived_day,due_day,updated_day,finished_day,risk,nutrition_deficits,intent_days[2],parent_ages[2];
} OriginAIPregnancyV5;
typedef struct {uint64_t id,actor,peer;uint32_t day,kind,amount;} OriginAIFamilyEventV5;
/* Coalesced total counts for all 12 event kinds; latest 256 event IDs retained. */
typedef struct {uint64_t counts[12],oldest_id,newest_id;uint32_t retained;} OriginAIFamilyEventsV5;
typedef struct {uint64_t attempts,failed,pregnancies;} OriginAIConceptionsV5;
typedef struct {OriginAIProgressV4 core;uint32_t births;uint64_t family_events;} OriginAIProgressV5;
typedef struct {
    uint32_t source_version,spatial_version,completed_day,pending_days,entity_records,initialized_positions;
    uint8_t source_hash[64],spatial_hash[64];
} OriginAIUpgradeV5;
uint32_t originai_v5_version(void);
uint32_t originai_v5_create(uint64_t seed,uint32_t mode,uint32_t count,OriginAIWorldV5 **out);
uint32_t originai_v5_close(OriginAIWorldV5 *world);
uint32_t originai_v5_population(OriginAIWorldV5 *world,OriginAIPopulationV5 *out);
uint32_t originai_v5_advance(OriginAIWorldV5 *world,uint32_t days,uint32_t budget,OriginAIProgressV5 *out);
uint32_t originai_v5_entity(OriginAIWorldV5 *world,uint64_t id,OriginAIEntityV5 *out);
uint32_t originai_v5_human(OriginAIWorldV5 *world,uint64_t id,OriginAIHumanV5 *out);
/* Neutral procedural parameters 0..100, not a medical or genetic-health score.
 * founder_lineage_mask records only which canonical founder roots contributed. */
typedef struct {uint64_t appearance_seed;uint32_t physical[8],temperament[5],founder_lineage_mask;} OriginAIHumanGenomeV5;
uint32_t originai_v5_genome(OriginAIWorldV5 *world,uint64_t id,OriginAIHumanGenomeV5 *out);
uint32_t originai_v5_bottleneck_unresolved(OriginAIWorldV5 *world,uint32_t *out);
uint32_t originai_v5_former_guardian(OriginAIWorldV5 *world,uint64_t actor,uint32_t index,uint64_t *out);
uint32_t originai_v5_romance(OriginAIWorldV5 *world,uint64_t id,uint32_t index,OriginAIRomanceV5 *out);
/* Eligibility query only; success is not conception, which requires actual
 * independent NPC interaction and deterministic probabilistic biological checks. */
uint32_t originai_v5_parenthood_gate(OriginAIWorldV5 *world,uint64_t a,uint64_t b,uint32_t *out);
uint32_t originai_v5_offer_guardianship(OriginAIWorldV5 *world,uint64_t adult,uint64_t child,uint32_t *reply);
/* Abusive directive is refused, causes bounded affect, never sets consent. */
uint32_t originai_v5_refuse_coercion(OriginAIWorldV5 *world,uint64_t a,uint64_t b);
uint32_t originai_v5_conceptions(OriginAIWorldV5 *world,OriginAIConceptionsV5 *out);
uint32_t originai_v5_pregnancy(OriginAIWorldV5 *world,uint64_t id,OriginAIPregnancyV5 *out);
uint32_t originai_v5_active_pregnancy(OriginAIWorldV5 *world,uint64_t actor,OriginAIPregnancyV5 *out);
uint32_t originai_v5_family_events(OriginAIWorldV5 *world,OriginAIFamilyEventsV5 *out);
uint32_t originai_v5_family_event(OriginAIWorldV5 *world,uint64_t event_id,OriginAIFamilyEventV5 *out);
uint32_t originai_v5_interest(OriginAIWorldV5 *world,uint32_t enabled,int32_t x,int32_t y,uint32_t detailed,uint32_t local,uint32_t settlement,uint32_t regional);
uint32_t originai_v5_gather(OriginAIWorldV5 *world,uint64_t actor,uint32_t r,uint32_t amount);
uint32_t originai_v5_transfer(OriginAIWorldV5 *world,uint64_t from,uint64_t to,uint32_t r,uint32_t amount);
uint32_t originai_v5_deposit(OriginAIWorldV5 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount);
uint32_t originai_v5_withdraw(OriginAIWorldV5 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount);
uint32_t originai_v5_build(OriginAIWorldV5 *world,uint64_t actor,uint64_t settlement,uint32_t kind);
uint32_t originai_v5_cancel_build(OriginAIWorldV5 *world,uint64_t actor,uint64_t settlement);
uint32_t originai_v5_spawn_synthetic(OriginAIWorldV5 *world,uint32_t kind,uint32_t detail,uint32_t age,int32_t x,int32_t y,uint64_t *out);
uint32_t originai_v5_retire_synthetic(OriginAIWorldV5 *world,uint64_t id);
uint32_t originai_v5_establish(OriginAIWorldV5 *world,uint64_t actor,const uint8_t *name,uint32_t len,uint64_t *out);
uint32_t originai_v5_invite(OriginAIWorldV5 *world,uint64_t settlement,uint64_t actor,uint32_t *accepted);
uint32_t originai_v5_leave(OriginAIWorldV5 *world,uint64_t actor);
uint32_t originai_v5_offer_travel(OriginAIWorldV5 *world,uint64_t actor,int32_t x,int32_t y,uint32_t *reply);
uint32_t originai_v5_offer_migration(OriginAIWorldV5 *world,uint64_t actor,uint64_t destination,uint32_t *reply);
uint32_t originai_v5_post_supply(OriginAIWorldV5 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount,uint32_t priority,uint64_t *out);
uint32_t originai_v5_cancel_supply(OriginAIWorldV5 *world,uint64_t actor,uint64_t task);
uint32_t originai_v5_abandon_task(OriginAIWorldV5 *world,uint64_t actor);
uint32_t originai_v5_chunk(OriginAIWorldV5 *world,int32_t x,int32_t y,OriginAIChunkV5 *out);
uint32_t originai_v5_settlement(OriginAIWorldV5 *world,uint64_t id,OriginAISettlementV5 *out);
uint32_t originai_v5_execution(OriginAIWorldV5 *world,OriginAIExecutionV5 *out);
uint32_t originai_v5_set_workers(OriginAIWorldV5 *world,uint32_t count); /* only1 */
uint32_t originai_v5_clear_caches(OriginAIWorldV5 *world);
uint32_t originai_v5_hash(OriginAIWorldV5 *world,uint8_t out[64]);
/* Compact format=0, plain=1. NULL buffer+capacity0 queries required size.
 * Too-small buffer unchanged, required size written. Explicit migration only. */
uint32_t originai_v5_save(OriginAIWorldV5 *world,uint32_t format,uint8_t *buffer,uint32_t capacity,uint32_t *out_len);
uint32_t originai_v5_load(const uint8_t *bytes,uint32_t len,OriginAIWorldV5 **out);
uint32_t originai_v5_migrate(const uint8_t *bytes,uint32_t len,OriginAIWorldV5 **out,OriginAIUpgradeV5 *receipt);
#ifdef __cplusplus
}
#endif
#endif

