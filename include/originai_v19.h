#ifndef ORIGINAI_V19_H
#define ORIGINAI_V19_H
#include "originai_v4.h"
#ifdef __cplusplus
extern "C" {
#endif
/* Opaque v19 world; exclusive caller ownership, no internal pointers returned.
 * No API sets romantic choices, consent, conception, pregnancy or parentage.
 * Generic statuses 0..8 match v4; migration 9..12 match v4 categories.
 * All pregnancy/relationship events are abstract fictional simulation records. */
typedef struct OriginAIWorldV19 OriginAIWorldV19;
enum { ORIGINAI_V19_OK=0,ORIGINAI_V19_INVALID=1,ORIGINAI_V19_INTERNAL=2,ORIGINAI_V19_BUSY=3,ORIGINAI_V19_CAPACITY=4,
       ORIGINAI_V19_NO_ROUTE=5,ORIGINAI_V19_INSUFFICIENT=6,ORIGINAI_V19_UNRESOLVED_CANON=7,ORIGINAI_V19_BAD_SAVE=8,
       ORIGINAI_V19_NONSPATIAL_HISTORY=9,ORIGINAI_V19_UNSAFE_BOUNDARY=10,ORIGINAI_V19_ALREADY_MODERN=11,ORIGINAI_V19_NOT_CANONICAL=12 };
enum { ORIGINAI_V19_CANONICAL=0,ORIGINAI_V19_SYNTHETIC_REGION=1,ORIGINAI_V19_COMPACT=0,ORIGINAI_V19_JSON=1 };
enum { ORIGINAI_V19_INFANT=1,ORIGINAI_V19_YOUNG_CHILD,ORIGINAI_V19_CHILD,ORIGINAI_V19_ADOLESCENT,ORIGINAI_V19_ADULT,ORIGINAI_V19_ELDER };
enum { ORIGINAI_V19_GESTATIONAL=1,ORIGINAI_V19_DONOR=2,ORIGINAI_V19_ROLE_UNSPECIFIED=3 };
enum { ORIGINAI_V19_GATE_ELIGIBLE=1,ORIGINAI_V19_GATE_NOT_HUMAN,ORIGINAI_V19_GATE_NOT_ADULT,ORIGINAI_V19_GATE_NOT_LIVING,
       ORIGINAI_V19_GATE_CLOSE_KIN,ORIGINAI_V19_GATE_NOT_MUTUAL_LOVE,ORIGINAI_V19_GATE_NOT_SHARED_INTENT,ORIGINAI_V19_GATE_INCOMPATIBLE,
       ORIGINAI_V19_GATE_HEALTH_OR_NEEDS,ORIGINAI_V19_GATE_NOT_COLOCATED,ORIGINAI_V19_GATE_STALE_INTENT,ORIGINAI_V19_GATE_RECENT_COERCION };
enum { ORIGINAI_V19_PREGNANCY_ONGOING=1,ORIGINAI_V19_PREGNANCY_READY=2,ORIGINAI_V19_PREGNANCY_BORN=3,ORIGINAI_V19_PREGNANCY_LOST=4 };
enum { ORIGINAI_V19_EVENT_INTEREST=1,ORIGINAI_V19_EVENT_LOVE,ORIGINAI_V19_EVENT_PARENT_INTENT,ORIGINAI_V19_EVENT_GUARDIAN_ACCEPTED,
       ORIGINAI_V19_EVENT_GUARDIAN_REFUSED,ORIGINAI_V19_EVENT_CARE,ORIGINAI_V19_EVENT_COERCION_REFUSED,ORIGINAI_V19_EVENT_CONCEIVED,
       ORIGINAI_V19_EVENT_PREGNANCY_LOST,ORIGINAI_V19_EVENT_BIRTH,ORIGINAI_V19_EVENT_LIFE_ENDED,ORIGINAI_V19_EVENT_COMMITMENT };
typedef OriginAIPopulationV4 OriginAIPopulationV19;
typedef OriginAIEntityV4 OriginAIEntityV19;
typedef OriginAIChunkV4 OriginAIChunkV19;
typedef OriginAISettlementV4 OriginAISettlementV19;
typedef OriginAIExecutionV4 OriginAIExecutionV19;
typedef struct {
    uint64_t id,parents[2],guardians[2];
    uint32_t age,stage,role,romantic_drive,parenthood_drive,relationship_count,birth_present,birth_day,guardian_count,former_guardian_count;
} OriginAIHumanV19;
typedef struct {
    uint64_t peer;
    uint32_t meetings,attraction,affection,trust,first_contact,last_contact,choice,choice_day,parenthood,parenthood_day,mutual,commitment,commitment_day,mutual_commitment;
} OriginAIRomanceV19;
typedef struct {
    uint64_t id,gestator,donor,child;
    uint32_t present,status,conceived_day,due_day,updated_day,finished_day,risk,nutrition_deficits,intent_days[2],parent_ages[2];
} OriginAIPregnancyV19;
typedef struct {uint64_t id,actor,peer;uint32_t day,kind,amount;} OriginAIFamilyEventV19;
/* Coalesced total counts for all 12 event kinds; latest 256 event IDs retained. */
typedef struct {uint64_t counts[12],oldest_id,newest_id;uint32_t retained;} OriginAIFamilyEventsV19;
typedef struct {uint64_t attempts,failed,pregnancies;} OriginAIConceptionsV19;
typedef struct {OriginAIProgressV4 core;uint32_t births;uint64_t family_events;} OriginAIProgressV19;
typedef struct {
    uint32_t source_version,spatial_version,completed_day,pending_days,entity_records,initialized_positions;
    uint8_t source_hash[64],spatial_hash[64];
} OriginAIUpgradeV19;
uint32_t originai_v19_version(void);
uint32_t originai_v19_create(uint64_t seed,uint32_t mode,uint32_t count,OriginAIWorldV19 **out);
uint32_t originai_v19_close(OriginAIWorldV19 *world);
uint32_t originai_v19_population(OriginAIWorldV19 *world,OriginAIPopulationV19 *out);
uint32_t originai_v19_advance(OriginAIWorldV19 *world,uint32_t days,uint32_t budget,OriginAIProgressV19 *out);
uint32_t originai_v19_entity(OriginAIWorldV19 *world,uint64_t id,OriginAIEntityV19 *out);
uint32_t originai_v19_human(OriginAIWorldV19 *world,uint64_t id,OriginAIHumanV19 *out);
/* Neutral procedural parameters 0..100, not a medical or genetic-health score.
 * founder_lineage_mask records only which canonical founder roots contributed. */
typedef struct {uint64_t appearance_seed;uint32_t physical[8],temperament[5],founder_lineage_mask;} OriginAIHumanGenomeV19;
uint32_t originai_v19_genome(OriginAIWorldV19 *world,uint64_t id,OriginAIHumanGenomeV19 *out);
uint32_t originai_v19_bottleneck_unresolved(OriginAIWorldV19 *world,uint32_t *out);
uint32_t originai_v19_former_guardian(OriginAIWorldV19 *world,uint64_t actor,uint32_t index,uint64_t *out);
uint32_t originai_v19_romance(OriginAIWorldV19 *world,uint64_t id,uint32_t index,OriginAIRomanceV19 *out);
/* Eligibility query only; success is not conception, which requires actual
 * independent NPC interaction and deterministic probabilistic biological checks. */
uint32_t originai_v19_parenthood_gate(OriginAIWorldV19 *world,uint64_t a,uint64_t b,uint32_t *out);
uint32_t originai_v19_offer_guardianship(OriginAIWorldV19 *world,uint64_t adult,uint64_t child,uint32_t *reply);
/* Abusive directive is refused, causes bounded affect, never sets consent. */
uint32_t originai_v19_refuse_coercion(OriginAIWorldV19 *world,uint64_t a,uint64_t b);
uint32_t originai_v19_conceptions(OriginAIWorldV19 *world,OriginAIConceptionsV19 *out);
uint32_t originai_v19_pregnancy(OriginAIWorldV19 *world,uint64_t id,OriginAIPregnancyV19 *out);
uint32_t originai_v19_active_pregnancy(OriginAIWorldV19 *world,uint64_t actor,OriginAIPregnancyV19 *out);
uint32_t originai_v19_family_events(OriginAIWorldV19 *world,OriginAIFamilyEventsV19 *out);
uint32_t originai_v19_family_event(OriginAIWorldV19 *world,uint64_t event_id,OriginAIFamilyEventV19 *out);
uint32_t originai_v19_interest(OriginAIWorldV19 *world,uint32_t enabled,int32_t x,int32_t y,uint32_t detailed,uint32_t local,uint32_t settlement,uint32_t regional);
uint32_t originai_v19_gather(OriginAIWorldV19 *world,uint64_t actor,uint32_t r,uint32_t amount);
uint32_t originai_v19_transfer(OriginAIWorldV19 *world,uint64_t from,uint64_t to,uint32_t r,uint32_t amount);
uint32_t originai_v19_deposit(OriginAIWorldV19 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount);
uint32_t originai_v19_withdraw(OriginAIWorldV19 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount);
uint32_t originai_v19_build(OriginAIWorldV19 *world,uint64_t actor,uint64_t settlement,uint32_t kind);
uint32_t originai_v19_cancel_build(OriginAIWorldV19 *world,uint64_t actor,uint64_t settlement);
uint32_t originai_v19_spawn_synthetic(OriginAIWorldV19 *world,uint32_t kind,uint32_t detail,uint32_t age,int32_t x,int32_t y,uint64_t *out);
uint32_t originai_v19_retire_synthetic(OriginAIWorldV19 *world,uint64_t id);
uint32_t originai_v19_establish(OriginAIWorldV19 *world,uint64_t actor,const uint8_t *name,uint32_t len,uint64_t *out);
uint32_t originai_v19_invite(OriginAIWorldV19 *world,uint64_t settlement,uint64_t actor,uint32_t *accepted);
uint32_t originai_v19_leave(OriginAIWorldV19 *world,uint64_t actor);
uint32_t originai_v19_offer_travel(OriginAIWorldV19 *world,uint64_t actor,int32_t x,int32_t y,uint32_t *reply);
uint32_t originai_v19_offer_migration(OriginAIWorldV19 *world,uint64_t actor,uint64_t destination,uint32_t *reply);
uint32_t originai_v19_post_supply(OriginAIWorldV19 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount,uint32_t priority,uint64_t *out);
uint32_t originai_v19_cancel_supply(OriginAIWorldV19 *world,uint64_t actor,uint64_t task);
uint32_t originai_v19_abandon_task(OriginAIWorldV19 *world,uint64_t actor);
uint32_t originai_v19_chunk(OriginAIWorldV19 *world,int32_t x,int32_t y,OriginAIChunkV19 *out);
uint32_t originai_v19_settlement(OriginAIWorldV19 *world,uint64_t id,OriginAISettlementV19 *out);
uint32_t originai_v19_execution(OriginAIWorldV19 *world,OriginAIExecutionV19 *out);
uint32_t originai_v19_set_workers(OriginAIWorldV19 *world,uint32_t count); /* only1 */
uint32_t originai_v19_clear_caches(OriginAIWorldV19 *world);
uint32_t originai_v19_hash(OriginAIWorldV19 *world,uint8_t out[64]);
/* Compact format=0, plain=1. NULL buffer+capacity0 queries required size.
 * Too-small buffer unchanged, required size written. Explicit migration only. */
uint32_t originai_v19_save(OriginAIWorldV19 *world,uint32_t format,uint8_t *buffer,uint32_t capacity,uint32_t *out_len);
uint32_t originai_v19_load(const uint8_t *bytes,uint32_t len,OriginAIWorldV19 **out);
uint32_t originai_v19_migrate(const uint8_t *bytes,uint32_t len,OriginAIWorldV19 **out,OriginAIUpgradeV19 *receipt);
/* v6 indexed goods and recipes. IDs are zero-based and stable in this ABI.
 * No direct inventory mutation, forced labor or instant construction operation. */
#define ORIGINAI_V19_GOODS_COUNT 15u
enum {ORIGINAI_V19_HAND_TOOL=0,ORIGINAI_V19_SPLIT_TIMBER,ORIGINAI_V19_WOOD_OFFCUT,ORIGINAI_V19_DRESSED_STONE,
 ORIGINAI_V19_STONE_RUBBLE,ORIGINAI_V19_CORDAGE,ORIGINAI_V19_FIBER_RESIDUE,ORIGINAI_V19_TOOL_SCRAP,ORIGINAI_V19_FUEL,
 ORIGINAI_V19_AGGREGATE,ORIGINAI_V19_ORGANIC_WASTE,ORIGINAI_V19_COMPOST,ORIGINAI_V19_CROP_SEED,ORIGINAI_V19_POTABLE_WATER,ORIGINAI_V19_ASH};
enum {ORIGINAI_V19_RECIPE_TOOL=0,ORIGINAI_V19_RECIPE_SPLIT_TIMBER,ORIGINAI_V19_RECIPE_DRESS_STONE,ORIGINAI_V19_RECIPE_TWIST_FIBER,
 ORIGINAI_V19_RECIPE_RECOVER_FUEL,ORIGINAI_V19_RECIPE_RECOVER_AGGREGATE,ORIGINAI_V19_RECIPE_COMPOST,ORIGINAI_V19_RECIPE_RECOVER_TOOL_PARTS,
 ORIGINAI_V19_RECIPE_REPAIR_SHELTER,ORIGINAI_V19_RECIPE_REPAIR_STORAGE,ORIGINAI_V19_RECIPE_DEMOLISH_SHELTER,ORIGINAI_V19_RECIPE_DEMOLISH_STORAGE,
 ORIGINAI_V19_RECIPE_SELECT_SEED,ORIGINAI_V19_RECIPE_PLANT_CROP,ORIGINAI_V19_RECIPE_HARVEST_CROP,ORIGINAI_V19_RECIPE_TREAT_WATER,ORIGINAI_V19_RECIPE_HEAT_CAMP};
enum {ORIGINAI_V19_PROCESS_OPEN=1,ORIGINAI_V19_PROCESS_COMPLETE=2,ORIGINAI_V19_PROCESS_CANCELLED=3};
typedef struct {uint32_t raw[6],input[15],output[15],labor,skill,needs_tool,special;} OriginAIRecipeV19;
typedef struct {uint64_t id,settlement,worker;
 uint32_t recipe,state,priority,posted_day,progress,required,lease_until,refusals,releases,result_units,raw[6],goods[15];} OriginAIProcessingV19;
typedef struct {uint32_t amounts[15],tool_uses,food_exposure;uint64_t spoiled;} OriginAIGoodsV19;
typedef struct {uint64_t raw_processed[6],raw_spoiled[6],created[15],used[15],structural_inputs[6],structural_salvage[6],structural_discard[6],
 sown_seeds,failed_crops,cultivated_food,irrigation_water,potable_consumed;} OriginAIEconomyTotalsV19;
typedef struct {uint32_t present,durability,built_day,last_inspection,repairs,material[6];} OriginAIConditionV19;
typedef struct {uint32_t present,planted_day,last_growth_day,growth,moisture,health,fertility,irrigated,dry_days,ripe,yield_units;} OriginAICropV19;
typedef struct {uint32_t last_heat_day,heat_jobs,treatment_jobs;} OriginAIUtilityV19;
uint32_t originai_v19_recipe(OriginAIWorldV19*,uint32_t,OriginAIRecipeV19*);
uint32_t originai_v19_processing_count(OriginAIWorldV19*,uint32_t*);
uint32_t originai_v19_offer_processing(OriginAIWorldV19*,uint64_t actor,uint64_t settlement,uint32_t recipe,uint32_t priority,uint64_t* job);
uint32_t originai_v19_cancel_processing(OriginAIWorldV19*,uint64_t actor,uint64_t job);
uint32_t originai_v19_processing(OriginAIWorldV19*,uint64_t job,OriginAIProcessingV19*);
uint32_t originai_v19_goods(OriginAIWorldV19*,uint64_t settlement,OriginAIGoodsV19*);
uint32_t originai_v19_personal_goods(OriginAIWorldV19*,uint64_t actor,OriginAIGoodsV19*);
uint32_t originai_v19_withdraw_good(OriginAIWorldV19*,uint64_t actor,uint64_t settlement,uint32_t good,uint32_t amount);
uint32_t originai_v19_deposit_good(OriginAIWorldV19*,uint64_t actor,uint64_t settlement,uint32_t good,uint32_t amount);
uint32_t originai_v19_transfer_good(OriginAIWorldV19*,uint64_t from,uint64_t to,uint32_t good,uint32_t amount);
uint32_t originai_v19_economy_totals(OriginAIWorldV19*,OriginAIEconomyTotalsV19*);
uint32_t originai_v19_condition(OriginAIWorldV19*,uint64_t settlement,uint32_t kind,OriginAIConditionV19*);
uint32_t originai_v19_crop(OriginAIWorldV19*,uint64_t settlement,OriginAICropV19*);
uint32_t originai_v19_utilities(OriginAIWorldV19*,uint64_t settlement,OriginAIUtilityV19*);


/* Optional additive reciprocal barter. Receiver consent occurs only during
 * its autonomous daily step, never through a force-accept setter. */
enum {ORIGINAI_V19_BARTER_RAW=0,ORIGINAI_V19_BARTER_GOOD=1};
enum {ORIGINAI_V19_BARTER_PENDING=1,ORIGINAI_V19_BARTER_ACCEPTED,ORIGINAI_V19_BARTER_MAKER_REFUSED,
 ORIGINAI_V19_BARTER_RECEIVER_REFUSED,ORIGINAI_V19_BARTER_UNAVAILABLE,ORIGINAI_V19_BARTER_CANCELLED,
 ORIGINAI_V19_BARTER_EXPIRED,ORIGINAI_V19_BARTER_SEPARATED,ORIGINAI_V19_BARTER_PARTICIPANT_ENDED};
typedef struct {uint32_t kind,asset,amount;} OriginAIBarterLegV19;
typedef struct {uint64_t id,maker,receiver;OriginAIBarterLegV19 offered,requested;uint32_t posted_day,expires_day,resolved,resolved_day,status;} OriginAIBarterV19;
uint32_t originai_v19_barter_count(OriginAIWorldV19*,uint32_t*);
uint32_t originai_v19_offer_barter(OriginAIWorldV19*,uint64_t maker,uint64_t receiver,uint32_t offered_kind,uint32_t offered_asset,uint32_t offered_amount,uint32_t requested_kind,uint32_t requested_asset,uint32_t requested_amount,uint64_t* offer);
uint32_t originai_v19_cancel_barter(OriginAIWorldV19*,uint64_t maker,uint64_t offer);
uint32_t originai_v19_barter(OriginAIWorldV19*,uint64_t offer,OriginAIBarterV19*);


/* Community institutions, actual ballots and learned shared practice.
 * No C call elects a leader, casts a vote, assigns a belief or forces participation. */
enum {ORIGINAI_V19_POLICY_BALANCED=0,ORIGINAI_V19_POLICY_FOOD_RESERVE,ORIGINAI_V19_POLICY_WATER_RESERVE};
enum {ORIGINAI_V19_COUNCIL_FORMED=0,ORIGINAI_V19_COUNCIL_JOINED,ORIGINAI_V19_COUNCIL_DEPARTED,ORIGINAI_V19_ELECTION_OPENED,
 ORIGINAI_V19_ELECTED,ORIGINAI_V19_ELECTION_FAILED,ORIGINAI_V19_LEADER_ENDED,ORIGINAI_V19_POLICY_PROPOSED,ORIGINAI_V19_POLICY_ADOPTED,ORIGINAI_V19_POLICY_REJECTED};
enum {ORIGINAI_V19_PRACTICE_AID=0,ORIGINAI_V19_PRACTICE_TEACHING=1};
typedef struct {
 uint64_t settlement,organizer,leader;
 uint32_t formed_day,members,opted_out,term_ends,next_election,election_present,election_closes,candidates,election_votes,last_election_day,last_electorate;
 uint64_t last_winner;
 uint32_t last_votes,confidence,policy,policy_ballot_present,proposed_policy,policy_closes,policy_votes,last_policy_day,last_policy_adopted;
 uint64_t adopted_policies,rejected_policies;
 uint32_t present;
} OriginAICouncilV19;
typedef struct {uint64_t voter,candidate;uint32_t yes;} OriginAIVoteV19;
typedef struct {uint64_t id,settlement,actor;uint32_t day,kind,amount;} OriginAICouncilEventV19;
typedef struct {uint64_t counts[10],oldest,newest;uint32_t retained;} OriginAICouncilEventsV19;
typedef struct {uint64_t origin_settlement,learned_from;uint32_t level,evidence_days,transmissions,last_present,last_observed;} OriginAIPracticeV19;
typedef struct {OriginAIPracticeV19 practices[2];} OriginAIPersonCultureV19;
typedef struct {uint64_t participation_days[2],transmitted[2],cross_community_exposures[2];} OriginAICommunityCultureV19;
uint32_t originai_v19_form_council(OriginAIWorldV19*,uint64_t actor,uint64_t settlement);
uint32_t originai_v19_propose_policy(OriginAIWorldV19*,uint64_t actor,uint64_t settlement,uint32_t policy);
uint32_t originai_v19_request_council_exit(OriginAIWorldV19*,uint64_t actor,uint64_t settlement,uint32_t* accepted);
uint32_t originai_v19_council(OriginAIWorldV19*,uint64_t settlement,OriginAICouncilV19*);
uint32_t originai_v19_council_member(OriginAIWorldV19*,uint64_t settlement,uint32_t index,uint64_t* actor);
/* last=0 active vote, last=1 most recent completed vote; no vote insertion API. */
uint32_t originai_v19_election_vote(OriginAIWorldV19*,uint64_t settlement,uint32_t last,uint32_t index,OriginAIVoteV19*);
uint32_t originai_v19_policy_vote(OriginAIWorldV19*,uint64_t settlement,uint32_t last,uint32_t index,OriginAIVoteV19*);
uint32_t originai_v19_council_events(OriginAIWorldV19*,OriginAICouncilEventsV19*);
uint32_t originai_v19_council_event(OriginAIWorldV19*,uint64_t event,OriginAICouncilEventV19*);
uint32_t originai_v19_person_culture(OriginAIWorldV19*,uint64_t actor,OriginAIPersonCultureV19*);
uint32_t originai_v19_community_culture(OriginAIWorldV19*,uint64_t settlement,OriginAICommunityCultureV19*);


/* Reciprocal welcome agreement only: physical elected-leader contact and
 * actual local majority ratification, not a forced treaty or relocation. */
enum {ORIGINAI_V19_TREATY_PENDING=1,ORIGINAI_V19_TREATY_LEADER_REFUSED,ORIGINAI_V19_TREATY_REJECTED,
 ORIGINAI_V19_TREATY_RATIFIED,ORIGINAI_V19_TREATY_EXPIRED,ORIGINAI_V19_TREATY_DISSOLVED};
typedef struct {
 uint64_t id,settlements[2],leaders[2];int32_t contact_x,contact_y;
 uint32_t posted_day,closes_day,status,resolved_present,resolved_day,ratified_present,ratified_day,ends_day,electorate[2],votes[2],active;
} OriginAITreatyV19;
uint32_t originai_v19_treaty_count(OriginAIWorldV19*,uint32_t*);
uint32_t originai_v19_propose_welcome_treaty(OriginAIWorldV19*,uint64_t leader_a,uint64_t leader_b,uint64_t* treaty);
uint32_t originai_v19_treaty(OriginAIWorldV19*,uint64_t treaty,OriginAITreatyV19*);
uint32_t originai_v19_treaty_vote(OriginAIWorldV19*,uint64_t treaty,uint32_t side,uint32_t index,OriginAIVoteV19*);

/* Real bounded survey expeditions consume actor-owned daily supplies and
 * only report physically observed procedural raw-resource stock. Archived data
 * does not guarantee current stock. Research uses actual comparative trials. */
enum {ORIGINAI_V19_EXPEDITION_REFUSED=1,ORIGINAI_V19_EXPEDITION_OUTBOUND,ORIGINAI_V19_EXPEDITION_SURVEYING,
 ORIGINAI_V19_EXPEDITION_RETURNING,ORIGINAI_V19_EXPEDITION_COMPLETED,ORIGINAI_V19_EXPEDITION_ABANDONED,ORIGINAI_V19_EXPEDITION_PARTICIPANT_ENDED};
enum {ORIGINAI_V19_RESEARCH_OPEN=1,ORIGINAI_V19_RESEARCH_VALIDATED,ORIGINAI_V19_RESEARCH_FAILED,ORIGINAI_V19_RESEARCH_CANCELLED,ORIGINAI_V19_RESEARCH_EXPIRED};
typedef struct {uint64_t expedition,observer,settlement,available,capacity;int32_t x,y;uint32_t resource,terrain,day,present;} OriginAIObservationV19;
typedef struct {
 uint64_t id,actor,settlement;int32_t x,y;uint32_t resource,posted_day,route_steps,supply_required,initial_food,initial_water,
 consent,status,arrived_present,arrived_day,ended_present,ended_day,required_survey_days,survey_progress,food_used,water_used,aborted;
 OriginAIObservationV19 observation;
} OriginAIExpeditionV19;
typedef struct {
 uint64_t id,settlement,proposer,observations[2],lead,trial_workers[2],trial_samples[2],validator;
 uint32_t posted_day,status,progress,reserved[6],ended_present,ended_day,last_work_present,last_work_day,trial_present,refusals;
} OriginAIResearchV19;
typedef struct {uint64_t research;uint32_t learned_day,survey_days,present;} OriginAISurveyTechnologyV19;
uint32_t originai_v19_expedition_count(OriginAIWorldV19*,uint32_t*);
uint32_t originai_v19_offer_expedition(OriginAIWorldV19*,uint64_t actor,int32_t x,int32_t y,uint32_t resource,uint64_t* expedition);
uint32_t originai_v19_cancel_expedition(OriginAIWorldV19*,uint64_t actor);
uint32_t originai_v19_expedition(OriginAIWorldV19*,uint64_t expedition,OriginAIExpeditionV19*);
uint32_t originai_v19_archive_count(OriginAIWorldV19*,uint64_t settlement,uint32_t*);
uint32_t originai_v19_archive_observation(OriginAIWorldV19*,uint64_t settlement,uint32_t index,OriginAIObservationV19*);
uint32_t originai_v19_research_count(OriginAIWorldV19*,uint32_t*);
uint32_t originai_v19_propose_survey_research(OriginAIWorldV19*,uint64_t actor,uint64_t settlement,uint64_t first_expedition,uint64_t second_expedition,uint64_t* research);
uint32_t originai_v19_cancel_survey_research(OriginAIWorldV19*,uint64_t actor,uint64_t research);
uint32_t originai_v19_research(OriginAIWorldV19*,uint64_t research,OriginAIResearchV19*);
uint32_t originai_v19_survey_technology(OriginAIWorldV19*,uint64_t settlement,OriginAISurveyTechnologyV19*);

/* Optional strategic science priority, not a forced expedition/research.
 * Clearing stops future agenda proposals; existing expedition ownership remains. */
typedef struct {uint64_t settlement,proposer;int32_t target_x,target_y;uint32_t resource,configured_day,present;} OriginAIScienceAgendaV19;
uint32_t originai_v19_configure_science_agenda(OriginAIWorldV19*,uint64_t actor,uint64_t settlement,int32_t x,int32_t y,uint32_t resource);
uint32_t originai_v19_clear_science_agenda(OriginAIWorldV19*,uint64_t actor,uint64_t settlement);
uint32_t originai_v19_science_agenda(OriginAIWorldV19*,uint64_t settlement,OriginAIScienceAgendaV19*);

/* Optional emergent footpaths; no manual path creation or forced movement.
 * Counts reflect actual traversal; cost excludes dynamic weather penalty.
 * Present=0 for an untracked valid edge, enabled=0 before explicit enable. */
typedef struct {uint64_t traversals;int32_t from_x,from_y,to_x,to_y;uint32_t last_day,wear,present;} OriginAITrailEdgeV19;
typedef struct {uint64_t total_steps,omitted_steps;uint32_t recorded_edges,established_edges,enabled;} OriginAITrailSummaryV19;
uint32_t originai_v19_enable_footpaths(OriginAIWorldV19*);
uint32_t originai_v19_footpath_summary(OriginAIWorldV19*,OriginAITrailSummaryV19*);
uint32_t originai_v19_footpath(OriginAIWorldV19*,int32_t ax,int32_t ay,int32_t bx,int32_t by,OriginAITrailEdgeV19*);
uint32_t originai_v19_footpath_cost(OriginAIWorldV19*,int32_t ax,int32_t ay,int32_t bx,int32_t by,uint32_t* cost);

/* Biome support proxies 0..1000, not actual species populations. Effective
 * carrying capacity applies to new regeneration: physical stock may exceed it.
 * Ecology query is an engine projection, not automatic NPC knowledge. */
typedef struct {int32_t x,y;uint32_t day,known,vegetation,wildlife_support;uint64_t effective_capacity[6],available[6],harvested_since[6],damage[2],recovery[2];} OriginAIEcologyV19;
/* Fictional human game sickness only; no real pathogen or medical model. */
enum {ORIGINAI_V19_SUSCEPTIBLE=1,ORIGINAI_V19_EXPOSED,ORIGINAI_V19_INFECTIOUS,ORIGINAI_V19_RECOVERED};
enum {ORIGINAI_V19_EXPOSURE_NONE=0,ORIGINAI_V19_EXPOSURE_ENVIRONMENT,ORIGINAI_V19_EXPOSURE_LOCAL_CONTACT};
enum {ORIGINAI_V19_EVENT_ENV_EXPOSED=0,ORIGINAI_V19_EVENT_CONTACT_EXPOSED,ORIGINAI_V19_EVENT_INFECTIOUS,ORIGINAI_V19_EVENT_RECOVERED,
 ORIGINAI_V19_EVENT_IMMUNITY_ENDED,ORIGINAI_V19_EVENT_TREATED,ORIGINAI_V19_EVENT_EXPOSED_ENDED,ORIGINAI_V19_EVENT_INFECTIOUS_ENDED,ORIGINAI_V19_EVENT_RECOVERED_ENDED};
typedef struct {uint64_t actor,source_actor;int32_t exposed_x,exposed_y;uint32_t stage,case_present,source,exposed_day,infectious_present,infectious_day,recovered_present,recovered_day,immune_until,treated_days;} OriginAIDiseaseV19;
typedef struct {uint32_t stages[4];} OriginAIDiseasePopulationV19; /* S,E,I,R actual living humans */
typedef struct {uint64_t counts[9],oldest,newest;uint32_t retained;} OriginAIDiseaseEventsV19;
typedef struct {uint64_t id,actor,peer;uint32_t day,kind;} OriginAIDiseaseEventV19;
enum {ORIGINAI_V19_SANITATION_OPEN=1,ORIGINAI_V19_SANITATION_COMPLETED,ORIGINAI_V19_SANITATION_CANCELLED,ORIGINAI_V19_SANITATION_EXPIRED};
typedef struct {uint64_t id,settlement,proposer,worker;uint32_t posted_day,status,ended_present,ended_day,refusals;} OriginAISanitationV19;
typedef struct {uint64_t spent_total;uint32_t active,next_day_active,reserved;} OriginAISanitationServiceV19;
uint32_t originai_v19_ecology_cells(OriginAIWorldV19*,uint32_t*);
uint32_t originai_v19_ecology(OriginAIWorldV19*,int32_t chunk_x,int32_t chunk_y,OriginAIEcologyV19*);
uint32_t originai_v19_disease(OriginAIWorldV19*,uint64_t actor,OriginAIDiseaseV19*);
uint32_t originai_v19_disease_population(OriginAIWorldV19*,OriginAIDiseasePopulationV19*);
uint32_t originai_v19_disease_events(OriginAIWorldV19*,OriginAIDiseaseEventsV19*);
uint32_t originai_v19_disease_event(OriginAIWorldV19*,uint64_t event,OriginAIDiseaseEventV19*);
uint32_t originai_v19_sanitation_count(OriginAIWorldV19*,uint32_t*);
uint32_t originai_v19_offer_sanitation(OriginAIWorldV19*,uint64_t actor,uint64_t settlement,uint64_t* job);
uint32_t originai_v19_cancel_sanitation(OriginAIWorldV19*,uint64_t actor,uint64_t job);
uint32_t originai_v19_sanitation(OriginAIWorldV19*,uint64_t job,OriginAISanitationV19*);
uint32_t originai_v19_sanitation_service(OriginAIWorldV19*,uint64_t settlement,OriginAISanitationServiceV19*);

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
} OriginAICheckpointSlotV19;
typedef struct {
    OriginAICheckpointSlotV19 slots[2],selected;
    uint64_t prior_generation;
    uint32_t selected_present,selected_slot,invalid_peer,durability_uncertain;
} OriginAICheckpointReportV19;
uint32_t originai_v19_checkpoint_save(OriginAIWorldV19*,const uint8_t*,uint32_t,OriginAICheckpointReportV19*);
uint32_t originai_v19_checkpoint_load(const uint8_t*,uint32_t,OriginAIWorldV19**,OriginAICheckpointReportV19*);
uint32_t originai_v19_checkpoint_inspect(const uint8_t*,uint32_t,OriginAICheckpointReportV19*);

