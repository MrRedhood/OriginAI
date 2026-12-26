#ifndef ORIGINAI_V12_H
#define ORIGINAI_V12_H
#include "originai_v4.h"
#ifdef __cplusplus
extern "C" {
#endif
/* Opaque v12 world; exclusive caller ownership, no internal pointers returned.
 * No API sets romantic choices, consent, conception, pregnancy or parentage.
 * Generic statuses 0..8 match v4; migration 9..12 match v4 categories.
 * All pregnancy/relationship events are abstract fictional simulation records. */
typedef struct OriginAIWorldV12 OriginAIWorldV12;
enum { ORIGINAI_V12_OK=0,ORIGINAI_V12_INVALID=1,ORIGINAI_V12_INTERNAL=2,ORIGINAI_V12_BUSY=3,ORIGINAI_V12_CAPACITY=4,
       ORIGINAI_V12_NO_ROUTE=5,ORIGINAI_V12_INSUFFICIENT=6,ORIGINAI_V12_UNRESOLVED_CANON=7,ORIGINAI_V12_BAD_SAVE=8,
       ORIGINAI_V12_NONSPATIAL_HISTORY=9,ORIGINAI_V12_UNSAFE_BOUNDARY=10,ORIGINAI_V12_ALREADY_MODERN=11,ORIGINAI_V12_NOT_CANONICAL=12 };
enum { ORIGINAI_V12_CANONICAL=0,ORIGINAI_V12_SYNTHETIC_REGION=1,ORIGINAI_V12_COMPACT=0,ORIGINAI_V12_JSON=1 };
enum { ORIGINAI_V12_INFANT=1,ORIGINAI_V12_YOUNG_CHILD,ORIGINAI_V12_CHILD,ORIGINAI_V12_ADOLESCENT,ORIGINAI_V12_ADULT,ORIGINAI_V12_ELDER };
enum { ORIGINAI_V12_GESTATIONAL=1,ORIGINAI_V12_DONOR=2,ORIGINAI_V12_ROLE_UNSPECIFIED=3 };
enum { ORIGINAI_V12_GATE_ELIGIBLE=1,ORIGINAI_V12_GATE_NOT_HUMAN,ORIGINAI_V12_GATE_NOT_ADULT,ORIGINAI_V12_GATE_NOT_LIVING,
       ORIGINAI_V12_GATE_CLOSE_KIN,ORIGINAI_V12_GATE_NOT_MUTUAL_LOVE,ORIGINAI_V12_GATE_NOT_SHARED_INTENT,ORIGINAI_V12_GATE_INCOMPATIBLE,
       ORIGINAI_V12_GATE_HEALTH_OR_NEEDS,ORIGINAI_V12_GATE_NOT_COLOCATED,ORIGINAI_V12_GATE_STALE_INTENT,ORIGINAI_V12_GATE_RECENT_COERCION };
enum { ORIGINAI_V12_PREGNANCY_ONGOING=1,ORIGINAI_V12_PREGNANCY_READY=2,ORIGINAI_V12_PREGNANCY_BORN=3,ORIGINAI_V12_PREGNANCY_LOST=4 };
enum { ORIGINAI_V12_EVENT_INTEREST=1,ORIGINAI_V12_EVENT_LOVE,ORIGINAI_V12_EVENT_PARENT_INTENT,ORIGINAI_V12_EVENT_GUARDIAN_ACCEPTED,
       ORIGINAI_V12_EVENT_GUARDIAN_REFUSED,ORIGINAI_V12_EVENT_CARE,ORIGINAI_V12_EVENT_COERCION_REFUSED,ORIGINAI_V12_EVENT_CONCEIVED,
       ORIGINAI_V12_EVENT_PREGNANCY_LOST,ORIGINAI_V12_EVENT_BIRTH,ORIGINAI_V12_EVENT_LIFE_ENDED,ORIGINAI_V12_EVENT_COMMITMENT };
typedef OriginAIPopulationV4 OriginAIPopulationV12;
typedef OriginAIEntityV4 OriginAIEntityV12;
typedef OriginAIChunkV4 OriginAIChunkV12;
typedef OriginAISettlementV4 OriginAISettlementV12;
typedef OriginAIExecutionV4 OriginAIExecutionV12;
typedef struct {
    uint64_t id,parents[2],guardians[2];
    uint32_t age,stage,role,romantic_drive,parenthood_drive,relationship_count,birth_present,birth_day,guardian_count,former_guardian_count;
} OriginAIHumanV12;
typedef struct {
    uint64_t peer;
    uint32_t meetings,attraction,affection,trust,first_contact,last_contact,choice,choice_day,parenthood,parenthood_day,mutual,commitment,commitment_day,mutual_commitment;
} OriginAIRomanceV12;
typedef struct {
    uint64_t id,gestator,donor,child;
    uint32_t present,status,conceived_day,due_day,updated_day,finished_day,risk,nutrition_deficits,intent_days[2],parent_ages[2];
} OriginAIPregnancyV12;
typedef struct {uint64_t id,actor,peer;uint32_t day,kind,amount;} OriginAIFamilyEventV12;
/* Coalesced total counts for all 12 event kinds; latest 256 event IDs retained. */
typedef struct {uint64_t counts[12],oldest_id,newest_id;uint32_t retained;} OriginAIFamilyEventsV12;
typedef struct {uint64_t attempts,failed,pregnancies;} OriginAIConceptionsV12;
typedef struct {OriginAIProgressV4 core;uint32_t births;uint64_t family_events;} OriginAIProgressV12;
typedef struct {
    uint32_t source_version,spatial_version,completed_day,pending_days,entity_records,initialized_positions;
    uint8_t source_hash[64],spatial_hash[64];
} OriginAIUpgradeV12;
uint32_t originai_v12_version(void);
uint32_t originai_v12_create(uint64_t seed,uint32_t mode,uint32_t count,OriginAIWorldV12 **out);
uint32_t originai_v12_close(OriginAIWorldV12 *world);
uint32_t originai_v12_population(OriginAIWorldV12 *world,OriginAIPopulationV12 *out);
uint32_t originai_v12_advance(OriginAIWorldV12 *world,uint32_t days,uint32_t budget,OriginAIProgressV12 *out);
uint32_t originai_v12_entity(OriginAIWorldV12 *world,uint64_t id,OriginAIEntityV12 *out);
uint32_t originai_v12_human(OriginAIWorldV12 *world,uint64_t id,OriginAIHumanV12 *out);
/* Neutral procedural parameters 0..100, not a medical or genetic-health score.
 * founder_lineage_mask records only which canonical founder roots contributed. */
typedef struct {uint64_t appearance_seed;uint32_t physical[8],temperament[5],founder_lineage_mask;} OriginAIHumanGenomeV12;
uint32_t originai_v12_genome(OriginAIWorldV12 *world,uint64_t id,OriginAIHumanGenomeV12 *out);
uint32_t originai_v12_bottleneck_unresolved(OriginAIWorldV12 *world,uint32_t *out);
uint32_t originai_v12_former_guardian(OriginAIWorldV12 *world,uint64_t actor,uint32_t index,uint64_t *out);
uint32_t originai_v12_romance(OriginAIWorldV12 *world,uint64_t id,uint32_t index,OriginAIRomanceV12 *out);
/* Eligibility query only; success is not conception, which requires actual
 * independent NPC interaction and deterministic probabilistic biological checks. */
uint32_t originai_v12_parenthood_gate(OriginAIWorldV12 *world,uint64_t a,uint64_t b,uint32_t *out);
uint32_t originai_v12_offer_guardianship(OriginAIWorldV12 *world,uint64_t adult,uint64_t child,uint32_t *reply);
/* Abusive directive is refused, causes bounded affect, never sets consent. */
uint32_t originai_v12_refuse_coercion(OriginAIWorldV12 *world,uint64_t a,uint64_t b);
uint32_t originai_v12_conceptions(OriginAIWorldV12 *world,OriginAIConceptionsV12 *out);
uint32_t originai_v12_pregnancy(OriginAIWorldV12 *world,uint64_t id,OriginAIPregnancyV12 *out);
uint32_t originai_v12_active_pregnancy(OriginAIWorldV12 *world,uint64_t actor,OriginAIPregnancyV12 *out);
uint32_t originai_v12_family_events(OriginAIWorldV12 *world,OriginAIFamilyEventsV12 *out);
uint32_t originai_v12_family_event(OriginAIWorldV12 *world,uint64_t event_id,OriginAIFamilyEventV12 *out);
uint32_t originai_v12_interest(OriginAIWorldV12 *world,uint32_t enabled,int32_t x,int32_t y,uint32_t detailed,uint32_t local,uint32_t settlement,uint32_t regional);
uint32_t originai_v12_gather(OriginAIWorldV12 *world,uint64_t actor,uint32_t r,uint32_t amount);
uint32_t originai_v12_transfer(OriginAIWorldV12 *world,uint64_t from,uint64_t to,uint32_t r,uint32_t amount);
uint32_t originai_v12_deposit(OriginAIWorldV12 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount);
uint32_t originai_v12_withdraw(OriginAIWorldV12 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount);
uint32_t originai_v12_build(OriginAIWorldV12 *world,uint64_t actor,uint64_t settlement,uint32_t kind);
uint32_t originai_v12_cancel_build(OriginAIWorldV12 *world,uint64_t actor,uint64_t settlement);
uint32_t originai_v12_spawn_synthetic(OriginAIWorldV12 *world,uint32_t kind,uint32_t detail,uint32_t age,int32_t x,int32_t y,uint64_t *out);
uint32_t originai_v12_retire_synthetic(OriginAIWorldV12 *world,uint64_t id);
uint32_t originai_v12_establish(OriginAIWorldV12 *world,uint64_t actor,const uint8_t *name,uint32_t len,uint64_t *out);
uint32_t originai_v12_invite(OriginAIWorldV12 *world,uint64_t settlement,uint64_t actor,uint32_t *accepted);
uint32_t originai_v12_leave(OriginAIWorldV12 *world,uint64_t actor);
uint32_t originai_v12_offer_travel(OriginAIWorldV12 *world,uint64_t actor,int32_t x,int32_t y,uint32_t *reply);
uint32_t originai_v12_offer_migration(OriginAIWorldV12 *world,uint64_t actor,uint64_t destination,uint32_t *reply);
uint32_t originai_v12_post_supply(OriginAIWorldV12 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount,uint32_t priority,uint64_t *out);
uint32_t originai_v12_cancel_supply(OriginAIWorldV12 *world,uint64_t actor,uint64_t task);
uint32_t originai_v12_abandon_task(OriginAIWorldV12 *world,uint64_t actor);
uint32_t originai_v12_chunk(OriginAIWorldV12 *world,int32_t x,int32_t y,OriginAIChunkV12 *out);
uint32_t originai_v12_settlement(OriginAIWorldV12 *world,uint64_t id,OriginAISettlementV12 *out);
uint32_t originai_v12_execution(OriginAIWorldV12 *world,OriginAIExecutionV12 *out);
uint32_t originai_v12_set_workers(OriginAIWorldV12 *world,uint32_t count); /* only1 */
uint32_t originai_v12_clear_caches(OriginAIWorldV12 *world);
uint32_t originai_v12_hash(OriginAIWorldV12 *world,uint8_t out[64]);
/* Compact format=0, plain=1. NULL buffer+capacity0 queries required size.
 * Too-small buffer unchanged, required size written. Explicit migration only. */
uint32_t originai_v12_save(OriginAIWorldV12 *world,uint32_t format,uint8_t *buffer,uint32_t capacity,uint32_t *out_len);
uint32_t originai_v12_load(const uint8_t *bytes,uint32_t len,OriginAIWorldV12 **out);
uint32_t originai_v12_migrate(const uint8_t *bytes,uint32_t len,OriginAIWorldV12 **out,OriginAIUpgradeV12 *receipt);
/* v6 indexed goods and recipes. IDs are zero-based and stable in this ABI.
 * No direct inventory mutation, forced labor or instant construction operation. */
#define ORIGINAI_V12_GOODS_COUNT 15u
enum {ORIGINAI_V12_HAND_TOOL=0,ORIGINAI_V12_SPLIT_TIMBER,ORIGINAI_V12_WOOD_OFFCUT,ORIGINAI_V12_DRESSED_STONE,
 ORIGINAI_V12_STONE_RUBBLE,ORIGINAI_V12_CORDAGE,ORIGINAI_V12_FIBER_RESIDUE,ORIGINAI_V12_TOOL_SCRAP,ORIGINAI_V12_FUEL,
 ORIGINAI_V12_AGGREGATE,ORIGINAI_V12_ORGANIC_WASTE,ORIGINAI_V12_COMPOST,ORIGINAI_V12_CROP_SEED,ORIGINAI_V12_POTABLE_WATER,ORIGINAI_V12_ASH};
enum {ORIGINAI_V12_RECIPE_TOOL=0,ORIGINAI_V12_RECIPE_SPLIT_TIMBER,ORIGINAI_V12_RECIPE_DRESS_STONE,ORIGINAI_V12_RECIPE_TWIST_FIBER,
 ORIGINAI_V12_RECIPE_RECOVER_FUEL,ORIGINAI_V12_RECIPE_RECOVER_AGGREGATE,ORIGINAI_V12_RECIPE_COMPOST,ORIGINAI_V12_RECIPE_RECOVER_TOOL_PARTS,
 ORIGINAI_V12_RECIPE_REPAIR_SHELTER,ORIGINAI_V12_RECIPE_REPAIR_STORAGE,ORIGINAI_V12_RECIPE_DEMOLISH_SHELTER,ORIGINAI_V12_RECIPE_DEMOLISH_STORAGE,
 ORIGINAI_V12_RECIPE_SELECT_SEED,ORIGINAI_V12_RECIPE_PLANT_CROP,ORIGINAI_V12_RECIPE_HARVEST_CROP,ORIGINAI_V12_RECIPE_TREAT_WATER,ORIGINAI_V12_RECIPE_HEAT_CAMP};
enum {ORIGINAI_V12_PROCESS_OPEN=1,ORIGINAI_V12_PROCESS_COMPLETE=2,ORIGINAI_V12_PROCESS_CANCELLED=3};
typedef struct {uint32_t raw[6],input[15],output[15],labor,skill,needs_tool,special;} OriginAIRecipeV12;
typedef struct {uint64_t id,settlement,worker;
 uint32_t recipe,state,priority,posted_day,progress,required,lease_until,refusals,releases,result_units,raw[6],goods[15];} OriginAIProcessingV12;
typedef struct {uint32_t amounts[15],tool_uses,food_exposure;uint64_t spoiled;} OriginAIGoodsV12;
typedef struct {uint64_t raw_processed[6],raw_spoiled[6],created[15],used[15],structural_inputs[6],structural_salvage[6],structural_discard[6],
 sown_seeds,failed_crops,cultivated_food,irrigation_water,potable_consumed;} OriginAIEconomyTotalsV12;
typedef struct {uint32_t present,durability,built_day,last_inspection,repairs,material[6];} OriginAIConditionV12;
typedef struct {uint32_t present,planted_day,last_growth_day,growth,moisture,health,fertility,irrigated,dry_days,ripe,yield_units;} OriginAICropV12;
typedef struct {uint32_t last_heat_day,heat_jobs,treatment_jobs;} OriginAIUtilityV12;
uint32_t originai_v12_recipe(OriginAIWorldV12*,uint32_t,OriginAIRecipeV12*);
uint32_t originai_v12_processing_count(OriginAIWorldV12*,uint32_t*);
uint32_t originai_v12_offer_processing(OriginAIWorldV12*,uint64_t actor,uint64_t settlement,uint32_t recipe,uint32_t priority,uint64_t* job);
uint32_t originai_v12_cancel_processing(OriginAIWorldV12*,uint64_t actor,uint64_t job);
uint32_t originai_v12_processing(OriginAIWorldV12*,uint64_t job,OriginAIProcessingV12*);
uint32_t originai_v12_goods(OriginAIWorldV12*,uint64_t settlement,OriginAIGoodsV12*);
uint32_t originai_v12_personal_goods(OriginAIWorldV12*,uint64_t actor,OriginAIGoodsV12*);
uint32_t originai_v12_withdraw_good(OriginAIWorldV12*,uint64_t actor,uint64_t settlement,uint32_t good,uint32_t amount);
uint32_t originai_v12_deposit_good(OriginAIWorldV12*,uint64_t actor,uint64_t settlement,uint32_t good,uint32_t amount);
uint32_t originai_v12_transfer_good(OriginAIWorldV12*,uint64_t from,uint64_t to,uint32_t good,uint32_t amount);
uint32_t originai_v12_economy_totals(OriginAIWorldV12*,OriginAIEconomyTotalsV12*);
uint32_t originai_v12_condition(OriginAIWorldV12*,uint64_t settlement,uint32_t kind,OriginAIConditionV12*);
uint32_t originai_v12_crop(OriginAIWorldV12*,uint64_t settlement,OriginAICropV12*);
uint32_t originai_v12_utilities(OriginAIWorldV12*,uint64_t settlement,OriginAIUtilityV12*);


/* Optional additive reciprocal barter. Receiver consent occurs only during
 * its autonomous daily step, never through a force-accept setter. */
enum {ORIGINAI_V12_BARTER_RAW=0,ORIGINAI_V12_BARTER_GOOD=1};
enum {ORIGINAI_V12_BARTER_PENDING=1,ORIGINAI_V12_BARTER_ACCEPTED,ORIGINAI_V12_BARTER_MAKER_REFUSED,
 ORIGINAI_V12_BARTER_RECEIVER_REFUSED,ORIGINAI_V12_BARTER_UNAVAILABLE,ORIGINAI_V12_BARTER_CANCELLED,
 ORIGINAI_V12_BARTER_EXPIRED,ORIGINAI_V12_BARTER_SEPARATED,ORIGINAI_V12_BARTER_PARTICIPANT_ENDED};
typedef struct {uint32_t kind,asset,amount;} OriginAIBarterLegV12;
typedef struct {uint64_t id,maker,receiver;OriginAIBarterLegV12 offered,requested;uint32_t posted_day,expires_day,resolved,resolved_day,status;} OriginAIBarterV12;
uint32_t originai_v12_barter_count(OriginAIWorldV12*,uint32_t*);
uint32_t originai_v12_offer_barter(OriginAIWorldV12*,uint64_t maker,uint64_t receiver,uint32_t offered_kind,uint32_t offered_asset,uint32_t offered_amount,uint32_t requested_kind,uint32_t requested_asset,uint32_t requested_amount,uint64_t* offer);
uint32_t originai_v12_cancel_barter(OriginAIWorldV12*,uint64_t maker,uint64_t offer);
uint32_t originai_v12_barter(OriginAIWorldV12*,uint64_t offer,OriginAIBarterV12*);


/* Community institutions, actual ballots and learned shared practice.
 * No C call elects a leader, casts a vote, assigns a belief or forces participation. */
enum {ORIGINAI_V12_POLICY_BALANCED=0,ORIGINAI_V12_POLICY_FOOD_RESERVE,ORIGINAI_V12_POLICY_WATER_RESERVE};
enum {ORIGINAI_V12_COUNCIL_FORMED=0,ORIGINAI_V12_COUNCIL_JOINED,ORIGINAI_V12_COUNCIL_DEPARTED,ORIGINAI_V12_ELECTION_OPENED,
 ORIGINAI_V12_ELECTED,ORIGINAI_V12_ELECTION_FAILED,ORIGINAI_V12_LEADER_ENDED,ORIGINAI_V12_POLICY_PROPOSED,ORIGINAI_V12_POLICY_ADOPTED,ORIGINAI_V12_POLICY_REJECTED};
enum {ORIGINAI_V12_PRACTICE_AID=0,ORIGINAI_V12_PRACTICE_TEACHING=1};
typedef struct {
 uint64_t settlement,organizer,leader;
 uint32_t formed_day,members,opted_out,term_ends,next_election,election_present,election_closes,candidates,election_votes,last_election_day,last_electorate;
 uint64_t last_winner;
 uint32_t last_votes,confidence,policy,policy_ballot_present,proposed_policy,policy_closes,policy_votes,last_policy_day,last_policy_adopted;
 uint64_t adopted_policies,rejected_policies;
 uint32_t present;
} OriginAICouncilV12;
typedef struct {uint64_t voter,candidate;uint32_t yes;} OriginAIVoteV12;
typedef struct {uint64_t id,settlement,actor;uint32_t day,kind,amount;} OriginAICouncilEventV12;
typedef struct {uint64_t counts[10],oldest,newest;uint32_t retained;} OriginAICouncilEventsV12;
typedef struct {uint64_t origin_settlement,learned_from;uint32_t level,evidence_days,transmissions,last_present,last_observed;} OriginAIPracticeV12;
typedef struct {OriginAIPracticeV12 practices[2];} OriginAIPersonCultureV12;
typedef struct {uint64_t participation_days[2],transmitted[2],cross_community_exposures[2];} OriginAICommunityCultureV12;
uint32_t originai_v12_form_council(OriginAIWorldV12*,uint64_t actor,uint64_t settlement);
uint32_t originai_v12_propose_policy(OriginAIWorldV12*,uint64_t actor,uint64_t settlement,uint32_t policy);
uint32_t originai_v12_request_council_exit(OriginAIWorldV12*,uint64_t actor,uint64_t settlement,uint32_t* accepted);
uint32_t originai_v12_council(OriginAIWorldV12*,uint64_t settlement,OriginAICouncilV12*);
uint32_t originai_v12_council_member(OriginAIWorldV12*,uint64_t settlement,uint32_t index,uint64_t* actor);
/* last=0 active vote, last=1 most recent completed vote; no vote insertion API. */
uint32_t originai_v12_election_vote(OriginAIWorldV12*,uint64_t settlement,uint32_t last,uint32_t index,OriginAIVoteV12*);
uint32_t originai_v12_policy_vote(OriginAIWorldV12*,uint64_t settlement,uint32_t last,uint32_t index,OriginAIVoteV12*);
uint32_t originai_v12_council_events(OriginAIWorldV12*,OriginAICouncilEventsV12*);
uint32_t originai_v12_council_event(OriginAIWorldV12*,uint64_t event,OriginAICouncilEventV12*);
uint32_t originai_v12_person_culture(OriginAIWorldV12*,uint64_t actor,OriginAIPersonCultureV12*);
uint32_t originai_v12_community_culture(OriginAIWorldV12*,uint64_t settlement,OriginAICommunityCultureV12*);


/* Reciprocal welcome agreement only: physical elected-leader contact and
 * actual local majority ratification, not a forced treaty or relocation. */
enum {ORIGINAI_V12_TREATY_PENDING=1,ORIGINAI_V12_TREATY_LEADER_REFUSED,ORIGINAI_V12_TREATY_REJECTED,
 ORIGINAI_V12_TREATY_RATIFIED,ORIGINAI_V12_TREATY_EXPIRED,ORIGINAI_V12_TREATY_DISSOLVED};
typedef struct {
 uint64_t id,settlements[2],leaders[2];int32_t contact_x,contact_y;
 uint32_t posted_day,closes_day,status,resolved_present,resolved_day,ratified_present,ratified_day,ends_day,electorate[2],votes[2],active;
} OriginAITreatyV12;
uint32_t originai_v12_treaty_count(OriginAIWorldV12*,uint32_t*);
uint32_t originai_v12_propose_welcome_treaty(OriginAIWorldV12*,uint64_t leader_a,uint64_t leader_b,uint64_t* treaty);
uint32_t originai_v12_treaty(OriginAIWorldV12*,uint64_t treaty,OriginAITreatyV12*);
uint32_t originai_v12_treaty_vote(OriginAIWorldV12*,uint64_t treaty,uint32_t side,uint32_t index,OriginAIVoteV12*);

/* Real bounded survey expeditions consume actor-owned daily supplies and
 * only report physically observed procedural raw-resource stock. Archived data
 * does not guarantee current stock. Research uses actual comparative trials. */
enum {ORIGINAI_V12_EXPEDITION_REFUSED=1,ORIGINAI_V12_EXPEDITION_OUTBOUND,ORIGINAI_V12_EXPEDITION_SURVEYING,
 ORIGINAI_V12_EXPEDITION_RETURNING,ORIGINAI_V12_EXPEDITION_COMPLETED,ORIGINAI_V12_EXPEDITION_ABANDONED,ORIGINAI_V12_EXPEDITION_PARTICIPANT_ENDED};
enum {ORIGINAI_V12_RESEARCH_OPEN=1,ORIGINAI_V12_RESEARCH_VALIDATED,ORIGINAI_V12_RESEARCH_FAILED,ORIGINAI_V12_RESEARCH_CANCELLED,ORIGINAI_V12_RESEARCH_EXPIRED};
typedef struct {uint64_t expedition,observer,settlement,available,capacity;int32_t x,y;uint32_t resource,terrain,day,present;} OriginAIObservationV12;
typedef struct {
 uint64_t id,actor,settlement;int32_t x,y;uint32_t resource,posted_day,route_steps,supply_required,initial_food,initial_water,
 consent,status,arrived_present,arrived_day,ended_present,ended_day,required_survey_days,survey_progress,food_used,water_used,aborted;
 OriginAIObservationV12 observation;
} OriginAIExpeditionV12;
typedef struct {
 uint64_t id,settlement,proposer,observations[2],lead,trial_workers[2],trial_samples[2],validator;
 uint32_t posted_day,status,progress,reserved[6],ended_present,ended_day,last_work_present,last_work_day,trial_present,refusals;
} OriginAIResearchV12;
typedef struct {uint64_t research;uint32_t learned_day,survey_days,present;} OriginAISurveyTechnologyV12;
uint32_t originai_v12_expedition_count(OriginAIWorldV12*,uint32_t*);
uint32_t originai_v12_offer_expedition(OriginAIWorldV12*,uint64_t actor,int32_t x,int32_t y,uint32_t resource,uint64_t* expedition);
uint32_t originai_v12_cancel_expedition(OriginAIWorldV12*,uint64_t actor);
uint32_t originai_v12_expedition(OriginAIWorldV12*,uint64_t expedition,OriginAIExpeditionV12*);
uint32_t originai_v12_archive_count(OriginAIWorldV12*,uint64_t settlement,uint32_t*);
uint32_t originai_v12_archive_observation(OriginAIWorldV12*,uint64_t settlement,uint32_t index,OriginAIObservationV12*);
uint32_t originai_v12_research_count(OriginAIWorldV12*,uint32_t*);
uint32_t originai_v12_propose_survey_research(OriginAIWorldV12*,uint64_t actor,uint64_t settlement,uint64_t first_expedition,uint64_t second_expedition,uint64_t* research);
uint32_t originai_v12_cancel_survey_research(OriginAIWorldV12*,uint64_t actor,uint64_t research);
uint32_t originai_v12_research(OriginAIWorldV12*,uint64_t research,OriginAIResearchV12*);
uint32_t originai_v12_survey_technology(OriginAIWorldV12*,uint64_t settlement,OriginAISurveyTechnologyV12*);

/* Optional strategic science priority, not a forced expedition/research.
 * Clearing stops future agenda proposals; existing expedition ownership remains. */
typedef struct {uint64_t settlement,proposer;int32_t target_x,target_y;uint32_t resource,configured_day,present;} OriginAIScienceAgendaV12;
uint32_t originai_v12_configure_science_agenda(OriginAIWorldV12*,uint64_t actor,uint64_t settlement,int32_t x,int32_t y,uint32_t resource);
uint32_t originai_v12_clear_science_agenda(OriginAIWorldV12*,uint64_t actor,uint64_t settlement);
uint32_t originai_v12_science_agenda(OriginAIWorldV12*,uint64_t settlement,OriginAIScienceAgendaV12*);

/* Optional emergent footpaths; no manual path creation or forced movement.
 * Counts reflect actual traversal; cost excludes dynamic weather penalty.
 * Present=0 for an untracked valid edge, enabled=0 before explicit enable. */
typedef struct {uint64_t traversals;int32_t from_x,from_y,to_x,to_y;uint32_t last_day,wear,present;} OriginAITrailEdgeV12;
typedef struct {uint64_t total_steps,omitted_steps;uint32_t recorded_edges,established_edges,enabled;} OriginAITrailSummaryV12;
uint32_t originai_v12_enable_footpaths(OriginAIWorldV12*);
uint32_t originai_v12_footpath_summary(OriginAIWorldV12*,OriginAITrailSummaryV12*);
uint32_t originai_v12_footpath(OriginAIWorldV12*,int32_t ax,int32_t ay,int32_t bx,int32_t by,OriginAITrailEdgeV12*);
uint32_t originai_v12_footpath_cost(OriginAIWorldV12*,int32_t ax,int32_t ay,int32_t bx,int32_t by,uint32_t* cost);

/* Biome support proxies 0..1000, not actual species populations. Effective
 * carrying capacity applies to new regeneration: physical stock may exceed it.
 * Ecology query is an engine projection, not automatic NPC knowledge. */
typedef struct {int32_t x,y;uint32_t day,known,vegetation,wildlife_support;uint64_t effective_capacity[6],available[6],harvested_since[6],damage[2],recovery[2];} OriginAIEcologyV12;
/* Fictional human game sickness only; no real pathogen or medical model. */
enum {ORIGINAI_V12_SUSCEPTIBLE=1,ORIGINAI_V12_EXPOSED,ORIGINAI_V12_INFECTIOUS,ORIGINAI_V12_RECOVERED};
enum {ORIGINAI_V12_EXPOSURE_NONE=0,ORIGINAI_V12_EXPOSURE_ENVIRONMENT,ORIGINAI_V12_EXPOSURE_LOCAL_CONTACT};
enum {ORIGINAI_V12_EVENT_ENV_EXPOSED=0,ORIGINAI_V12_EVENT_CONTACT_EXPOSED,ORIGINAI_V12_EVENT_INFECTIOUS,ORIGINAI_V12_EVENT_RECOVERED,
 ORIGINAI_V12_EVENT_IMMUNITY_ENDED,ORIGINAI_V12_EVENT_TREATED,ORIGINAI_V12_EVENT_EXPOSED_ENDED,ORIGINAI_V12_EVENT_INFECTIOUS_ENDED,ORIGINAI_V12_EVENT_RECOVERED_ENDED};
typedef struct {uint64_t actor,source_actor;int32_t exposed_x,exposed_y;uint32_t stage,case_present,source,exposed_day,infectious_present,infectious_day,recovered_present,recovered_day,immune_until,treated_days;} OriginAIDiseaseV12;
typedef struct {uint32_t stages[4];} OriginAIDiseasePopulationV12; /* S,E,I,R actual living humans */
typedef struct {uint64_t counts[9],oldest,newest;uint32_t retained;} OriginAIDiseaseEventsV12;
typedef struct {uint64_t id,actor,peer;uint32_t day,kind;} OriginAIDiseaseEventV12;
enum {ORIGINAI_V12_SANITATION_OPEN=1,ORIGINAI_V12_SANITATION_COMPLETED,ORIGINAI_V12_SANITATION_CANCELLED,ORIGINAI_V12_SANITATION_EXPIRED};
typedef struct {uint64_t id,settlement,proposer,worker;uint32_t posted_day,status,ended_present,ended_day,refusals;} OriginAISanitationV12;
typedef struct {uint64_t spent_total;uint32_t active,next_day_active,reserved;} OriginAISanitationServiceV12;
uint32_t originai_v12_ecology_cells(OriginAIWorldV12*,uint32_t*);
uint32_t originai_v12_ecology(OriginAIWorldV12*,int32_t chunk_x,int32_t chunk_y,OriginAIEcologyV12*);
uint32_t originai_v12_disease(OriginAIWorldV12*,uint64_t actor,OriginAIDiseaseV12*);
uint32_t originai_v12_disease_population(OriginAIWorldV12*,OriginAIDiseasePopulationV12*);
uint32_t originai_v12_disease_events(OriginAIWorldV12*,OriginAIDiseaseEventsV12*);
uint32_t originai_v12_disease_event(OriginAIWorldV12*,uint64_t event,OriginAIDiseaseEventV12*);
uint32_t originai_v12_sanitation_count(OriginAIWorldV12*,uint32_t*);
uint32_t originai_v12_offer_sanitation(OriginAIWorldV12*,uint64_t actor,uint64_t settlement,uint64_t* job);
uint32_t originai_v12_cancel_sanitation(OriginAIWorldV12*,uint64_t actor,uint64_t job);
uint32_t originai_v12_sanitation(OriginAIWorldV12*,uint64_t job,OriginAISanitationV12*);
uint32_t originai_v12_sanitation_service(OriginAIWorldV12*,uint64_t settlement,OriginAISanitationServiceV12*);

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
} OriginAICheckpointSlotV12;
typedef struct {
    OriginAICheckpointSlotV12 slots[2],selected;
    uint64_t prior_generation;
    uint32_t selected_present,selected_slot,invalid_peer,durability_uncertain;
} OriginAICheckpointReportV12;
uint32_t originai_v12_checkpoint_save(OriginAIWorldV12*,const uint8_t*,uint32_t,OriginAICheckpointReportV12*);
uint32_t originai_v12_checkpoint_load(const uint8_t*,uint32_t,OriginAIWorldV12**,OriginAICheckpointReportV12*);
uint32_t originai_v12_checkpoint_inspect(const uint8_t*,uint32_t,OriginAICheckpointReportV12*);

