#ifndef ORIGINAI_V8_H
#define ORIGINAI_V8_H
#include "originai_v4.h"
#ifdef __cplusplus
extern "C" {
#endif
/* Opaque v8 world; exclusive caller ownership, no internal pointers returned.
 * No API sets romantic choices, consent, conception, pregnancy or parentage.
 * Generic statuses 0..8 match v4; migration 9..12 match v4 categories.
 * All pregnancy/relationship events are abstract fictional simulation records. */
typedef struct OriginAIWorldV8 OriginAIWorldV8;
enum { ORIGINAI_V8_OK=0,ORIGINAI_V8_INVALID=1,ORIGINAI_V8_INTERNAL=2,ORIGINAI_V8_BUSY=3,ORIGINAI_V8_CAPACITY=4,
       ORIGINAI_V8_NO_ROUTE=5,ORIGINAI_V8_INSUFFICIENT=6,ORIGINAI_V8_UNRESOLVED_CANON=7,ORIGINAI_V8_BAD_SAVE=8,
       ORIGINAI_V8_NONSPATIAL_HISTORY=9,ORIGINAI_V8_UNSAFE_BOUNDARY=10,ORIGINAI_V8_ALREADY_MODERN=11,ORIGINAI_V8_NOT_CANONICAL=12 };
enum { ORIGINAI_V8_CANONICAL=0,ORIGINAI_V8_SYNTHETIC_REGION=1,ORIGINAI_V8_COMPACT=0,ORIGINAI_V8_JSON=1 };
enum { ORIGINAI_V8_INFANT=1,ORIGINAI_V8_YOUNG_CHILD,ORIGINAI_V8_CHILD,ORIGINAI_V8_ADOLESCENT,ORIGINAI_V8_ADULT,ORIGINAI_V8_ELDER };
enum { ORIGINAI_V8_GESTATIONAL=1,ORIGINAI_V8_DONOR=2,ORIGINAI_V8_ROLE_UNSPECIFIED=3 };
enum { ORIGINAI_V8_GATE_ELIGIBLE=1,ORIGINAI_V8_GATE_NOT_HUMAN,ORIGINAI_V8_GATE_NOT_ADULT,ORIGINAI_V8_GATE_NOT_LIVING,
       ORIGINAI_V8_GATE_CLOSE_KIN,ORIGINAI_V8_GATE_NOT_MUTUAL_LOVE,ORIGINAI_V8_GATE_NOT_SHARED_INTENT,ORIGINAI_V8_GATE_INCOMPATIBLE,
       ORIGINAI_V8_GATE_HEALTH_OR_NEEDS,ORIGINAI_V8_GATE_NOT_COLOCATED,ORIGINAI_V8_GATE_STALE_INTENT,ORIGINAI_V8_GATE_RECENT_COERCION };
enum { ORIGINAI_V8_PREGNANCY_ONGOING=1,ORIGINAI_V8_PREGNANCY_READY=2,ORIGINAI_V8_PREGNANCY_BORN=3,ORIGINAI_V8_PREGNANCY_LOST=4 };
enum { ORIGINAI_V8_EVENT_INTEREST=1,ORIGINAI_V8_EVENT_LOVE,ORIGINAI_V8_EVENT_PARENT_INTENT,ORIGINAI_V8_EVENT_GUARDIAN_ACCEPTED,
       ORIGINAI_V8_EVENT_GUARDIAN_REFUSED,ORIGINAI_V8_EVENT_CARE,ORIGINAI_V8_EVENT_COERCION_REFUSED,ORIGINAI_V8_EVENT_CONCEIVED,
       ORIGINAI_V8_EVENT_PREGNANCY_LOST,ORIGINAI_V8_EVENT_BIRTH,ORIGINAI_V8_EVENT_LIFE_ENDED,ORIGINAI_V8_EVENT_COMMITMENT };
typedef OriginAIPopulationV4 OriginAIPopulationV8;
typedef OriginAIEntityV4 OriginAIEntityV8;
typedef OriginAIChunkV4 OriginAIChunkV8;
typedef OriginAISettlementV4 OriginAISettlementV8;
typedef OriginAIExecutionV4 OriginAIExecutionV8;
typedef struct {
    uint64_t id,parents[2],guardians[2];
    uint32_t age,stage,role,romantic_drive,parenthood_drive,relationship_count,birth_present,birth_day,guardian_count,former_guardian_count;
} OriginAIHumanV8;
typedef struct {
    uint64_t peer;
    uint32_t meetings,attraction,affection,trust,first_contact,last_contact,choice,choice_day,parenthood,parenthood_day,mutual,commitment,commitment_day,mutual_commitment;
} OriginAIRomanceV8;
typedef struct {
    uint64_t id,gestator,donor,child;
    uint32_t present,status,conceived_day,due_day,updated_day,finished_day,risk,nutrition_deficits,intent_days[2],parent_ages[2];
} OriginAIPregnancyV8;
typedef struct {uint64_t id,actor,peer;uint32_t day,kind,amount;} OriginAIFamilyEventV8;
/* Coalesced total counts for all 12 event kinds; latest 256 event IDs retained. */
typedef struct {uint64_t counts[12],oldest_id,newest_id;uint32_t retained;} OriginAIFamilyEventsV8;
typedef struct {uint64_t attempts,failed,pregnancies;} OriginAIConceptionsV8;
typedef struct {OriginAIProgressV4 core;uint32_t births;uint64_t family_events;} OriginAIProgressV8;
typedef struct {
    uint32_t source_version,spatial_version,completed_day,pending_days,entity_records,initialized_positions;
    uint8_t source_hash[64],spatial_hash[64];
} OriginAIUpgradeV8;
uint32_t originai_v8_version(void);
uint32_t originai_v8_create(uint64_t seed,uint32_t mode,uint32_t count,OriginAIWorldV8 **out);
uint32_t originai_v8_close(OriginAIWorldV8 *world);
uint32_t originai_v8_population(OriginAIWorldV8 *world,OriginAIPopulationV8 *out);
uint32_t originai_v8_advance(OriginAIWorldV8 *world,uint32_t days,uint32_t budget,OriginAIProgressV8 *out);
uint32_t originai_v8_entity(OriginAIWorldV8 *world,uint64_t id,OriginAIEntityV8 *out);
uint32_t originai_v8_human(OriginAIWorldV8 *world,uint64_t id,OriginAIHumanV8 *out);
/* Neutral procedural parameters 0..100, not a medical or genetic-health score.
 * founder_lineage_mask records only which canonical founder roots contributed. */
typedef struct {uint64_t appearance_seed;uint32_t physical[8],temperament[5],founder_lineage_mask;} OriginAIHumanGenomeV8;
uint32_t originai_v8_genome(OriginAIWorldV8 *world,uint64_t id,OriginAIHumanGenomeV8 *out);
uint32_t originai_v8_bottleneck_unresolved(OriginAIWorldV8 *world,uint32_t *out);
uint32_t originai_v8_former_guardian(OriginAIWorldV8 *world,uint64_t actor,uint32_t index,uint64_t *out);
uint32_t originai_v8_romance(OriginAIWorldV8 *world,uint64_t id,uint32_t index,OriginAIRomanceV8 *out);
/* Eligibility query only; success is not conception, which requires actual
 * independent NPC interaction and deterministic probabilistic biological checks. */
uint32_t originai_v8_parenthood_gate(OriginAIWorldV8 *world,uint64_t a,uint64_t b,uint32_t *out);
uint32_t originai_v8_offer_guardianship(OriginAIWorldV8 *world,uint64_t adult,uint64_t child,uint32_t *reply);
/* Abusive directive is refused, causes bounded affect, never sets consent. */
uint32_t originai_v8_refuse_coercion(OriginAIWorldV8 *world,uint64_t a,uint64_t b);
uint32_t originai_v8_conceptions(OriginAIWorldV8 *world,OriginAIConceptionsV8 *out);
uint32_t originai_v8_pregnancy(OriginAIWorldV8 *world,uint64_t id,OriginAIPregnancyV8 *out);
uint32_t originai_v8_active_pregnancy(OriginAIWorldV8 *world,uint64_t actor,OriginAIPregnancyV8 *out);
uint32_t originai_v8_family_events(OriginAIWorldV8 *world,OriginAIFamilyEventsV8 *out);
uint32_t originai_v8_family_event(OriginAIWorldV8 *world,uint64_t event_id,OriginAIFamilyEventV8 *out);
uint32_t originai_v8_interest(OriginAIWorldV8 *world,uint32_t enabled,int32_t x,int32_t y,uint32_t detailed,uint32_t local,uint32_t settlement,uint32_t regional);
uint32_t originai_v8_gather(OriginAIWorldV8 *world,uint64_t actor,uint32_t r,uint32_t amount);
uint32_t originai_v8_transfer(OriginAIWorldV8 *world,uint64_t from,uint64_t to,uint32_t r,uint32_t amount);
uint32_t originai_v8_deposit(OriginAIWorldV8 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount);
uint32_t originai_v8_withdraw(OriginAIWorldV8 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount);
uint32_t originai_v8_build(OriginAIWorldV8 *world,uint64_t actor,uint64_t settlement,uint32_t kind);
uint32_t originai_v8_cancel_build(OriginAIWorldV8 *world,uint64_t actor,uint64_t settlement);
uint32_t originai_v8_spawn_synthetic(OriginAIWorldV8 *world,uint32_t kind,uint32_t detail,uint32_t age,int32_t x,int32_t y,uint64_t *out);
uint32_t originai_v8_retire_synthetic(OriginAIWorldV8 *world,uint64_t id);
uint32_t originai_v8_establish(OriginAIWorldV8 *world,uint64_t actor,const uint8_t *name,uint32_t len,uint64_t *out);
uint32_t originai_v8_invite(OriginAIWorldV8 *world,uint64_t settlement,uint64_t actor,uint32_t *accepted);
uint32_t originai_v8_leave(OriginAIWorldV8 *world,uint64_t actor);
uint32_t originai_v8_offer_travel(OriginAIWorldV8 *world,uint64_t actor,int32_t x,int32_t y,uint32_t *reply);
uint32_t originai_v8_offer_migration(OriginAIWorldV8 *world,uint64_t actor,uint64_t destination,uint32_t *reply);
uint32_t originai_v8_post_supply(OriginAIWorldV8 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount,uint32_t priority,uint64_t *out);
uint32_t originai_v8_cancel_supply(OriginAIWorldV8 *world,uint64_t actor,uint64_t task);
uint32_t originai_v8_abandon_task(OriginAIWorldV8 *world,uint64_t actor);
uint32_t originai_v8_chunk(OriginAIWorldV8 *world,int32_t x,int32_t y,OriginAIChunkV8 *out);
uint32_t originai_v8_settlement(OriginAIWorldV8 *world,uint64_t id,OriginAISettlementV8 *out);
uint32_t originai_v8_execution(OriginAIWorldV8 *world,OriginAIExecutionV8 *out);
uint32_t originai_v8_set_workers(OriginAIWorldV8 *world,uint32_t count); /* only1 */
uint32_t originai_v8_clear_caches(OriginAIWorldV8 *world);
uint32_t originai_v8_hash(OriginAIWorldV8 *world,uint8_t out[64]);
/* Compact format=0, plain=1. NULL buffer+capacity0 queries required size.
 * Too-small buffer unchanged, required size written. Explicit migration only. */
uint32_t originai_v8_save(OriginAIWorldV8 *world,uint32_t format,uint8_t *buffer,uint32_t capacity,uint32_t *out_len);
uint32_t originai_v8_load(const uint8_t *bytes,uint32_t len,OriginAIWorldV8 **out);
uint32_t originai_v8_migrate(const uint8_t *bytes,uint32_t len,OriginAIWorldV8 **out,OriginAIUpgradeV8 *receipt);
/* v6 indexed goods and recipes. IDs are zero-based and stable in this ABI.
 * No direct inventory mutation, forced labor or instant construction operation. */
#define ORIGINAI_V8_GOODS_COUNT 15u
enum {ORIGINAI_V8_HAND_TOOL=0,ORIGINAI_V8_SPLIT_TIMBER,ORIGINAI_V8_WOOD_OFFCUT,ORIGINAI_V8_DRESSED_STONE,
 ORIGINAI_V8_STONE_RUBBLE,ORIGINAI_V8_CORDAGE,ORIGINAI_V8_FIBER_RESIDUE,ORIGINAI_V8_TOOL_SCRAP,ORIGINAI_V8_FUEL,
 ORIGINAI_V8_AGGREGATE,ORIGINAI_V8_ORGANIC_WASTE,ORIGINAI_V8_COMPOST,ORIGINAI_V8_CROP_SEED,ORIGINAI_V8_POTABLE_WATER,ORIGINAI_V8_ASH};
enum {ORIGINAI_V8_RECIPE_TOOL=0,ORIGINAI_V8_RECIPE_SPLIT_TIMBER,ORIGINAI_V8_RECIPE_DRESS_STONE,ORIGINAI_V8_RECIPE_TWIST_FIBER,
 ORIGINAI_V8_RECIPE_RECOVER_FUEL,ORIGINAI_V8_RECIPE_RECOVER_AGGREGATE,ORIGINAI_V8_RECIPE_COMPOST,ORIGINAI_V8_RECIPE_RECOVER_TOOL_PARTS,
 ORIGINAI_V8_RECIPE_REPAIR_SHELTER,ORIGINAI_V8_RECIPE_REPAIR_STORAGE,ORIGINAI_V8_RECIPE_DEMOLISH_SHELTER,ORIGINAI_V8_RECIPE_DEMOLISH_STORAGE,
 ORIGINAI_V8_RECIPE_SELECT_SEED,ORIGINAI_V8_RECIPE_PLANT_CROP,ORIGINAI_V8_RECIPE_HARVEST_CROP,ORIGINAI_V8_RECIPE_TREAT_WATER,ORIGINAI_V8_RECIPE_HEAT_CAMP};
enum {ORIGINAI_V8_PROCESS_OPEN=1,ORIGINAI_V8_PROCESS_COMPLETE=2,ORIGINAI_V8_PROCESS_CANCELLED=3};
typedef struct {uint32_t raw[6],input[15],output[15],labor,skill,needs_tool,special;} OriginAIRecipeV8;
typedef struct {uint64_t id,settlement,worker;
 uint32_t recipe,state,priority,posted_day,progress,required,lease_until,refusals,releases,result_units,raw[6],goods[15];} OriginAIProcessingV8;
typedef struct {uint32_t amounts[15],tool_uses,food_exposure;uint64_t spoiled;} OriginAIGoodsV8;
typedef struct {uint64_t raw_processed[6],raw_spoiled[6],created[15],used[15],structural_inputs[6],structural_salvage[6],structural_discard[6],
 sown_seeds,failed_crops,cultivated_food,irrigation_water,potable_consumed;} OriginAIEconomyTotalsV8;
typedef struct {uint32_t present,durability,built_day,last_inspection,repairs,material[6];} OriginAIConditionV8;
typedef struct {uint32_t present,planted_day,last_growth_day,growth,moisture,health,fertility,irrigated,dry_days,ripe,yield_units;} OriginAICropV8;
typedef struct {uint32_t last_heat_day,heat_jobs,treatment_jobs;} OriginAIUtilityV8;
uint32_t originai_v8_recipe(OriginAIWorldV8*,uint32_t,OriginAIRecipeV8*);
uint32_t originai_v8_processing_count(OriginAIWorldV8*,uint32_t*);
uint32_t originai_v8_offer_processing(OriginAIWorldV8*,uint64_t actor,uint64_t settlement,uint32_t recipe,uint32_t priority,uint64_t* job);
uint32_t originai_v8_cancel_processing(OriginAIWorldV8*,uint64_t actor,uint64_t job);
uint32_t originai_v8_processing(OriginAIWorldV8*,uint64_t job,OriginAIProcessingV8*);
uint32_t originai_v8_goods(OriginAIWorldV8*,uint64_t settlement,OriginAIGoodsV8*);
uint32_t originai_v8_personal_goods(OriginAIWorldV8*,uint64_t actor,OriginAIGoodsV8*);
uint32_t originai_v8_withdraw_good(OriginAIWorldV8*,uint64_t actor,uint64_t settlement,uint32_t good,uint32_t amount);
uint32_t originai_v8_deposit_good(OriginAIWorldV8*,uint64_t actor,uint64_t settlement,uint32_t good,uint32_t amount);
uint32_t originai_v8_transfer_good(OriginAIWorldV8*,uint64_t from,uint64_t to,uint32_t good,uint32_t amount);
uint32_t originai_v8_economy_totals(OriginAIWorldV8*,OriginAIEconomyTotalsV8*);
uint32_t originai_v8_condition(OriginAIWorldV8*,uint64_t settlement,uint32_t kind,OriginAIConditionV8*);
uint32_t originai_v8_crop(OriginAIWorldV8*,uint64_t settlement,OriginAICropV8*);
uint32_t originai_v8_utilities(OriginAIWorldV8*,uint64_t settlement,OriginAIUtilityV8*);


/* Optional additive reciprocal barter. Receiver consent occurs only during
 * its autonomous daily step, never through a force-accept setter. */
enum {ORIGINAI_V8_BARTER_RAW=0,ORIGINAI_V8_BARTER_GOOD=1};
enum {ORIGINAI_V8_BARTER_PENDING=1,ORIGINAI_V8_BARTER_ACCEPTED,ORIGINAI_V8_BARTER_MAKER_REFUSED,
 ORIGINAI_V8_BARTER_RECEIVER_REFUSED,ORIGINAI_V8_BARTER_UNAVAILABLE,ORIGINAI_V8_BARTER_CANCELLED,
 ORIGINAI_V8_BARTER_EXPIRED,ORIGINAI_V8_BARTER_SEPARATED,ORIGINAI_V8_BARTER_PARTICIPANT_ENDED};
typedef struct {uint32_t kind,asset,amount;} OriginAIBarterLegV8;
typedef struct {uint64_t id,maker,receiver;OriginAIBarterLegV8 offered,requested;uint32_t posted_day,expires_day,resolved,resolved_day,status;} OriginAIBarterV8;
uint32_t originai_v8_barter_count(OriginAIWorldV8*,uint32_t*);
uint32_t originai_v8_offer_barter(OriginAIWorldV8*,uint64_t maker,uint64_t receiver,uint32_t offered_kind,uint32_t offered_asset,uint32_t offered_amount,uint32_t requested_kind,uint32_t requested_asset,uint32_t requested_amount,uint64_t* offer);
uint32_t originai_v8_cancel_barter(OriginAIWorldV8*,uint64_t maker,uint64_t offer);
uint32_t originai_v8_barter(OriginAIWorldV8*,uint64_t offer,OriginAIBarterV8*);


/* Community institutions, actual ballots and learned shared practice.
 * No C call elects a leader, casts a vote, assigns a belief or forces participation. */
enum {ORIGINAI_V8_POLICY_BALANCED=0,ORIGINAI_V8_POLICY_FOOD_RESERVE,ORIGINAI_V8_POLICY_WATER_RESERVE};
enum {ORIGINAI_V8_COUNCIL_FORMED=0,ORIGINAI_V8_COUNCIL_JOINED,ORIGINAI_V8_COUNCIL_DEPARTED,ORIGINAI_V8_ELECTION_OPENED,
 ORIGINAI_V8_ELECTED,ORIGINAI_V8_ELECTION_FAILED,ORIGINAI_V8_LEADER_ENDED,ORIGINAI_V8_POLICY_PROPOSED,ORIGINAI_V8_POLICY_ADOPTED,ORIGINAI_V8_POLICY_REJECTED};
enum {ORIGINAI_V8_PRACTICE_AID=0,ORIGINAI_V8_PRACTICE_TEACHING=1};
typedef struct {
 uint64_t settlement,organizer,leader;
 uint32_t formed_day,members,opted_out,term_ends,next_election,election_present,election_closes,candidates,election_votes,last_election_day,last_electorate;
 uint64_t last_winner;
 uint32_t last_votes,confidence,policy,policy_ballot_present,proposed_policy,policy_closes,policy_votes,last_policy_day,last_policy_adopted;
 uint64_t adopted_policies,rejected_policies;
 uint32_t present;
} OriginAICouncilV8;
typedef struct {uint64_t voter,candidate;uint32_t yes;} OriginAIVoteV8;
typedef struct {uint64_t id,settlement,actor;uint32_t day,kind,amount;} OriginAICouncilEventV8;
typedef struct {uint64_t counts[10],oldest,newest;uint32_t retained;} OriginAICouncilEventsV8;
typedef struct {uint64_t origin_settlement,learned_from;uint32_t level,evidence_days,transmissions,last_present,last_observed;} OriginAIPracticeV8;
typedef struct {OriginAIPracticeV8 practices[2];} OriginAIPersonCultureV8;
typedef struct {uint64_t participation_days[2],transmitted[2],cross_community_exposures[2];} OriginAICommunityCultureV8;
uint32_t originai_v8_form_council(OriginAIWorldV8*,uint64_t actor,uint64_t settlement);
uint32_t originai_v8_propose_policy(OriginAIWorldV8*,uint64_t actor,uint64_t settlement,uint32_t policy);
uint32_t originai_v8_request_council_exit(OriginAIWorldV8*,uint64_t actor,uint64_t settlement,uint32_t* accepted);
uint32_t originai_v8_council(OriginAIWorldV8*,uint64_t settlement,OriginAICouncilV8*);
uint32_t originai_v8_council_member(OriginAIWorldV8*,uint64_t settlement,uint32_t index,uint64_t* actor);
/* last=0 active vote, last=1 most recent completed vote; no vote insertion API. */
uint32_t originai_v8_election_vote(OriginAIWorldV8*,uint64_t settlement,uint32_t last,uint32_t index,OriginAIVoteV8*);
uint32_t originai_v8_policy_vote(OriginAIWorldV8*,uint64_t settlement,uint32_t last,uint32_t index,OriginAIVoteV8*);
uint32_t originai_v8_council_events(OriginAIWorldV8*,OriginAICouncilEventsV8*);
uint32_t originai_v8_council_event(OriginAIWorldV8*,uint64_t event,OriginAICouncilEventV8*);
uint32_t originai_v8_person_culture(OriginAIWorldV8*,uint64_t actor,OriginAIPersonCultureV8*);
uint32_t originai_v8_community_culture(OriginAIWorldV8*,uint64_t settlement,OriginAICommunityCultureV8*);


/* Reciprocal welcome agreement only: physical elected-leader contact and
 * actual local majority ratification, not a forced treaty or relocation. */
enum {ORIGINAI_V8_TREATY_PENDING=1,ORIGINAI_V8_TREATY_LEADER_REFUSED,ORIGINAI_V8_TREATY_REJECTED,
 ORIGINAI_V8_TREATY_RATIFIED,ORIGINAI_V8_TREATY_EXPIRED,ORIGINAI_V8_TREATY_DISSOLVED};
typedef struct {
 uint64_t id,settlements[2],leaders[2];int32_t contact_x,contact_y;
 uint32_t posted_day,closes_day,status,resolved_present,resolved_day,ratified_present,ratified_day,ends_day,electorate[2],votes[2],active;
} OriginAITreatyV8;
uint32_t originai_v8_treaty_count(OriginAIWorldV8*,uint32_t*);
uint32_t originai_v8_propose_welcome_treaty(OriginAIWorldV8*,uint64_t leader_a,uint64_t leader_b,uint64_t* treaty);
uint32_t originai_v8_treaty(OriginAIWorldV8*,uint64_t treaty,OriginAITreatyV8*);
uint32_t originai_v8_treaty_vote(OriginAIWorldV8*,uint64_t treaty,uint32_t side,uint32_t index,OriginAIVoteV8*);

/* Real bounded survey expeditions consume actor-owned daily supplies and
 * only report physically observed procedural raw-resource stock. Archived data
 * does not guarantee current stock. Research uses actual comparative trials. */
enum {ORIGINAI_V8_EXPEDITION_REFUSED=1,ORIGINAI_V8_EXPEDITION_OUTBOUND,ORIGINAI_V8_EXPEDITION_SURVEYING,
 ORIGINAI_V8_EXPEDITION_RETURNING,ORIGINAI_V8_EXPEDITION_COMPLETED,ORIGINAI_V8_EXPEDITION_ABANDONED,ORIGINAI_V8_EXPEDITION_PARTICIPANT_ENDED};
enum {ORIGINAI_V8_RESEARCH_OPEN=1,ORIGINAI_V8_RESEARCH_VALIDATED,ORIGINAI_V8_RESEARCH_FAILED,ORIGINAI_V8_RESEARCH_CANCELLED,ORIGINAI_V8_RESEARCH_EXPIRED};
typedef struct {uint64_t expedition,observer,settlement,available,capacity;int32_t x,y;uint32_t resource,terrain,day,present;} OriginAIObservationV8;
typedef struct {
 uint64_t id,actor,settlement;int32_t x,y;uint32_t resource,posted_day,route_steps,supply_required,initial_food,initial_water,
 consent,status,arrived_present,arrived_day,ended_present,ended_day,required_survey_days,survey_progress,food_used,water_used,aborted;
 OriginAIObservationV8 observation;
} OriginAIExpeditionV8;
typedef struct {
 uint64_t id,settlement,proposer,observations[2],lead,trial_workers[2],trial_samples[2],validator;
 uint32_t posted_day,status,progress,reserved[6],ended_present,ended_day,last_work_present,last_work_day,trial_present,refusals;
} OriginAIResearchV8;
typedef struct {uint64_t research;uint32_t learned_day,survey_days,present;} OriginAISurveyTechnologyV8;
uint32_t originai_v8_expedition_count(OriginAIWorldV8*,uint32_t*);
uint32_t originai_v8_offer_expedition(OriginAIWorldV8*,uint64_t actor,int32_t x,int32_t y,uint32_t resource,uint64_t* expedition);
uint32_t originai_v8_cancel_expedition(OriginAIWorldV8*,uint64_t actor);
uint32_t originai_v8_expedition(OriginAIWorldV8*,uint64_t expedition,OriginAIExpeditionV8*);
uint32_t originai_v8_archive_count(OriginAIWorldV8*,uint64_t settlement,uint32_t*);
uint32_t originai_v8_archive_observation(OriginAIWorldV8*,uint64_t settlement,uint32_t index,OriginAIObservationV8*);
uint32_t originai_v8_research_count(OriginAIWorldV8*,uint32_t*);
uint32_t originai_v8_propose_survey_research(OriginAIWorldV8*,uint64_t actor,uint64_t settlement,uint64_t first_expedition,uint64_t second_expedition,uint64_t* research);
uint32_t originai_v8_cancel_survey_research(OriginAIWorldV8*,uint64_t actor,uint64_t research);
uint32_t originai_v8_research(OriginAIWorldV8*,uint64_t research,OriginAIResearchV8*);
uint32_t originai_v8_survey_technology(OriginAIWorldV8*,uint64_t settlement,OriginAISurveyTechnologyV8*);

/* Optional strategic science priority, not a forced expedition/research.
 * Clearing stops future agenda proposals; existing expedition ownership remains. */
typedef struct {uint64_t settlement,proposer;int32_t target_x,target_y;uint32_t resource,configured_day,present;} OriginAIScienceAgendaV8;
uint32_t originai_v8_configure_science_agenda(OriginAIWorldV8*,uint64_t actor,uint64_t settlement,int32_t x,int32_t y,uint32_t resource);
uint32_t originai_v8_clear_science_agenda(OriginAIWorldV8*,uint64_t actor,uint64_t settlement);
uint32_t originai_v8_science_agenda(OriginAIWorldV8*,uint64_t settlement,OriginAIScienceAgendaV8*);

/* Optional emergent footpaths; no manual path creation or forced movement.
 * Counts reflect actual traversal; cost excludes dynamic weather penalty.
 * Present=0 for an untracked valid edge, enabled=0 before explicit enable. */
typedef struct {uint64_t traversals;int32_t from_x,from_y,to_x,to_y;uint32_t last_day,wear,present;} OriginAITrailEdgeV8;
typedef struct {uint64_t total_steps,omitted_steps;uint32_t recorded_edges,established_edges,enabled;} OriginAITrailSummaryV8;
uint32_t originai_v8_enable_footpaths(OriginAIWorldV8*);
uint32_t originai_v8_footpath_summary(OriginAIWorldV8*,OriginAITrailSummaryV8*);
uint32_t originai_v8_footpath(OriginAIWorldV8*,int32_t ax,int32_t ay,int32_t bx,int32_t by,OriginAITrailEdgeV8*);
uint32_t originai_v8_footpath_cost(OriginAIWorldV8*,int32_t ax,int32_t ay,int32_t bx,int32_t by,uint32_t* cost);

#ifdef __cplusplus
}
#endif
#endif