/* Cargo is a voluntary actor-owned nonperishable gift, not trade or forced labor.
 * Resource must be Wood, Stone or Fiber; 1..20 units. Driver's inventory
 * becomes reserved until physically accepted at the destination or restored.
 * Successful offer may still produce CarrierRefused, inspect job to determine.
 */
#define ORIGINAI_V19_CARGO_CARRIER_REFUSED 1u
#define ORIGINAI_V19_CARGO_OUTBOUND 2u
#define ORIGINAI_V19_CARGO_DELIVERED 3u
#define ORIGINAI_V19_CARGO_RECEIVER_REFUSED 4u
#define ORIGINAI_V19_CARGO_DESTINATION_FULL 5u
#define ORIGINAI_V19_CARGO_ABANDONED 6u
#define ORIGINAI_V19_CARGO_PARTICIPANT_ENDED 7u
typedef struct{
    uint64_t id,actor,receiver,source,destination;
    uint32_t resource,amount,posted_day,route_steps,consent,status,ended_present,ended_day;
    int32_t end_x,end_y;
    uint32_t receiver_present;
} OriginAICargoV19;
typedef struct{uint64_t delivered[6];} OriginAICargoTotalsV19;
uint32_t originai_v19_offer_cargo(OriginAIWorldV19*,uint64_t,uint64_t,uint32_t,uint32_t,uint64_t*);
uint32_t originai_v19_cancel_cargo(OriginAIWorldV19*,uint64_t);
uint32_t originai_v19_cargo_count(OriginAIWorldV19*,uint32_t*);
uint32_t originai_v19_cargo(OriginAIWorldV19*,uint64_t,OriginAICargoV19*);
uint32_t originai_v19_cargo_totals(OriginAIWorldV19*,OriginAICargoTotalsV19*);

