#ifndef ORIGINAI_V20_H
#define ORIGINAI_V20_H
#define ORIGINAI_LOCAL_TERRAIN_V1 1
#include "originai_v4.h"
#ifdef __cplusplus
extern "C" {
#endif
/* Opaque v20 world; exclusive caller ownership, no internal pointers returned.
 * No API sets romantic choices, consent, conception, pregnancy or parentage.
 * Generic statuses 0..8 match v4; migration 9..12 match v4 categories.
 * All pregnancy/relationship events are abstract fictional simulation records. */
typedef struct OriginAIWorldV20 OriginAIWorldV20;
enum { ORIGINAI_V20_OK=0,ORIGINAI_V20_INVALID=1,ORIGINAI_V20_INTERNAL=2,ORIGINAI_V20_BUSY=3,ORIGINAI_V20_CAPACITY=4,
       ORIGINAI_V20_NO_ROUTE=5,ORIGINAI_V20_INSUFFICIENT=6,ORIGINAI_V20_UNRESOLVED_CANON=7,ORIGINAI_V20_BAD_SAVE=8,
       ORIGINAI_V20_NONSPATIAL_HISTORY=9,ORIGINAI_V20_UNSAFE_BOUNDARY=10,ORIGINAI_V20_ALREADY_MODERN=11,ORIGINAI_V20_NOT_CANONICAL=12 };
enum { ORIGINAI_V20_CANONICAL=0,ORIGINAI_V20_SYNTHETIC_REGION=1,ORIGINAI_V20_COMPACT=0,ORIGINAI_V20_JSON=1 };
enum { ORIGINAI_V20_INFANT=1,ORIGINAI_V20_YOUNG_CHILD,ORIGINAI_V20_CHILD,ORIGINAI_V20_ADOLESCENT,ORIGINAI_V20_ADULT,ORIGINAI_V20_ELDER };
enum { ORIGINAI_V20_GESTATIONAL=1,ORIGINAI_V20_DONOR=2,ORIGINAI_V20_ROLE_UNSPECIFIED=3 };
enum { ORIGINAI_V20_GATE_ELIGIBLE=1,ORIGINAI_V20_GATE_NOT_HUMAN,ORIGINAI_V20_GATE_NOT_ADULT,ORIGINAI_V20_GATE_NOT_LIVING,
       ORIGINAI_V20_GATE_CLOSE_KIN,ORIGINAI_V20_GATE_NOT_MUTUAL_LOVE,ORIGINAI_V20_GATE_NOT_SHARED_INTENT,ORIGINAI_V20_GATE_INCOMPATIBLE,
       ORIGINAI_V20_GATE_HEALTH_OR_NEEDS,ORIGINAI_V20_GATE_NOT_COLOCATED,ORIGINAI_V20_GATE_STALE_INTENT,ORIGINAI_V20_GATE_RECENT_COERCION };
enum { ORIGINAI_V20_PREGNANCY_ONGOING=1,ORIGINAI_V20_PREGNANCY_READY=2,ORIGINAI_V20_PREGNANCY_BORN=3,ORIGINAI_V20_PREGNANCY_LOST=4 };
enum { ORIGINAI_V20_EVENT_INTEREST=1,ORIGINAI_V20_EVENT_LOVE,ORIGINAI_V20_EVENT_PARENT_INTENT,ORIGINAI_V20_EVENT_GUARDIAN_ACCEPTED,
       ORIGINAI_V20_EVENT_GUARDIAN_REFUSED,ORIGINAI_V20_EVENT_CARE,ORIGINAI_V20_EVENT_COERCION_REFUSED,ORIGINAI_V20_EVENT_CONCEIVED,
       ORIGINAI_V20_EVENT_PREGNANCY_LOST,ORIGINAI_V20_EVENT_BIRTH,ORIGINAI_V20_EVENT_LIFE_ENDED,ORIGINAI_V20_EVENT_COMMITMENT };
typedef OriginAIPopulationV4 OriginAIPopulationV20;
typedef OriginAIEntityV4 OriginAIEntityV20;
typedef OriginAIChunkV4 OriginAIChunkV20;
typedef OriginAISettlementV4 OriginAISettlementV20;
typedef OriginAIExecutionV4 OriginAIExecutionV20;
typedef struct {
    uint64_t id,parents[2],guardians[2];
    uint32_t age,stage,role,romantic_drive,parenthood_drive,relationship_count,birth_present,birth_day,guardian_count,former_guardian_count;
} OriginAIHumanV20;
typedef struct {
    uint64_t peer;
    uint32_t meetings,attraction,affection,trust,first_contact,last_contact,choice,choice_day,parenthood,parenthood_day,mutual,commitment,commitment_day,mutual_commitment;
} OriginAIRomanceV20;
typedef struct {
    uint64_t id,gestator,donor,child;
    uint32_t present,status,conceived_day,due_day,updated_day,finished_day,risk,nutrition_deficits,intent_days[2],parent_ages[2];
} OriginAIPregnancyV20;
typedef struct {uint64_t id,actor,peer;uint32_t day,kind,amount;} OriginAIFamilyEventV20;
/* Coalesced total counts for all 12 event kinds; latest 256 event IDs retained. */
typedef struct {uint64_t counts[12],oldest_id,newest_id;uint32_t retained;} OriginAIFamilyEventsV20;
typedef struct {uint64_t attempts,failed,pregnancies;} OriginAIConceptionsV20;
typedef struct {OriginAIProgressV4 core;uint32_t births;uint64_t family_events;} OriginAIProgressV20;
typedef struct {
    uint32_t source_version,spatial_version,completed_day,pending_days,entity_records,initialized_positions;
    uint8_t source_hash[64],spatial_hash[64];
} OriginAIUpgradeV20;
uint32_t originai_v20_version(void);
uint32_t originai_v20_create(uint64_t seed,uint32_t mode,uint32_t count,OriginAIWorldV20 **out);
/* Additive opt-in local terrain contract schema 1. Caller supplies trusted
 * OriginFall sampler's bounded UTF-8 JSON (<=256 KiB), never resource stocks.
 * Creates canonical five founders with immutable checked local classes;
 * unsurveyed/mixed/salt/ocean chunks fail closed. Legacy create unchanged.
 * Local snapshots require a reader supporting this schema.
 * out fresh/disjoint; source bytes readable for len; no callback ownership. */
uint32_t originai_v20_create_local_terrain_v1(uint64_t seed,const uint8_t *bytes,uint32_t len,OriginAIWorldV20 **out);
/* 64 non-NUL ASCII hex bytes; Invalid for normal procedural worlds. */
/* One explicit idle-only expansion of a full dry 3x3 source to exactly 5x5.
 * prior is 64 readable lowercase hex ASCII bytes; receipt <=256 KiB.
 * Schema 2 contains parent_sha256 and the unchanged original nine records.
 * Failures do not change authoritative state. Source hash getter returns current digest. */
#define ORIGINAI_V20_HAS_LOCAL_TERRAIN_EXPANSION_V2 1
uint32_t originai_v20_extend_local_terrain_v2(OriginAIWorldV20 *world,const uint8_t *prior,const uint8_t *bytes,uint32_t len);
uint32_t originai_v20_local_terrain_hash_v1(OriginAIWorldV20 *world,uint8_t *out);

uint32_t originai_v20_close(OriginAIWorldV20 *world);
uint32_t originai_v20_population(OriginAIWorldV20 *world,OriginAIPopulationV20 *out);
uint32_t originai_v20_advance(OriginAIWorldV20 *world,uint32_t days,uint32_t budget,OriginAIProgressV20 *out);
uint32_t originai_v20_entity(OriginAIWorldV20 *world,uint64_t id,OriginAIEntityV20 *out);
uint32_t originai_v20_human(OriginAIWorldV20 *world,uint64_t id,OriginAIHumanV20 *out);
/* Neutral procedural parameters 0..100, not a medical or genetic-health score.
 * founder_lineage_mask records only which canonical founder roots contributed. */
typedef struct {uint64_t appearance_seed;uint32_t physical[8],temperament[5],founder_lineage_mask;} OriginAIHumanGenomeV20;
uint32_t originai_v20_genome(OriginAIWorldV20 *world,uint64_t id,OriginAIHumanGenomeV20 *out);
uint32_t originai_v20_bottleneck_unresolved(OriginAIWorldV20 *world,uint32_t *out);
uint32_t originai_v20_former_guardian(OriginAIWorldV20 *world,uint64_t actor,uint32_t index,uint64_t *out);
uint32_t originai_v20_romance(OriginAIWorldV20 *world,uint64_t id,uint32_t index,OriginAIRomanceV20 *out);
/* Eligibility query only; success is not conception, which requires actual
 * independent NPC interaction and deterministic probabilistic biological checks. */
uint32_t originai_v20_parenthood_gate(OriginAIWorldV20 *world,uint64_t a,uint64_t b,uint32_t *out);
uint32_t originai_v20_offer_guardianship(OriginAIWorldV20 *world,uint64_t adult,uint64_t child,uint32_t *reply);
/* Abusive directive is refused, causes bounded affect, never sets consent. */
uint32_t originai_v20_refuse_coercion(OriginAIWorldV20 *world,uint64_t a,uint64_t b);
uint32_t originai_v20_conceptions(OriginAIWorldV20 *world,OriginAIConceptionsV20 *out);
uint32_t originai_v20_pregnancy(OriginAIWorldV20 *world,uint64_t id,OriginAIPregnancyV20 *out);
uint32_t originai_v20_active_pregnancy(OriginAIWorldV20 *world,uint64_t actor,OriginAIPregnancyV20 *out);
uint32_t originai_v20_family_events(OriginAIWorldV20 *world,OriginAIFamilyEventsV20 *out);
uint32_t originai_v20_family_event(OriginAIWorldV20 *world,uint64_t event_id,OriginAIFamilyEventV20 *out);
uint32_t originai_v20_interest(OriginAIWorldV20 *world,uint32_t enabled,int32_t x,int32_t y,uint32_t detailed,uint32_t local,uint32_t settlement,uint32_t regional);
uint32_t originai_v20_gather(OriginAIWorldV20 *world,uint64_t actor,uint32_t r,uint32_t amount);
uint32_t originai_v20_transfer(OriginAIWorldV20 *world,uint64_t from,uint64_t to,uint32_t r,uint32_t amount);
uint32_t originai_v20_deposit(OriginAIWorldV20 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount);
uint32_t originai_v20_withdraw(OriginAIWorldV20 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount);
uint32_t originai_v20_build(OriginAIWorldV20 *world,uint64_t actor,uint64_t settlement,uint32_t kind);
uint32_t originai_v20_cancel_build(OriginAIWorldV20 *world,uint64_t actor,uint64_t settlement);
uint32_t originai_v20_spawn_synthetic(OriginAIWorldV20 *world,uint32_t kind,uint32_t detail,uint32_t age,int32_t x,int32_t y,uint64_t *out);
uint32_t originai_v20_retire_synthetic(OriginAIWorldV20 *world,uint64_t id);
uint32_t originai_v20_establish(OriginAIWorldV20 *world,uint64_t actor,const uint8_t *name,uint32_t len,uint64_t *out);
uint32_t originai_v20_invite(OriginAIWorldV20 *world,uint64_t settlement,uint64_t actor,uint32_t *accepted);
uint32_t originai_v20_leave(OriginAIWorldV20 *world,uint64_t actor);
uint32_t originai_v20_offer_travel(OriginAIWorldV20 *world,uint64_t actor,int32_t x,int32_t y,uint32_t *reply);
/* Additive current local-plan receipt, only for a living resident at a
 * completed-day boundary. Actual stored queued cardinal cells (excluding
 * current), not a route computation or past occupied path. Long-distance
 * migration may have further legs not in this receipt. Replanning, hazards,
 * refusal or arrival may change the next receipt. Zero count means no
 * currently queued local route; destination fields and unused cells are zero.
 * BUSY with pending days, INVALID for missing/nonliving actor/null output.
 * Errors leave output unchanged; no state/hash/cache mutation. Caller owns
 * fixed-size output and must serialize access to the existing world handle. */
#define ORIGINAI_PLANNED_ROUTE_V1 1
#define ORIGINAI_PLANNED_ROUTE_V1_MAX_CELLS 96u
typedef struct { int32_t x,y; } OriginAIRouteCellV1;
typedef struct {
    uint64_t id;
    uint32_t day,count,has_destination,reserved;
    int32_t current_x,current_y,destination_x,destination_y;
    OriginAIRouteCellV1 cells[ORIGINAI_PLANNED_ROUTE_V1_MAX_CELLS];
} OriginAIPlannedRouteV1;
uint32_t originai_v20_planned_route_v1(OriginAIWorldV20*,uint64_t id,OriginAIPlannedRouteV1 *out);
/* Optional ephemeral actual movement subscription, one living ID per world.
 * Arm a living ID only when no days are pending; same ID is idempotent.
 * ID zero disarms and discards at any time. Selecting another ID discards
 * the previous receipt. Actual successful actor movement assignments only:
 * start plus at most 12 cardinally adjacent occupied cells, never queued
 * planned route or earlier history. Latest completed observed day only.
 * Count 1 means observed no movement. BUSY while days are pending;
 * INVALID if no matching completed observation, nonliving/missing actor or
 * null output. Errors leave output unchanged. Unused cells are zero.
 * Observation does not enter state hash or persistence; load has no watch
 * or receipt. Caller owns fixed output; serialize access to world handle. */
#define ORIGINAI_COMMITTED_MOVEMENT_V1 1
#define ORIGINAI_COMMITTED_MOVEMENT_V1_MAX_CELLS 13u
typedef struct {
    uint64_t id;
    uint32_t day,count;
    OriginAIRouteCellV1 cells[ORIGINAI_COMMITTED_MOVEMENT_V1_MAX_CELLS];
} OriginAICommittedMovementV1;
uint32_t originai_v20_observe_movement_v1(OriginAIWorldV20*,uint64_t id);
uint32_t originai_v20_committed_movement_v1(OriginAIWorldV20*,uint64_t id,OriginAICommittedMovementV1 *out);


uint32_t originai_v20_offer_migration(OriginAIWorldV20 *world,uint64_t actor,uint64_t destination,uint32_t *reply);
uint32_t originai_v20_post_supply(OriginAIWorldV20 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount,uint32_t priority,uint64_t *out);
uint32_t originai_v20_cancel_supply(OriginAIWorldV20 *world,uint64_t actor,uint64_t task);
uint32_t originai_v20_abandon_task(OriginAIWorldV20 *world,uint64_t actor);
uint32_t originai_v20_chunk(OriginAIWorldV20 *world,int32_t x,int32_t y,OriginAIChunkV20 *out);
/* Additive actual completed-day weather for a checked native chunk.
 * Caller-owned 44-byte receipt, schema 1; chunk x/y (not individual cells).
 * BUSY during pending work, INVALID for unsupported/outside mapped terrain.
 * No stock, discovery, cache, time or authoritative mutation. Existing model
 * only: no inferred snowfall, wind direction, cloud or daylight information. */
#define ORIGINAI_COMPLETED_WEATHER_V1 1
typedef struct {
    uint32_t schema,day;
    int32_t x,y,temperature_deci_c;
    uint32_t rainfall_mm,wind_kmh,drought,storm,heat_exposure,cold_exposure;
} OriginAICompletedWeatherV20V1;
uint32_t originai_v20_completed_weather_v1(OriginAIWorldV20 *world,int32_t chunk_x,int32_t chunk_y,OriginAICompletedWeatherV20V1 *out);
uint32_t originai_v20_settlement(OriginAIWorldV20 *world,uint64_t id,OriginAISettlementV20 *out);
uint32_t originai_v20_execution(OriginAIWorldV20 *world,OriginAIExecutionV20 *out);
uint32_t originai_v20_set_workers(OriginAIWorldV20 *world,uint32_t count); /* only1 */
uint32_t originai_v20_clear_caches(OriginAIWorldV20 *world);
uint32_t originai_v20_hash(OriginAIWorldV20 *world,uint8_t out[64]);
/* Compact format=0, plain=1. NULL buffer+capacity0 queries required size.
 * Too-small buffer unchanged, required size written. Explicit migration only. */
uint32_t originai_v20_save(OriginAIWorldV20 *world,uint32_t format,uint8_t *buffer,uint32_t capacity,uint32_t *out_len);
uint32_t originai_v20_load(const uint8_t *bytes,uint32_t len,OriginAIWorldV20 **out);
uint32_t originai_v20_migrate(const uint8_t *bytes,uint32_t len,OriginAIWorldV20 **out,OriginAIUpgradeV20 *receipt);
/* v6 indexed goods and recipes. IDs are zero-based and stable in this ABI.
 * No direct inventory mutation, forced labor or instant construction operation. */
#define ORIGINAI_V20_GOODS_COUNT 15u
enum {ORIGINAI_V20_HAND_TOOL=0,ORIGINAI_V20_SPLIT_TIMBER,ORIGINAI_V20_WOOD_OFFCUT,ORIGINAI_V20_DRESSED_STONE,
 ORIGINAI_V20_STONE_RUBBLE,ORIGINAI_V20_CORDAGE,ORIGINAI_V20_FIBER_RESIDUE,ORIGINAI_V20_TOOL_SCRAP,ORIGINAI_V20_FUEL,
 ORIGINAI_V20_AGGREGATE,ORIGINAI_V20_ORGANIC_WASTE,ORIGINAI_V20_COMPOST,ORIGINAI_V20_CROP_SEED,ORIGINAI_V20_POTABLE_WATER,ORIGINAI_V20_ASH};
enum {ORIGINAI_V20_RECIPE_TOOL=0,ORIGINAI_V20_RECIPE_SPLIT_TIMBER,ORIGINAI_V20_RECIPE_DRESS_STONE,ORIGINAI_V20_RECIPE_TWIST_FIBER,
 ORIGINAI_V20_RECIPE_RECOVER_FUEL,ORIGINAI_V20_RECIPE_RECOVER_AGGREGATE,ORIGINAI_V20_RECIPE_COMPOST,ORIGINAI_V20_RECIPE_RECOVER_TOOL_PARTS,
 ORIGINAI_V20_RECIPE_REPAIR_SHELTER,ORIGINAI_V20_RECIPE_REPAIR_STORAGE,ORIGINAI_V20_RECIPE_DEMOLISH_SHELTER,ORIGINAI_V20_RECIPE_DEMOLISH_STORAGE,
 ORIGINAI_V20_RECIPE_SELECT_SEED,ORIGINAI_V20_RECIPE_PLANT_CROP,ORIGINAI_V20_RECIPE_HARVEST_CROP,ORIGINAI_V20_RECIPE_TREAT_WATER,ORIGINAI_V20_RECIPE_HEAT_CAMP};
enum {ORIGINAI_V20_PROCESS_OPEN=1,ORIGINAI_V20_PROCESS_COMPLETE=2,ORIGINAI_V20_PROCESS_CANCELLED=3};
typedef struct {uint32_t raw[6],input[15],output[15],labor,skill,needs_tool,special;} OriginAIRecipeV20;
typedef struct {uint64_t id,settlement,worker;
 uint32_t recipe,state,priority,posted_day,progress,required,lease_until,refusals,releases,result_units,raw[6],goods[15];} OriginAIProcessingV20;
typedef struct {uint32_t amounts[15],tool_uses,food_exposure;uint64_t spoiled;} OriginAIGoodsV20;
typedef struct {uint64_t raw_processed[6],raw_spoiled[6],created[15],used[15],structural_inputs[6],structural_salvage[6],structural_discard[6],
 sown_seeds,failed_crops,cultivated_food,irrigation_water,potable_consumed;} OriginAIEconomyTotalsV20;
typedef struct {uint32_t present,durability,built_day,last_inspection,repairs,material[6];} OriginAIConditionV20;
typedef struct {uint32_t present,planted_day,last_growth_day,growth,moisture,health,fertility,irrigated,dry_days,ripe,yield_units;} OriginAICropV20;
typedef struct {uint32_t last_heat_day,heat_jobs,treatment_jobs;} OriginAIUtilityV20;
uint32_t originai_v20_recipe(OriginAIWorldV20*,uint32_t,OriginAIRecipeV20*);
uint32_t originai_v20_processing_count(OriginAIWorldV20*,uint32_t*);
uint32_t originai_v20_offer_processing(OriginAIWorldV20*,uint64_t actor,uint64_t settlement,uint32_t recipe,uint32_t priority,uint64_t* job);
uint32_t originai_v20_cancel_processing(OriginAIWorldV20*,uint64_t actor,uint64_t job);
uint32_t originai_v20_processing(OriginAIWorldV20*,uint64_t job,OriginAIProcessingV20*);
uint32_t originai_v20_goods(OriginAIWorldV20*,uint64_t settlement,OriginAIGoodsV20*);
uint32_t originai_v20_personal_goods(OriginAIWorldV20*,uint64_t actor,OriginAIGoodsV20*);
uint32_t originai_v20_withdraw_good(OriginAIWorldV20*,uint64_t actor,uint64_t settlement,uint32_t good,uint32_t amount);
uint32_t originai_v20_deposit_good(OriginAIWorldV20*,uint64_t actor,uint64_t settlement,uint32_t good,uint32_t amount);
uint32_t originai_v20_transfer_good(OriginAIWorldV20*,uint64_t from,uint64_t to,uint32_t good,uint32_t amount);
uint32_t originai_v20_economy_totals(OriginAIWorldV20*,OriginAIEconomyTotalsV20*);
uint32_t originai_v20_condition(OriginAIWorldV20*,uint64_t settlement,uint32_t kind,OriginAIConditionV20*);
uint32_t originai_v20_crop(OriginAIWorldV20*,uint64_t settlement,OriginAICropV20*);
uint32_t originai_v20_utilities(OriginAIWorldV20*,uint64_t settlement,OriginAIUtilityV20*);


/* Optional additive reciprocal barter. Receiver consent occurs only during
 * its autonomous daily step, never through a force-accept setter. */
enum {ORIGINAI_V20_BARTER_RAW=0,ORIGINAI_V20_BARTER_GOOD=1};
enum {ORIGINAI_V20_BARTER_PENDING=1,ORIGINAI_V20_BARTER_ACCEPTED,ORIGINAI_V20_BARTER_MAKER_REFUSED,
 ORIGINAI_V20_BARTER_RECEIVER_REFUSED,ORIGINAI_V20_BARTER_UNAVAILABLE,ORIGINAI_V20_BARTER_CANCELLED,
 ORIGINAI_V20_BARTER_EXPIRED,ORIGINAI_V20_BARTER_SEPARATED,ORIGINAI_V20_BARTER_PARTICIPANT_ENDED};
typedef struct {uint32_t kind,asset,amount;} OriginAIBarterLegV20;
typedef struct {uint64_t id,maker,receiver;OriginAIBarterLegV20 offered,requested;uint32_t posted_day,expires_day,resolved,resolved_day,status;} OriginAIBarterV20;
uint32_t originai_v20_barter_count(OriginAIWorldV20*,uint32_t*);
uint32_t originai_v20_offer_barter(OriginAIWorldV20*,uint64_t maker,uint64_t receiver,uint32_t offered_kind,uint32_t offered_asset,uint32_t offered_amount,uint32_t requested_kind,uint32_t requested_asset,uint32_t requested_amount,uint64_t* offer);
uint32_t originai_v20_cancel_barter(OriginAIWorldV20*,uint64_t maker,uint64_t offer);
uint32_t originai_v20_barter(OriginAIWorldV20*,uint64_t offer,OriginAIBarterV20*);


/* Community institutions, actual ballots and learned shared practice.
 * No C call elects a leader, casts a vote, assigns a belief or forces participation. */
enum {ORIGINAI_V20_POLICY_BALANCED=0,ORIGINAI_V20_POLICY_FOOD_RESERVE,ORIGINAI_V20_POLICY_WATER_RESERVE};
enum {ORIGINAI_V20_COUNCIL_FORMED=0,ORIGINAI_V20_COUNCIL_JOINED,ORIGINAI_V20_COUNCIL_DEPARTED,ORIGINAI_V20_ELECTION_OPENED,
 ORIGINAI_V20_ELECTED,ORIGINAI_V20_ELECTION_FAILED,ORIGINAI_V20_LEADER_ENDED,ORIGINAI_V20_POLICY_PROPOSED,ORIGINAI_V20_POLICY_ADOPTED,ORIGINAI_V20_POLICY_REJECTED};
enum {ORIGINAI_V20_PRACTICE_AID=0,ORIGINAI_V20_PRACTICE_TEACHING=1};
typedef struct {
 uint64_t settlement,organizer,leader;
 uint32_t formed_day,members,opted_out,term_ends,next_election,election_present,election_closes,candidates,election_votes,last_election_day,last_electorate;
 uint64_t last_winner;
 uint32_t last_votes,confidence,policy,policy_ballot_present,proposed_policy,policy_closes,policy_votes,last_policy_day,last_policy_adopted;
 uint64_t adopted_policies,rejected_policies;
 uint32_t present;
} OriginAICouncilV20;
typedef struct {uint64_t voter,candidate;uint32_t yes;} OriginAIVoteV20;
typedef struct {uint64_t id,settlement,actor;uint32_t day,kind,amount;} OriginAICouncilEventV20;
typedef struct {uint64_t counts[10],oldest,newest;uint32_t retained;} OriginAICouncilEventsV20;
typedef struct {uint64_t origin_settlement,learned_from;uint32_t level,evidence_days,transmissions,last_present,last_observed;} OriginAIPracticeV20;
typedef struct {OriginAIPracticeV20 practices[2];} OriginAIPersonCultureV20;
typedef struct {uint64_t participation_days[2],transmitted[2],cross_community_exposures[2];} OriginAICommunityCultureV20;
uint32_t originai_v20_form_council(OriginAIWorldV20*,uint64_t actor,uint64_t settlement);
uint32_t originai_v20_propose_policy(OriginAIWorldV20*,uint64_t actor,uint64_t settlement,uint32_t policy);
uint32_t originai_v20_request_council_exit(OriginAIWorldV20*,uint64_t actor,uint64_t settlement,uint32_t* accepted);
uint32_t originai_v20_council(OriginAIWorldV20*,uint64_t settlement,OriginAICouncilV20*);
uint32_t originai_v20_council_member(OriginAIWorldV20*,uint64_t settlement,uint32_t index,uint64_t* actor);
/* last=0 active vote, last=1 most recent completed vote; no vote insertion API. */
uint32_t originai_v20_election_vote(OriginAIWorldV20*,uint64_t settlement,uint32_t last,uint32_t index,OriginAIVoteV20*);
uint32_t originai_v20_policy_vote(OriginAIWorldV20*,uint64_t settlement,uint32_t last,uint32_t index,OriginAIVoteV20*);
uint32_t originai_v20_council_events(OriginAIWorldV20*,OriginAICouncilEventsV20*);
uint32_t originai_v20_council_event(OriginAIWorldV20*,uint64_t event,OriginAICouncilEventV20*);
uint32_t originai_v20_person_culture(OriginAIWorldV20*,uint64_t actor,OriginAIPersonCultureV20*);
uint32_t originai_v20_community_culture(OriginAIWorldV20*,uint64_t settlement,OriginAICommunityCultureV20*);


/* Reciprocal welcome agreement only: physical elected-leader contact and
 * actual local majority ratification, not a forced treaty or relocation. */
enum {ORIGINAI_V20_TREATY_PENDING=1,ORIGINAI_V20_TREATY_LEADER_REFUSED,ORIGINAI_V20_TREATY_REJECTED,
 ORIGINAI_V20_TREATY_RATIFIED,ORIGINAI_V20_TREATY_EXPIRED,ORIGINAI_V20_TREATY_DISSOLVED};
typedef struct {
 uint64_t id,settlements[2],leaders[2];int32_t contact_x,contact_y;
 uint32_t posted_day,closes_day,status,resolved_present,resolved_day,ratified_present,ratified_day,ends_day,electorate[2],votes[2],active;
} OriginAITreatyV20;
uint32_t originai_v20_treaty_count(OriginAIWorldV20*,uint32_t*);
uint32_t originai_v20_propose_welcome_treaty(OriginAIWorldV20*,uint64_t leader_a,uint64_t leader_b,uint64_t* treaty);
uint32_t originai_v20_treaty(OriginAIWorldV20*,uint64_t treaty,OriginAITreatyV20*);
uint32_t originai_v20_treaty_vote(OriginAIWorldV20*,uint64_t treaty,uint32_t side,uint32_t index,OriginAIVoteV20*);

/* Real bounded survey expeditions consume actor-owned daily supplies and
 * only report physically observed procedural raw-resource stock. Archived data
 * does not guarantee current stock. Research uses actual comparative trials. */
enum {ORIGINAI_V20_EXPEDITION_REFUSED=1,ORIGINAI_V20_EXPEDITION_OUTBOUND,ORIGINAI_V20_EXPEDITION_SURVEYING,
 ORIGINAI_V20_EXPEDITION_RETURNING,ORIGINAI_V20_EXPEDITION_COMPLETED,ORIGINAI_V20_EXPEDITION_ABANDONED,ORIGINAI_V20_EXPEDITION_PARTICIPANT_ENDED};
enum {ORIGINAI_V20_RESEARCH_OPEN=1,ORIGINAI_V20_RESEARCH_VALIDATED,ORIGINAI_V20_RESEARCH_FAILED,ORIGINAI_V20_RESEARCH_CANCELLED,ORIGINAI_V20_RESEARCH_EXPIRED};
typedef struct {uint64_t expedition,observer,settlement,available,capacity;int32_t x,y;uint32_t resource,terrain,day,present;} OriginAIObservationV20;
typedef struct {
 uint64_t id,actor,settlement;int32_t x,y;uint32_t resource,posted_day,route_steps,supply_required,initial_food,initial_water,
 consent,status,arrived_present,arrived_day,ended_present,ended_day,required_survey_days,survey_progress,food_used,water_used,aborted;
 OriginAIObservationV20 observation;
} OriginAIExpeditionV20;
typedef struct {
 uint64_t id,settlement,proposer,observations[2],lead,trial_workers[2],trial_samples[2],validator;
 uint32_t posted_day,status,progress,reserved[6],ended_present,ended_day,last_work_present,last_work_day,trial_present,refusals;
} OriginAIResearchV20;
typedef struct {uint64_t research;uint32_t learned_day,survey_days,present;} OriginAISurveyTechnologyV20;
uint32_t originai_v20_expedition_count(OriginAIWorldV20*,uint32_t*);
uint32_t originai_v20_offer_expedition(OriginAIWorldV20*,uint64_t actor,int32_t x,int32_t y,uint32_t resource,uint64_t* expedition);
uint32_t originai_v20_cancel_expedition(OriginAIWorldV20*,uint64_t actor);
uint32_t originai_v20_expedition(OriginAIWorldV20*,uint64_t expedition,OriginAIExpeditionV20*);
uint32_t originai_v20_archive_count(OriginAIWorldV20*,uint64_t settlement,uint32_t*);
uint32_t originai_v20_archive_observation(OriginAIWorldV20*,uint64_t settlement,uint32_t index,OriginAIObservationV20*);
uint32_t originai_v20_research_count(OriginAIWorldV20*,uint32_t*);
uint32_t originai_v20_propose_survey_research(OriginAIWorldV20*,uint64_t actor,uint64_t settlement,uint64_t first_expedition,uint64_t second_expedition,uint64_t* research);
uint32_t originai_v20_cancel_survey_research(OriginAIWorldV20*,uint64_t actor,uint64_t research);
uint32_t originai_v20_research(OriginAIWorldV20*,uint64_t research,OriginAIResearchV20*);
uint32_t originai_v20_survey_technology(OriginAIWorldV20*,uint64_t settlement,OriginAISurveyTechnologyV20*);

/* Optional strategic science priority, not a forced expedition/research.
 * Clearing stops future agenda proposals; existing expedition ownership remains. */
typedef struct {uint64_t settlement,proposer;int32_t target_x,target_y;uint32_t resource,configured_day,present;} OriginAIScienceAgendaV20;
uint32_t originai_v20_configure_science_agenda(OriginAIWorldV20*,uint64_t actor,uint64_t settlement,int32_t x,int32_t y,uint32_t resource);
uint32_t originai_v20_clear_science_agenda(OriginAIWorldV20*,uint64_t actor,uint64_t settlement);
uint32_t originai_v20_science_agenda(OriginAIWorldV20*,uint64_t settlement,OriginAIScienceAgendaV20*);

/* Optional emergent footpaths; no manual path creation or forced movement.
 * Counts reflect actual traversal; cost excludes dynamic weather penalty.
 * Present=0 for an untracked valid edge, enabled=0 before explicit enable. */
typedef struct {uint64_t traversals;int32_t from_x,from_y,to_x,to_y;uint32_t last_day,wear,present;} OriginAITrailEdgeV20;
typedef struct {uint64_t total_steps,omitted_steps;uint32_t recorded_edges,established_edges,enabled;} OriginAITrailSummaryV20;
uint32_t originai_v20_enable_footpaths(OriginAIWorldV20*);
uint32_t originai_v20_footpath_summary(OriginAIWorldV20*,OriginAITrailSummaryV20*);
uint32_t originai_v20_footpath(OriginAIWorldV20*,int32_t ax,int32_t ay,int32_t bx,int32_t by,OriginAITrailEdgeV20*);
uint32_t originai_v20_footpath_cost(OriginAIWorldV20*,int32_t ax,int32_t ay,int32_t bx,int32_t by,uint32_t* cost);

/* Biome support proxies 0..1000, not actual species populations. Effective
 * carrying capacity applies to new regeneration: physical stock may exceed it.
 * Ecology query is an engine projection, not automatic NPC knowledge. */
typedef struct {int32_t x,y;uint32_t day,known,vegetation,wildlife_support;uint64_t effective_capacity[6],available[6],harvested_since[6],damage[2],recovery[2];} OriginAIEcologyV20;
/* Fictional human game sickness only; no real pathogen or medical model. */
enum {ORIGINAI_V20_SUSCEPTIBLE=1,ORIGINAI_V20_EXPOSED,ORIGINAI_V20_INFECTIOUS,ORIGINAI_V20_RECOVERED};
enum {ORIGINAI_V20_EXPOSURE_NONE=0,ORIGINAI_V20_EXPOSURE_ENVIRONMENT,ORIGINAI_V20_EXPOSURE_LOCAL_CONTACT};
enum {ORIGINAI_V20_EVENT_ENV_EXPOSED=0,ORIGINAI_V20_EVENT_CONTACT_EXPOSED,ORIGINAI_V20_EVENT_INFECTIOUS,ORIGINAI_V20_EVENT_RECOVERED,
 ORIGINAI_V20_EVENT_IMMUNITY_ENDED,ORIGINAI_V20_EVENT_TREATED,ORIGINAI_V20_EVENT_EXPOSED_ENDED,ORIGINAI_V20_EVENT_INFECTIOUS_ENDED,ORIGINAI_V20_EVENT_RECOVERED_ENDED};
typedef struct {uint64_t actor,source_actor;int32_t exposed_x,exposed_y;uint32_t stage,case_present,source,exposed_day,infectious_present,infectious_day,recovered_present,recovered_day,immune_until,treated_days;} OriginAIDiseaseV20;
typedef struct {uint32_t stages[4];} OriginAIDiseasePopulationV20; /* S,E,I,R actual living humans */
typedef struct {uint64_t counts[9],oldest,newest;uint32_t retained;} OriginAIDiseaseEventsV20;
typedef struct {uint64_t id,actor,peer;uint32_t day,kind;} OriginAIDiseaseEventV20;
enum {ORIGINAI_V20_SANITATION_OPEN=1,ORIGINAI_V20_SANITATION_COMPLETED,ORIGINAI_V20_SANITATION_CANCELLED,ORIGINAI_V20_SANITATION_EXPIRED};
typedef struct {uint64_t id,settlement,proposer,worker;uint32_t posted_day,status,ended_present,ended_day,refusals;} OriginAISanitationV20;
typedef struct {uint64_t spent_total;uint32_t active,next_day_active,reserved;} OriginAISanitationServiceV20;
uint32_t originai_v20_ecology_cells(OriginAIWorldV20*,uint32_t*);
uint32_t originai_v20_ecology(OriginAIWorldV20*,int32_t chunk_x,int32_t chunk_y,OriginAIEcologyV20*);
uint32_t originai_v20_disease(OriginAIWorldV20*,uint64_t actor,OriginAIDiseaseV20*);
uint32_t originai_v20_disease_population(OriginAIWorldV20*,OriginAIDiseasePopulationV20*);
uint32_t originai_v20_disease_events(OriginAIWorldV20*,OriginAIDiseaseEventsV20*);
uint32_t originai_v20_disease_event(OriginAIWorldV20*,uint64_t event,OriginAIDiseaseEventV20*);
uint32_t originai_v20_sanitation_count(OriginAIWorldV20*,uint32_t*);
uint32_t originai_v20_offer_sanitation(OriginAIWorldV20*,uint64_t actor,uint64_t settlement,uint64_t* job);
uint32_t originai_v20_cancel_sanitation(OriginAIWorldV20*,uint64_t actor,uint64_t job);
uint32_t originai_v20_sanitation(OriginAIWorldV20*,uint64_t job,OriginAISanitationV20*);
uint32_t originai_v20_sanitation_service(OriginAIWorldV20*,uint64_t settlement,OriginAISanitationServiceV20*);

/* Additive two-generation checkpoint file API. Caller precreates a private,
 * writable persistent directory and uses only these cooperating APIs for its slots.
 * UTF-8 directory path is not NUL-terminated and len excludes any terminator.
 * The caller must not alter slots/lock while operations run.
 * Hash is 64 ASCII hex bytes, no terminator, checks integrity not authenticity.
 * Status: 13 no valid generation; 14 conflicting generations; 15 I/O failure;
 * 16 rename completed, directory durability uncertain (inspect/load to resolve);
 * 17 unsafe path type. Existing status values remain unchanged.
 * Status16 report has only selected_present/selected_slot/selected.generation/
 * durability_uncertain set; it does not confirm a durable save.
 * Other nonzero status leaves outputs untouched. Successful load must be closed.
 * Save report slots describe pre-save state; load/inspect slots describe the
 * actual checked files. Inspect reports slots but does not select a generation.
 * Slot status 0 missing, 1 valid, 2 invalid.
 * Reason for invalid: 1 unsafe file, 2 envelope, 3 checksum, 4 capacity, 5 world.
 */
typedef struct {
    uint64_t generation, compact_bytes;
    uint32_t completed_day,pending_days,status,reason;
    uint8_t state_hash[64];
} OriginAICheckpointSlotV20;
typedef struct {
    OriginAICheckpointSlotV20 slots[2],selected;
    uint64_t prior_generation;
    uint32_t selected_present,selected_slot,invalid_peer,durability_uncertain;
} OriginAICheckpointReportV20;
uint32_t originai_v20_checkpoint_save(OriginAIWorldV20*,const uint8_t*,uint32_t,OriginAICheckpointReportV20*);
uint32_t originai_v20_checkpoint_load(const uint8_t*,uint32_t,OriginAIWorldV20**,OriginAICheckpointReportV20*);
uint32_t originai_v20_checkpoint_inspect(const uint8_t*,uint32_t,OriginAICheckpointReportV20*);

/* Cargo is a voluntary actor-owned nonperishable gift, not trade or forced labor.
 * Resource must be Wood, Stone or Fiber; 1..20 units. Driver's inventory
 * becomes reserved until physically accepted at the destination or restored.
 * Successful offer may still produce CarrierRefused, inspect job to determine.
 */
#define ORIGINAI_V20_CARGO_CARRIER_REFUSED 1u
#define ORIGINAI_V20_CARGO_OUTBOUND 2u
#define ORIGINAI_V20_CARGO_DELIVERED 3u
#define ORIGINAI_V20_CARGO_RECEIVER_REFUSED 4u
#define ORIGINAI_V20_CARGO_DESTINATION_FULL 5u
#define ORIGINAI_V20_CARGO_ABANDONED 6u
#define ORIGINAI_V20_CARGO_PARTICIPANT_ENDED 7u
typedef struct{
    uint64_t id,actor,receiver,source,destination;
    uint32_t resource,amount,posted_day,route_steps,consent,status,ended_present,ended_day;
    int32_t end_x,end_y;
    uint32_t receiver_present;
} OriginAICargoV20;
typedef struct{uint64_t delivered[6];} OriginAICargoTotalsV20;
uint32_t originai_v20_offer_cargo(OriginAIWorldV20*,uint64_t,uint64_t,uint32_t,uint32_t,uint64_t*);
uint32_t originai_v20_cancel_cargo(OriginAIWorldV20*,uint64_t);
uint32_t originai_v20_cargo_count(OriginAIWorldV20*,uint32_t*);
uint32_t originai_v20_cargo(OriginAIWorldV20*,uint64_t,OriginAICargoV20*);
uint32_t originai_v20_cargo_totals(OriginAIWorldV20*,OriginAICargoTotalsV20*);

/* Optional autonomous gifts. Disabled by default; disabling prevents new
 * observed-contact based offers but does not cancel already active deliveries.
 * Contact is a bounded remembered actual encounter, not a current remote lookup.
 * No direct API can inject contact or set an actor's consent.
 */
typedef struct{uint32_t enabled,remembered_contacts;} OriginAICargoAutonomyV20;
typedef struct{uint64_t peer,settlement;uint32_t observed_day,present;} OriginAICargoContactV20;
typedef struct{uint32_t autonomous,contact_present,contact_day;} OriginAICargoProvenanceV20;
uint32_t originai_v20_set_cargo_autonomy(OriginAIWorldV20*,uint32_t);
uint32_t originai_v20_cargo_autonomy(OriginAIWorldV20*,OriginAICargoAutonomyV20*);
uint32_t originai_v20_cargo_contact(OriginAIWorldV20*,uint64_t,OriginAICargoContactV20*);
uint32_t originai_v20_cargo_provenance(OriginAIWorldV20*,uint64_t,OriginAICargoProvenanceV20*);

/* Explicit synthetic evidence reserve; default and canonical strictly 100k.
 * Initial and simultaneous living cap remain 100k. Caller chooses a lifetime
 * record limit 100001..110000 once before simulated time starts. No device
 * RAM/serialization guarantee; Capacity remains an explicit possible result.
 */
#define ORIGINAI_V20_MAX_SYNTHETIC_RECORDS 110000u
typedef struct{uint32_t total_records,living,ready_births,initial_limit,living_limit,lifetime_limit,opted_in;} OriginAIRecordCapacityV20;
uint32_t originai_v20_create_reserved(uint64_t seed,uint32_t count,uint32_t record_limit,OriginAIWorldV20**);
uint32_t originai_v20_configure_record_limit(OriginAIWorldV20*,uint32_t);
uint32_t originai_v20_record_capacity(OriginAIWorldV20*,OriginAIRecordCapacityV20*);

/* Spatial-11 state, compact OAI12D dictionary wire. Optional autonomous
 * founding/local join disabled by default; actual vacancy lifecycle always
 * tracked in spatial11. No automatic enrollment, new people or removed stock.
 * Dates with present==0 are unknown/absent (not necessarily day0). Abandoned
 * means at least 30 observed days with no members, not destruction. */
#define ORIGINAI_V20_SETTLEMENT_OCCUPIED 1u
#define ORIGINAI_V20_SETTLEMENT_VACANT 2u
#define ORIGINAI_V20_SETTLEMENT_ABANDONED 3u
typedef struct{
    uint64_t settlement;
    uint32_t residents,status,founded_present,founded_day,autonomous_founder,empty_present,empty_since,
      abandoned_present,abandoned_since,last_abandoned_present,last_abandoned_day,last_reoccupied_present,last_reoccupied_day,abandonments,reoccupations;
} OriginAISettlementLifecycleV20;
typedef struct{uint32_t occupied,vacant,abandoned;} OriginAISettlementLifecycleCountsV20;
/* Enabling personal camp provisioning requires settlement autonomy.
 * No property or action is assigned. Turning off autonomy clears permission. */
uint32_t originai_v20_set_camp_reserves(OriginAIWorldV20*,uint32_t enabled);
uint32_t originai_v20_camp_reserves(OriginAIWorldV20*,uint32_t *enabled);
uint32_t originai_v20_set_settlement_autonomy(OriginAIWorldV20*,uint32_t);
uint32_t originai_v20_settlement_autonomy(OriginAIWorldV20*,uint32_t*);
uint32_t originai_v20_settlement_lifecycle(OriginAIWorldV20*,uint64_t,OriginAISettlementLifecycleV20*);
uint32_t originai_v20_settlement_lifecycle_counts(OriginAIWorldV20*,OriginAISettlementLifecycleCountsV20*);

/* Local storm inundation game proxy, not water depth or engineering.
 * 0 none; 1 mild; 2 substantial; 3 severe. An absent record for a known
 * settlement returns present=0 and zero totals (no fabricated history). */
typedef struct {
    uint64_t settlement,food_spoiled_total,crop_health_lost_total,structure_wear_total;
    uint32_t present,last_day,last_severity,affected_days,failed_crops_total;
    uint32_t last_food_spoiled,last_crop_health_lost,last_crop_failed,last_structure_wear;
} OriginAIInundationV20;
uint32_t originai_v20_inundation_at(OriginAIWorldV20 *world,int32_t x,int32_t y,uint32_t day,uint32_t *out);
uint32_t originai_v20_inundation_record(OriginAIWorldV20 *world,uint64_t settlement,OriginAIInundationV20 *out);
uint32_t originai_v20_inundation_record_count(OriginAIWorldV20 *world,uint32_t *out);

/* Abstract fictional game care. Only actual mutually willing adult
 * assistance consuming owned Medicine emits an aid event; no setter for
 * injury, willingness, treatment, or price. Latest 256 completed events,
 * lifetime totals retained. Missing donor record for known actor => present0. */
typedef struct {uint64_t total,oldest_event,newest_event;uint32_t donors,retained;} OriginAIMedicalAidSummaryV20;
typedef struct {
    uint64_t id,donor,patient;uint32_t day;int32_t x,y;
    uint32_t donor_before,injury_before,illness_before;
} OriginAIMedicalAidEventV20;
typedef struct {uint64_t actor,donated;uint32_t present,last_day;} OriginAIMedicalDonorV20;
typedef struct {
    uint64_t actor;uint32_t day,health,injury,illness,injury_recovered,illness_recovered,medicine_used;
} OriginAIMedicalVitalsV20;
uint32_t originai_v20_medical_aid_summary(OriginAIWorldV20*,OriginAIMedicalAidSummaryV20*);
uint32_t originai_v20_medical_aid_event(OriginAIWorldV20*,uint64_t id,OriginAIMedicalAidEventV20*);
uint32_t originai_v20_medical_donor(OriginAIWorldV20*,uint64_t actor,OriginAIMedicalDonorV20*);
uint32_t originai_v20_medical_vitals(OriginAIWorldV20*,uint64_t actor,OriginAIMedicalVitalsV20*);


/* Optional autonomous co-located proposals; default disabled. Uses the
 * original v6 reservation and independent maker/receiver valuation. No
 * price, currency, explicit force or implicit new market. Disable stops
 * new proposals, preserving existing pending contract/cancel semantics. */
typedef struct {uint32_t enabled,proposed,distinct_makers,pending,accepted,closed_without_exchange,history_limit;} OriginAIAutoBarterSummaryV20;
typedef struct {uint64_t offer;uint32_t autonomous,posted_day;int32_t x,y;} OriginAIAutoBarterProvenanceV20;
typedef struct {uint64_t maker;uint32_t present,last_offer_day;} OriginAIAutoBarterMakerV20;
uint32_t originai_v20_set_auto_barter(OriginAIWorldV20*,uint32_t enabled);
uint32_t originai_v20_auto_barter_summary(OriginAIWorldV20*,OriginAIAutoBarterSummaryV20*);
uint32_t originai_v20_auto_barter_provenance(OriginAIWorldV20*,uint64_t offer,OriginAIAutoBarterProvenanceV20*);
uint32_t originai_v20_auto_barter_maker(OriginAIWorldV20*,uint64_t maker,OriginAIAutoBarterMakerV20*);


/* Voluntary existing communal access, fictional normalized resources.
 * Totals arrays [Food, raw Water, processed PotableWater]. Policy defaults
 * disabled. Each actual issue event records whether that unit was consumed
 * in its actor step. Latest 256 events, cumulative totals retained.
 * Missing record for a known settlement returns present=0. No water-safety
 * or equitable-rationing claim; no command overriding actor ownership. */
enum {ORIGINAI_V20_RATION_FOOD=1,ORIGINAI_V20_RATION_RAW_WATER,ORIGINAI_V20_RATION_POTABLE_WATER};
typedef struct {uint64_t issued[3],consumed[3],oldest_event,newest_event;uint32_t enabled,settlements,retained;} OriginAIRationSummaryV20;
typedef struct {uint64_t settlement,issued[3],consumed[3];uint32_t present,last_day,issued_today[3],consumed_today[3];} OriginAIRationSettlementV20;
typedef struct {uint64_t id,actor,settlement;uint32_t day,kind,stock_before,consumed;} OriginAIRationEventV20;
uint32_t originai_v20_set_rationing(OriginAIWorldV20*,uint32_t enabled);
uint32_t originai_v20_ration_summary(OriginAIWorldV20*,OriginAIRationSummaryV20*);
uint32_t originai_v20_ration_settlement(OriginAIWorldV20*,uint64_t settlement,OriginAIRationSettlementV20*);
uint32_t originai_v20_ration_event(OriginAIWorldV20*,uint64_t id,OriginAIRationEventV20*);


/* Optional finite daily health protection, provisional game balance.
 * One actually built BasicShelter, up to four usable places by durability.
 * Claims are historical applied health benefit, not bed reservations or
 * guaranteed housing. At a day boundary availability refers to the next day.
 * No forced occupancy; capacity figures apply only when policy is enabled. */
typedef struct {uint64_t total_protected_days;uint32_t enabled,sites;} OriginAIShelterSummaryV20;
typedef struct {uint64_t settlement,total_protected_days,actors[4];uint32_t capacity_at_claim[4],present,last_day,claims,
    availability_day,capacity,used_today,remaining;} OriginAIShelterSiteV20;
uint32_t originai_v20_set_finite_shelter(OriginAIWorldV20*,uint32_t enabled);
uint32_t originai_v20_shelter_summary(OriginAIWorldV20*,OriginAIShelterSummaryV20*);
uint32_t originai_v20_shelter_site(OriginAIWorldV20*,uint64_t settlement,OriginAIShelterSiteV20*);


/* Optional transfer of fictional survey calibration via documented original
 * validated participant's actual arrived migration and voluntary local
 * demonstration. No direct setter for adoption. Real communal Stone+Fiber
 * consumed only at completion. Effect starts the following day. Existing
 * survey_technology query still identifies original local validated research. */
typedef struct {uint64_t attempts,refusals,closed;uint32_t enabled,sites,pending,adopted;} OriginAIDiffusionSummaryV20;
typedef struct {uint64_t settlement,refusals,source,research,carrier,learner;
    uint32_t present,attempts,closed,last_offer_day,pending,adopted,migration_started,arrived_day,demonstrated_day,traversed,learned_day,effective_day;
} OriginAIDiffusionSiteV20;
uint32_t originai_v20_set_survey_diffusion(OriginAIWorldV20*,uint32_t enabled);
uint32_t originai_v20_diffusion_summary(OriginAIWorldV20*,OriginAIDiffusionSummaryV20*);
uint32_t originai_v20_diffusion_site(OriginAIWorldV20*,uint64_t settlement,OriginAIDiffusionSiteV20*);
uint32_t originai_v20_effective_survey_days(OriginAIWorldV20*,uint64_t settlement,uint32_t day,uint32_t*);


/* Optional observed nonperishable communal supply need, existing personal
 * cargo reservation and consent. New offers use actual remembered local
 * contact only. Delivered cargo credits only matching still-open task,
 * without another inventory change. Pending links reconcile after disable. */
typedef struct {uint64_t credited[6];uint32_t enabled,contacts,offers,pending,delivered,closed_without_delivery;} OriginAIDemandCargoSummaryV20;
typedef struct {uint64_t observer,peer,source,destination,task;uint32_t present,resource,remaining,priority,observed_day;} OriginAITaskDemandV20;
typedef struct {uint64_t cargo;OriginAITaskDemandV20 demand;uint32_t present,credited,credited_present,credited_day;} OriginAIDemandCargoLinkV20;
typedef struct {uint64_t id,settlement;uint32_t resource,state,priority,required,progress,posted_day,workers;} OriginAISupplyTaskV20;
uint32_t originai_v20_set_demand_cargo(OriginAIWorldV20*,uint32_t enabled);
uint32_t originai_v20_demand_cargo_summary(OriginAIWorldV20*,OriginAIDemandCargoSummaryV20*);
uint32_t originai_v20_task_demand(OriginAIWorldV20*,uint64_t observer,OriginAITaskDemandV20*);
uint32_t originai_v20_demand_cargo_link(OriginAIWorldV20*,uint64_t cargo,OriginAIDemandCargoLinkV20*);
uint32_t originai_v20_supply_task(OriginAIWorldV20*,uint64_t task,OriginAISupplyTaskV20*);


/* Optional game-balanced actual processing experience. Arrays use these
 * five recipe domains. No occupation assignment or direct skill setter.
 * Bonus work is bounded by original remaining labor and unchanged inputs. */
enum {ORIGINAI_V20_MATERIAL_CRAFT=0,ORIGINAI_V20_RECYCLING,ORIGINAI_V20_AGRICULTURE,ORIGINAI_V20_STRUCTURAL_UPKEEP,ORIGINAI_V20_UTILITIES};
#define ORIGINAI_V20_PRACTICE_THRESHOLD 6u
typedef struct {uint64_t days[5],work[5],bonus[5];uint32_t enabled,profiles;} OriginAIProficiencySummaryV20;
typedef struct {uint64_t actor,last_job;uint32_t days[5],work[5],present,last_day,last_domain,last_units;} OriginAIWorkProfileV20;
uint32_t originai_v20_set_work_proficiency(OriginAIWorldV20*,uint32_t enabled);
uint32_t originai_v20_proficiency_summary(OriginAIWorldV20*,OriginAIProficiencySummaryV20*);
uint32_t originai_v20_work_profile(OriginAIWorldV20*,uint64_t actor,OriginAIWorkProfileV20*);
uint32_t originai_v20_recipe_domain(OriginAIWorldV20*,uint32_t recipe,uint32_t*);


/* Optional fictional persistent soil fertility, not agronomic guidance.
 * Real harvest depletes, actual fallow time recovers, actual free communal
 * Compost can be consumed during independent local work. Existing planted
 * fertility is fixed. Unsupported terrain => supported=0; absent history
 * for suitable terrain => present=0 and initial base/current values. */
typedef struct {uint64_t harvests,depleted,natural_recovered,compost_used,compost_recovered;uint32_t enabled,sites;} OriginAISoilSummaryV20;
typedef struct {uint64_t settlement,depleted,natural_recovered,compost_recovered,last_amender;
    uint32_t supported,present,base,current,last_day,plant_present,planted_day,planted_fertility,fallow_present,fallow_anchor,
    harvests,harvest_present,last_harvest_day,amendments,amend_present,last_amend_day,last_amend_gain;
} OriginAISoilSiteV20;
uint32_t originai_v20_set_soil_care(OriginAIWorldV20*,uint32_t enabled);
uint32_t originai_v20_soil_summary(OriginAIWorldV20*,OriginAISoilSummaryV20*);
uint32_t originai_v20_soil_site(OriginAIWorldV20*,uint64_t settlement,OriginAISoilSiteV20*);


/* Optional tracked-cell waste pressure. Damage is cumulative vegetation
 * and wildlife-support loss. Onsite includes material reserved for work. */
typedef struct {
    uint64_t load_days,damage[2];
    uint32_t enabled,last_day,exposed_days,onsite;
} OriginAIWasteV20;
uint32_t originai_v20_set_waste_pressure(OriginAIWorldV20*,uint32_t enabled);
uint32_t originai_v20_waste_exposure(OriginAIWorldV20*,uint64_t settlement,OriginAIWasteV20*);
/* Landscape extension. Coordinates are signed world tiles, profiles 1..54.
 * plant is a native OriginFall PLT number or zero for bare ground.
 * Batch addition is atomic at an idle day boundary, up to 8192 total plots.
 * Query care codes: 0 none, 1 irrigation, 2 drainage, 3 erosion control.
 * Absent trees, seeds and visits have zero fields. */
typedef struct {
    int32_t x,y;
    uint32_t profile,plant;
} OriginAIPlotInputV20;
typedef struct {
    uint64_t actor;
    uint32_t visit_day,care,profile,plant,health,growth_days;
    uint32_t moisture,runoff,erosion,debris,seed_plant,warm_days;
} OriginAIPlotStateV20;
uint32_t originai_v20_add_plots(OriginAIWorldV20*,const OriginAIPlotInputV20 *rows,uint32_t count);
uint32_t originai_v20_plot(OriginAIWorldV20*,int32_t x,int32_t y,OriginAIPlotStateV20 *out);
/* Stable UI name, including for old Child-/Synthetic- records. Supply 81 bytes.
 * Capacity includes the terminating NUL. Written length excludes it. */
uint32_t originai_v20_display_name(OriginAIWorldV20*,uint64_t id,uint8_t *out,uint32_t capacity,uint32_t *len);
/* Completed-day view. Rectangles start at (x,y), grow toward positive
 * coordinates and have width and height in 1..64. Start with cursor=0.
 * Reuse page.next until zero, keeping the rectangle and world unchanged.
 * Supply disjoint storage for 1..1024 rows. Only page.count rows are written.
 * Returns BUSY while days are pending. Tiles sort by y then x. A registered
 * plot (id=0) precedes living residents in ID order. Empty tiles are omitted.
 * health represents tree health on a plot, personal health on a resident.
 * goal and purpose: 0 none, 1 food, 2 water, 3 recover, 4 shelter, 5 explore,
 * 6 supplies, 7 study, 8 social, 9 help, 10 contribute, 11 travel, 12 rest.
 * status: 0 none, 1 active, 2 completed, 3 postponed, 4 abandoned.
 * progress, required and review_day refer to the long-term purpose. */
typedef struct {
    uint64_t cursor;
    int32_t x,y;
    uint32_t width,height;
} OriginAIViewRequestV20;
typedef struct {
    uint64_t next;
    uint32_t count,day;
} OriginAIViewPageV20;
typedef struct {
    uint64_t id;
    int32_t x,y;
    uint32_t profile,plant,growth_days,moisture,erosion,debris;
    uint32_t health,species,detail,age,fatigue;
    uint32_t goal,status,purpose,progress,required,review_day,continuity;
} OriginAIViewRowV20;
uint32_t originai_v20_view(OriginAIWorldV20*,const OriginAIViewRequestV20*,
    OriginAIViewRowV20*,uint32_t capacity,OriginAIViewPageV20*);
/* Additive, bounded, read-only presentation page with the same cursor and
 * completed-day rules as view. A plot has all added fields zero.
 * Human life_stage uses the constants above. Nonhuman synthetic species
 * retain their existing species/detail and have no approved SPC mapping.
 * founder=1..5 only for canonical founder identities; otherwise zero.
 * presentation_body=1 male-shaped or 2 female-shaped strategy art, selected
 * deterministically from appearance_seed for nonfounders, not biological sex,
 * gender, consent or reproductive role; 0 unknown. Name is UTF-8, NUL-terminated,
 * length excludes NUL. No unique-name guarantee; use entity IDs instead.
 * Supply disjoint caller-owned output storage. Existing ABI unchanged. */
typedef struct {
    OriginAIViewRowV20 base;
    uint64_t appearance_seed;
    uint32_t founder,life_stage,presentation_body,name_len;
    uint8_t name[81];
} OriginAICitizenViewRowV20;
uint32_t originai_v20_citizen_view(OriginAIWorldV20*,const OriginAIViewRequestV20*,
    OriginAICitizenViewRowV20*,uint32_t capacity,OriginAIViewPageV20*);
/* Adult living humans only. Enable (1) or disable (0) progress-based review
 * of an individual's own purpose at an idle day boundary. */
uint32_t originai_v20_purpose_continuity(OriginAIWorldV20*,uint64_t id,uint32_t enabled);
/* Zoomed-out snapshot of the detailed world. Request a tile rectangle
 * [x,x+width) by [y,y+height). Each grid dimension must be 1..64 and no
 * greater than the corresponding tile dimension. Whole-world rectangle:
 * {-20000000,-20000000,40000000,40000000,64,64}.
 * Supply at least columns*rows cells, row-major, increasing y then x.
 * Column = floor((tile_x-x)*columns/width), likewise for row.
 * Empty cells are zeroed. Errors leave outputs unchanged. BUSY while advancing.
 * Residents count living entities of all species, excluding synthetic ledger
 * estimates. Plot sums cover registered plots only. canopy_sum uses the smaller
 * of tree canopy and health (0..100). Stressed means health below 60.
 * seedlings_pending counts viable seed cohorts. visits_today counts plots
 * tended on the returned day. Cache between world edits and completed days. */
typedef struct {
    int32_t x,y;
    uint32_t width,height,columns,rows;
} OriginAIOverviewRequestV20;
typedef struct {
    uint32_t residents,settlements,plots,trees;
    uint32_t seedlings_pending,stressed_trees,canopy_sum,moisture_sum;
    uint32_t erosion_sum,debris_sum,visits_today;
} OriginAIOverviewCellV20;
uint32_t originai_v20_overview(OriginAIWorldV20*,const OriginAIOverviewRequestV20*,
    OriginAIOverviewCellV20*,uint32_t capacity,uint32_t *day);
/* Synthetic districts are independent scenarios, never OriginAIWorldV20 pointers.
 * All calls require exclusive access. Buffers must be aligned, disjoint and valid.
 * Wide fields are unsigned {low64,high64}. Facilities and jobs use
 * {farms,wells,workshops,trees}. Stocks use {food,water,timber,tools}.
 * The parent projection covers one region with "population" residents and
 * "total" facilities. "first" is a 1-based resident slot. Select count 1..100000
 * and local capacities no greater than total. Initial stores are scenario inputs.
 * Starting years are projected analytically. Detailed ticks then advance one day.
 * Output handles are caller-owned. Close exactly once. */
typedef struct OriginAIDistrictV20 OriginAIDistrictV20;
typedef struct {
    uint64_t seed,years[2],population,first,total[4],local[4],stores[4];
    uint32_t region,count;
} OriginAIDistrictConfigV20;
typedef struct {
    uint64_t day[2],first,installed[4],online[4],stores[4];
    uint32_t region,count;
} OriginAIDistrictStatusV20;
typedef struct {
    uint64_t day[2],workers[4],stores[4],surplus[4],meals,drinks;
    uint32_t successions,reserved;
} OriginAIDistrictDayV20;
/* Stable identity within a scenario is (region,slot,generation).
 * Actions 0 grow, 1 draw, 2 build, 3 tend, 4 rest. Experience in work days.
 * Personality order: curiosity, courage, sociability, empathy, cooperation,
 * independence, ambition, patience, adaptability, risk tolerance, sensitivity, trust. */
typedef struct {
    uint64_t slot,generation[2];
    uint32_t age,completions;
    uint16_t experience[4];
    uint8_t goal,commitment,intended,performed,hunger,thirst,fatigue,reserved;
    uint8_t personality[12];
    uint32_t region;
} OriginAIDistrictPersonV20;
uint32_t originai_v20_district_create(const OriginAIDistrictConfigV20*,OriginAIDistrictV20**);
uint32_t originai_v20_district_status(const OriginAIDistrictV20*,OriginAIDistrictStatusV20*);
/* Zero-based offset. Capacity 1..1024. Do not mutate the district between pages. */
uint32_t originai_v20_district_read(const OriginAIDistrictV20*,uint32_t offset,OriginAIDistrictPersonV20*,uint32_t capacity,uint32_t *written);
uint32_t originai_v20_district_tick(OriginAIDistrictV20*,uint32_t threads,OriginAIDistrictDayV20*);
/* Supply counts of working facilities, bounded by installed counts. */
uint32_t originai_v20_district_online(OriginAIDistrictV20*,const uint64_t values[4]);
/* Caller authorizes completed delivery between distinct regions sharing seed
 * and day. Caller owns scenario membership and must not replay a delivery. */
uint32_t originai_v20_district_deliver(OriginAIDistrictV20 *from,OriginAIDistrictV20 *to,const uint64_t values[4]);
/* Query size with NULL,0 then provide needed bytes, without ticking in between. */
uint32_t originai_v20_district_save(const OriginAIDistrictV20*,uint8_t *out,uint32_t capacity,uint32_t *needed);
uint32_t originai_v20_district_load(const uint8_t*,uint32_t len,OriginAIDistrictV20**);
uint32_t originai_v20_district_close(OriginAIDistrictV20*);
/* Separate Godot workforce session. UTF-8 JSON. One exclusive owner per session.
 * Free each response with the matching function, including error responses. */
typedef struct OriginAIWorkforceV20 OriginAIWorkforceV20;
OriginAIWorkforceV20 *originai_v20_workforce_create(void);
char *originai_v20_workforce_request(OriginAIWorkforceV20*,const uint8_t*,uint32_t);
void originai_v20_workforce_free(char*);
void originai_v20_workforce_close(OriginAIWorkforceV20*);
#ifdef __cplusplus
}
#endif
#endif
