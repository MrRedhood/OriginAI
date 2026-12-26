#ifndef ORIGINAI_V7_H
#define ORIGINAI_V7_H
#include "originai_v4.h"
#ifdef __cplusplus
extern "C" {
#endif
/* Opaque v7 world; exclusive caller ownership, no internal pointers returned.
 * No API sets romantic choices, consent, conception, pregnancy or parentage.
 * Generic statuses 0..8 match v4; migration 9..12 match v4 categories.
 * All pregnancy/relationship events are abstract fictional simulation records. */
typedef struct OriginAIWorldV7 OriginAIWorldV7;
enum { ORIGINAI_V7_OK=0,ORIGINAI_V7_INVALID=1,ORIGINAI_V7_INTERNAL=2,ORIGINAI_V7_BUSY=3,ORIGINAI_V7_CAPACITY=4,
       ORIGINAI_V7_NO_ROUTE=5,ORIGINAI_V7_INSUFFICIENT=6,ORIGINAI_V7_UNRESOLVED_CANON=7,ORIGINAI_V7_BAD_SAVE=8,
       ORIGINAI_V7_NONSPATIAL_HISTORY=9,ORIGINAI_V7_UNSAFE_BOUNDARY=10,ORIGINAI_V7_ALREADY_MODERN=11,ORIGINAI_V7_NOT_CANONICAL=12 };
enum { ORIGINAI_V7_CANONICAL=0,ORIGINAI_V7_SYNTHETIC_REGION=1,ORIGINAI_V7_COMPACT=0,ORIGINAI_V7_JSON=1 };
enum { ORIGINAI_V7_INFANT=1,ORIGINAI_V7_YOUNG_CHILD,ORIGINAI_V7_CHILD,ORIGINAI_V7_ADOLESCENT,ORIGINAI_V7_ADULT,ORIGINAI_V7_ELDER };
enum { ORIGINAI_V7_GESTATIONAL=1,ORIGINAI_V7_DONOR=2,ORIGINAI_V7_ROLE_UNSPECIFIED=3 };
enum { ORIGINAI_V7_GATE_ELIGIBLE=1,ORIGINAI_V7_GATE_NOT_HUMAN,ORIGINAI_V7_GATE_NOT_ADULT,ORIGINAI_V7_GATE_NOT_LIVING,
       ORIGINAI_V7_GATE_CLOSE_KIN,ORIGINAI_V7_GATE_NOT_MUTUAL_LOVE,ORIGINAI_V7_GATE_NOT_SHARED_INTENT,ORIGINAI_V7_GATE_INCOMPATIBLE,
       ORIGINAI_V7_GATE_HEALTH_OR_NEEDS,ORIGINAI_V7_GATE_NOT_COLOCATED,ORIGINAI_V7_GATE_STALE_INTENT,ORIGINAI_V7_GATE_RECENT_COERCION };
enum { ORIGINAI_V7_PREGNANCY_ONGOING=1,ORIGINAI_V7_PREGNANCY_READY=2,ORIGINAI_V7_PREGNANCY_BORN=3,ORIGINAI_V7_PREGNANCY_LOST=4 };
enum { ORIGINAI_V7_EVENT_INTEREST=1,ORIGINAI_V7_EVENT_LOVE,ORIGINAI_V7_EVENT_PARENT_INTENT,ORIGINAI_V7_EVENT_GUARDIAN_ACCEPTED,
       ORIGINAI_V7_EVENT_GUARDIAN_REFUSED,ORIGINAI_V7_EVENT_CARE,ORIGINAI_V7_EVENT_COERCION_REFUSED,ORIGINAI_V7_EVENT_CONCEIVED,
       ORIGINAI_V7_EVENT_PREGNANCY_LOST,ORIGINAI_V7_EVENT_BIRTH,ORIGINAI_V7_EVENT_LIFE_ENDED,ORIGINAI_V7_EVENT_COMMITMENT };
typedef OriginAIPopulationV4 OriginAIPopulationV7;
typedef OriginAIEntityV4 OriginAIEntityV7;
typedef OriginAIChunkV4 OriginAIChunkV7;
typedef OriginAISettlementV4 OriginAISettlementV7;
typedef OriginAIExecutionV4 OriginAIExecutionV7;
typedef struct {
    uint64_t id,parents[2],guardians[2];
    uint32_t age,stage,role,romantic_drive,parenthood_drive,relationship_count,birth_present,birth_day,guardian_count,former_guardian_count;
} OriginAIHumanV7;
typedef struct {
    uint64_t peer;
    uint32_t meetings,attraction,affection,trust,first_contact,last_contact,choice,choice_day,parenthood,parenthood_day,mutual,commitment,commitment_day,mutual_commitment;
} OriginAIRomanceV7;
typedef struct {
    uint64_t id,gestator,donor,child;
    uint32_t present,status,conceived_day,due_day,updated_day,finished_day,risk,nutrition_deficits,intent_days[2],parent_ages[2];
} OriginAIPregnancyV7;
typedef struct {uint64_t id,actor,peer;uint32_t day,kind,amount;} OriginAIFamilyEventV7;
/* Coalesced total counts for all 12 event kinds; latest 256 event IDs retained. */
typedef struct {uint64_t counts[12],oldest_id,newest_id;uint32_t retained;} OriginAIFamilyEventsV7;
typedef struct {uint64_t attempts,failed,pregnancies;} OriginAIConceptionsV7;
typedef struct {OriginAIProgressV4 core;uint32_t births;uint64_t family_events;} OriginAIProgressV7;
typedef struct {
    uint32_t source_version,spatial_version,completed_day,pending_days,entity_records,initialized_positions;
    uint8_t source_hash[64],spatial_hash[64];
} OriginAIUpgradeV7;
uint32_t originai_v7_version(void);
uint32_t originai_v7_create(uint64_t seed,uint32_t mode,uint32_t count,OriginAIWorldV7 **out);
uint32_t originai_v7_close(OriginAIWorldV7 *world);
uint32_t originai_v7_population(OriginAIWorldV7 *world,OriginAIPopulationV7 *out);
uint32_t originai_v7_advance(OriginAIWorldV7 *world,uint32_t days,uint32_t budget,OriginAIProgressV7 *out);
uint32_t originai_v7_entity(OriginAIWorldV7 *world,uint64_t id,OriginAIEntityV7 *out);
uint32_t originai_v7_human(OriginAIWorldV7 *world,uint64_t id,OriginAIHumanV7 *out);
/* Neutral procedural parameters 0..100, not a medical or genetic-health score.
 * founder_lineage_mask records only which canonical founder roots contributed. */
typedef struct {uint64_t appearance_seed;uint32_t physical[8],temperament[5],founder_lineage_mask;} OriginAIHumanGenomeV7;
uint32_t originai_v7_genome(OriginAIWorldV7 *world,uint64_t id,OriginAIHumanGenomeV7 *out);
uint32_t originai_v7_bottleneck_unresolved(OriginAIWorldV7 *world,uint32_t *out);
uint32_t originai_v7_former_guardian(OriginAIWorldV7 *world,uint64_t actor,uint32_t index,uint64_t *out);
uint32_t originai_v7_romance(OriginAIWorldV7 *world,uint64_t id,uint32_t index,OriginAIRomanceV7 *out);
/* Eligibility query only; success is not conception, which requires actual
 * independent NPC interaction and deterministic probabilistic biological checks. */
uint32_t originai_v7_parenthood_gate(OriginAIWorldV7 *world,uint64_t a,uint64_t b,uint32_t *out);
uint32_t originai_v7_offer_guardianship(OriginAIWorldV7 *world,uint64_t adult,uint64_t child,uint32_t *reply);
/* Abusive directive is refused, causes bounded affect, never sets consent. */
uint32_t originai_v7_refuse_coercion(OriginAIWorldV7 *world,uint64_t a,uint64_t b);
uint32_t originai_v7_conceptions(OriginAIWorldV7 *world,OriginAIConceptionsV7 *out);
uint32_t originai_v7_pregnancy(OriginAIWorldV7 *world,uint64_t id,OriginAIPregnancyV7 *out);
uint32_t originai_v7_active_pregnancy(OriginAIWorldV7 *world,uint64_t actor,OriginAIPregnancyV7 *out);
uint32_t originai_v7_family_events(OriginAIWorldV7 *world,OriginAIFamilyEventsV7 *out);
uint32_t originai_v7_family_event(OriginAIWorldV7 *world,uint64_t event_id,OriginAIFamilyEventV7 *out);
uint32_t originai_v7_interest(OriginAIWorldV7 *world,uint32_t enabled,int32_t x,int32_t y,uint32_t detailed,uint32_t local,uint32_t settlement,uint32_t regional);
uint32_t originai_v7_gather(OriginAIWorldV7 *world,uint64_t actor,uint32_t r,uint32_t amount);
uint32_t originai_v7_transfer(OriginAIWorldV7 *world,uint64_t from,uint64_t to,uint32_t r,uint32_t amount);
uint32_t originai_v7_deposit(OriginAIWorldV7 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount);
uint32_t originai_v7_withdraw(OriginAIWorldV7 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount);
uint32_t originai_v7_build(OriginAIWorldV7 *world,uint64_t actor,uint64_t settlement,uint32_t kind);
uint32_t originai_v7_cancel_build(OriginAIWorldV7 *world,uint64_t actor,uint64_t settlement);
uint32_t originai_v7_spawn_synthetic(OriginAIWorldV7 *world,uint32_t kind,uint32_t detail,uint32_t age,int32_t x,int32_t y,uint64_t *out);
uint32_t originai_v7_retire_synthetic(OriginAIWorldV7 *world,uint64_t id);
uint32_t originai_v7_establish(OriginAIWorldV7 *world,uint64_t actor,const uint8_t *name,uint32_t len,uint64_t *out);
uint32_t originai_v7_invite(OriginAIWorldV7 *world,uint64_t settlement,uint64_t actor,uint32_t *accepted);
uint32_t originai_v7_leave(OriginAIWorldV7 *world,uint64_t actor);
uint32_t originai_v7_offer_travel(OriginAIWorldV7 *world,uint64_t actor,int32_t x,int32_t y,uint32_t *reply);
uint32_t originai_v7_offer_migration(OriginAIWorldV7 *world,uint64_t actor,uint64_t destination,uint32_t *reply);
uint32_t originai_v7_post_supply(OriginAIWorldV7 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount,uint32_t priority,uint64_t *out);
uint32_t originai_v7_cancel_supply(OriginAIWorldV7 *world,uint64_t actor,uint64_t task);
uint32_t originai_v7_abandon_task(OriginAIWorldV7 *world,uint64_t actor);
uint32_t originai_v7_chunk(OriginAIWorldV7 *world,int32_t x,int32_t y,OriginAIChunkV7 *out);
uint32_t originai_v7_settlement(OriginAIWorldV7 *world,uint64_t id,OriginAISettlementV7 *out);
uint32_t originai_v7_execution(OriginAIWorldV7 *world,OriginAIExecutionV7 *out);
uint32_t originai_v7_set_workers(OriginAIWorldV7 *world,uint32_t count); /* only1 */
uint32_t originai_v7_clear_caches(OriginAIWorldV7 *world);
uint32_t originai_v7_hash(OriginAIWorldV7 *world,uint8_t out[64]);
/* Compact format=0, plain=1. NULL buffer+capacity0 queries required size.
 * Too-small buffer unchanged, required size written. Explicit migration only. */
uint32_t originai_v7_save(OriginAIWorldV7 *world,uint32_t format,uint8_t *buffer,uint32_t capacity,uint32_t *out_len);
uint32_t originai_v7_load(const uint8_t *bytes,uint32_t len,OriginAIWorldV7 **out);
uint32_t originai_v7_migrate(const uint8_t *bytes,uint32_t len,OriginAIWorldV7 **out,OriginAIUpgradeV7 *receipt);
/* v6 indexed goods and recipes. IDs are zero-based and stable in this ABI.
 * No direct inventory mutation, forced labor or instant construction operation. */
#define ORIGINAI_V7_GOODS_COUNT 15u
enum {ORIGINAI_V7_HAND_TOOL=0,ORIGINAI_V7_SPLIT_TIMBER,ORIGINAI_V7_WOOD_OFFCUT,ORIGINAI_V7_DRESSED_STONE,
 ORIGINAI_V7_STONE_RUBBLE,ORIGINAI_V7_CORDAGE,ORIGINAI_V7_FIBER_RESIDUE,ORIGINAI_V7_TOOL_SCRAP,ORIGINAI_V7_FUEL,
 ORIGINAI_V7_AGGREGATE,ORIGINAI_V7_ORGANIC_WASTE,ORIGINAI_V7_COMPOST,ORIGINAI_V7_CROP_SEED,ORIGINAI_V7_POTABLE_WATER,ORIGINAI_V7_ASH};
enum {ORIGINAI_V7_RECIPE_TOOL=0,ORIGINAI_V7_RECIPE_SPLIT_TIMBER,ORIGINAI_V7_RECIPE_DRESS_STONE,ORIGINAI_V7_RECIPE_TWIST_FIBER,
 ORIGINAI_V7_RECIPE_RECOVER_FUEL,ORIGINAI_V7_RECIPE_RECOVER_AGGREGATE,ORIGINAI_V7_RECIPE_COMPOST,ORIGINAI_V7_RECIPE_RECOVER_TOOL_PARTS,
 ORIGINAI_V7_RECIPE_REPAIR_SHELTER,ORIGINAI_V7_RECIPE_REPAIR_STORAGE,ORIGINAI_V7_RECIPE_DEMOLISH_SHELTER,ORIGINAI_V7_RECIPE_DEMOLISH_STORAGE,
 ORIGINAI_V7_RECIPE_SELECT_SEED,ORIGINAI_V7_RECIPE_PLANT_CROP,ORIGINAI_V7_RECIPE_HARVEST_CROP,ORIGINAI_V7_RECIPE_TREAT_WATER,ORIGINAI_V7_RECIPE_HEAT_CAMP};
enum {ORIGINAI_V7_PROCESS_OPEN=1,ORIGINAI_V7_PROCESS_COMPLETE=2,ORIGINAI_V7_PROCESS_CANCELLED=3};
typedef struct {uint32_t raw[6],input[15],output[15],labor,skill,needs_tool,special;} OriginAIRecipeV7;
typedef struct {uint64_t id,settlement,worker;
 uint32_t recipe,state,priority,posted_day,progress,required,lease_until,refusals,releases,result_units,raw[6],goods[15];} OriginAIProcessingV7;
typedef struct {uint32_t amounts[15],tool_uses,food_exposure;uint64_t spoiled;} OriginAIGoodsV7;
typedef struct {uint64_t raw_processed[6],raw_spoiled[6],created[15],used[15],structural_inputs[6],structural_salvage[6],structural_discard[6],
 sown_seeds,failed_crops,cultivated_food,irrigation_water,potable_consumed;} OriginAIEconomyTotalsV7;
typedef struct {uint32_t present,durability,built_day,last_inspection,repairs,material[6];} OriginAIConditionV7;
typedef struct {uint32_t present,planted_day,last_growth_day,growth,moisture,health,fertility,irrigated,dry_days,ripe,yield_units;} OriginAICropV7;
typedef struct {uint32_t last_heat_day,heat_jobs,treatment_jobs;} OriginAIUtilityV7;
uint32_t originai_v7_recipe(OriginAIWorldV7*,uint32_t,OriginAIRecipeV7*);
uint32_t originai_v7_processing_count(OriginAIWorldV7*,uint32_t*);
uint32_t originai_v7_offer_processing(OriginAIWorldV7*,uint64_t actor,uint64_t settlement,uint32_t recipe,uint32_t priority,uint64_t* job);
uint32_t originai_v7_cancel_processing(OriginAIWorldV7*,uint64_t actor,uint64_t job);
uint32_t originai_v7_processing(OriginAIWorldV7*,uint64_t job,OriginAIProcessingV7*);
uint32_t originai_v7_goods(OriginAIWorldV7*,uint64_t settlement,OriginAIGoodsV7*);
uint32_t originai_v7_personal_goods(OriginAIWorldV7*,uint64_t actor,OriginAIGoodsV7*);
uint32_t originai_v7_withdraw_good(OriginAIWorldV7*,uint64_t actor,uint64_t settlement,uint32_t good,uint32_t amount);
uint32_t originai_v7_deposit_good(OriginAIWorldV7*,uint64_t actor,uint64_t settlement,uint32_t good,uint32_t amount);
uint32_t originai_v7_transfer_good(OriginAIWorldV7*,uint64_t from,uint64_t to,uint32_t good,uint32_t amount);
uint32_t originai_v7_economy_totals(OriginAIWorldV7*,OriginAIEconomyTotalsV7*);
uint32_t originai_v7_condition(OriginAIWorldV7*,uint64_t settlement,uint32_t kind,OriginAIConditionV7*);
uint32_t originai_v7_crop(OriginAIWorldV7*,uint64_t settlement,OriginAICropV7*);
uint32_t originai_v7_utilities(OriginAIWorldV7*,uint64_t settlement,OriginAIUtilityV7*);


/* Optional additive reciprocal barter. Receiver consent occurs only during
 * its autonomous daily step, never through a force-accept setter. */
enum {ORIGINAI_V7_BARTER_RAW=0,ORIGINAI_V7_BARTER_GOOD=1};
enum {ORIGINAI_V7_BARTER_PENDING=1,ORIGINAI_V7_BARTER_ACCEPTED,ORIGINAI_V7_BARTER_MAKER_REFUSED,
 ORIGINAI_V7_BARTER_RECEIVER_REFUSED,ORIGINAI_V7_BARTER_UNAVAILABLE,ORIGINAI_V7_BARTER_CANCELLED,
 ORIGINAI_V7_BARTER_EXPIRED,ORIGINAI_V7_BARTER_SEPARATED,ORIGINAI_V7_BARTER_PARTICIPANT_ENDED};
typedef struct {uint32_t kind,asset,amount;} OriginAIBarterLegV7;
typedef struct {uint64_t id,maker,receiver;OriginAIBarterLegV7 offered,requested;uint32_t posted_day,expires_day,resolved,resolved_day,status;} OriginAIBarterV7;
uint32_t originai_v7_barter_count(OriginAIWorldV7*,uint32_t*);
uint32_t originai_v7_offer_barter(OriginAIWorldV7*,uint64_t maker,uint64_t receiver,uint32_t offered_kind,uint32_t offered_asset,uint32_t offered_amount,uint32_t requested_kind,uint32_t requested_asset,uint32_t requested_amount,uint64_t* offer);
uint32_t originai_v7_cancel_barter(OriginAIWorldV7*,uint64_t maker,uint64_t offer);
uint32_t originai_v7_barter(OriginAIWorldV7*,uint64_t offer,OriginAIBarterV7*);


/* Community institutions, actual ballots and learned shared practice.
 * No C call elects a leader, casts a vote, assigns a belief or forces participation. */
enum {ORIGINAI_V7_POLICY_BALANCED=0,ORIGINAI_V7_POLICY_FOOD_RESERVE,ORIGINAI_V7_POLICY_WATER_RESERVE};
enum {ORIGINAI_V7_COUNCIL_FORMED=0,ORIGINAI_V7_COUNCIL_JOINED,ORIGINAI_V7_COUNCIL_DEPARTED,ORIGINAI_V7_ELECTION_OPENED,
 ORIGINAI_V7_ELECTED,ORIGINAI_V7_ELECTION_FAILED,ORIGINAI_V7_LEADER_ENDED,ORIGINAI_V7_POLICY_PROPOSED,ORIGINAI_V7_POLICY_ADOPTED,ORIGINAI_V7_POLICY_REJECTED};
enum {ORIGINAI_V7_PRACTICE_AID=0,ORIGINAI_V7_PRACTICE_TEACHING=1};
typedef struct {
 uint64_t settlement,organizer,leader;
 uint32_t formed_day,members,opted_out,term_ends,next_election,election_present,election_closes,candidates,election_votes,last_election_day,last_electorate;
 uint64_t last_winner;
 uint32_t last_votes,confidence,policy,policy_ballot_present,proposed_policy,policy_closes,policy_votes,last_policy_day,last_policy_adopted;
 uint64_t adopted_policies,rejected_policies;
 uint32_t present;
} OriginAICouncilV7;
typedef struct {uint64_t voter,candidate;uint32_t yes;} OriginAIVoteV7;
typedef struct {uint64_t id,settlement,actor;uint32_t day,kind,amount;} OriginAICouncilEventV7;
typedef struct {uint64_t counts[10],oldest,newest;uint32_t retained;} OriginAICouncilEventsV7;
typedef struct {uint64_t origin_settlement,learned_from;uint32_t level,evidence_days,transmissions,last_present,last_observed;} OriginAIPracticeV7;
typedef struct {OriginAIPracticeV7 practices[2];} OriginAIPersonCultureV7;
typedef struct {uint64_t participation_days[2],transmitted[2],cross_community_exposures[2];} OriginAICommunityCultureV7;
uint32_t originai_v7_form_council(OriginAIWorldV7*,uint64_t actor,uint64_t settlement);
uint32_t originai_v7_propose_policy(OriginAIWorldV7*,uint64_t actor,uint64_t settlement,uint32_t policy);
uint32_t originai_v7_request_council_exit(OriginAIWorldV7*,uint64_t actor,uint64_t settlement,uint32_t* accepted);
uint32_t originai_v7_council(OriginAIWorldV7*,uint64_t settlement,OriginAICouncilV7*);
uint32_t originai_v7_council_member(OriginAIWorldV7*,uint64_t settlement,uint32_t index,uint64_t* actor);
/* last=0 active vote, last=1 most recent completed vote; no vote insertion API. */
uint32_t originai_v7_election_vote(OriginAIWorldV7*,uint64_t settlement,uint32_t last,uint32_t index,OriginAIVoteV7*);
uint32_t originai_v7_policy_vote(OriginAIWorldV7*,uint64_t settlement,uint32_t last,uint32_t index,OriginAIVoteV7*);
uint32_t originai_v7_council_events(OriginAIWorldV7*,OriginAICouncilEventsV7*);
uint32_t originai_v7_council_event(OriginAIWorldV7*,uint64_t event,OriginAICouncilEventV7*);
uint32_t originai_v7_person_culture(OriginAIWorldV7*,uint64_t actor,OriginAIPersonCultureV7*);
uint32_t originai_v7_community_culture(OriginAIWorldV7*,uint64_t settlement,OriginAICommunityCultureV7*);


/* Reciprocal welcome agreement only: physical elected-leader contact and
 * actual local majority ratification, not a forced treaty or relocation. */
enum {ORIGINAI_V7_TREATY_PENDING=1,ORIGINAI_V7_TREATY_LEADER_REFUSED,ORIGINAI_V7_TREATY_REJECTED,
 ORIGINAI_V7_TREATY_RATIFIED,ORIGINAI_V7_TREATY_EXPIRED,ORIGINAI_V7_TREATY_DISSOLVED};
typedef struct {
 uint64_t id,settlements[2],leaders[2];int32_t contact_x,contact_y;
 uint32_t posted_day,closes_day,status,resolved_present,resolved_day,ratified_present,ratified_day,ends_day,electorate[2],votes[2],active;
} OriginAITreatyV7;
uint32_t originai_v7_treaty_count(OriginAIWorldV7*,uint32_t*);
uint32_t originai_v7_propose_welcome_treaty(OriginAIWorldV7*,uint64_t leader_a,uint64_t leader_b,uint64_t* treaty);
uint32_t originai_v7_treaty(OriginAIWorldV7*,uint64_t treaty,OriginAITreatyV7*);
uint32_t originai_v7_treaty_vote(OriginAIWorldV7*,uint64_t treaty,uint32_t side,uint32_t index,OriginAIVoteV7*);

#ifdef __cplusplus
}
#endif
#endif