/* Optional autonomous gifts. Disabled by default; disabling prevents new
 * observed-contact based offers but does not cancel already active deliveries.
 * Contact is a bounded remembered actual encounter, not a current remote lookup.
 * No direct API can inject contact or set an actor's consent.
 */
typedef struct{uint32_t enabled,remembered_contacts;} OriginAICargoAutonomyV19;
typedef struct{uint64_t peer,settlement;uint32_t observed_day,present;} OriginAICargoContactV19;
typedef struct{uint32_t autonomous,contact_present,contact_day;} OriginAICargoProvenanceV19;
uint32_t originai_v19_set_cargo_autonomy(OriginAIWorldV19*,uint32_t);
uint32_t originai_v19_cargo_autonomy(OriginAIWorldV19*,OriginAICargoAutonomyV19*);
uint32_t originai_v19_cargo_contact(OriginAIWorldV19*,uint64_t,OriginAICargoContactV19*);
uint32_t originai_v19_cargo_provenance(OriginAIWorldV19*,uint64_t,OriginAICargoProvenanceV19*);

/* Explicit synthetic evidence reserve; default and canonical strictly 100k.
 * Initial and simultaneous living cap remain 100k. Caller chooses a lifetime
 * record limit 100001..110000 once before simulated time starts. No device
 * RAM/serialization guarantee; Capacity remains an explicit possible result.
 */