/* Cargo is a voluntary actor-owned nonperishable gift, not trade or forced labor.
 * Resource must be Wood, Stone or Fiber; 1..20 units. Driver's inventory
 * becomes reserved until physically accepted at the destination or restored.
 * Successful offer may still produce CarrierRefused, inspect job to determine.
 */
#define ORIGINAI_V12_CARGO_CARRIER_REFUSED 1u
#define ORIGINAI_V12_CARGO_OUTBOUND 2u
#define ORIGINAI_V12_CARGO_DELIVERED 3u
#define ORIGINAI_V12_CARGO_RECEIVER_REFUSED 4u
#define ORIGINAI_V12_CARGO_DESTINATION_FULL 5u
#define ORIGINAI_V12_CARGO_ABANDONED 6u
#define ORIGINAI_V12_CARGO_PARTICIPANT_ENDED 7u
typedef struct{
    uint64_t id,actor,receiver,source,destination;
    uint32_t resource,amount,posted_day,route_steps,consent,status,ended_present,ended_day;
    int32_t end_x,end_y;
    uint32_t receiver_present;
} OriginAICargoV12;
typedef struct{uint64_t delivered[6];} OriginAICargoTotalsV12;
uint32_t originai_v12_offer_cargo(OriginAIWorldV12*,uint64_t,uint64_t,uint32_t,uint32_t,uint64_t*);
uint32_t originai_v12_cancel_cargo(OriginAIWorldV12*,uint64_t);
uint32_t originai_v12_cargo_count(OriginAIWorldV12*,uint32_t*);
uint32_t originai_v12_cargo(OriginAIWorldV12*,uint64_t,OriginAICargoV12*);
uint32_t originai_v12_cargo_totals(OriginAIWorldV12*,OriginAICargoTotalsV12*);

