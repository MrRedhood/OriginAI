#ifndef ORIGINAI_V14_H
#define ORIGINAI_V14_H
#include "originai_v4.h"
#ifdef __cplusplus
extern "C" {
#endif
/* Opaque v14 world; exclusive caller ownership, no internal pointers returned.
 * No API sets romantic choices, consent, conception, pregnancy or parentage.
 * Generic statuses 0..8 match v4; migration 9..12 match v4 categories.
 * All pregnancy/relationship events are abstract fictional simulation records. */
typedef struct OriginAIWorldV14 OriginAIWorldV14;
enum { ORIGINAI_V14_OK=0,ORIGINAI_V14_INVALID=1,ORIGINAI_V14_INTERNAL=2,ORIGINAI_V14_BUSY=3,ORIGINAI_V14_CAPACITY=4,
       ORIGINAI_V14_NO_ROUTE=5,ORIGINAI_V14_INSUFFICIENT=6,ORIGINAI_V14_UNRESOLVED_CANON=7,ORIGINAI_V14_BAD_SAVE=8,
       ORIGINAI_V14_NONSPATIAL_HISTORY=9,ORIGINAI_V14_UNSAFE_BOUNDARY=10,ORIGINAI_V14_ALREADY_MODERN=11,ORIGINAI_V14_NOT_CANONICAL=12 };
enum { ORIGINAI_V14_CANONICAL=0,ORIGINAI_V14_SYNTHETIC_REGION=1,ORIGINAI_V14_COMPACT=0,ORIGINAI_V14_JSON=1 };
enum { ORIGINAI_V14_INFANT=1,ORIGINAI_V14_YOUNG_CHILD,ORIGINAI_V14_CHILD,ORIGINAI_V14_ADOLESCENT,ORIGINAI_V14_ADULT,ORIGINAI_V14_ELDER };
enum { ORIGINAI_V14_GESTATIONAL=1,ORIGINAI_V14_DONOR=2,ORIGINAI_V14_ROLE_UNSPECIFIED=3 };
enum { ORIGINAI_V14_GATE_ELIGIBLE=1,ORIGINAI_V14_GATE_NOT_HUMAN,ORIGINAI_V14_GATE_NOT_ADULT,ORIGINAI_V14_GATE_NOT_LIVING,
       ORIGINAI_V14_GATE_CLOSE_KIN,ORIGINAI_V14_GATE_NOT_MUTUAL_LOVE,ORIGINAI_V14_GATE_NOT_SHARED_INTENT,ORIGINAI_V14_GATE_INCOMPATIBLE,
       ORIGINAI_V14_GATE_HEALTH_OR_NEEDS,ORIGINAI_V14_GATE_NOT_COLOCATED,ORIGINAI_V14_GATE_STALE_INTENT,ORIGINAI_V14_GATE_RECENT_COERCION };
enum { ORIGINAI_V14_PREGNANCY_ONGOING=1,ORIGINAI_V14_PREGNANCY_READY=2,ORIGINAI_V14_PREGNANCY_BORN=3,ORIGINAI_V14_PREGNANCY_LOST=4 };
enum { ORIGINAI_V14_EVENT_INTEREST=1,ORIGINAI_V14_EVENT_LOVE,ORIGINAI_V14_EVENT_PARENT_INTENT,ORIGINAI_V14_EVENT_GUARDIAN_ACCEPTED,
       ORIGINAI_V14_EVENT_GUARDIAN_REFUSED,ORIGINAI_V14_EVENT_CARE,ORIGINAI_V14_EVENT_COERCION_REFUSED,ORIGINAI_V14_EVENT_CONCEIVED,
       ORIGINAI_V14_EVENT_PREGNANCY_LOST,ORIGINAI_V14_EVENT_BIRTH,ORIGINAI_V14_EVENT_LIFE_ENDED,ORIGINAI_V14_EVENT_COMMITMENT };
typedef OriginAIPopulationV4 OriginAIPopulationV14;
typedef OriginAIEntityV4 OriginAIEntityV14;
typedef OriginAIChunkV4 OriginAIChunkV14;
typedef OriginAISettlementV4 OriginAISettlementV14;
typedef OriginAIExecutionV4 OriginAIExecutionV14;
typedef struct {
    uint64_t id,parents[2],guardians[2];
    uint32_t age,stage,role,romantic_drive,parenthood_drive,relationship_count,birth_present,birth_day,guardian_count,former_guardian_count;
} OriginAIHumanV14;
typedef struct {
    uint64_t peer;
    uint32_t meetings,attraction,affection,trust,first_contact,last_contact,choice,choice_day,parenthood,parenthood_day,mutual,commitment,commitment_day,mutual_commitment;
} OriginAIRomanceV14;
typedef struct {
    uint64_t id,gestator,donor,child;
    uint32_t present,status,conceived_day,due_day,updated_day,finished_day,risk,nutrition_deficits,intent_days[2],parent_ages[2];
} OriginAIPregnancyV14;
typedef struct {uint64_t id,actor,peer;uint32_t day,kind,amount;} OriginAIFamilyEventV14;
/* Coalesced total counts for all 12 event kinds; latest 256 event IDs retained. */
typedef struct {uint64_t counts[12],oldest_id,newest_id;uint32_t retained;} OriginAIFamilyEventsV14;
typedef struct {uint64_t attempts,failed,pregnancies;} OriginAIConceptionsV14;
typedef struct {OriginAIProgressV4 core;uint32_t births;uint64_t family_events;} OriginAIProgressV14;
typedef struct {
    uint32_t source_version,spatial_version,completed_day,pending_days,entity_records,initialized_positions;
    uint8_t source_hash[64],spatial_hash[64];
} OriginAIUpgradeV14;
uint32_t originai_v14_version(void);
uint32_t originai_v14_create(uint64_t seed,uint32_t mode,uint32_t count,OriginAIWorldV14 **out);
uint32_t originai_v14_close(OriginAIWorldV14 *world);
uint32_t originai_v14_population(OriginAIWorldV14 *world,OriginAIPopulationV14 *out);
uint32_t originai_v14_advance(OriginAIWorldV14 *world,uint32_t days,uint32_t budget,OriginAIProgressV14 *out);
uint32_t originai_v14_entity(OriginAIWorldV14 *world,uint64_t id,OriginAIEntityV14 *out);
uint32_t originai_v14_human(OriginAIWorldV14 *world,uint64_t id,OriginAIHumanV14 *out);
/* Neutral procedural parameters 0..100, not a medical or genetic-health score.
 * founder_lineage_mask records only which canonical founder roots contributed. */
typedef struct {uint64_t appearance_seed;uint32_t physical[8],temperament[5],founder_lineage_mask;} OriginAIHumanGenomeV14;
uint32_t originai_v14_genome(OriginAIWorldV14 *world,uint64_t id,OriginAIHumanGenomeV14 *out);
uint32_t originai_v14_bottleneck_unresolved(OriginAIWorldV14 *world,uint32_t *out);
uint32_t originai_v14_former_guardian(OriginAIWorldV14 *world,uint64_t actor,uint32_t index,uint64_t *out);
uint32_t originai_v14_romance(OriginAIWorldV14 *world,uint64_t id,uint32_t index,OriginAIRomanceV14 *out);
/* Eligibility query only; success is not conception, which requires actual
 * independent NPC interaction and deterministic probabilistic biological checks. */
uint32_t originai_v14_parenthood_gate(OriginAIWorldV14 *world,uint64_t a,uint64_t b,uint32_t *out);
uint32_t originai_v14_offer_guardianship(OriginAIWorldV14 *world,uint64_t adult,uint64_t child,uint32_t *reply);
/* Abusive directive is refused, causes bounded affect, never sets consent. */
uint32_t originai_v14_refuse_coercion(OriginAIWorldV14 *world,uint64_t a,uint64_t b);
uint32_t originai_v14_conceptions(OriginAIWorldV14 *world,OriginAIConceptionsV14 *out);
uint32_t originai_v14_pregnancy(OriginAIWorldV14 *world,uint64_t id,OriginAIPregnancyV14 *out);
uint32_t originai_v14_active_pregnancy(OriginAIWorldV14 *world,uint64_t actor,OriginAIPregnancyV14 *out);
uint32_t originai_v14_family_events(OriginAIWorldV14 *world,OriginAIFamilyEventsV14 *out);
uint32_t originai_v14_family_event(OriginAIWorldV14 *world,uint64_t event_id,OriginAIFamilyEventV14 *out);
uint32_t originai_v14_interest(OriginAIWorldV14 *world,uint32_t enabled,int32_t x,int32_t y,uint32_t detailed,uint32_t local,uint32_t settlement,uint32_t regional);
uint32_t originai_v14_gather(OriginAIWorldV14 *world,uint64_t actor,uint32_t r,uint32_t amount);
uint32_t originai_v14_transfer(OriginAIWorldV14 *world,uint64_t from,uint64_t to,uint32_t r,uint32_t amount);
uint32_t originai_v14_deposit(OriginAIWorldV14 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount);
uint32_t originai_v14_withdraw(OriginAIWorldV14 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount);
uint32_t originai_v14_build(OriginAIWorldV14 *world,uint64_t actor,uint64_t settlement,uint32_t kind);
uint32_t originai_v14_cancel_build(OriginAIWorldV14 *world,uint64_t actor,uint64_t settlement);
uint32_t originai_v14_spawn_synthetic(OriginAIWorldV14 *world,uint32_t kind,uint32_t detail,uint32_t age,int32_t x,int32_t y,uint64_t *out);
uint32_t originai_v14_retire_synthetic(OriginAIWorldV14 *world,uint64_t id);
uint32_t originai_v14_establish(OriginAIWorldV14 *world,uint64_t actor,const uint8_t *name,uint32_t len,uint64_t *out);
uint32_t originai_v14_invite(OriginAIWorldV14 *world,uint64_t settlement,uint64_t actor,uint32_t *accepted);
uint32_t originai_v14_leave(OriginAIWorldV14 *world,uint64_t actor);
uint32_t originai_v14_offer_travel(OriginAIWorldV14 *world,uint64_t actor,int32_t x,int32_t y,uint32_t *reply);
uint32_t originai_v14_offer_migration(OriginAIWorldV14 *world,uint64_t actor,uint64_t destination,uint32_t *reply);
uint32_t originai_v14_post_supply(OriginAIWorldV14 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount,uint32_t priority,uint64_t *out);
uint32_t originai_v14_cancel_supply(OriginAIWorldV14 *world,uint64_t actor,uint64_t task);
uint32_t originai_v14_abandon_task(OriginAIWorldV14 *world,uint64_t actor);
uint32_t originai_v14_chunk(OriginAIWorldV14 *world,int32_t x,int32_t y,OriginAIChunkV14 *out);
uint32_t originai_v14_settlement(OriginAIWorldV14 *world,uint64_t id,OriginAISettlementV14 *out);
uint32_t originai_v14_execution(OriginAIWorldV14 *world,OriginAIExecutionV14 *out);
uint32_t originai_v14_set_workers(OriginAIWorldV14 *world,uint32_t count); /* only1 */
uint32_t originai_v14_clear_caches(OriginAIWorldV14 *world);
uint32_t originai_v14_hash(OriginAIWorldV14 *world,uint8_t out[64]);
/* Compact format=0, plain=1. NULL buffer+capacity0 queries required size.
 * Too-small buffer unchanged, required size written. Explicit migration only. */
uint32_t originai_v14_save(OriginAIWorldV14 *world,uint32_t format,uint8_t *buffer,uint32_t capacity,uint32_t *out_len);
uint32_t originai_v14_load(const uint8_t *bytes,uint32_t len,OriginAIWorldV14 **out);
uint32_t originai_v14_migrate(const uint8_t *bytes,uint32_t len,OriginAIWorldV14 **out,OriginAIUpgradeV14 *receipt);
/* v6 indexed goods and recipes. IDs are zero-based and stable in this ABI.
 * No direct inventory mutation, forced labor or instant construction operation. */
#define ORIGINAI_V14_GOODS_COUNT 15u
enum {ORIGINAI_V14_HAND_TOOL=0,ORIGINAI_V14_SPLIT_TIMBER,ORIGINAI_V14_WOOD_OFFCUT,ORIGINAI_V14_DRESSED_STONE,
 ORIGINAI_V14_STONE_RUBBLE,ORIGINAI_V14_CORDAGE,ORIGINAI_V14_FIBER_RESIDUE,ORIGINAI_V14_TOOL_SCRAP,ORIGINAI_V14_FUEL,
 ORIGINAI_V14_AGGREGATE,ORIGINAI_V14_ORGANIC_WASTE,ORIGINAI_V14_COMPOST,ORIGINAI_V14_CROP_SEED,ORIGINAI_V14_POTABLE_WATER,ORIGINAI_V14_ASH};
enum {ORIGINAI_V14_RECIPE_TOOL=0,ORIGINAI_V14_RECIPE_SPLIT_TIMBER,ORIGINAI_V14_RECIPE_DRESS_STONE,ORIGINAI_V14_RECIPE_TWIST_FIBER,
 ORIGINAI_V14_RECIPE_RECOVER_FUEL,ORIGINAI_V14_RECIPE_RECOVER_AGGREGATE,ORIGINAI_V14_RECIPE_COMPOST,ORIGINAI_V14_RECIPE_RECOVER_TOOL_PARTS,
 ORIGINAI_V14_RECIPE_REPAIR_SHELTER,ORIGINAI_V14_RECIPE_REPAIR_STORAGE,ORIGINAI_V14_RECIPE_DEMOLISH_SHELTER,ORIGINAI_V14_RECIPE_DEMOLISH_STORAGE,
 ORIGINAI_V14_RECIPE_SELECT_SEED,ORIGINAI_V14_RECIPE_PLANT_CROP,ORIGINAI_V14_RECIPE_HARVEST_CROP,ORIGINAI_V14_RECIPE_TREAT_WATER,ORIGINAI_V14_RECIPE_HEAT_CAMP};
enum {ORIGINAI_V14_PROCESS_OPEN=1,ORIGINAI_V14_PROCESS_COMPLETE=2,ORIGINAI_V14_PROCESS_CANCELLED=3};
typedef struct {uint32_t raw[6],input[15],output[15],labor,skill,needs_tool,special;} OriginAIRecipeV14;
typedef struct {uint64_t id,settlement,worker;
 uint32_t recipe,state,priority,posted_day,progress,required,lease_until,refusals,releases,result_units,raw[6],goods[15];} OriginAIProcessingV14;
typedef struct {uint32_t amounts[15],tool_uses,food_exposure;uint64_t spoiled;} OriginAIGoodsV14;
typedef struct {uint64_t raw_processed[6],raw_spoiled[6],created[15],used[15],structural_inputs[6],structural_salvage[6],structural_discard[6],
 sown_seeds,failed_crops,cultivated_food,irrigation_water,potable_consumed;} OriginAIEconomyTotalsV14;
typedef struct {uint32_t present,durability,built_day,last_inspection,repairs,material[6];} OriginAIConditionV14;
typedef struct {uint32_t present,planted_day,last_growth_day,growth,moisture,health,fertility,irrigated,dry_days,ripe,yield_units;} OriginAICropV14;
typedef struct {uint32_t last_heat_day,heat_jobs,treatment_jobs;} OriginAIUtilityV14;
uint32_t originai_v14_recipe(OriginAIWorldV14*,uint32_t,OriginAIRecipeV14*);
uint32_t originai_v14_processing_count(OriginAIWorldV14*,uint32_t*);
uint32_t originai_v14_offer_processing(OriginAIWorldV14*,uint64_t actor,uint64_t settlement,uint32_t recipe,uint32_t priority,uint64_t* job);
uint32_t originai_v14_cancel_processing(OriginAIWorldV14*,uint64_t actor,uint64_t job);
uint32_t originai_v14_processing(OriginAIWorldV14*,uint64_t job,OriginAIProcessingV14*);
uint32_t originai_v14_goods(OriginAIWorldV14*,uint64_t settlement,OriginAIGoodsV14*);
uint32_t originai_v14_personal_goods(OriginAIWorldV14*,uint64_t actor,OriginAIGoodsV14*);
uint32_t originai_v14_withdraw_good(OriginAIWorldV14*,uint64_t actor,uint64_t settlement,uint32_t good,uint32_t amount);
uint32_t originai_v14_deposit_good(OriginAIWorldV14*,uint64_t actor,uint64_t settlement,uint32_t good,uint32_t amount);
uint32_t originai_v14_transfer_good(OriginAIWorldV14*,uint64_t from,uint64_t to,uint32_t good,uint32_t amount);
uint32_t originai_v14_economy_totals(OriginAIWorldV14*,OriginAIEconomyTotalsV14*);
uint32_t originai_v14_condition(OriginAIWorldV14*,uint64_t settlement,uint32_t kind,OriginAIConditionV14*);
uint32_t originai_v14_crop(OriginAIWorldV14*,uint64_t settlement,OriginAICropV14*);
uint32_t originai_v14_utilities(OriginAIWorldV14*,uint64_t settlement,OriginAIUtilityV14*);


/* Optional additive reciprocal barter. Receiver consent occurs only during
 * its autonomous daily step, never through a force-accept setter. */
enum {ORIGINAI_V14_BARTER_RAW=0,ORIGINAI_V14_BARTER_GOOD=1};
enum {ORIGINAI_V14_BARTER_PENDING=1,ORIGINAI_V14_BARTER_ACCEPTED,ORIGINAI_V14_BARTER_MAKER_REFUSED,
 ORIGINAI_V14_BARTER_RECEIVER_REFUSED,ORIGINAI_V14_BARTER_UNAVAILABLE,ORIGINAI_V14_BARTER_CANCELLED,
 ORIGINAI_V14_BARTER_EXPIRED,ORIGINAI_V14_BARTER_SEPARATED,ORIGINAI_V14_BARTER_PARTICIPANT_ENDED};
typedef struct {uint32_t kind,asset,amount;} OriginAIBarterLegV14;
typedef struct {uint64_t id,maker,receiver;OriginAIBarterLegV14 offered,requested;uint32_t posted_day,expires_day,resolved,resolved_day,status;} OriginAIBarterV14;
uint32_t originai_v14_barter_count(OriginAIWorldV14*,uint32_t*);
uint32_t originai_v14_offer_barter(OriginAIWorldV14*,uint64_t maker,uint64_t receiver,uint32_t offered_kind,uint32_t offered_asset,uint32_t offered_amount,uint32_t requested_kind,uint32_t requested_asset,uint32_t requested_amount,uint64_t* offer);
uint32_t originai_v14_cancel_barter(OriginAIWorldV14*,uint64_t maker,uint64_t offer);
uint32_t originai_v14_barter(OriginAIWorldV14*,uint64_t offer,OriginAIBarterV14*);


/* Community institutions, actual ballots and learned shared practice.
 * No C call elects a leader, casts a vote, assigns a belief or forces participation. */
enum {ORIGINAI_V14_POLICY_BALANCED=0,ORIGINAI_V14_POLICY_FOOD_RESERVE,ORIGINAI_V14_POLICY_WATER_RESERVE};
enum {ORIGINAI_V14_COUNCIL_FORMED=0,ORIGINAI_V14_COUNCIL_JOINED,ORIGINAI_V14_COUNCIL_DEPARTED,ORIGINAI_V14_ELECTION_OPENED,
 ORIGINAI_V14_ELECTED,ORIGINAI_V14_ELECTION_FAILED,ORIGINAI_V14_LEADER_ENDED,ORIGINAI_V14_POLICY_PROPOSED,ORIGINAI_V14_POLICY_ADOPTED,ORIGINAI_V14_POLICY_REJECTED};
enum {ORIGINAI_V14_PRACTICE_AID=0,ORIGINAI_V14_PRACTICE_TEACHING=1};
typedef struct {
 uint64_t settlement,organizer,leader;
 uint32_t formed_day,members,opted_out,term_ends,next_election,election_present,election_closes,candidates,election_votes,last_election_day,last_electorate;
 uint64_t last_winner;
 uint32_t last_votes,confidence,policy,policy_ballot_present,proposed_policy,policy_closes,policy_votes,last_policy_day,last_policy_adopted;
 uint64_t adopted_policies,rejected_policies;
 uint32_t present;
} OriginAICouncilV14;
typedef struct {uint64_t voter,candidate;uint32_t yes;} OriginAIVoteV14;
typedef struct {uint64_t id,settlement,actor;uint32_t day,kind,amount;} OriginAICouncilEventV14;
typedef struct {uint64_t counts[10],oldest,newest;uint32_t retained;} OriginAICouncilEventsV14;
typedef struct {uint64_t origin_settlement,learned_from;uint32_t level,evidence_days,transmissions,last_present,last_observed;} OriginAIPracticeV14;
typedef struct {OriginAIPracticeV14 practices[2];} OriginAIPersonCultureV14;
typedef struct {uint64_t participation_days[2],transmitted[2],cross_community_exposures[2];} OriginAICommunityCultureV14;
uint32_t originai_v14_form_council(OriginAIWorldV14*,uint64_t actor,uint64_t settlement);
uint32_t originai_v14_propose_policy(OriginAIWorldV14*,uint64_t actor,uint64_t settlement,uint32_t policy);
uint32_t originai_v14_request_council_exit(OriginAIWorldV14*,uint64_t actor,uint64_t settlement,uint32_t* accepted);
uint32_t originai_v14_council(OriginAIWorldV14*,uint64_t settlement,OriginAICouncilV14*);
uint32_t originai_v14_council_member(OriginAIWorldV14*,uint64_t settlement,uint32_t index,uint64_t* actor);
/* last=0 active vote, last=1 most recent completed vote; no vote insertion API. */
uint32_t originai_v14_election_vote(OriginAIWorldV14*,uint64_t settlement,uint32_t last,uint32_t index,OriginAIVoteV14*);
uint32_t originai_v14_policy_vote(OriginAIWorldV14*,uint64_t settlement,uint32_t last,uint32_t index,OriginAIVoteV14*);
uint32_t originai_v14_council_events(OriginAIWorldV14*,OriginAICouncilEventsV14*);
uint32_t originai_v14_council_event(OriginAIWorldV14*,uint64_t event,OriginAICouncilEventV14*);
uint32_t originai_v14_person_culture(OriginAIWorldV14*,uint64_t actor,OriginAIPersonCultureV14*);
uint32_t originai_v14_community_culture(OriginAIWorldV14*,uint64_t settlement,OriginAICommunityCultureV14*);


/* Reciprocal welcome agreement only: physical elected-leader contact and
 * actual local majority ratification, not a forced treaty or relocation. */
enum {ORIGINAI_V14_TREATY_PENDING=1,ORIGINAI_V14_TREATY_LEADER_REFUSED,ORIGINAI_V14_TREATY_REJECTED,
 ORIGINAI_V14_TREATY_RATIFIED,ORIGINAI_V14_TREATY_EXPIRED,ORIGINAI_V14_TREATY_DISSOLVED};
typedef struct {
 uint64_t id,settlements[2],leaders[2];int32_t contact_x,contact_y;
 uint32_t posted_day,closes_day,status,resolved_present,resolved_day,ratified_present,ratified_day,ends_day,electorate[2],votes[2],active;
} OriginAITreatyV14;
uint32_t originai_v14_treaty_count(OriginAIWorldV14*,uint32_t*);
uint32_t originai_v14_propose_welcome_treaty(OriginAIWorldV14*,uint64_t leader_a,uint64_t leader_b,uint64_t* treaty);
uint32_t originai_v14_treaty(OriginAIWorldV14*,uint64_t treaty,OriginAITreatyV14*);
uint32_t originai_v14_treaty_vote(OriginAIWorldV14*,uint64_t treaty,uint32_t side,uint32_t index,OriginAIVoteV14*);

/* Real bounded survey expeditions consume actor-owned daily supplies and
 * only report physically observed procedural raw-resource stock. Archived data
 * does not guarantee current stock. Research uses actual comparative trials. */
enum {ORIGINAI_V14_EXPEDITION_REFUSED=1,ORIGINAI_V14_EXPEDITION_OUTBOUND,ORIGINAI_V14_EXPEDITION_SURVEYING,
 ORIGINAI_V14_EXPEDITION_RETURNING,ORIGINAI_V14_EXPEDITION_COMPLETED,ORIGINAI_V14_EXPEDITION_ABANDONED,ORIGINAI_V14_EXPEDITION_PARTICIPANT_ENDED};
enum {ORIGINAI_V14_RESEARCH_OPEN=1,ORIGINAI_V14_RESEARCH_VALIDATED,ORIGINAI_V14_RESEARCH_FAILED,ORIGINAI_V14_RESEARCH_CANCELLED,ORIGINAI_V14_RESEARCH_EXPIRED};
typedef struct {uint64_t expedition,observer,settlement,available,capacity;int32_t x,y;uint32_t resource,terrain,day,present;} OriginAIObservationV14;
typedef struct {
 uint64_t id,actor,settlement;int32_t x,y;uint32_t resource,posted_day,route_steps,supply_required,initial_food,initial_water,
 consent,status,arrived_present,arrived_day,ended_present,ended_day,required_survey_days,survey_progress,food_used,water_used,aborted;
 OriginAIObservationV14 observation;
} OriginAIExpeditionV14;
typedef struct {
 uint64_t id,settlement,proposer,observations[2],lead,trial_workers[2],trial_samples[2],validator;
 uint32_t posted_day,status,progress,reserved[6],ended_present,ended_day,last_work_present,last_work_day,trial_present,refusals;
} OriginAIResearchV14;
typedef struct {uint64_t research;uint32_t learned_day,survey_days,present;} OriginAISurveyTechnologyV14;
uint32_t originai_v14_expedition_count(OriginAIWorldV14*,uint32_t*);
uint32_t originai_v14_offer_expedition(OriginAIWorldV14*,uint64_t actor,int32_t x,int32_t y,uint32_t resource,uint64_t* expedition);
uint32_t originai_v14_cancel_expedition(OriginAIWorldV14*,uint64_t actor);
uint32_t originai_v14_expedition(OriginAIWorldV14*,uint64_t expedition,OriginAIExpeditionV14*);
uint32_t originai_v14_archive_count(OriginAIWorldV14*,uint64_t settlement,uint32_t*);
uint32_t originai_v14_archive_observation(OriginAIWorldV14*,uint64_t settlement,uint32_t index,OriginAIObservationV14*);
uint32_t originai_v14_research_count(OriginAIWorldV14*,uint32_t*);
uint32_t originai_v14_propose_survey_research(OriginAIWorldV14*,uint64_t actor,uint64_t settlement,uint64_t first_expedition,uint64_t second_expedition,uint64_t* research);
uint32_t originai_v14_cancel_survey_research(OriginAIWorldV14*,uint64_t actor,uint64_t research);
uint32_t originai_v14_research(OriginAIWorldV14*,uint64_t research,OriginAIResearchV14*);
uint32_t originai_v14_survey_technology(OriginAIWorldV14*,uint64_t settlement,OriginAISurveyTechnologyV14*);

/* Optional strategic science priority, not a forced expedition/research.
 * Clearing stops future agenda proposals; existing expedition ownership remains. */
typedef struct {uint64_t settlement,proposer;int32_t target_x,target_y;uint32_t resource,configured_day,present;} OriginAIScienceAgendaV14;
uint32_t originai_v14_configure_science_agenda(OriginAIWorldV14*,uint64_t actor,uint64_t settlement,int32_t x,int32_t y,uint32_t resource);
uint32_t originai_v14_clear_science_agenda(OriginAIWorldV14*,uint64_t actor,uint64_t settlement);
uint32_t originai_v14_science_agenda(OriginAIWorldV14*,uint64_t settlement,OriginAIScienceAgendaV14*);

/* Optional emergent footpaths; no manual path creation or forced movement.
 * Counts reflect actual traversal; cost excludes dynamic weather penalty.
 * Present=0 for an untracked valid edge, enabled=0 before explicit enable. */
typedef struct {uint64_t traversals;int32_t from_x,from_y,to_x,to_y;uint32_t last_day,wear,present;} OriginAITrailEdgeV14;
typedef struct {uint64_t total_steps,omitted_steps;uint32_t recorded_edges,established_edges,enabled;} OriginAITrailSummaryV14;
uint32_t originai_v14_enable_footpaths(OriginAIWorldV14*);
uint32_t originai_v14_footpath_summary(OriginAIWorldV14*,OriginAITrailSummaryV14*);
uint32_t originai_v14_footpath(OriginAIWorldV14*,int32_t ax,int32_t ay,int32_t bx,int32_t by,OriginAITrailEdgeV14*);
uint32_t originai_v14_footpath_cost(OriginAIWorldV14*,int32_t ax,int32_t ay,int32_t bx,int32_t by,uint32_t* cost);

/* Biome support proxies 0..1000, not actual species populations. Effective
 * carrying capacity applies to new regeneration: physical stock may exceed it.
 * Ecology query is an engine projection, not automatic NPC knowledge. */
typedef struct {int32_t x,y;uint32_t day,known,vegetation,wildlife_support;uint64_t effective_capacity[6],available[6],harvested_since[6],damage[2],recovery[2];} OriginAIEcologyV14;
/* Fictional human game sickness only; no real pathogen or medical model. */
enum {ORIGINAI_V14_SUSCEPTIBLE=1,ORIGINAI_V14_EXPOSED,ORIGINAI_V14_INFECTIOUS,ORIGINAI_V14_RECOVERED};
enum {ORIGINAI_V14_EXPOSURE_NONE=0,ORIGINAI_V14_EXPOSURE_ENVIRONMENT,ORIGINAI_V14_EXPOSURE_LOCAL_CONTACT};
enum {ORIGINAI_V14_EVENT_ENV_EXPOSED=0,ORIGINAI_V14_EVENT_CONTACT_EXPOSED,ORIGINAI_V14_EVENT_INFECTIOUS,ORIGINAI_V14_EVENT_RECOVERED,
 ORIGINAI_V14_EVENT_IMMUNITY_ENDED,ORIGINAI_V14_EVENT_TREATED,ORIGINAI_V14_EVENT_EXPOSED_ENDED,ORIGINAI_V14_EVENT_INFECTIOUS_ENDED,ORIGINAI_V14_EVENT_RECOVERED_ENDED};
typedef struct {uint64_t actor,source_actor;int32_t exposed_x,exposed_y;uint32_t stage,case_present,source,exposed_day,infectious_present,infectious_day,recovered_present,recovered_day,immune_until,treated_days;} OriginAIDiseaseV14;
typedef struct {uint32_t stages[4];} OriginAIDiseasePopulationV14; /* S,E,I,R actual living humans */
typedef struct {uint64_t counts[9],oldest,newest;uint32_t retained;} OriginAIDiseaseEventsV14;
typedef struct {uint64_t id,actor,peer;uint32_t day,kind;} OriginAIDiseaseEventV14;
enum {ORIGINAI_V14_SANITATION_OPEN=1,ORIGINAI_V14_SANITATION_COMPLETED,ORIGINAI_V14_SANITATION_CANCELLED,ORIGINAI_V14_SANITATION_EXPIRED};
typedef struct {uint64_t id,settlement,proposer,worker;uint32_t posted_day,status,ended_present,ended_day,refusals;} OriginAISanitationV14;
typedef struct {uint64_t spent_total;uint32_t active,next_day_active,reserved;} OriginAISanitationServiceV14;
uint32_t originai_v14_ecology_cells(OriginAIWorldV14*,uint32_t*);
uint32_t originai_v14_ecology(OriginAIWorldV14*,int32_t chunk_x,int32_t chunk_y,OriginAIEcologyV14*);
uint32_t originai_v14_disease(OriginAIWorldV14*,uint64_t actor,OriginAIDiseaseV14*);
uint32_t originai_v14_disease_population(OriginAIWorldV14*,OriginAIDiseasePopulationV14*);
uint32_t originai_v14_disease_events(OriginAIWorldV14*,OriginAIDiseaseEventsV14*);
uint32_t originai_v14_disease_event(OriginAIWorldV14*,uint64_t event,OriginAIDiseaseEventV14*);
uint32_t originai_v14_sanitation_count(OriginAIWorldV14*,uint32_t*);
uint32_t originai_v14_offer_sanitation(OriginAIWorldV14*,uint64_t actor,uint64_t settlement,uint64_t* job);
uint32_t originai_v14_cancel_sanitation(OriginAIWorldV14*,uint64_t actor,uint64_t job);
uint32_t originai_v14_sanitation(OriginAIWorldV14*,uint64_t job,OriginAISanitationV14*);
uint32_t originai_v14_sanitation_service(OriginAIWorldV14*,uint64_t settlement,OriginAISanitationServiceV14*);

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
} OriginAICheckpointSlotV14;
typedef struct {
    OriginAICheckpointSlotV14 slots[2],selected;
    uint64_t prior_generation;
    uint32_t selected_present,selected_slot,invalid_peer,durability_uncertain;
} OriginAICheckpointReportV14;
uint32_t originai_v14_checkpoint_save(OriginAIWorldV14*,const uint8_t*,uint32_t,OriginAICheckpointReportV14*);
uint32_t originai_v14_checkpoint_load(const uint8_t*,uint32_t,OriginAIWorldV14**,OriginAICheckpointReportV14*);
uint32_t originai_v14_checkpoint_inspect(const uint8_t*,uint32_t,OriginAICheckpointReportV14*);