#define ORIGINAI_V19_MAX_SYNTHETIC_RECORDS 110000u
typedef struct{uint32_t total_records,living,ready_births,initial_limit,living_limit,lifetime_limit,opted_in;} OriginAIRecordCapacityV19;
uint32_t originai_v19_create_reserved(uint64_t seed,uint32_t count,uint32_t record_limit,OriginAIWorldV19**);
uint32_t originai_v19_configure_record_limit(OriginAIWorldV19*,uint32_t);
uint32_t originai_v19_record_capacity(OriginAIWorldV19*,OriginAIRecordCapacityV19*);

/* Spatial-11 state, compact OAI12D dictionary wire. Optional autonomous
 * founding/local join disabled by default; actual vacancy lifecycle always
 * tracked in spatial11. No automatic enrollment, new people or removed stock.
 * Dates with present==0 are unknown/absent (not necessarily day0). Abandoned
 * means at least 30 observed days with no members, not destruction. */
#define ORIGINAI_V19_SETTLEMENT_OCCUPIED 1u
#define ORIGINAI_V19_SETTLEMENT_VACANT 2u
#define ORIGINAI_V19_SETTLEMENT_ABANDONED 3u
typedef struct{
    uint64_t settlement;
    uint32_t residents,status,founded_present,founded_day,autonomous_founder,empty_present,empty_since,
      abandoned_present,abandoned_since,last_abandoned_present,last_abandoned_day,last_reoccupied_present,last_reoccupied_day,abandonments,reoccupations;
} OriginAISettlementLifecycleV19;
typedef struct{uint32_t occupied,vacant,abandoned;} OriginAISettlementLifecycleCountsV19;
uint32_t originai_v19_set_settlement_autonomy(OriginAIWorldV19*,uint32_t);
uint32_t originai_v19_settlement_autonomy(OriginAIWorldV19*,uint32_t*);
uint32_t originai_v19_settlement_lifecycle(OriginAIWorldV19*,uint64_t,OriginAISettlementLifecycleV19*);
uint32_t originai_v19_settlement_lifecycle_counts(OriginAIWorldV19*,OriginAISettlementLifecycleCountsV19*);