/* Optional autonomous gifts. Disabled by default; disabling prevents new
 * observed-contact based offers but does not cancel already active deliveries.
 * Contact is a bounded remembered actual encounter, not a current remote lookup.
 * No direct API can inject contact or set an actor's consent.
 */
typedef struct{uint32_t enabled,remembered_contacts;} OriginAICargoAutonomyV12;
typedef struct{uint64_t peer,settlement;uint32_t observed_day,present;} OriginAICargoContactV12;
typedef struct{uint32_t autonomous,contact_present,contact_day;} OriginAICargoProvenanceV12;
uint32_t originai_v12_set_cargo_autonomy(OriginAIWorldV12*,uint32_t);
uint32_t originai_v12_cargo_autonomy(OriginAIWorldV12*,OriginAICargoAutonomyV12*);
uint32_t originai_v12_cargo_contact(OriginAIWorldV12*,uint64_t,OriginAICargoContactV12*);
uint32_t originai_v12_cargo_provenance(OriginAIWorldV12*,uint64_t,OriginAICargoProvenanceV12*);

/* Explicit synthetic evidence reserve; default and canonical strictly 100k.
 * Initial and simultaneous living cap remain 100k. Caller chooses a lifetime
 * record limit 100001..110000 once before simulated time starts. No device
 * RAM/serialization guarantee; Capacity remains an explicit possible result.
 */