/* Cargo is a voluntary actor-owned nonperishable gift, not trade or forced labor.
 * Resource must be Wood, Stone or Fiber; 1..20 units. Driver's inventory
 * becomes reserved until physically accepted at the destination or restored.
 * Successful offer may still produce CarrierRefused, inspect job to determine.
 */
#define ORIGINAI_V14_CARGO_CARRIER_REFUSED 1u
#define ORIGINAI_V14_CARGO_OUTBOUND 2u
#define ORIGINAI_V14_CARGO_DELIVERED 3u
#define ORIGINAI_V14_CARGO_RECEIVER_REFUSED 4u
#define ORIGINAI_V14_CARGO_DESTINATION_FULL 5u
#define ORIGINAI_V14_CARGO_ABANDONED 6u
#define ORIGINAI_V14_CARGO_PARTICIPANT_ENDED 7u
typedef struct{
    uint64_t id,actor,receiver,source,destination;
    uint32_t resource,amount,posted_day,route_steps,consent,status,ended_present,ended_day;
    int32_t end_x,end_y;
    uint32_t receiver_present;
} OriginAICargoV14;
typedef struct{uint64_t delivered[6];} OriginAICargoTotalsV14;
uint32_t originai_v14_offer_cargo(OriginAIWorldV14*,uint64_t,uint64_t,uint32_t,uint32_t,uint64_t*);
uint32_t originai_v14_cancel_cargo(OriginAIWorldV14*,uint64_t);
uint32_t originai_v14_cargo_count(OriginAIWorldV14*,uint32_t*);
uint32_t originai_v14_cargo(OriginAIWorldV14*,uint64_t,OriginAICargoV14*);
uint32_t originai_v14_cargo_totals(OriginAIWorldV14*,OriginAICargoTotalsV14*);