/* Local storm inundation game proxy, not water depth or engineering.
 * 0 none; 1 mild; 2 substantial; 3 severe. An absent record for a known
 * settlement returns present=0 and zero totals (no fabricated history). */
typedef struct {
    uint64_t settlement,food_spoiled_total,crop_health_lost_total,structure_wear_total;
    uint32_t present,last_day,last_severity,affected_days,failed_crops_total;
    uint32_t last_food_spoiled,last_crop_health_lost,last_crop_failed,last_structure_wear;
} OriginAIInundationV19;
uint32_t originai_v19_inundation_at(OriginAIWorldV19 *world,int32_t x,int32_t y,uint32_t day,uint32_t *out);
uint32_t originai_v19_inundation_record(OriginAIWorldV19 *world,uint64_t settlement,OriginAIInundationV19 *out);
uint32_t originai_v19_inundation_record_count(OriginAIWorldV19 *world,uint32_t *out);

/* Abstract fictional game care. Only actual mutually willing adult
 * assistance consuming owned Medicine emits an aid event; no setter for
 * injury, willingness, treatment, or price. Latest 256 completed events,
 * lifetime totals retained. Missing donor record for known actor => present0. */
typedef struct {uint64_t total,oldest_event,newest_event;uint32_t donors,retained;} OriginAIMedicalAidSummaryV19;
typedef struct {
    uint64_t id,donor,patient;uint32_t day;int32_t x,y;
    uint32_t donor_before,injury_before,illness_before;
} OriginAIMedicalAidEventV19;
typedef struct {uint64_t actor,donated;uint32_t present,last_day;} OriginAIMedicalDonorV19;
typedef struct {
    uint64_t actor;uint32_t day,health,injury,illness,injury_recovered,illness_recovered,medicine_used;
} OriginAIMedicalVitalsV19;
uint32_t originai_v19_medical_aid_summary(OriginAIWorldV19*,OriginAIMedicalAidSummaryV19*);
uint32_t originai_v19_medical_aid_event(OriginAIWorldV19*,uint64_t id,OriginAIMedicalAidEventV19*);
uint32_t originai_v19_medical_donor(OriginAIWorldV19*,uint64_t actor,OriginAIMedicalDonorV19*);
uint32_t originai_v19_medical_vitals(OriginAIWorldV19*,uint64_t actor,OriginAIMedicalVitalsV19*);