#define ORIGINAI_V12_MAX_SYNTHETIC_RECORDS 110000u
typedef struct{uint32_t total_records,living,ready_births,initial_limit,living_limit,lifetime_limit,opted_in;} OriginAIRecordCapacityV12;
uint32_t originai_v12_create_reserved(uint64_t seed,uint32_t count,uint32_t record_limit,OriginAIWorldV12**);
uint32_t originai_v12_configure_record_limit(OriginAIWorldV12*,uint32_t);
uint32_t originai_v12_record_capacity(OriginAIWorldV12*,OriginAIRecordCapacityV12*);

/* Spatial-11 state, compact OAI12D dictionary wire. Optional autonomous
 * founding/local join disabled by default; actual vacancy lifecycle always
 * tracked in spatial11. No automatic enrollment, new people or removed stock.
 * Dates with present==0 are unknown/absent (not necessarily day0). Abandoned
 * means at least 30 observed days with no members, not destruction. */
#define ORIGINAI_V12_SETTLEMENT_OCCUPIED 1u
#define ORIGINAI_V12_SETTLEMENT_VACANT 2u
#define ORIGINAI_V12_SETTLEMENT_ABANDONED 3u
typedef struct{
    uint64_t settlement;
    uint32_t residents,status,founded_present,founded_day,autonomous_founder,empty_present,empty_since,
      abandoned_present,abandoned_since,last_abandoned_present,last_abandoned_day,last_reoccupied_present,last_reoccupied_day,abandonments,reoccupations;
} OriginAISettlementLifecycleV12;
typedef struct{uint32_t occupied,vacant,abandoned;} OriginAISettlementLifecycleCountsV12;
uint32_t originai_v12_set_settlement_autonomy(OriginAIWorldV12*,uint32_t);
uint32_t originai_v12_settlement_autonomy(OriginAIWorldV12*,uint32_t*);
uint32_t originai_v12_settlement_lifecycle(OriginAIWorldV12*,uint64_t,OriginAISettlementLifecycleV12*);
uint32_t originai_v12_settlement_lifecycle_counts(OriginAIWorldV12*,OriginAISettlementLifecycleCountsV12*);

/* Local storm inundation game proxy, not water depth or engineering.
 * 0 none; 1 mild; 2 substantial; 3 severe. An absent record for a known
 * settlement returns present=0 and zero totals (no fabricated history). */
typedef struct {
    uint64_t settlement,food_spoiled_total,crop_health_lost_total,structure_wear_total;
    uint32_t present,last_day,last_severity,affected_days,failed_crops_total;
    uint32_t last_food_spoiled,last_crop_health_lost,last_crop_failed,last_structure_wear;
} OriginAIInundationV12;
uint32_t originai_v12_inundation_at(OriginAIWorldV12 *world,int32_t x,int32_t y,uint32_t day,uint32_t *out);
uint32_t originai_v12_inundation_record(OriginAIWorldV12 *world,uint64_t settlement,OriginAIInundationV12 *out);
uint32_t originai_v12_inundation_record_count(OriginAIWorldV12 *world,uint32_t *out);

#ifdef __cplusplus
}
#endif
#endif