/* Optional autonomous gifts. Disabled by default; disabling prevents new
 * observed-contact based offers but does not cancel already active deliveries.
 * Contact is a bounded remembered actual encounter, not a current remote lookup.
 * No direct API can inject contact or set an actor's consent.
 */
typedef struct{uint32_t enabled,remembered_contacts;} OriginAICargoAutonomyV14;
typedef struct{uint64_t peer,settlement;uint32_t observed_day,present;} OriginAICargoContactV14;
typedef struct{uint32_t autonomous,contact_present,contact_day;} OriginAICargoProvenanceV14;
uint32_t originai_v14_set_cargo_autonomy(OriginAIWorldV14*,uint32_t);
uint32_t originai_v14_cargo_autonomy(OriginAIWorldV14*,OriginAICargoAutonomyV14*);
uint32_t originai_v14_cargo_contact(OriginAIWorldV14*,uint64_t,OriginAICargoContactV14*);
uint32_t originai_v14_cargo_provenance(OriginAIWorldV14*,uint64_t,OriginAICargoProvenanceV14*);

/* Explicit synthetic evidence reserve; default and canonical strictly 100k.
 * Initial and simultaneous living cap remain 100k. Caller chooses a lifetime
 * record limit 100001..110000 once before simulated time starts. No device
 * RAM/serialization guarantee; Capacity remains an explicit possible result.
 */