/* Optional autonomous co-located proposals; default disabled. Uses the
 * original v6 reservation and independent maker/receiver valuation. No
 * price, currency, explicit force or implicit new market. Disable stops
 * new proposals, preserving existing pending contract/cancel semantics. */
typedef struct {uint32_t enabled,proposed,distinct_makers,pending,accepted,closed_without_exchange,history_limit;} OriginAIAutoBarterSummaryV19;
typedef struct {uint64_t offer;uint32_t autonomous,posted_day;int32_t x,y;} OriginAIAutoBarterProvenanceV19;
typedef struct {uint64_t maker;uint32_t present,last_offer_day;} OriginAIAutoBarterMakerV19;
uint32_t originai_v19_set_auto_barter(OriginAIWorldV19*,uint32_t enabled);
uint32_t originai_v19_auto_barter_summary(OriginAIWorldV19*,OriginAIAutoBarterSummaryV19*);
uint32_t originai_v19_auto_barter_provenance(OriginAIWorldV19*,uint64_t offer,OriginAIAutoBarterProvenanceV19*);
uint32_t originai_v19_auto_barter_maker(OriginAIWorldV19*,uint64_t maker,OriginAIAutoBarterMakerV19*);


/* Voluntary existing communal access, fictional normalized resources.
 * Totals arrays [Food, raw Water, processed PotableWater]. Policy defaults
 * disabled. Each actual issue event records whether that unit was consumed
 * in its actor step. Latest 256 events, cumulative totals retained.
 * Missing record for a known settlement returns present=0. No water-safety
 * or equitable-rationing claim; no command overriding actor ownership. */
