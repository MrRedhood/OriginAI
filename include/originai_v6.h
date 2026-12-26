#ifndef ORIGINAI_V6_H
#define ORIGINAI_V6_H
#include "originai_v4.h"
#ifdef __cplusplus
extern "C" {
#endif
/* Opaque v6 world; exclusive caller ownership, no internal pointers returned.
 * No API sets romantic choices, consent, conception, pregnancy or parentage.
 * Generic statuses 0..8 match v4; migration 9..12 match v4 categories.
 * All pregnancy/relationship events are abstract fictional simulation records. */
typedef struct OriginAIWorldV6 OriginAIWorldV6;
enum { ORIGINAI_V6_OK=0,ORIGINAI_V6_INVALID=1,ORIGINAI_V6_INTERNAL=2,ORIGINAI_V6_BUSY=3,ORIGINAI_V6_CAPACITY=4,
       ORIGINAI_V6_NO_ROUTE=5,ORIGINAI_V6_INSUFFICIENT=6,ORIGINAI_V6_UNRESOLVED_CANON=7,ORIGINAI_V6_BAD_SAVE=8,
       ORIGINAI_V6_NONSPATIAL_HISTORY=9,ORIGINAI_V6_UNSAFE_BOUNDARY=10,ORIGINAI_V6_ALREADY_MODERN=11,ORIGINAI_V6_NOT_CANONICAL=12 };
enum { ORIGINAI_V6_CANONICAL=0,ORIGINAI_V6_SYNTHETIC_REGION=1,ORIGINAI_V6_COMPACT=0,ORIGINAI_V6_JSON=1 };
enum { ORIGINAI_V6_INFANT=1,ORIGINAI_V6_YOUNG_CHILD,ORIGINAI_V6_CHILD,ORIGINAI_V6_ADOLESCENT,ORIGINAI_V6_ADULT,ORIGINAI_V6_ELDER };
enum { ORIGINAI_V6_GESTATIONAL=1,ORIGINAI_V6_DONOR=2,ORIGINAI_V6_ROLE_UNSPECIFIED=3 };
enum { ORIGINAI_V6_GATE_ELIGIBLE=1,ORIGINAI_V6_GATE_NOT_HUMAN,ORIGINAI_V6_GATE_NOT_ADULT,ORIGINAI_V6_GATE_NOT_LIVING,
       ORIGINAI_V6_GATE_CLOSE_KIN,ORIGINAI_V6_GATE_NOT_MUTUAL_LOVE,ORIGINAI_V6_GATE_NOT_SHARED_INTENT,ORIGINAI_V6_GATE_INCOMPATIBLE,
       ORIGINAI_V6_GATE_HEALTH_OR_NEEDS,ORIGINAI_V6_GATE_NOT_COLOCATED,ORIGINAI_V6_GATE_STALE_INTENT,ORIGINAI_V6_GATE_RECENT_COERCION };
enum { ORIGINAI_V6_PREGNANCY_ONGOING=1,ORIGINAI_V6_PREGNANCY_READY=2,ORIGINAI_V6_PREGNANCY_BORN=3,ORIGINAI_V6_PREGNANCY_LOST=4 };
enum { ORIGINAI_V6_EVENT_INTEREST=1,ORIGINAI_V6_EVENT_LOVE,ORIGINAI_V6_EVENT_PARENT_INTENT,ORIGINAI_V6_EVENT_GUARDIAN_ACCEPTED,
       ORIGINAI_V6_EVENT_GUARDIAN_REFUSED,ORIGINAI_V6_EVENT_CARE,ORIGINAI_V6_EVENT_COERCION_REFUSED,ORIGINAI_V6_EVENT_CONCEIVED,
       ORIGINAI_V6_EVENT_PREGNANCY_LOST,ORIGINAI_V6_EVENT_BIRTH,ORIGINAI_V6_EVENT_LIFE_ENDED,ORIGINAI_V6_EVENT_COMMITMENT };
typedef OriginAIPopulationV4 OriginAIPopulationV6;
typedef OriginAIEntityV4 OriginAIEntityV6;
typedef OriginAIChunkV4 OriginAIChunkV6;
typedef OriginAISettlementV4 OriginAISettlementV6;
typedef OriginAIExecutionV4 OriginAIExecutionV6;
typedef struct {
    uint64_t id,parents[2],guardians[2];
    uint32_t age,stage,role,romantic_drive,parenthood_drive,relationship_count,birth_present,birth_day,guardian_count,former_guardian_count;
} OriginAIHumanV6;
typedef struct {
    uint64_t peer;
    uint32_t meetings,attraction,affection,trust,first_contact,last_contact,choice,choice_day,parenthood,parenthood_day,mutual,commitment,commitment_day,mutual_commitment;
} OriginAIRomanceV6;
typedef struct {
    uint64_t id,gestator,donor,child;
    uint32_t present,status,conceived_day,due_day,updated_day,finished_day,risk,nutrition_deficits,intent_days[2],parent_ages[2];
} OriginAIPregnancyV6;
typedef struct {uint64_t id,actor,peer;uint32_t day,kind,amount;} OriginAIFamilyEventV6;
/* Coalesced total counts for all 12 event kinds; latest 256 event IDs retained. */
typedef struct {uint64_t counts[12],oldest_id,newest_id;uint32_t retained;} OriginAIFamilyEventsV6;
typedef struct {uint64_t attempts,failed,pregnancies;} OriginAIConceptionsV6;
typedef struct {OriginAIProgressV4 core;uint32_t births;uint64_t family_events;} OriginAIProgressV6;
typedef struct {
    uint32_t source_version,spatial_version,completed_day,pending_days,entity_records,initialized_positions;
    uint8_t source_hash[64],spatial_hash[64];
} OriginAIUpgradeV6;
uint32_t originai_v6_version(void);
uint32_t originai_v6_create(uint64_t seed,uint32_t mode,uint32_t count,OriginAIWorldV6 **out);
uint32_t originai_v6_close(OriginAIWorldV6 *world);
uint32_t originai_v6_population(OriginAIWorldV6 *world,OriginAIPopulationV6 *out);
uint32_t originai_v6_advance(OriginAIWorldV6 *world,uint32_t days,uint32_t budget,OriginAIProgressV6 *out);
uint32_t originai_v6_entity(OriginAIWorldV6 *world,uint64_t id,OriginAIEntityV6 *out);
uint32_t originai_v6_human(OriginAIWorldV6 *world,uint64_t id,OriginAIHumanV6 *out);
/* Neutral procedural parameters 0..100, not a medical or genetic-health score.
 * founder_lineage_mask records only which canonical founder roots contributed. */
typedef struct {uint64_t appearance_seed;uint32_t physical[8],temperament[5],founder_lineage_mask;} OriginAIHumanGenomeV6;
uint32_t originai_v6_genome(OriginAIWorldV6 *world,uint64_t id,OriginAIHumanGenomeV6 *out);
uint32_t originai_v6_bottleneck_unresolved(OriginAIWorldV6 *world,uint32_t *out);
uint32_t originai_v6_former_guardian(OriginAIWorldV6 *world,uint64_t actor,uint32_t index,uint64_t *out);
uint32_t originai_v6_romance(OriginAIWorldV6 *world,uint64_t id,uint32_t index,OriginAIRomanceV6 *out);
/* Eligibility query only; success is not conception, which requires actual
 * independent NPC interaction and deterministic probabilistic biological checks. */
uint32_t originai_v6_parenthood_gate(OriginAIWorldV6 *world,uint64_t a,uint64_t b,uint32_t *out);
uint32_t originai_v6_offer_guardianship(OriginAIWorldV6 *world,uint64_t adult,uint64_t child,uint32_t *reply);
/* Abusive directive is refused, causes bounded affect, never sets consent. */
uint32_t originai_v6_refuse_coercion(OriginAIWorldV6 *world,uint64_t a,uint64_t b);
uint32_t originai_v6_conceptions(OriginAIWorldV6 *world,OriginAIConceptionsV6 *out);
uint32_t originai_v6_pregnancy(OriginAIWorldV6 *world,uint64_t id,OriginAIPregnancyV6 *out);
uint32_t originai_v6_active_pregnancy(OriginAIWorldV6 *world,uint64_t actor,OriginAIPregnancyV6 *out);
uint32_t originai_v6_family_events(OriginAIWorldV6 *world,OriginAIFamilyEventsV6 *out);
uint32_t originai_v6_family_event(OriginAIWorldV6 *world,uint64_t event_id,OriginAIFamilyEventV6 *out);
uint32_t originai_v6_interest(OriginAIWorldV6 *world,uint32_t enabled,int32_t x,int32_t y,uint32_t detailed,uint32_t local,uint32_t settlement,uint32_t regional);
uint32_t originai_v6_gather(OriginAIWorldV6 *world,uint64_t actor,uint32_t r,uint32_t amount);
uint32_t originai_v6_transfer(OriginAIWorldV6 *world,uint64_t from,uint64_t to,uint32_t r,uint32_t amount);
uint32_t originai_v6_deposit(OriginAIWorldV6 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount);
uint32_t originai_v6_withdraw(OriginAIWorldV6 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount);
uint32_t originai_v6_build(OriginAIWorldV6 *world,uint64_t actor,uint64_t settlement,uint32_t kind);
uint32_t originai_v6_cancel_build(OriginAIWorldV6 *world,uint64_t actor,uint64_t settlement);
uint32_t originai_v6_spawn_synthetic(OriginAIWorldV6 *world,uint32_t kind,uint32_t detail,uint32_t age,int32_t x,int32_t y,uint64_t *out);
uint32_t originai_v6_retire_synthetic(OriginAIWorldV6 *world,uint64_t id);
uint32_t originai_v6_establish(OriginAIWorldV6 *world,uint64_t actor,const uint8_t *name,uint32_t len,uint64_t *out);
uint32_t originai_v6_invite(OriginAIWorldV6 *world,uint64_t settlement,uint64_t actor,uint32_t *accepted);
uint32_t originai_v6_leave(OriginAIWorldV6 *world,uint64_t actor);
uint32_t originai_v6_offer_travel(OriginAIWorldV6 *world,uint64_t actor,int32_t x,int32_t y,uint32_t *reply);
uint32_t originai_v6_offer_migration(OriginAIWorldV6 *world,uint64_t actor,uint64_t destination,uint32_t *reply);
uint32_t originai_v6_post_supply(OriginAIWorldV6 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount,uint32_t priority,uint64_t *out);
uint32_t originai_v6_cancel_supply(OriginAIWorldV6 *world,uint64_t actor,uint64_t task);
uint32_t originai_v6_abandon_task(OriginAIWorldV6 *world,uint64_t actor);
uint32_t originai_v6_chunk(OriginAIWorldV6 *world,int32_t x,int32_t y,OriginAIChunkV6 *out);
uint32_t originai_v6_settlement(OriginAIWorldV6 *world,uint64_t id,OriginAISettlementV6 *out);
uint32_t originai_v6_execution(OriginAIWorldV6 *world,OriginAIExecutionV6 *out);
uint32_t originai_v6_set_workers(OriginAIWorldV6 *world,uint32_t count); /* only1 */
uint32_t originai_v6_clear_caches(OriginAIWorldV6 *world);
uint32_t originai_v6_hash(OriginAIWorldV6 *world,uint8_t out[64]);
/* Compact format=0, plain=1. NULL buffer+capacity0 queries required size.
 * Too-small buffer unchanged, required size written. Explicit migration only. */
uint32_t originai_v6_save(OriginAIWorldV6 *world,uint32_t format,uint8_t *buffer,uint32_t capacity,uint32_t *out_len);
uint32_t originai_v6_load(const uint8_t *bytes,uint32_t len,OriginAIWorldV6 **out);
uint32_t originai_v6_migrate(const uint8_t *bytes,uint32_t len,OriginAIWorldV6 **out,OriginAIUpgradeV6 *receipt);
/* v6 indexed goods and recipes. IDs are zero-based and stable in this ABI.
 * No direct inventory mutation, forced labor or instant construction operation. */
#define ORIGINAI_V6_GOODS_COUNT 15u
enum {ORIGINAI_V6_HAND_TOOL=0,ORIGINAI_V6_SPLIT_TIMBER,ORIGINAI_V6_WOOD_OFFCUT,ORIGINAI_V6_DRESSED_STONE,
 ORIGINAI_V6_STONE_RUBBLE,ORIGINAI_V6_CORDAGE,ORIGINAI_V6_FIBER_RESIDUE,ORIGINAI_V6_TOOL_SCRAP,ORIGINAI_V6_FUEL,
 ORIGINAI_V6_AGGREGATE,ORIGINAI_V6_ORGANIC_WASTE,ORIGINAI_V6_COMPOST,ORIGINAI_V6_CROP_SEED,ORIGINAI_V6_POTABLE_WATER,ORIGINAI_V6_ASH};
enum {ORIGINAI_V6_RECIPE_TOOL=0,ORIGINAI_V6_RECIPE_SPLIT_TIMBER,ORIGINAI_V6_RECIPE_DRESS_STONE,ORIGINAI_V6_RECIPE_TWIST_FIBER,
 ORIGINAI_V6_RECIPE_RECOVER_FUEL,ORIGINAI_V6_RECIPE_RECOVER_AGGREGATE,ORIGINAI_V6_RECIPE_COMPOST,ORIGINAI_V6_RECIPE_RECOVER_TOOL_PARTS,
 ORIGINAI_V6_RECIPE_REPAIR_SHELTER,ORIGINAI_V6_RECIPE_REPAIR_STORAGE,ORIGINAI_V6_RECIPE_DEMOLISH_SHELTER,ORIGINAI_V6_RECIPE_DEMOLISH_STORAGE,
 ORIGINAI_V6_RECIPE_SELECT_SEED,ORIGINAI_V6_RECIPE_PLANT_CROP,ORIGINAI_V6_RECIPE_HARVEST_CROP,ORIGINAI_V6_RECIPE_TREAT_WATER,ORIGINAI_V6_RECIPE_HEAT_CAMP};
enum {ORIGINAI_V6_PROCESS_OPEN=1,ORIGINAI_V6_PROCESS_COMPLETE=2,ORIGINAI_V6_PROCESS_CANCELLED=3};
typedef struct {uint32_t raw[6],input[15],output[15],labor,skill,needs_tool,special;} OriginAIRecipeV6;
typedef struct {uint64_t id,settlement,worker;
 uint32_t recipe,state,priority,posted_day,progress,required,lease_until,refusals,releases,result_units,raw[6],goods[15];} OriginAIProcessingV6;
typedef struct {uint32_t amounts[15],tool_uses,food_exposure;uint64_t spoiled;} OriginAIGoodsV6;
typedef struct {uint64_t raw_processed[6],raw_spoiled[6],created[15],used[15],structural_inputs[6],structural_salvage[6],structural_discard[6],
 sown_seeds,failed_crops,cultivated_food,irrigation_water,potable_consumed;} OriginAIEconomyTotalsV6;
typedef struct {uint32_t present,durability,built_day,last_inspection,repairs,material[6];} OriginAIConditionV6;
typedef struct {uint32_t present,planted_day,last_growth_day,growth,moisture,health,fertility,irrigated,dry_days,ripe,yield_units;} OriginAICropV6;
typedef struct {uint32_t last_heat_day,heat_jobs,treatment_jobs;} OriginAIUtilityV6;
uint32_t originai_v6_recipe(OriginAIWorldV6*,uint32_t,OriginAIRecipeV6*);
uint32_t originai_v6_processing_count(OriginAIWorldV6*,uint32_t*);
uint32_t originai_v6_offer_processing(OriginAIWorldV6*,uint64_t actor,uint64_t settlement,uint32_t recipe,uint32_t priority,uint64_t* job);
uint32_t originai_v6_cancel_processing(OriginAIWorldV6*,uint64_t actor,uint64_t job);
uint32_t originai_v6_processing(OriginAIWorldV6*,uint64_t job,OriginAIProcessingV6*);
uint32_t originai_v6_goods(OriginAIWorldV6*,uint64_t settlement,OriginAIGoodsV6*);
uint32_t originai_v6_personal_goods(OriginAIWorldV6*,uint64_t actor,OriginAIGoodsV6*);
uint32_t originai_v6_withdraw_good(OriginAIWorldV6*,uint64_t actor,uint64_t settlement,uint32_t good,uint32_t amount);
uint32_t originai_v6_deposit_good(OriginAIWorldV6*,uint64_t actor,uint64_t settlement,uint32_t good,uint32_t amount);
uint32_t originai_v6_transfer_good(OriginAIWorldV6*,uint64_t from,uint64_t to,uint32_t good,uint32_t amount);
uint32_t originai_v6_economy_totals(OriginAIWorldV6*,OriginAIEconomyTotalsV6*);
uint32_t originai_v6_condition(OriginAIWorldV6*,uint64_t settlement,uint32_t kind,OriginAIConditionV6*);
uint32_t originai_v6_crop(OriginAIWorldV6*,uint64_t settlement,OriginAICropV6*);
uint32_t originai_v6_utilities(OriginAIWorldV6*,uint64_t settlement,OriginAIUtilityV6*);


/* Optional additive reciprocal barter. Receiver consent occurs only during
 * its autonomous daily step, never through a force-accept setter. */
enum {ORIGINAI_V6_BARTER_RAW=0,ORIGINAI_V6_BARTER_GOOD=1};
enum {ORIGINAI_V6_BARTER_PENDING=1,ORIGINAI_V6_BARTER_ACCEPTED,ORIGINAI_V6_BARTER_MAKER_REFUSED,
 ORIGINAI_V6_BARTER_RECEIVER_REFUSED,ORIGINAI_V6_BARTER_UNAVAILABLE,ORIGINAI_V6_BARTER_CANCELLED,
 ORIGINAI_V6_BARTER_EXPIRED,ORIGINAI_V6_BARTER_SEPARATED,ORIGINAI_V6_BARTER_PARTICIPANT_ENDED};
typedef struct {uint32_t kind,asset,amount;} OriginAIBarterLegV6;
typedef struct {uint64_t id,maker,receiver;OriginAIBarterLegV6 offered,requested;uint32_t posted_day,expires_day,resolved,resolved_day,status;} OriginAIBarterV6;
uint32_t originai_v6_barter_count(OriginAIWorldV6*,uint32_t*);
uint32_t originai_v6_offer_barter(OriginAIWorldV6*,uint64_t maker,uint64_t receiver,uint32_t offered_kind,uint32_t offered_asset,uint32_t offered_amount,uint32_t requested_kind,uint32_t requested_asset,uint32_t requested_amount,uint64_t* offer);
uint32_t originai_v6_cancel_barter(OriginAIWorldV6*,uint64_t maker,uint64_t offer);
uint32_t originai_v6_barter(OriginAIWorldV6*,uint64_t offer,OriginAIBarterV6*);


#ifdef __cplusplus
}
#endif
#endif