#define ORIGINAI_V14_MAX_SYNTHETIC_RECORDS 110000u
typedef struct{uint32_t total_records,living,ready_births,initial_limit,living_limit,lifetime_limit,opted_in;} OriginAIRecordCapacityV14;
uint32_t originai_v14_create_reserved(uint64_t seed,uint32_t count,uint32_t record_limit,OriginAIWorldV14**);
uint32_t originai_v14_configure_record_limit(OriginAIWorldV14*,uint32_t);
uint32_t originai_v14_record_capacity(OriginAIWorldV14*,OriginAIRecordCapacityV14*);

/* Spatial-11 state, compact OAI12D dictionary wire. Optional autonomous
 * founding/local join disabled by default; actual vacancy lifecycle always
 * tracked in spatial11. No automatic enrollment, new people or removed stock.
 * Dates with present==0 are unknown/absent (not necessarily day0). Abandoned
 * means at least 30 observed days with no members, not destruction. */
#define ORIGINAI_V14_SETTLEMENT_OCCUPIED 1u
#define ORIGINAI_V14_SETTLEMENT_VACANT 2u
#define ORIGINAI_V14_SETTLEMENT_ABANDONED 3u
typedef struct{
    uint64_t settlement;
    uint32_t residents,status,founded_present,founded_day,autonomous_founder,empty_present,empty_since,
      abandoned_present,abandoned_since,last_abandoned_present,last_abandoned_day,last_reoccupied_present,last_reoccupied_day,abandonments,reoccupations;
} OriginAISettlementLifecycleV14;
typedef struct{uint32_t occupied,vacant,abandoned;} OriginAISettlementLifecycleCountsV14;
uint32_t originai_v14_set_settlement_autonomy(OriginAIWorldV14*,uint32_t);
uint32_t originai_v14_settlement_autonomy(OriginAIWorldV14*,uint32_t*);
uint32_t originai_v14_settlement_lifecycle(OriginAIWorldV14*,uint64_t,OriginAISettlementLifecycleV14*);
uint32_t originai_v14_settlement_lifecycle_counts(OriginAIWorldV14*,OriginAISettlementLifecycleCountsV14*);