enum {ORIGINAI_V19_RATION_FOOD=1,ORIGINAI_V19_RATION_RAW_WATER,ORIGINAI_V19_RATION_POTABLE_WATER};
typedef struct {uint64_t issued[3],consumed[3],oldest_event,newest_event;uint32_t enabled,settlements,retained;} OriginAIRationSummaryV19;
typedef struct {uint64_t settlement,issued[3],consumed[3];uint32_t present,last_day,issued_today[3],consumed_today[3];} OriginAIRationSettlementV19;
typedef struct {uint64_t id,actor,settlement;uint32_t day,kind,stock_before,consumed;} OriginAIRationEventV19;
uint32_t originai_v19_set_rationing(OriginAIWorldV19*,uint32_t enabled);
uint32_t originai_v19_ration_summary(OriginAIWorldV19*,OriginAIRationSummaryV19*);
uint32_t originai_v19_ration_settlement(OriginAIWorldV19*,uint64_t settlement,OriginAIRationSettlementV19*);
uint32_t originai_v19_ration_event(OriginAIWorldV19*,uint64_t id,OriginAIRationEventV19*);


/* Optional finite daily health protection, provisional game balance.
 * One actually built BasicShelter, up to four usable places by durability.
 * Claims are historical applied health benefit, not bed reservations or
 * guaranteed housing. At a day boundary availability refers to the next day.
 * No forced occupancy; capacity figures apply only when policy is enabled. */
