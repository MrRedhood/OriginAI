#ifndef ORIGINAI_V9_H
#define ORIGINAI_V9_H
#include "originai_v4.h"
#ifdef __cplusplus
extern "C" {
#endif
/* Opaque v9 world; exclusive caller ownership, no internal pointers returned.
 * No API sets romantic choices, consent, conception, pregnancy or parentage.
 * Generic statuses 0..8 match v4; migration 9..12 match v4 categories.
 * All pregnancy/relationship events are abstract fictional simulation records. */
typedef struct OriginAIWorldV9 OriginAIWorldV9;
enum { ORIGINAI_V9_OK=0,ORIGINAI_V9_INVALID=1,ORIGINAI_V9_INTERNAL=2,ORIGINAI_V9_BUSY=3,ORIGINAI_V9_CAPACITY=4,
       ORIGINAI_V9_NO_ROUTE=5,ORIGINAI_V9_INSUFFICIENT=6,ORIGINAI_V9_UNRESOLVED_CANON=7,ORIGINAI_V9_BAD_SAVE=8,
       ORIGINAI_V9_NONSPATIAL_HISTORY=9,ORIGINAI_V9_UNSAFE_BOUNDARY=10,ORIGINAI_V9_ALREADY_MODERN=11,ORIGINAI_V9_NOT_CANONICAL=12 };
enum { ORIGINAI_V9_CANONICAL=0,ORIGINAI_V9_SYNTHETIC_REGION=1,ORIGINAI_V9_COMPACT=0,ORIGINAI_V9_JSON=1 };
enum { ORIGINAI_V9_INFANT=1,ORIGINAI_V9_YOUNG_CHILD,ORIGINAI_V9_CHILD,ORIGINAI_V9_ADOLESCENT,ORIGINAI_V9_ADULT,ORIGINAI_V9_ELDER };
enum { ORIGINAI_V9_GESTATIONAL=1,ORIGINAI_V9_DONOR=2,ORIGINAI_V9_ROLE_UNSPECIFIED=3 };
enum { ORIGINAI_V9_GATE_ELIGIBLE=1,ORIGINAI_V9_GATE_NOT_HUMAN,ORIGINAI_V9_GATE_NOT_ADULT,ORIGINAI_V9_GATE_NOT_LIVING,
       ORIGINAI_V9_GATE_CLOSE_KIN,ORIGINAI_V9_GATE_NOT_MUTUAL_LOVE,ORIGINAI_V9_GATE_NOT_SHARED_INTENT,ORIGINAI_V9_GATE_INCOMPATIBLE,
       ORIGINAI_V9_GATE_HEALTH_OR_NEEDS,ORIGINAI_V9_GATE_NOT_COLOCATED,ORIGINAI_V9_GATE_STALE_INTENT,ORIGINAI_V9_GATE_RECENT_COERCION };
enum { ORIGINAI_V9_PREGNANCY_ONGOING=1,ORIGINAI_V9_PREGNANCY_READY=2,ORIGINAI_V9_PREGNANCY_BORN=3,ORIGINAI_V9_PREGNANCY_LOST=4 };
enum { ORIGINAI_V9_EVENT_INTEREST=1,ORIGINAI_V9_EVENT_LOVE,ORIGINAI_V9_EVENT_PARENT_INTENT,ORIGINAI_V9_EVENT_GUARDIAN_ACCEPTED,
       ORIGINAI_V9_EVENT_GUARDIAN_REFUSED,ORIGINAI_V9_EVENT_CARE,ORIGINAI_V9_EVENT_COERCION_REFUSED,ORIGINAI_V9_EVENT_CONCEIVED,
       ORIGINAI_V9_EVENT_PREGNANCY_LOST,ORIGINAI_V9_EVENT_BIRTH,ORIGINAI_V9_EVENT_LIFE_ENDED,ORIGINAI_V9_EVENT_COMMITMENT };
typedef OriginAIPopulationV4 OriginAIPopulationV9;
typedef OriginAIEntityV4 OriginAIEntityV9;
typedef OriginAIChunkV4 OriginAIChunkV9;
typedef OriginAISettlementV4 OriginAISettlementV9;
typedef OriginAIExecutionV4 OriginAIExecutionV9;
typedef struct {
    uint64_t id,parents[2],guardians[2];
    uint32_t age,stage,role,romantic_drive,parenthood_drive,relationship_count,birth_present,birth_day,guardian_count,former_guardian_count;
} OriginAIHumanV9;
typedef struct {
    uint64_t peer;
    uint32_t meetings,attraction,affection,trust,first_contact,last_contact,choice,choice_day,parenthood,parenthood_day,mutual,commitment,commitment_day,mutual_commitment;
} OriginAIRomanceV9;
typedef struct {
    uint64_t id,gestator,donor,child;
    uint32_t present,status,conceived_day,due_day,updated_day,finished_day,risk,nutrition_deficits,intent_days[2],parent_ages[2];
} OriginAIPregnancyV9;
typedef struct {uint64_t id,actor,peer;uint32_t day,kind,amount;} OriginAIFamilyEventV9;
/* Coalesced total counts for all 12 event kinds; latest 256 event IDs retained. */
typedef struct {uint64_t counts[12],oldest_id,newest_id;uint32_t retained;} OriginAIFamilyEventsV9;
typedef struct {uint64_t attempts,failed,pregnancies;} OriginAIConceptionsV9;
typedef struct {OriginAIProgressV4 core;uint32_t births;uint64_t family_events;} OriginAIProgressV9;
typedef struct {
    uint32_t source_version,spatial_version,completed_day,pending_days,entity_records,initialized_positions;
    uint8_t source_hash[64],spatial_hash[64];
} OriginAIUpgradeV9;
uint32_t originai_v9_version(void);
uint32_t originai_v9_create(uint64_t seed,uint32_t mode,uint32_t count,OriginAIWorldV9 **out);
uint32_t originai_v9_close(OriginAIWorldV9 *world);
uint32_t originai_v9_population(OriginAIWorldV9 *world,OriginAIPopulationV9 *out);
uint32_t originai_v9_advance(OriginAIWorldV9 *world,uint32_t days,uint32_t budget,OriginAIProgressV9 *out);
uint32_t originai_v9_entity(OriginAIWorldV9 *world,uint64_t id,OriginAIEntityV9 *out);
uint32_t originai_v9_human(OriginAIWorldV9 *world,uint64_t id,OriginAIHumanV9 *out);
/* Neutral procedural parameters 0..100, not a medical or genetic-health score.
 * founder_lineage_mask records only which canonical founder roots contributed. */
typedef struct {uint64_t appearance_seed;uint32_t physical[8],temperament[5],founder_lineage_mask;} OriginAIHumanGenomeV9;
uint32_t originai_v9_genome(OriginAIWorldV9 *world,uint64_t id,OriginAIHumanGenomeV9 *out);
uint32_t originai_v9_bottleneck_unresolved(OriginAIWorldV9 *world,uint32_t *out);
uint32_t originai_v9_former_guardian(OriginAIWorldV9 *world,uint64_t actor,uint32_t index,uint64_t *out);
uint32_t originai_v9_romance(OriginAIWorldV9 *world,uint64_t id,uint32_t index,OriginAIRomanceV9 *out);
/* Eligibility query only; success is not conception, which requires actual
 * independent NPC interaction and deterministic probabilistic biological checks. */
uint32_t originai_v9_parenthood_gate(OriginAIWorldV9 *world,uint64_t a,uint64_t b,uint32_t *out);
uint32_t originai_v9_offer_guardianship(OriginAIWorldV9 *world,uint64_t adult,uint64_t child,uint32_t *reply);
/* Abusive directive is refused, causes bounded affect, never sets consent. */
uint32_t originai_v9_refuse_coercion(OriginAIWorldV9 *world,uint64_t a,uint64_t b);
uint32_t originai_v9_conceptions(OriginAIWorldV9 *world,OriginAIConceptionsV9 *out);
uint32_t originai_v9_pregnancy(OriginAIWorldV9 *world,uint64_t id,OriginAIPregnancyV9 *out);
uint32_t originai_v9_active_pregnancy(OriginAIWorldV9 *world,uint64_t actor,OriginAIPregnancyV9 *out);
uint32_t originai_v9_family_events(OriginAIWorldV9 *world,OriginAIFamilyEventsV9 *out);
uint32_t originai_v9_family_event(OriginAIWorldV9 *world,uint64_t event_id,OriginAIFamilyEventV9 *out);
uint32_t originai_v9_interest(OriginAIWorldV9 *world,uint32_t enabled,int32_t x,int32_t y,uint32_t detailed,uint32_t local,uint32_t settlement,uint32_t regional);
uint32_t originai_v9_gather(OriginAIWorldV9 *world,uint64_t actor,uint32_t r,uint32_t amount);
uint32_t originai_v9_transfer(OriginAIWorldV9 *world,uint64_t from,uint64_t to,uint32_t r,uint32_t amount);
uint32_t originai_v9_deposit(OriginAIWorldV9 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount);
uint32_t originai_v9_withdraw(OriginAIWorldV9 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount);
uint32_t originai_v9_build(OriginAIWorldV9 *world,uint64_t actor,uint64_t settlement,uint32_t kind);
uint32_t originai_v9_cancel_build(OriginAIWorldV9 *world,uint64_t actor,uint64_t settlement);
uint32_t originai_v9_spawn_synthetic(OriginAIWorldV9 *world,uint32_t kind,uint32_t detail,uint32_t age,int32_t x,int32_t y,uint64_t *out);
uint32_t originai_v9_retire_synthetic(OriginAIWorldV9 *world,uint64_t id);
uint32_t originai_v9_establish(OriginAIWorldV9 *world,uint64_t actor,const uint8_t *name,uint32_t len,uint64_t *out);
uint32_t originai_v9_invite(OriginAIWorldV9 *world,uint64_t settlement,uint64_t actor,uint32_t *accepted);
uint32_t originai_v9_leave(OriginAIWorldV9 *world,uint64_t actor);
uint32_t originai_v9_offer_travel(OriginAIWorldV9 *world,uint64_t actor,int32_t x,int32_t y,uint32_t *reply);
uint32_t originai_v9_offer_migration(OriginAIWorldV9 *world,uint64_t actor,uint64_t destination,uint32_t *reply);
uint32_t originai_v9_post_supply(OriginAIWorldV9 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount,uint32_t priority,uint64_t *out);
uint32_t originai_v9_cancel_supply(OriginAIWorldV9 *world,uint64_t actor,uint64_t task);
uint32_t originai_v9_abandon_task(OriginAIWorldV9 *world,uint64_t actor);
uint32_t originai_v9_chunk(OriginAIWorldV9 *world,int32_t x,int32_t y,OriginAIChunkV9 *out);
uint32_t originai_v9_settlement(OriginAIWorldV9 *world,uint64_t id,OriginAISettlementV9 *out);
uint32_t originai_v9_execution(OriginAIWorldV9 *world,OriginAIExecutionV9 *out);
uint32_t originai_v9_set_workers(OriginAIWorldV9 *world,uint32_t count); /* only1 */
uint32_t originai_v9_clear_caches(OriginAIWorldV9 *world);
uint32_t originai_v9_hash(OriginAIWorldV9 *world,uint8_t out[64]);
/* Compact format=0, plain=1. NULL buffer+capacity0 queries required size.
 * Too-small buffer unchanged, required size written. Explicit migration only. */
uint32_t originai_v9_save(OriginAIWorldV9 *world,uint32_t format,uint8_t *buffer,uint32_t capacity,uint32_t *out_len);
uint32_t originai_v9_load(const uint8_t *bytes,uint32_t len,OriginAIWorldV9 **out);
uint32_t originai_v9_migrate(const uint8_t *bytes,uint32_t len,OriginAIWorldV9 **out,OriginAIUpgradeV9 *receipt);
/* v6 indexed goods and recipes. IDs are zero-based and stable in this ABI.
 * No direct inventory mutation, forced labor or instant construction operation. */
#define ORIGINAI_V9_GOODS_COUNT 15u
enum {ORIGINAI_V9_HAND_TOOL=0,ORIGINAI_V9_SPLIT_TIMBER,ORIGINAI_V9_WOOD_OFFCUT,ORIGINAI_V9_DRESSED_STONE,
 ORIGINAI_V9_STONE_RUBBLE,ORIGINAI_V9_CORDAGE,ORIGINAI_V9_FIBER_RESIDUE,ORIGINAI_V9_TOOL_SCRAP,ORIGINAI_V9_FUEL,
 ORIGINAI_V9_AGGREGATE,ORIGINAI_V9_ORGANIC_WASTE,ORIGINAI_V9_COMPOST,ORIGINAI_V9_CROP_SEED,ORIGINAI_V9_POTABLE_WATER,ORIGINAI_V9_ASH};
enum {ORIGINAI_V9_RECIPE_TOOL=0,ORIGINAI_V9_RECIPE_SPLIT_TIMBER,ORIGINAI_V9_RECIPE_DRESS_STONE,ORIGINAI_V9_RECIPE_TWIST_FIBER,
 ORIGINAI_V9_RECIPE_RECOVER_FUEL,ORIGINAI_V9_RECIPE_RECOVER_AGGREGATE,ORIGINAI_V9_RECIPE_COMPOST,ORIGINAI_V9_RECIPE_RECOVER_TOOL_PARTS,
 ORIGINAI_V9_RECIPE_REPAIR_SHELTER,ORIGINAI_V9_RECIPE_REPAIR_STORAGE,ORIGINAI_V9_RECIPE_DEMOLISH_SHELTER,ORIGINAI_V9_RECIPE_DEMOLISH_STORAGE,
 ORIGINAI_V9_RECIPE_SELECT_SEED,ORIGINAI_V9_RECIPE_PLANT_CROP,ORIGINAI_V9_RECIPE_HARVEST_CROP,ORIGINAI_V9_RECIPE_TREAT_WATER,ORIGINAI_V9_RECIPE_HEAT_CAMP};
enum {ORIGINAI_V9_PROCESS_OPEN=1,ORIGINAI_V9_PROCESS_COMPLETE=2,ORIGINAI_V9_PROCESS_CANCELLED=3};
typedef struct {uint32_t raw[6],input[15],output[15],labor,skill,needs_tool,special;} OriginAIRecipeV9;
typedef struct {uint64_t id,settlement,worker;
 uint32_t recipe,state,priority,posted_day,progress,required,lease_until,refusals,releases,result_units,raw[6],goods[15];} OriginAIProcessingV9;
typedef struct {uint32_t amounts[15],tool_uses,food_exposure;uint64_t spoiled;} OriginAIGoodsV9;
typedef struct {uint64_t raw_processed[6],raw_spoiled[6],created[15],used[15],structural_inputs[6],structural_salvage[6],structural_discard[6],
 sown_seeds,failed_crops,cultivated_food,irrigation_water,potable_consumed;} OriginAIEconomyTotalsV9;
typedef struct {uint32_t present,durability,built_day,last_inspection,repairs,material[6];} OriginAIConditionV9;
typedef struct {uint32_t present,planted_day,last_growth_day,growth,moisture,health,fertility,irrigated,dry_days,ripe,yield_units;} OriginAICropV9;
typedef struct {uint32_t last_heat_day,heat_jobs,treatment_jobs;} OriginAIUtilityV9;
uint32_t originai_v9_recipe(OriginAIWorldV9*,uint32_t,OriginAIRecipeV9*);
uint32_t originai_v9_processing_count(OriginAIWorldV9*,uint32_t*);
uint32_t originai_v9_offer_processing(OriginAIWorldV9*,uint64_t actor,uint64_t settlement,uint32_t recipe,uint32_t priority,uint64_t* job);
uint32_t originai_v9_cancel_processing(OriginAIWorldV9*,uint64_t actor,uint64_t job);
uint32_t originai_v9_processing(OriginAIWorldV9*,uint64_t job,OriginAIProcessingV9*);
uint32_t originai_v9_goods(OriginAIWorldV9*,uint64_t settlement,OriginAIGoodsV9*);
uint32_t originai_v9_personal_goods(OriginAIWorldV9*,uint64_t actor,OriginAIGoodsV9*);
uint32_t originai_v9_withdraw_good(OriginAIWorldV9*,uint64_t actor,uint64_t settlement,uint32_t good,uint32_t amount);
uint32_t originai_v9_deposit_good(OriginAIWorldV9*,uint64_t actor,uint64_t settlement,uint32_t good,uint32_t amount);
uint32_t originai_v9_transfer_good(OriginAIWorldV9*,uint64_t from,uint64_t to,uint32_t good,uint32_t amount);
uint32_t originai_v9_economy_totals(OriginAIWorldV9*,OriginAIEconomyTotalsV9*);
uint32_t originai_v9_condition(OriginAIWorldV9*,uint64_t settlement,uint32_t kind,OriginAIConditionV9*);
uint32_t originai_v9_crop(OriginAIWorldV9*,uint64_t settlement,OriginAICropV9*);
uint32_t originai_v9_utilities(OriginAIWorldV9*,uint64_t settlement,OriginAIUtilityV9*);


/* Optional additive reciprocal barter. Receiver consent occurs only during
 * its autonomous daily step, never through a force-accept setter. */
enum {ORIGINAI_V9_BARTER_RAW=0,ORIGINAI_V9_BARTER_GOOD=1};
enum {ORIGINAI_V9_BARTER_PENDING=1,ORIGINAI_V9_BARTER_ACCEPTED,ORIGINAI_V9_BARTER_MAKER_REFUSED,
 ORIGINAI_V9_BARTER_RECEIVER_REFUSED,ORIGINAI_V9_BARTER_UNAVAILABLE,ORIGINAI_V9_BARTER_CANCELLED,
 ORIGINAI_V9_BARTER_EXPIRED,ORIGINAI_V9_BARTER_SEPARATED,ORIGINAI_V9_BARTER_PARTICIPANT_ENDED};
typedef struct {uint32_t kind,asset,amount;} OriginAIBarterLegV9;
typedef struct {uint64_t id,maker,receiver;OriginAIBarterLegV9 offered,requested;uint32_t posted_day,expires_day,resolved,resolved_day,status;} OriginAIBarterV9;
uint32_t originai_v9_barter_count(OriginAIWorldV9*,uint32_t*);
uint32_t originai_v9_offer_barter(OriginAIWorldV9*,uint64_t maker,uint64_t receiver,uint32_t offered_kind,uint32_t offered_asset,uint32_t offered_amount,uint32_t requested_kind,uint32_t requested_asset,uint32_t requested_amount,uint64_t* offer);
uint32_t originai_v9_cancel_barter(OriginAIWorldV9*,uint64_t maker,uint64_t offer);
uint32_t originai_v9_barter(OriginAIWorldV9*,uint64_t offer,OriginAIBarterV9*);


/* Community institutions, actual ballots and learned shared practice.
 * No C call elects a leader, casts a vote, assigns a belief or forces participation. */
enum {ORIGINAI_V9_POLICY_BALANCED=0,ORIGINAI_V9_POLICY_FOOD_RESERVE,ORIGINAI_V9_POLICY_WATER_RESERVE};
enum {ORIGINAI_V9_COUNCIL_FORMED=0,ORIGINAI_V9_COUNCIL_JOINED,ORIGINAI_V9_COUNCIL_DEPARTED,ORIGINAI_V9_ELECTION_OPENED,
 ORIGINAI_V9_ELECTED,ORIGINAI_V9_ELECTION_FAILED,ORIGINAI_V9_LEADER_ENDED,ORIGINAI_V9_POLICY_PROPOSED,ORIGINAI_V9_POLICY_ADOPTED,ORIGINAI_V9_POLICY_REJECTED};
enum {ORIGINAI_V9_PRACTICE_AID=0,ORIGINAI_V9_PRACTICE_TEACHING=1};
typedef struct {
 uint64_t settlement,organizer,leader;
 uint32_t formed_day,members,opted_out,term_ends,next_election,election_present,election_closes,candidates,election_votes,last_election_day,last_electorate;
 uint64_t last_winner;
 uint32_t last_votes,confidence,policy,policy_ballot_present,proposed_policy,policy_closes,policy_votes,last_policy_day,last_policy_adopted;
 uint64_t adopted_policies,rejected_policies;
 uint32_t present;
} OriginAICouncilV9;
typedef struct {uint64_t voter,candidate;uint32_t yes;} OriginAIVoteV9;
typedef struct {uint64_t id,settlement,actor;uint32_t day,kind,amount;} OriginAICouncilEventV9;
typedef struct {uint64_t counts[10],oldest,newest;uint32_t retained;} OriginAICouncilEventsV9;
typedef struct {uint64_t origin_settlement,learned_from;uint32_t level,evidence_days,transmissions,last_present,last_observed;} OriginAIPracticeV9;
typedef struct {OriginAIPracticeV9 practices[2];} OriginAIPersonCultureV9;
typedef struct {uint64_t participation_days[2],transmitted[2],cross_community_exposures[2];} OriginAICommunityCultureV9;
uint32_t originai_v9_form_council(OriginAIWorldV9*,uint64_t actor,uint64_t settlement);
uint32_t originai_v9_propose_policy(OriginAIWorldV9*,uint64_t actor,uint64_t settlement,uint32_t policy);
uint32_t originai_v9_request_council_exit(OriginAIWorldV9*,uint64_t actor,uint64_t settlement,uint32_t* accepted);
uint32_t originai_v9_council(OriginAIWorldV9*,uint64_t settlement,OriginAICouncilV9*);
uint32_t originai_v9_council_member(OriginAIWorldV9*,uint64_t settlement,uint32_t index,uint64_t* actor);
/* last=0 active vote, last=1 most recent completed vote; no vote insertion API. */
uint32_t originai_v9_election_vote(OriginAIWorldV9*,uint64_t settlement,uint32_t last,uint32_t index,OriginAIVoteV9*);
uint32_t originai_v9_policy_vote(OriginAIWorldV9*,uint64_t settlement,uint32_t last,uint32_t index,OriginAIVoteV9*);
uint32_t originai_v9_council_events(OriginAIWorldV9*,OriginAICouncilEventsV9*);
uint32_t originai_v9_council_event(OriginAIWorldV9*,uint64_t event,OriginAICouncilEventV9*);
uint32_t originai_v9_person_culture(OriginAIWorldV9*,uint64_t actor,OriginAIPersonCultureV9*);
uint32_t originai_v9_community_culture(OriginAIWorldV9*,uint64_t settlement,OriginAICommunityCultureV9*);


/* Reciprocal welcome agreement only: physical elected-leader contact and
 * actual local majority ratification, not a forced treaty or relocation. */
enum {ORIGINAI_V9_TREATY_PENDING=1,ORIGINAI_V9_TREATY_LEADER_REFUSED,ORIGINAI_V9_TREATY_REJECTED,
 ORIGINAI_V9_TREATY_RATIFIED,ORIGINAI_V9_TREATY_EXPIRED,ORIGINAI_V9_TREATY_DISSOLVED};
typedef struct {
 uint64_t id,settlements[2],leaders[2];int32_t contact_x,contact_y;
 uint32_t posted_day,closes_day,status,resolved_present,resolved_day,ratified_present,ratified_day,ends_day,electorate[2],votes[2],active;
} OriginAITreatyV9;
uint32_t originai_v9_treaty_count(OriginAIWorldV9*,uint32_t*);
uint32_t originai_v9_propose_welcome_treaty(OriginAIWorldV9*,uint64_t leader_a,uint64_t leader_b,uint64_t* treaty);
uint32_t originai_v9_treaty(OriginAIWorldV9*,uint64_t treaty,OriginAITreatyV9*);
uint32_t originai_v9_treaty_vote(OriginAIWorldV9*,uint64_t treaty,uint32_t side,uint32_t index,OriginAIVoteV9*);

/* Real bounded survey expeditions consume actor-owned daily supplies and
 * only report physically observed procedural raw-resource stock. Archived data
 * does not guarantee current stock. Research uses actual comparative trials. */
enum {ORIGINAI_V9_EXPEDITION_REFUSED=1,ORIGINAI_V9_EXPEDITION_OUTBOUND,ORIGINAI_V9_EXPEDITION_SURVEYING,
 ORIGINAI_V9_EXPEDITION_RETURNING,ORIGINAI_V9_EXPEDITION_COMPLETED,ORIGINAI_V9_EXPEDITION_ABANDONED,ORIGINAI_V9_EXPEDITION_PARTICIPANT_ENDED};
enum {ORIGINAI_V9_RESEARCH_OPEN=1,ORIGINAI_V9_RESEARCH_VALIDATED,ORIGINAI_V9_RESEARCH_FAILED,ORIGINAI_V9_RESEARCH_CANCELLED,ORIGINAI_V9_RESEARCH_EXPIRED};
typedef struct {uint64_t expedition,observer,settlement,available,capacity;int32_t x,y;uint32_t resource,terrain,day,present;} OriginAIObservationV9;
typedef struct {
 uint64_t id,actor,settlement;int32_t x,y;uint32_t resource,posted_day,route_steps,supply_required,initial_food,initial_water,
 consent,status,arrived_present,arrived_day,ended_present,ended_day,required_survey_days,survey_progress,food_used,water_used,aborted;
 OriginAIObservationV9 observation;
} OriginAIExpeditionV9;
typedef struct {
 uint64_t id,settlement,proposer,observations[2],lead,trial_workers[2],trial_samples[2],validator;
 uint32_t posted_day,status,progress,reserved[6],ended_present,ended_day,last_work_present,last_work_day,trial_present,refusals;
} OriginAIResearchV9;
typedef struct {uint64_t research;uint32_t learned_day,survey_days,present;} OriginAISurveyTechnologyV9;
uint32_t originai_v9_expedition_count(OriginAIWorldV9*,uint32_t*);
uint32_t originai_v9_offer_expedition(OriginAIWorldV9*,uint64_t actor,int32_t x,int32_t y,uint32_t resource,uint64_t* expedition);
uint32_t originai_v9_cancel_expedition(OriginAIWorldV9*,uint64_t actor);
uint32_t originai_v9_expedition(OriginAIWorldV9*,uint64_t expedition,OriginAIExpeditionV9*);
uint32_t originai_v9_archive_count(OriginAIWorldV9*,uint64_t settlement,uint32_t*);
uint32_t originai_v9_archive_observation(OriginAIWorldV9*,uint64_t settlement,uint32_t index,OriginAIObservationV9*);
uint32_t originai_v9_research_count(OriginAIWorldV9*,uint32_t*);
uint32_t originai_v9_propose_survey_research(OriginAIWorldV9*,uint64_t actor,uint64_t settlement,uint64_t first_expedition,uint64_t second_expedition,uint64_t* research);
uint32_t originai_v9_cancel_survey_research(OriginAIWorldV9*,uint64_t actor,uint64_t research);
uint32_t originai_v9_research(OriginAIWorldV9*,uint64_t research,OriginAIResearchV9*);
uint32_t originai_v9_survey_technology(OriginAIWorldV9*,uint64_t settlement,OriginAISurveyTechnologyV9*);

/* Optional strategic science priority, not a forced expedition/research.
 * Clearing stops future agenda proposals; existing expedition ownership remains. */
typedef struct {uint64_t settlement,proposer;int32_t target_x,target_y;uint32_t resource,configured_day,present;} OriginAIScienceAgendaV9;
uint32_t originai_v9_configure_science_agenda(OriginAIWorldV9*,uint64_t actor,uint64_t settlement,int32_t x,int32_t y,uint32_t resource);
uint32_t originai_v9_clear_science_agenda(OriginAIWorldV9*,uint64_t actor,uint64_t settlement);
uint32_t originai_v9_science_agenda(OriginAIWorldV9*,uint64_t settlement,OriginAIScienceAgendaV9*);

/* Optional emergent footpaths; no manual path creation or forced movement.
 * Counts reflect actual traversal; cost excludes dynamic weather penalty.
 * Present=0 for an untracked valid edge, enabled=0 before explicit enable. */
typedef struct {uint64_t traversals;int32_t from_x,from_y,to_x,to_y;uint32_t last_day,wear,present;} OriginAITrailEdgeV9;
typedef struct {uint64_t total_steps,omitted_steps;uint32_t recorded_edges,established_edges,enabled;} OriginAITrailSummaryV9;
uint32_t originai_v9_enable_footpaths(OriginAIWorldV9*);
uint32_t originai_v9_footpath_summary(OriginAIWorldV9*,OriginAITrailSummaryV9*);
uint32_t originai_v9_footpath(OriginAIWorldV9*,int32_t ax,int32_t ay,int32_t bx,int32_t by,OriginAITrailEdgeV9*);
uint32_t originai_v9_footpath_cost(OriginAIWorldV9*,int32_t ax,int32_t ay,int32_t bx,int32_t by,uint32_t* cost);

/* Biome support proxies 0..1000, not actual species populations. Effective
 * carrying capacity applies to new regeneration: physical stock may exceed it.
 * Ecology query is an engine projection, not automatic NPC knowledge. */
typedef struct {int32_t x,y;uint32_t day,known,vegetation,wildlife_support;uint64_t effective_capacity[6],available[6],harvested_since[6],damage[2],recovery[2];} OriginAIEcologyV9;
/* Fictional human game sickness only; no real pathogen or medical model. */
enum {ORIGINAI_V9_SUSCEPTIBLE=1,ORIGINAI_V9_EXPOSED,ORIGINAI_V9_INFECTIOUS,ORIGINAI_V9_RECOVERED};
enum {ORIGINAI_V9_EXPOSURE_NONE=0,ORIGINAI_V9_EXPOSURE_ENVIRONMENT,ORIGINAI_V9_EXPOSURE_LOCAL_CONTACT};
enum {ORIGINAI_V9_EVENT_ENV_EXPOSED=0,ORIGINAI_V9_EVENT_CONTACT_EXPOSED,ORIGINAI_V9_EVENT_INFECTIOUS,ORIGINAI_V9_EVENT_RECOVERED,
 ORIGINAI_V9_EVENT_IMMUNITY_ENDED,ORIGINAI_V9_EVENT_TREATED,ORIGINAI_V9_EVENT_EXPOSED_ENDED,ORIGINAI_V9_EVENT_INFECTIOUS_ENDED,ORIGINAI_V9_EVENT_RECOVERED_ENDED};
typedef struct {uint64_t actor,source_actor;int32_t exposed_x,exposed_y;uint32_t stage,case_present,source,exposed_day,infectious_present,infectious_day,recovered_present,recovered_day,immune_until,treated_days;} OriginAIDiseaseV9;
typedef struct {uint32_t stages[4];} OriginAIDiseasePopulationV9; /* S,E,I,R actual living humans */
typedef struct {uint64_t counts[9],oldest,newest;uint32_t retained;} OriginAIDiseaseEventsV9;
typedef struct {uint64_t id,actor,peer;uint32_t day,kind;} OriginAIDiseaseEventV9;
enum {ORIGINAI_V9_SANITATION_OPEN=1,ORIGINAI_V9_SANITATION_COMPLETED,ORIGINAI_V9_SANITATION_CANCELLED,ORIGINAI_V9_SANITATION_EXPIRED};
typedef struct {uint64_t id,settlement,proposer,worker;uint32_t posted_day,status,ended_present,ended_day,refusals;} OriginAISanitationV9;
typedef struct {uint64_t spent_total;uint32_t active,next_day_active,reserved;} OriginAISanitationServiceV9;
uint32_t originai_v9_ecology_cells(OriginAIWorldV9*,uint32_t*);
uint32_t originai_v9_ecology(OriginAIWorldV9*,int32_t chunk_x,int32_t chunk_y,OriginAIEcologyV9*);
uint32_t originai_v9_disease(OriginAIWorldV9*,uint64_t actor,OriginAIDiseaseV9*);
uint32_t originai_v9_disease_population(OriginAIWorldV9*,OriginAIDiseasePopulationV9*);
uint32_t originai_v9_disease_events(OriginAIWorldV9*,OriginAIDiseaseEventsV9*);
uint32_t originai_v9_disease_event(OriginAIWorldV9*,uint64_t event,OriginAIDiseaseEventV9*);
uint32_t originai_v9_sanitation_count(OriginAIWorldV9*,uint32_t*);
uint32_t originai_v9_offer_sanitation(OriginAIWorldV9*,uint64_t actor,uint64_t settlement,uint64_t* job);
uint32_t originai_v9_cancel_sanitation(OriginAIWorldV9*,uint64_t actor,uint64_t job);
uint32_t originai_v9_sanitation(OriginAIWorldV9*,uint64_t job,OriginAISanitationV9*);
uint32_t originai_v9_sanitation_service(OriginAIWorldV9*,uint64_t settlement,OriginAISanitationServiceV9*);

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
} OriginAICheckpointSlotV9;
typedef struct {
    OriginAICheckpointSlotV9 slots[2],selected;
    uint64_t prior_generation;
    uint32_t selected_present,selected_slot,invalid_peer,durability_uncertain;
} OriginAICheckpointReportV9;
uint32_t originai_v9_checkpoint_save(OriginAIWorldV9*,const uint8_t*,uint32_t,OriginAICheckpointReportV9*);
uint32_t originai_v9_checkpoint_load(const uint8_t*,uint32_t,OriginAIWorldV9**,OriginAICheckpointReportV9*);
uint32_t originai_v9_checkpoint_inspect(const uint8_t*,uint32_t,OriginAICheckpointReportV9*);

#ifdef __cplusplus
}
#endif
#endif

