#ifndef ORIGINAI_V4_H
#define ORIGINAI_V4_H
#include "originai_v3.h"
#ifdef __cplusplus
extern "C" {
#endif
/* Opaque v4 handle, exclusive owner. Never forge, alias or double-close.
 * All outputs are caller-owned copied values; no internal pointers returned.
 * Status 0=success; 1..8 match v3, migration statuses 9..12 below.
 * Refusal is successful assessment with nonaccepted reply, not an API error.
 * Names/hash use explicit lengths (hash always 64 lowercase ASCII bytes). */
typedef struct OriginAIWorldV4 OriginAIWorldV4;
enum { ORIGINAI_V4_OK=0,ORIGINAI_V4_INVALID=1,ORIGINAI_V4_INTERNAL=2,ORIGINAI_V4_BUSY=3,
       ORIGINAI_V4_CAPACITY=4,ORIGINAI_V4_NO_ROUTE=5,ORIGINAI_V4_INSUFFICIENT=6,ORIGINAI_V4_UNRESOLVED_CANON=7,
       ORIGINAI_V4_BAD_SAVE=8,ORIGINAI_V4_NONSPATIAL_HISTORY=9,ORIGINAI_V4_PARTIAL_SPATIAL_DAY=10,
       ORIGINAI_V4_ALREADY_MODERN=11,ORIGINAI_V4_NOT_CANONICAL=12 };
enum { ORIGINAI_V4_CANONICAL=0,ORIGINAI_V4_SYNTHETIC_REGION=1,ORIGINAI_V4_COMPACT=0,ORIGINAI_V4_JSON=1 };
enum { ORIGINAI_V4_GOAL_FOOD=1,ORIGINAI_V4_GOAL_WATER,ORIGINAI_V4_GOAL_RECOVER,ORIGINAI_V4_GOAL_SHELTER,
       ORIGINAI_V4_GOAL_EXPLORE,ORIGINAI_V4_GOAL_SUPPLIES,ORIGINAI_V4_GOAL_STUDY,ORIGINAI_V4_GOAL_SOCIAL,
       ORIGINAI_V4_GOAL_HELP,ORIGINAI_V4_GOAL_CONTRIBUTE,ORIGINAI_V4_GOAL_TRAVEL,ORIGINAI_V4_GOAL_REST };
enum { ORIGINAI_V4_PLAN_ACTIVE=1,ORIGINAI_V4_PLAN_COMPLETED=2,ORIGINAI_V4_PLAN_POSTPONED=3,ORIGINAI_V4_PLAN_ABANDONED=4 };
enum { ORIGINAI_V4_CURRENT_PLAN=0,ORIGINAI_V4_LAST_COMPLETED=1,ORIGINAI_V4_LAST_INTERRUPTED=2 };
enum { ORIGINAI_V4_PLANET=0,ORIGINAI_V4_REGION=1,ORIGINAI_V4_SETTLEMENT=2 };
enum { ORIGINAI_V4_BUILD=1,ORIGINAI_V4_SUPPLY=2,ORIGINAI_V4_TASK_OPEN=1,ORIGINAI_V4_TASK_COMPLETED=2,ORIGINAI_V4_TASK_CANCELLED=3 };
enum { ORIGINAI_V4_MIGRATION_ACCEPTED=1,ORIGINAI_V4_MIGRATION_REFUSED_HEALTH=2,
       ORIGINAI_V4_MIGRATION_REFUSED_PREFERENCE=3,ORIGINAI_V4_MIGRATION_REFUSED_NO_ROUTE=4,
       ORIGINAI_V4_MIGRATION_REFUSED_EXISTING=5 };
/* Existing copied record layouts, explicitly reused for v4 (entity.lod is 0..4). */
typedef OriginAIEntityV3 OriginAIEntityV4;
typedef OriginAIChunkV3 OriginAIChunkV4;
typedef OriginAIWeatherV3 OriginAIWeatherV4;
typedef OriginAIHealthV3 OriginAIHealthV4;
typedef OriginAIKnowledgeV3 OriginAIKnowledgeV4;
typedef OriginAISettlementV3 OriginAISettlementV4;
typedef struct {
    uint64_t next_entity_id;
    uint32_t total_records,living_entities,living_humans,completed_day,pending_days,game_over,tiers[5];
} OriginAIPopulationV4;
typedef struct {
    uint32_t completed_day,actor_steps,work_used,pending_days,in_progress_day,loaded_chunks,modified_chunks,aggregate_work;
    uint64_t aggregate_total;
} OriginAIProgressV4;
typedef struct {
    uint64_t partner;
    uint32_t present,goal,alternative,cause,status;
    int32_t score,margin;
    uint32_t start_day,evaluated_day,has_target;
    int32_t x,y;
    uint32_t progress,required,attempts;
} OriginAIPlanV4;
/* Traits: curiosity,courage,sociability,empathy,cooperation,independence,ambition,
 * patience,adaptability,risk tolerance,sensitivity,trust disposition.
 * Moods: happiness,sadness,fear,anger,stress,hope,trust,loneliness,confidence,grief. */
typedef struct {
    uint32_t traits[12],moods[10],tier,tier_transitions,cognition_steps,relationships,known_settlements,plan_switches;
    uint32_t purpose_goal,purpose_start,purpose_review,purpose_progress,purpose_required;
    uint64_t recent_peer;
    uint32_t recent_day,recent_outcome; /* 0 absent,1 observed,2 lesson,3 aid,4 refusal */
} OriginAIMindV4;
typedef struct {
    uint64_t peer;
    uint32_t familiarity,trust,friendship,respect,cooperation,conflicts,rivalry,last_contact,death_known;
} OriginAIRelationshipV4;
typedef struct {
    uint64_t id,settlement;
    uint32_t kind,resource_or_structure,state,priority,required,progress,posted_day,refusals,releases,workers;
    uint64_t worker_ids[4];
} OriginAITaskV4;
typedef struct {
    uint64_t actor,task;
    uint32_t present,phase,accepted_day,expiry_day,failures; /* phase:1 acquire,2 deliver,3 labor */
} OriginAIWorkerV4;
typedef struct {
    uint64_t from,destination,offer_destination;
    uint32_t present,status,offer_day,offer_reply,start_day,last_day,finished_day,stalled_days,traversed,remaining;
    int32_t x,y,next_x,next_y; /* status 1 travelling,2 arrived,3 abandoned */
} OriginAIMigrationV4;
typedef struct {
    uint64_t personal_stock[6],gathered[6],consumed[6],known_capacity[6],available[6],communal_stock[6],health_sum;
    uint32_t kind,complete,day,resource_day,living,humans,shortages,exposed,migrants,deaths,labor,tiers[5];
    uint32_t regions,settlements,modified_chunks,extinct,renewal,onsite,project_progress,project_required,
      shelter,weather_danger,supply_proposals,event_kind,event_day,event_occurrences;
} OriginAISummaryV4;
typedef struct {
    uint32_t source_version,spatial_version,completed_day,pending_days,entity_records,initialized_positions;
    uint64_t gathered[6],consumed[6];
    uint8_t source_hash[64],spatial_hash[64];
} OriginAIMigrationReceiptV4;
typedef struct {
    uint32_t workers,parallel_supported,route_cache_entries,route_cache_limit,loaded_chunks,chunk_cache_limit;
} OriginAIExecutionV4;
uint32_t originai_v4_version(void);
uint32_t originai_v4_create(uint64_t seed,uint32_t mode,uint32_t count,OriginAIWorldV4 **out);
uint32_t originai_v4_close(OriginAIWorldV4 *world);
uint32_t originai_v4_population(OriginAIWorldV4 *world,OriginAIPopulationV4 *out);
uint32_t originai_v4_advance(OriginAIWorldV4 *world,uint32_t days,uint32_t budget,OriginAIProgressV4 *out);
uint32_t originai_v4_entity(OriginAIWorldV4 *world,uint64_t id,OriginAIEntityV4 *out);
uint32_t originai_v4_mind(OriginAIWorldV4 *world,uint64_t id,OriginAIMindV4 *out);
uint32_t originai_v4_plan(OriginAIWorldV4 *world,uint64_t id,uint32_t selector,OriginAIPlanV4 *out);
uint32_t originai_v4_relationship(OriginAIWorldV4 *world,uint64_t id,uint32_t index,OriginAIRelationshipV4 *out);
uint32_t originai_v4_known_settlement(OriginAIWorldV4 *world,uint64_t id,uint32_t index,uint64_t *out);
/* Summary coordinates are signed REGION coordinates, not cells; id is settlement
 * ID for kind=2; planet ignores x,y,id. Complete=0 means partial/historical,
 * resource_day is separate for atomic renewal. Capacity covers modified chunks
 * only, not theoretical planetary geography. Daily activity is actor-update
 * region attributed; final living stock is reconciled after all actor turns. */
uint32_t originai_v4_summary(OriginAIWorldV4 *world,uint32_t kind,int32_t region_x,int32_t region_y,uint64_t id,OriginAISummaryV4 *out);
uint32_t originai_v4_task_count(OriginAIWorldV4 *world,uint32_t *out);
uint32_t originai_v4_task(OriginAIWorldV4 *world,uint64_t id,OriginAITaskV4 *out);
uint32_t originai_v4_worker(OriginAIWorldV4 *world,uint64_t actor,OriginAIWorkerV4 *out);
uint32_t originai_v4_migration(OriginAIWorldV4 *world,uint64_t actor,OriginAIMigrationV4 *out);
uint32_t originai_v4_interest(OriginAIWorldV4 *world,uint32_t enabled,int32_t x,int32_t y,uint32_t detailed,uint32_t local,uint32_t settlement,uint32_t regional);
uint32_t originai_v4_offer_travel(OriginAIWorldV4 *world,uint64_t actor,int32_t x,int32_t y,uint32_t *reply);
uint32_t originai_v4_offer_migration(OriginAIWorldV4 *world,uint64_t actor,uint64_t destination,uint32_t *reply);
uint32_t originai_v4_post_supply(OriginAIWorldV4 *world,uint64_t actor,uint64_t settlement,uint32_t resource,uint32_t amount,uint32_t priority,uint64_t *out);
uint32_t originai_v4_cancel_supply(OriginAIWorldV4 *world,uint64_t actor,uint64_t task);
uint32_t originai_v4_abandon_task(OriginAIWorldV4 *world,uint64_t actor);
uint32_t originai_v4_gather(OriginAIWorldV4 *world,uint64_t actor,uint32_t resource,uint32_t amount);
uint32_t originai_v4_transfer(OriginAIWorldV4 *world,uint64_t from,uint64_t to,uint32_t resource,uint32_t amount);
uint32_t originai_v4_deposit(OriginAIWorldV4 *world,uint64_t actor,uint64_t settlement,uint32_t resource,uint32_t amount);
uint32_t originai_v4_withdraw(OriginAIWorldV4 *world,uint64_t actor,uint64_t settlement,uint32_t resource,uint32_t amount);
uint32_t originai_v4_build(OriginAIWorldV4 *world,uint64_t actor,uint64_t settlement,uint32_t kind);
uint32_t originai_v4_cancel_build(OriginAIWorldV4 *world,uint64_t actor,uint64_t settlement);
uint32_t originai_v4_spawn_synthetic(OriginAIWorldV4 *world,uint32_t kind,uint32_t detail,uint32_t age,int32_t x,int32_t y,uint64_t *out);
uint32_t originai_v4_retire_synthetic(OriginAIWorldV4 *world,uint64_t id);
uint32_t originai_v4_establish(OriginAIWorldV4 *world,uint64_t actor,const uint8_t *name,uint32_t len,uint64_t *out);
uint32_t originai_v4_invite(OriginAIWorldV4 *world,uint64_t settlement,uint64_t actor,uint32_t *accepted);
uint32_t originai_v4_leave(OriginAIWorldV4 *world,uint64_t actor);
uint32_t originai_v4_hash(OriginAIWorldV4 *world,uint8_t out[64]);
/* format=0 compact,1 plain JSON. NULL buffer + capacity=0 queries size.
 * If supplied buffer too small, returns CAPACITY and writes required size; bytes unchanged.
 * Load auto-detects compact, accepts only v4. Migrate is explicit and nonmutating. */
uint32_t originai_v4_save(OriginAIWorldV4 *world,uint32_t format,uint8_t *buffer,uint32_t capacity,uint32_t *out_len);
uint32_t originai_v4_load(const uint8_t *bytes,uint32_t len,OriginAIWorldV4 **out);
uint32_t originai_v4_migrate(const uint8_t *bytes,uint32_t len,OriginAIWorldV4 **out,OriginAIMigrationReceiptV4 *receipt);
uint32_t originai_v4_chunk(OriginAIWorldV4 *world,int32_t x,int32_t y,OriginAIChunkV4 *out);
uint32_t originai_v4_weather(OriginAIWorldV4 *world,int32_t x,int32_t y,uint32_t day,OriginAIWeatherV4 *out);
uint32_t originai_v4_health(OriginAIWorldV4 *world,uint64_t id,OriginAIHealthV4 *out);
uint32_t originai_v4_knowledge_count(OriginAIWorldV4 *world,uint64_t id,uint32_t *out);
uint32_t originai_v4_knowledge(OriginAIWorldV4 *world,uint64_t id,uint32_t index,OriginAIKnowledgeV4 *out);
uint32_t originai_v4_settlement(OriginAIWorldV4 *world,uint64_t id,OriginAISettlementV4 *out);
/* Single-thread engine: positive worker count 1, parallel_supported=0; budget
 * is caller's deterministic work limit. Cache eviction is derived/no hash change. */
uint32_t originai_v4_execution(OriginAIWorldV4 *world,OriginAIExecutionV4 *out);
uint32_t originai_v4_clear_caches(OriginAIWorldV4 *world);
/* Cumulative occurrence counts [scarcity, exposure, migration, stable].
 * kind=0 planet (retains counts for pruned sparse regions),1 region. */
uint32_t originai_v4_event_counts(OriginAIWorldV4 *world,uint32_t kind,int32_t region_x,int32_t region_y,uint64_t out[4]);
uint32_t originai_v4_set_workers(OriginAIWorldV4 *world,uint32_t count); /* only 1 supported */
/* Optional Android host-supplied resource pressure. No state/time changes:
 * memory=1 caps one call at512 work units and clears derived caches;
 * thermal=2 caps at256; battery=4 caps at1024; combine with bitwise OR.
 * Unknown bits invalid. Request0 remains0. Exact final state independent of
 * budget split/pressure; host should provide actual OS telemetry. */
enum { ORIGINAI_V4_LOW_MEMORY=1,ORIGINAI_V4_THERMAL_LIMIT=2,ORIGINAI_V4_LOW_BATTERY=4 };
uint32_t originai_v4_recommend_budget(uint32_t requested,uint32_t flags,uint32_t *out);
uint32_t originai_v4_advance_constrained(OriginAIWorldV4 *world,uint32_t days,uint32_t requested,uint32_t flags,OriginAIProgressV4 *out);

#ifdef __cplusplus
}
#endif
#endif