typedef struct {uint64_t total_protected_days;uint32_t enabled,sites;} OriginAIShelterSummaryV19;
typedef struct {uint64_t settlement,total_protected_days,actors[4];uint32_t capacity_at_claim[4],present,last_day,claims,
    availability_day,capacity,used_today,remaining;} OriginAIShelterSiteV19;
uint32_t originai_v19_set_finite_shelter(OriginAIWorldV19*,uint32_t enabled);
uint32_t originai_v19_shelter_summary(OriginAIWorldV19*,OriginAIShelterSummaryV19*);
uint32_t originai_v19_shelter_site(OriginAIWorldV19*,uint64_t settlement,OriginAIShelterSiteV19*);


/* Optional transfer of fictional survey calibration via documented original
 * validated participant's actual arrived migration and voluntary local
 * demonstration. No direct setter for adoption. Real communal Stone+Fiber
 * consumed only at completion. Effect starts the following day. Existing
 * survey_technology query still identifies original local validated research. */
typedef struct {uint64_t attempts,refusals,closed;uint32_t enabled,sites,pending,adopted;} OriginAIDiffusionSummaryV19;
typedef struct {uint64_t settlement,refusals,source,research,carrier,learner;
    uint32_t present,attempts,closed,last_offer_day,pending,adopted,migration_started,arrived_day,demonstrated_day,traversed,learned_day,effective_day;
} OriginAIDiffusionSiteV19;
uint32_t originai_v19_set_survey_diffusion(OriginAIWorldV19*,uint32_t enabled);
uint32_t originai_v19_diffusion_summary(OriginAIWorldV19*,OriginAIDiffusionSummaryV19*);
uint32_t originai_v19_diffusion_site(OriginAIWorldV19*,uint64_t settlement,OriginAIDiffusionSiteV19*);
uint32_t originai_v19_effective_survey_days(OriginAIWorldV19*,uint64_t settlement,uint32_t day,uint32_t*);


/* Optional observed nonperishable communal supply need, existing personal
 * cargo reservation and consent. New offers use actual remembered local
 * contact only. Delivered cargo credits only matching still-open task,
 * without another inventory change. Pending links reconcile after disable. */
typedef struct {uint64_t credited[6];uint32_t enabled,contacts,offers,pending,delivered,closed_without_delivery;} OriginAIDemandCargoSummaryV19;
typedef struct {uint64_t observer,peer,source,destination,task;uint32_t present,resource,remaining,priority,observed_day;} OriginAITaskDemandV19;
typedef struct {uint64_t cargo;OriginAITaskDemandV19 demand;uint32_t present,credited,credited_present,credited_day;} OriginAIDemandCargoLinkV19;
typedef struct {uint64_t id,settlement;uint32_t resource,state,priority,required,progress,posted_day,workers;} OriginAISupplyTaskV19;
uint32_t originai_v19_set_demand_cargo(OriginAIWorldV19*,uint32_t enabled);
uint32_t originai_v19_demand_cargo_summary(OriginAIWorldV19*,OriginAIDemandCargoSummaryV19*);
uint32_t originai_v19_task_demand(OriginAIWorldV19*,uint64_t observer,OriginAITaskDemandV19*);
uint32_t originai_v19_demand_cargo_link(OriginAIWorldV19*,uint64_t cargo,OriginAIDemandCargoLinkV19*);
uint32_t originai_v19_supply_task(OriginAIWorldV19*,uint64_t task,OriginAISupplyTaskV19*);


/* Optional game-balanced actual processing experience. Arrays use these
 * five recipe domains. No occupation assignment or direct skill setter.
 * Bonus work is bounded by original remaining labor and unchanged inputs. */
enum {ORIGINAI_V19_MATERIAL_CRAFT=0,ORIGINAI_V19_RECYCLING,ORIGINAI_V19_AGRICULTURE,ORIGINAI_V19_STRUCTURAL_UPKEEP,ORIGINAI_V19_UTILITIES};
#define ORIGINAI_V19_PRACTICE_THRESHOLD 6u
typedef struct {uint64_t days[5],work[5],bonus[5];uint32_t enabled,profiles;} OriginAIProficiencySummaryV19;
typedef struct {uint64_t actor,last_job;uint32_t days[5],work[5],present,last_day,last_domain,last_units;} OriginAIWorkProfileV19;
uint32_t originai_v19_set_work_proficiency(OriginAIWorldV19*,uint32_t enabled);
uint32_t originai_v19_proficiency_summary(OriginAIWorldV19*,OriginAIProficiencySummaryV19*);
uint32_t originai_v19_work_profile(OriginAIWorldV19*,uint64_t actor,OriginAIWorkProfileV19*);
uint32_t originai_v19_recipe_domain(OriginAIWorldV19*,uint32_t recipe,uint32_t*);


#ifdef __cplusplus
}
#endif
#endif