/* Local storm inundation game proxy, not water depth or engineering.
 * 0 none; 1 mild; 2 substantial; 3 severe. An absent record for a known
 * settlement returns present=0 and zero totals (no fabricated history). */
typedef struct {
    uint64_t settlement,food_spoiled_total,crop_health_lost_total,structure_wear_total;
    uint32_t present,last_day,last_severity,affected_days,failed_crops_total;
    uint32_t last_food_spoiled,last_crop_health_lost,last_crop_failed,last_structure_wear;
} OriginAIInundationV14;
uint32_t originai_v14_inundation_at(OriginAIWorldV14 *world,int32_t x,int32_t y,uint32_t day,uint32_t *out);
uint32_t originai_v14_inundation_record(OriginAIWorldV14 *world,uint64_t settlement,OriginAIInundationV14 *out);
uint32_t originai_v14_inundation_record_count(OriginAIWorldV14 *world,uint32_t *out);

/* Abstract fictional game care. Only actual mutually willing adult
 * assistance consuming owned Medicine emits an aid event; no setter for
 * injury, willingness, treatment, or price. Latest 256 completed events,
 * lifetime totals retained. Missing donor record for known actor => present0. */
typedef struct {uint64_t total,oldest_event,newest_event;uint32_t donors,retained;} OriginAIMedicalAidSummaryV14;
typedef struct {
    uint64_t id,donor,patient;uint32_t day;int32_t x,y;
    uint32_t donor_before,injury_before,illness_before;
} OriginAIMedicalAidEventV14;
typedef struct {uint64_t actor,donated;uint32_t present,last_day;} OriginAIMedicalDonorV14;
typedef struct {
    uint64_t actor;uint32_t day,health,injury,illness,injury_recovered,illness_recovered,medicine_used;
} OriginAIMedicalVitalsV14;
uint32_t originai_v14_medical_aid_summary(OriginAIWorldV14*,OriginAIMedicalAidSummaryV14*);
uint32_t originai_v14_medical_aid_event(OriginAIWorldV14*,uint64_t id,OriginAIMedicalAidEventV14*);
uint32_t originai_v14_medical_donor(OriginAIWorldV14*,uint64_t actor,OriginAIMedicalDonorV14*);
uint32_t originai_v14_medical_vitals(OriginAIWorldV14*,uint64_t actor,OriginAIMedicalVitalsV14*);


/* Optional autonomous co-located proposals; default disabled. Uses the
 * original v6 reservation and independent maker/receiver valuation. No
 * price, currency, explicit force or implicit new market. Disable stops
 * new proposals, preserving existing pending contract/cancel semantics. */
typedef struct {uint32_t enabled,proposed,distinct_makers,pending,accepted,closed_without_exchange,history_limit;} OriginAIAutoBarterSummaryV14;
typedef struct {uint64_t offer;uint32_t autonomous,posted_day;int32_t x,y;} OriginAIAutoBarterProvenanceV14;
typedef struct {uint64_t maker;uint32_t present,last_offer_day;} OriginAIAutoBarterMakerV14;
uint32_t originai_v14_set_auto_barter(OriginAIWorldV14*,uint32_t enabled);
uint32_t originai_v14_auto_barter_summary(OriginAIWorldV14*,OriginAIAutoBarterSummaryV14*);
uint32_t originai_v14_auto_barter_provenance(OriginAIWorldV14*,uint64_t offer,OriginAIAutoBarterProvenanceV14*);
uint32_t originai_v14_auto_barter_maker(OriginAIWorldV14*,uint64_t maker,OriginAIAutoBarterMakerV14*);


#ifdef __cplusplus
}
#endif
#endif

