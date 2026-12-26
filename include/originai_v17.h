#ifndef ORIGINAI_V17_H
#define ORIGINAI_V17_H
#include "originai_v4.h"
#ifdef __cplusplus
extern "C" {
#endif
/* Opaque v17 world; exclusive caller ownership, no internal pointers returned.
 * No API sets romantic choices, consent, conception, pregnancy or parentage.
 * Generic statuses 0..8 match v4; migration 9..12 match v4 categories.
 * All pregnancy/relationship events are abstract fictional simulation records. */
typedef struct OriginAIWorldV17 OriginAIWorldV17;
enum { ORIGINAI_V17_OK=0,ORIGINAI_V17_INVALID=1,ORIGINAI_V17_INTERNAL=2,ORIGINAI_V17_BUSY=3,ORIGINAI_V17_CAPACITY=4,
       ORIGINAI_V17_NO_ROUTE=5,ORIGINAI_V17_INSUFFICIENT=6,ORIGINAI_V17_UNRESOLVED_CANON=7,ORIGINAI_V17_BAD_SAVE=8,
       ORIGINAI_V17_NONSPATIAL_HISTORY=9,ORIGINAI_V17_UNSAFE_BOUNDARY=10,ORIGINAI_V17_ALREADY_MODERN=11,ORIGINAI_V17_NOT_CANONICAL=12 };
enum { ORIGINAI_V17_CANONICAL=0,ORIGINAI_V17_SYNTHETIC_REGION=1,ORIGINAI_V17_COMPACT=0,ORIGINAI_V17_JSON=1 };
enum { ORIGINAI_V17_INFANT=1,ORIGINAI_V17_YOUNG_CHILD,ORIGINAI_V17_CHILD,ORIGINAI_V17_ADOLESCENT,ORIGINAI_V17_ADULT,ORIGINAI_V17_ELDER };
enum { ORIGINAI_V17_GESTATIONAL=1,ORIGINAI_V17_DONOR=2,ORIGINAI_V17_ROLE_UNSPECIFIED=3 };
enum { ORIGINAI_V17_GATE_ELIGIBLE=1,ORIGINAI_V17_GATE_NOT_HUMAN,ORIGINAI_V17_GATE_NOT_ADULT,ORIGINAI_V17_GATE_NOT_LIVING,
       ORIGINAI_V17_GATE_CLOSE_KIN,ORIGINAI_V17_GATE_NOT_MUTUAL_LOVE,ORIGINAI_V17_GATE_NOT_SHARED_INTENT,ORIGINAI_V17_GATE_INCOMPATIBLE,
       ORIGINAI_V17_GATE_HEALTH_OR_NEEDS,ORIGINAI_V17_GATE_NOT_COLOCATED,ORIGINAI_V17_GATE_STALE_INTENT,ORIGINAI_V17_GATE_RECENT_COERCION };
enum { ORIGINAI_V17_PREGNANCY_ONGOING=1,ORIGINAI_V17_PREGNANCY_READY=2,ORIGINAI_V17_PREGNANCY_BORN=3,ORIGINAI_V17_PREGNANCY_LOST=4 };
enum { ORIGINAI_V17_EVENT_INTEREST=1,ORIGINAI_V17_EVENT_LOVE,ORIGINAI_V17_EVENT_PARENT_INTENT,ORIGINAI_V17_EVENT_GUARDIAN_ACCEPTED,
       ORIGINAI_V17_EVENT_GUARDIAN_REFUSED,ORIGINAI_V17_EVENT_CARE,ORIGINAI_V17_EVENT_COERCION_REFUSED,ORIGINAI_V17_EVENT_CONCEIVED,
       ORIGINAI_V17_EVENT_PREGNANCY_LOST,ORIGINAI_V17_EVENT_BIRTH,ORIGINAI_V17_EVENT_LIFE_ENDED,ORIGINAI_V17_EVENT_COMMITMENT };
typedef OriginAIPopulationV4 OriginAIPopulationV17;
typedef OriginAIEntityV4 OriginAIEntityV17;
typedef OriginAIChunkV4 OriginAIChunkV17;
typedef OriginAISettlementV4 OriginAISettlementV17;
typedef OriginAIExecutionV4 OriginAIExecutionV17;
typedef struct {
    uint64_t id,parents[2],guardians[2];
    uint32_t age,stage,role,romantic_drive,parenthood_drive,relationship_count,birth_present,birth_day,guardian_count,former_guardian_count;
} OriginAIHumanV17;
typedef struct {
    uint64_t peer;
    uint32_t meetings,attraction,affection,trust,first_contact,last_contact,choice,choice_day,parenthood,parenthood_day,mutual,commitment,commitment_day,mutual_commitment;
} OriginAIRomanceV17;
typedef struct {
    uint64_t id,gestator,donor,child;
    uint32_t present,status,conceived_day,due_day,updated_day,finished_day,risk,nutrition_deficits,intent_days[2],parent_ages[2];
} OriginAIPregnancyV17;
typedef struct {uint64_t id,actor,peer;uint32_t day,kind,amount;} OriginAIFamilyEventV17;
/* Coalesced total counts for all 12 event kinds; latest 256 event IDs retained. */
typedef struct {uint64_t counts[12],oldest_id,newest_id;uint32_t retained;} OriginAIFamilyEventsV17;
typedef struct {uint64_t attempts,failed,pregnancies;} OriginAIConceptionsV17;
typedef struct {OriginAIProgressV4 core;uint32_t births;uint64_t family_events;} OriginAIProgressV17;
typedef struct {
    uint32_t source_version,spatial_version,completed_day,pending_days,entity_records,initialized_positions;
    uint8_t source_hash[64],spatial_hash[64];
} OriginAIUpgradeV17;
uint32_t originai_v17_version(void);
uint32_t originai_v17_create(uint64_t seed,uint32_t mode,uint32_t count,OriginAIWorldV17 **out);
uint32_t originai_v17_close(OriginAIWorldV17 *world);
uint32_t originai_v17_population(OriginAIWorldV17 *world,OriginAIPopulationV17 *out);
uint32_t originai_v17_advance(OriginAIWorldV17 *world,uint32_t days,uint32_t budget,OriginAIProgressV17 *out);
uint32_t originai_v17_entity(OriginAIWorldV17 *world,uint64_t id,OriginAIEntityV17 *out);
uint32_t originai_v17_human(OriginAIWorldV17 *world,uint64_t id,OriginAIHumanV17 *out);
/* Neutral procedural parameters 0..100, not a medical or genetic-health score.
 * founder_lineage_mask records only which canonical founder roots contributed. */
typedef struct {uint64_t appearance_seed;uint32_t physical[8],temperament[5],founder_lineage_mask;} OriginAIHumanGenomeV17;
uint32_t originai_v17_genome(OriginAIWorldV17 *world,uint64_t id,OriginAIHumanGenomeV17 *out);
uint32_t originai_v17_bottleneck_unresolved(OriginAIWorldV17 *world,uint32_t *out);
uint32_t originai_v17_former_guardian(OriginAIWorldV17 *world,uint64_t actor,uint32_t index,uint64_t *out);
uint32_t originai_v17_romance(OriginAIWorldV17 *world,uint64_t id,uint32_t index,OriginAIRomanceV17 *out);
/* Eligibility query only; success is not conception, which requires actual
 * independent NPC interaction and deterministic probabilistic biological checks. */
uint32_t originai_v17_parenthood_gate(OriginAIWorldV17 *world,uint64_t a,uint64_t b,uint32_t *out);
uint32_t originai_v17_offer_guardianship(OriginAIWorldV17 *world,uint64_t adult,uint64_t child,uint32_t *reply);
/* Abusive directive is refused, causes bounded affect, never sets consent. */
uint32_t originai_v17_refuse_coercion(OriginAIWorldV17 *world,uint64_t a,uint64_t b);
uint32_t originai_v17_conceptions(OriginAIWorldV17 *world,OriginAIConceptionsV17 *out);
uint32_t originai_v17_pregnancy(OriginAIWorldV17 *world,uint64_t id,OriginAIPregnancyV17 *out);
uint32_t originai_v17_active_pregnancy(OriginAIWorldV17 *world,uint64_t actor,OriginAIPregnancyV17 *out);
uint32_t originai_v17_family_events(OriginAIWorldV17 *world,OriginAIFamilyEventsV17 *out);
uint32_t originai_v17_family_event(OriginAIWorldV17 *world,uint64_t event_id,OriginAIFamilyEventV17 *out);
uint32_t originai_v17_interest(OriginAIWorldV17 *world,uint32_t enabled,int32_t x,int32_t y,uint32_t detailed,uint32_t local,uint32_t settlement,uint32_t regional);
uint32_t originai_v17_gather(OriginAIWorldV17 *world,uint64_t actor,uint32_t r,uint32_t amount);
uint32_t originai_v17_transfer(OriginAIWorldV17 *world,uint64_t from,uint64_t to,uint32_t r,uint32_t amount);
uint32_t originai_v17_deposit(OriginAIWorldV17 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount);
uint32_t originai_v17_withdraw(OriginAIWorldV17 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount);
uint32_t originai_v17_build(OriginAIWorldV17 *world,uint64_t actor,uint64_t settlement,uint32_t kind);
uint32_t originai_v17_cancel_build(OriginAIWorldV17 *world,uint64_t actor,uint64_t settlement);
uint32_t originai_v17_spawn_synthetic(OriginAIWorldV17 *world,uint32_t kind,uint32_t detail,uint32_t age,int32_t x,int32_t y,uint64_t *out);
uint32_t originai_v17_retire_synthetic(OriginAIWorldV17 *world,uint64_t id);
uint32_t originai_v17_establish(OriginAIWorldV17 *world,uint64_t actor,const uint8_t *name,uint32_t len,uint64_t *out);
uint32_t originai_v17_invite(OriginAIWorldV17 *world,uint64_t settlement,uint64_t actor,uint32_t *accepted);
uint32_t originai_v17_leave(OriginAIWorldV17 *world,uint64_t actor);
uint32_t originai_v17_offer_travel(OriginAIWorldV17 *world,uint64_t actor,int32_t x,int32_t y,uint32_t *reply);
uint32_t originai_v17_offer_migration(OriginAIWorldV17 *world,uint64_t actor,uint64_t destination,uint32_t *reply);
uint32_t originai_v17_post_supply(OriginAIWorldV17 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount,uint32_t priority,uint64_t *out);
uint32_t originai_v17_cancel_supply(OriginAIWorldV17 *world,uint64_t actor,uint64_t task);
uint32_t originai_v17_abandon_task(OriginAIWorldV17 *world,uint64_t actor);
uint32_t originai_v17_chunk(OriginAIWorldV17 *world,int32_t x,int32_t y,OriginAIChunkV17 *out);
uint32_t originai_v17_settlement(OriginAIWorldV17 *world,uint64_t id,OriginAISettlementV17 *out);
uint32_t originai_v17_execution(OriginAIWorldV17 *world,OriginAIExecutionV17 *out);
uint32_t originai_v17_set_workers(OriginAIWorldV17 *world,uint32_t count); /* only1 */
uint32_t originai_v17_clear_caches(OriginAIWorldV17 *world);
uint32_t originai_v17_hash(OriginAIWorldV17 *world,uint8_t out[64]);
/* Compact format=0, plain=1. NULL buffer+capacity0 queries required size.
 * Too-small buffer unchanged, required size written. Explicit migration only. */
uint32_t originai_v17_save(OriginAIWorldV17 *world,uint32_t format,uint8_t *buffer,uint32_t capacity,uint32_t *out_len);
uint32_t originai_v17_load(const uint8_t *bytes,uint32_t len,OriginAIWorldV17 **out);
uint32_t originai_v17_migrate(const uint8_t *bytes,uint32_t len,OriginAIWorldV17 **out,OriginAIUpgradeV17 *receipt);
/* v6 indexed goods and recipes. IDs are zero-based and stable in this ABI.
 * No direct inventory mutation, forced labor or instant construction operation. */
#define ORIGINAI_V17_GOODS_COUNT 15u
enum {ORIGINAI_V17_HAND_TOOL=0,ORIGINAI_V17_SPLIT_TIMBER,ORIGINAI_V17_WOOD_OFFCUT,ORIGINAI_V17_DRESSED_STONE,
 ORIGINAI_V17_STONE_RUBBLE,ORIGINAI_V17_CORDAGE,ORIGINAI_V17_FIBER_RESIDUE,ORIGINAI_V17_TOOL_SCRAP,ORIGINAI_V17_FUEL,
 ORIGINAI_V17_AGGREGATE,ORIGINAI_V17_ORGANIC_WASTE,ORIGINAI_V17_COMPOST,ORIGINAI_V17_CROP_SEED,ORIGINAI_V17_POTABLE_WATER,ORIGINAI_V17_ASH};
enum {ORIGINAI_V17_RECIPE_TOOL=0,ORIGINAI_V17_RECIPE_SPLIT_TIMBER,ORIGINAI_V17_RECIPE_DRESS_STONE,ORIGINAI_V17_RECIPE_TWIST_FIBER,
 ORIGINAI_V17_RECIPE_RECOVER_FUEL,ORIGINAI_V17_RECIPE_RECOVER_AGGREGATE,ORIGINAI_V17_RECIPE_COMPOST,ORIGINAI_V17_RECIPE_RECOVER_TOOL_PARTS,
 ORIGINAI_V17_RECIPE_REPAIR_SHELTER,ORIGINAI_V17_RECIPE_REPAIR_STORAGE,ORIGINAI_V17_RECIPE_DEMOLISH_SHELTER,ORIGINAI_V17_RECIPE_DEMOLISH_STORAGE,
 ORIGINAI_V17_RECIPE_SELECT_SEED,ORIGINAI_V17_RECIPE_PLANT_CROP,ORIGINAI_V17_RECIPE_HARVEST_CROP,ORIGINAI_V17_RECIPE_TREAT_WATER,ORIGINAI_V17_RECIPE_HEAT_CAMP};
enum {ORIGINAI_V17_PROCESS_OPEN=1,ORIGINAI_V17_PROCESS_COMPLETE=2,ORIGINAI_V17_PROCESS_CANCELLED=3};
typedef struct {uint32_t raw[6],input[15],output[15],labor,skill,needs_tool,special;} OriginAIRecipeV17;
typedef struct {uint64_t id,settlement,worker;
 uint32_t recipe,state,priority,posted_day,progress,required,lease_until,refusals,releases,result_units,raw[6],goods[15];} OriginAIProcessingV17;
typedef struct {uint32_t amounts[15],tool_uses,food_exposure;uint64_t spoiled;} OriginAIGoodsV17;
typedef struct {uint64_t raw_processed[6],raw_spoiled[6],created[15],used[15],structural_inputs[6],structural_salvage[6],structural_discard[6],
 sown_seeds,failed_crops,cultivated_food,irrigation_water,potable_consumed;} OriginAIEconomyTotalsV17;
typedef struct {uint32_t present,durability,built_day,last_inspection,repairs,material[6];} OriginAIConditionV17;
typedef struct {uint32_t present,planted_day,last_growth_day,growth,moisture,health,fertility,irrigated,dry_days,ripe,yield_units;} OriginAICropV17;
typedef struct {uint32_t last_heat_day,heat_jobs,treatment_jobs;} OriginAIUtilityV17;
uint32_t originai_v17_recipe(OriginAIWorldV17*,uint32_t,OriginAIRecipeV17*);
uint32_t originai_v17_processing_count(OriginAIWorldV17*,uint32_t*);
uint32_t originai_v17_offer_processing(OriginAIWorldV17*,uint64_t actor,uint64_t settlement,uint32_t recipe,uint32_t priority,uint64_t* job);
uint32_t originai_v17_cancel_processing(OriginAIWorldV17*,uint64_t actor,uint64_t job);
uint32_t originai_v17_processing(OriginAIWorldV17*,uint64_t job,OriginAIProcessingV17*);
uint32_t originai_v17_goods(OriginAIWorldV17*,uint64_t settlement,OriginAIGoodsV17*);
uint32_t originai_v17_personal_goods(OriginAIWorldV17*,uint64_t actor,OriginAIGoodsV17*);
uint32_t originai_v17_withdraw_good(OriginAIWorldV17*,uint64_t actor,uint64_t settlement,uint32_t good,uint32_t amount);
uint32_t originai_v17_deposit_good(OriginAIWorldV17*,uint64_t actor,uint64_t settlement,uint32_t good,uint32_t amount);
uint32_t originai_v17_transfer_good(OriginAIWorldV17*,uint64_t from,uint64_t to,uint32_t good,uint32_t amount);
uint32_t originai_v17_economy_totals(OriginAIWorldV17*,OriginAIEconomyTotalsV17*);
uint32_t originai_v17_condition(OriginAIWorldV17*,uint64_t settlement,uint32_t kind,OriginAIConditionV17*);
uint32_t originai_v17_crop(OriginAIWorldV17*,uint64_t settlement,OriginAICropV17*);
uint32_t originai_v17_utilities(OriginAIWorldV17*,uint64_t settlement,OriginAIUtilityV17*);


/* Optional additive reciprocal barter. Receiver consent occurs only during
 * its autonomous daily step, never through a force-accept setter. */
enum {ORIGINAI_V17_BARTER_RAW=0,ORIGINAI_V17_BARTER_GOOD=1};
enum {ORIGINAI_V17_BARTER_PENDING=1,ORIGINAI_V17_BARTER_ACCEPTED,ORIGINAI_V17_BARTER_MAKER_REFUSED,
 ORIGINAI_V17_BARTER_RECEIVER_REFUSED,ORIGINAI_V17_BARTER_UNAVAILABLE,ORIGINAI_V17_BARTER_CANCELLED,
 ORIGINAI_V17_BARTER_EXPIRED,ORIGINAI_V17_BARTER_SEPARATED,ORIGINAI_V17_BARTER_PARTICIPANT_ENDED};
typedef struct {uint32_t kind,asset,amount;} OriginAIBarterLegV17;
typedef struct {uint64_t id,maker,receiver;OriginAIBarterLegV17 offered,requested;uint32_t posted_day,expires_day,resolved,resolved_day,status;} OriginAIBarterV17;
uint32_t originai_v17_barter_count(OriginAIWorldV17*,uint32_t*);
uint32_t originai_v17_offer_barter(OriginAIWorldV17*,uint64_t maker,uint64_t receiver,uint32_t offered_kind,uint32_t offered_asset,uint32_t offered_amount,uint32_t requested_kind,uint32_t requested_asset,uint32_t requested_amount,uint64_t* offer);
uint32_t originai_v17_cancel_barter(OriginAIWorldV17*,uint64_t maker,uint64_t offer);
uint32_t originai_v17_barter(OriginAIWorldV17*,uint64_t offer,OriginAIBarterV17*);


/* Community institutions, actual ballots and learned shared practice.
 * No C call elects a leader, casts a vote, assigns a belief or forces participation. */
enum {ORIGINAI_V17_POLICY_BALANCED=0,ORIGINAI_V17_POLICY_FOOD_RESERVE,ORIGINAI_V17_POLICY_WATER_RESERVE};
enum {ORIGINAI_V17_COUNCIL_FORMED=0,ORIGINAI_V17_COUNCIL_JOINED,ORIGINAI_V17_COUNCIL_DEPARTED,ORIGINAI_V17_ELECTION_OPENED,
 ORIGINAI_V17_ELECTED,ORIGINAI_V17_ELECTION_FAILED,ORIGINAI_V17_LEADER_ENDED,ORIGINAI_V17_POLICY_PROPOSED,ORIGINAI_V17_POLICY_ADOPTED,ORIGINAI_V17_POLICY_REJECTED};
enum {ORIGINAI_V17_PRACTICE_AID=0,ORIGINAI_V17_PRACTICE_TEACHING=1};
typedef struct {
 uint64_t settlement,organizer,leader;
 uint32_t formed_day,members,opted_out,term_ends,next_election,election_present,election_closes,candidates,election_votes,last_election_day,last_electorate;
 uint64_t last_winner;
 uint32_t last_votes,confidence,policy,policy_ballot_present,proposed_policy,policy_closes,policy_votes,last_policy_day,last_policy_adopted;
 uint64_t adopted_policies,rejected_policies;
 uint32_t present;
} OriginAICouncilV17;
typedef struct {uint64_t voter,candidate;uint32_t yes;} OriginAIVoteV17;
typedef struct {uint64_t id,settlement,actor;uint32_t day,kind,amount;} OriginAICouncilEventV17;
typedef struct {uint64_t counts[10],oldest,newest;uint32_t retained;} OriginAICouncilEventsV17;
typedef struct {uint64_t origin_settlement,learned_from;uint32_t level,evidence_days,transmissions,last_present,last_observed;} OriginAIPracticeV17;
typedef struct {OriginAIPracticeV17 practices[2];} OriginAIPersonCultureV17;
typedef struct {uint64_t participation_days[2],transmitted[2],cross_community_exposures[2];} OriginAICommunityCultureV17;
uint32_t originai_v17_form_council(OriginAIWorldV17*,uint64_t actor,uint64_t settlement);
uint32_t originai_v17_propose_policy(OriginAIWorldV17*,uint64_t actor,uint64_t settlement,uint32_t policy);
uint32_t originai_v17_request_council_exit(OriginAIWorldV17*,uint64_t actor,uint64_t settlement,uint32_t* accepted);
uint32_t originai_v17_council(OriginAIWorldV17*,uint64_t settlement,OriginAICouncilV17*);
uint32_t originai_v17_council_member(OriginAIWorldV17*,uint64_t settlement,uint32_t index,uint64_t* actor);
/* last=0 active vote, last=1 most recent completed vote; no vote insertion API. */
uint32_t originai_v17_election_vote(OriginAIWorldV17*,uint64_t settlement,uint32_t last,uint32_t index,OriginAIVoteV17*);
uint32_t originai_v17_policy_vote(OriginAIWorldV17*,uint64_t settlement,uint32_t last,uint32_t index,OriginAIVoteV17*);
uint32_t originai_v17_council_events(OriginAIWorldV17*,OriginAICouncilEventsV17*);
uint32_t originai_v17_council_event(OriginAIWorldV17*,uint64_t event,OriginAICouncilEventV17*);
uint32_t originai_v17_person_culture(OriginAIWorldV17*,uint64_t actor,OriginAIPersonCultureV17*);
uint32_t originai_v17_community_culture(OriginAIWorldV17*,uint64_t settlement,OriginAICommunityCultureV17*);


/* Reciprocal welcome agreement only: physical elected-leader contact and
 * actual local majority ratification, not a forced treaty or relocation. */
enum {ORIGINAI_V17_TREATY_PENDING=1,ORIGINAI_V17_TREATY_LEADER_REFUSED,ORIGINAI_V17_TREATY_REJECTED,
 ORIGINAI_V17_TREATY_RATIFIED,ORIGINAI_V17_TREATY_EXPIRED,ORIGINAI_V17_TREATY_DISSOLVED};
typedef struct {
 uint64_t id,settlements[2],leaders[2];int32_t contact_x,contact_y;
 uint32_t posted_day,closes_day,status,resolved_present,resolved_day,ratified_present,ratified_day,ends_day,electorate[2],votes[2],active;
} OriginAITreatyV17;
uint32_t originai_v17_treaty_count(OriginAIWorldV17*,uint32_t*);
uint32_t originai_v17_propose_welcome_treaty(OriginAIWorldV17*,uint64_t leader_a,uint64_t leader_b,uint64_t* treaty);
uint32_t originai_v17_treaty(OriginAIWorldV17*,uint64_t treaty,OriginAITreatyV17*);
uint32_t originai_v17_treaty_vote(OriginAIWorldV17*,uint64_t treaty,uint32_t side,uint32_t index,OriginAIVoteV17*);

/* Real bounded survey expeditions consume actor-owned daily supplies and
 * only report physically observed procedural raw-resource stock. Archived data
 * does not guarantee current stock. Research uses actual comparative trials. */
enum {ORIGINAI_V17_EXPEDITION_REFUSED=1,ORIGINAI_V17_EXPEDITION_OUTBOUND,ORIGINAI_V17_EXPEDITION_SURVEYING,
 ORIGINAI_V17_EXPEDITION_RETURNING,ORIGINAI_V17_EXPEDITION_COMPLETED,ORIGINAI_V17_EXPEDITION_ABANDONED,ORIGINAI_V17_EXPEDITION_PARTICIPANT_ENDED};
enum {ORIGINAI_V17_RESEARCH_OPEN=1,ORIGINAI_V17_RESEARCH_VALIDATED,ORIGINAI_V17_RESEARCH_FAILED,ORIGINAI_V17_RESEARCH_CANCELLED,ORIGINAI_V17_RESEARCH_EXPIRED};
typedef struct {uint64_t expedition,observer,settlement,available,capacity;int32_t x,y;uint32_t resource,terrain,day,present;} OriginAIObservationV17;
typedef struct {
 uint64_t id,actor,settlement;int32_t x,y;uint32_t resource,posted_day,route_steps,supply_required,initial_food,initial_water,
 consent,status,arrived_present,arrived_day,ended_present,ended_day,required_survey_days,survey_progress,food_used,water_used,aborted;
 OriginAIObservationV17 observation;
} OriginAIExpeditionV17;
typedef struct {
 uint64_t id,settlement,proposer,observations[2],lead,trial_workers[2],trial_samples[2],validator;
 uint32_t posted_day,status,progress,reserved[6],ended_present,ended_day,last_work_present,last_work_day,trial_present,refusals;
} OriginAIResearchV17;
typedef struct {uint64_t research;uint32_t learned_day,survey_days,present;} OriginAISurveyTechnologyV17;
uint32_t originai_v17_expedition_count(OriginAIWorldV17*,uint32_t*);
uint32_t originai_v17_offer_expedition(OriginAIWorldV17*,uint64_t actor,int32_t x,int32_t y,uint32_t resource,uint64_t* expedition);
uint32_t originai_v17_cancel_expedition(OriginAIWorldV17*,uint64_t actor);
uint32_t originai_v17_expedition(OriginAIWorldV17*,uint64_t expedition,OriginAIExpeditionV17*);
uint32_t originai_v17_archive_count(OriginAIWorldV17*,uint64_t settlement,uint32_t*);
uint32_t originai_v17_archive_observation(OriginAIWorldV17*,uint64_t settlement,uint32_t index,OriginAIObservationV17*);
uint32_t originai_v17_research_count(OriginAIWorldV17*,uint32_t*);
uint32_t originai_v17_propose_survey_research(OriginAIWorldV17*,uint64_t actor,uint64_t settlement,uint64_t first_expedition,uint64_t second_expedition,uint64_t* research);
uint32_t originai_v17_cancel_survey_research(OriginAIWorldV17*,uint64_t actor,uint64_t research);
uint32_t originai_v17_research(OriginAIWorldV17*,uint64_t research,OriginAIResearchV17*);
uint32_t originai_v17_survey_technology(OriginAIWorldV17*,uint64_t settlement,OriginAISurveyTechnologyV17*);

/* Optional strategic science priority, not a forced expedition/research.
 * Clearing stops future agenda proposals; existing expedition ownership remains. */
typedef struct {uint64_t settlement,proposer;int32_t target_x,target_y;uint32_t resource,configured_day,present;} OriginAIScienceAgendaV17;
uint32_t originai_v17_configure_science_agenda(OriginAIWorldV17*,uint64_t actor,uint64_t settlement,int32_t x,int32_t y,uint32_t resource);
uint32_t originai_v17_clear_science_agenda(OriginAIWorldV17*,uint64_t actor,uint64_t settlement);
uint32_t originai_v17_science_agenda(OriginAIWorldV17*,uint64_t settlement,OriginAIScienceAgendaV17*);

/* Optional emergent footpaths; no manual path creation or forced movement.
 * Counts reflect actual traversal; cost excludes dynamic weather penalty.
 * Present=0 for an untracked valid edge, enabled=0 before explicit enable. */
typedef struct {uint64_t traversals;int32_t from_x,from_y,to_x,to_y;uint32_t last_day,wear,present;} OriginAITrailEdgeV17;
typedef struct {uint64_t total_steps,omitted_steps;uint32_t recorded_edges,established_edges,enabled;} OriginAITrailSummaryV17;
uint32_t originai_v17_enable_footpaths(OriginAIWorldV17*);
uint32_t originai_v17_footpath_summary(OriginAIWorldV17*,OriginAITrailSummaryV17*);
uint32_t originai_v17_footpath(OriginAIWorldV17*,int32_t ax,int32_t ay,int32_t bx,int32_t by,OriginAITrailEdgeV17*);
uint32_t originai_v17_footpath_cost(OriginAIWorldV17*,int32_t ax,int32_t ay,int32_t bx,int32_t by,uint32_t* cost);

/* Biome support proxies 0..1000, not actual species populations. Effective
 * carrying capacity applies to new regeneration: physical stock may exceed it.
 * Ecology query is an engine projection, not automatic NPC knowledge. */
typedef struct {int32_t x,y;uint32_t day,known,vegetation,wildlife_support;uint64_t effective_capacity[6],available[6],harvested_since[6],damage[2],recovery[2];} OriginAIEcologyV17;
/* Fictional human game sickness only; no real pathogen or medical model. */
enum {ORIGINAI_V17_SUSCEPTIBLE=1,ORIGINAI_V17_EXPOSED,ORIGINAI_V17_INFECTIOUS,ORIGINAI_V17_RECOVERED};
enum {ORIGINAI_V17_EXPOSURE_NONE=0,ORIGINAI_V17_EXPOSURE_ENVIRONMENT,ORIGINAI_V17_EXPOSURE_LOCAL_CONTACT};
enum {ORIGINAI_V17_EVENT_ENV_EXPOSED=0,ORIGINAI_V17_EVENT_CONTACT_EXPOSED,ORIGINAI_V17_EVENT_INFECTIOUS,ORIGINAI_V17_EVENT_RECOVERED,
 ORIGINAI_V17_EVENT_IMMUNITY_ENDED,ORIGINAI_V17_EVENT_TREATED,ORIGINAI_V17_EVENT_EXPOSED_ENDED,ORIGINAI_V17_EVENT_INFECTIOUS_ENDED,ORIGINAI_V17_EVENT_RECOVERED_ENDED};
typedef struct {uint64_t actor,source_actor;int32_t exposed_x,exposed_y;uint32_t stage,case_present,source,exposed_day,infectious_present,infectious_day,recovered_present,recovered_day,immune_until,treated_days;} OriginAIDiseaseV17;
typedef struct {uint32_t stages[4];} OriginAIDiseasePopulationV17; /* S,E,I,R actual living humans */
typedef struct {uint64_t counts[9],oldest,newest;uint32_t retained;} OriginAIDiseaseEventsV17;
typedef struct {uint64_t id,actor,peer;uint32_t day,kind;} OriginAIDiseaseEventV17;
enum {ORIGINAI_V17_SANITATION_OPEN=1,ORIGINAI_V17_SANITATION_COMPLETED,ORIGINAI_V17_SANITATION_CANCELLED,ORIGINAI_V17_SANITATION_EXPIRED};
typedef struct {uint64_t id,settlement,proposer,worker;uint32_t posted_day,status,ended_present,ended_day,refusals;} OriginAISanitationV17;
typedef struct {uint64_t spent_total;uint32_t active,next_day_active,reserved;} OriginAISanitationServiceV17;
uint32_t originai_v17_ecology_cells(OriginAIWorldV17*,uint32_t*);
uint32_t originai_v17_ecology(OriginAIWorldV17*,int32_t chunk_x,int32_t chunk_y,OriginAIEcologyV17*);
uint32_t originai_v17_disease(OriginAIWorldV17*,uint64_t actor,OriginAIDiseaseV17*);
uint32_t originai_v17_disease_population(OriginAIWorldV17*,OriginAIDiseasePopulationV17*);
uint32_t originai_v17_disease_events(OriginAIWorldV17*,OriginAIDiseaseEventsV17*);
uint32_t originai_v17_disease_event(OriginAIWorldV17*,uint64_t event,OriginAIDiseaseEventV17*);
uint32_t originai_v17_sanitation_count(OriginAIWorldV17*,uint32_t*);
uint32_t originai_v17_offer_sanitation(OriginAIWorldV17*,uint64_t actor,uint64_t settlement,uint64_t* job);
uint32_t originai_v17_cancel_sanitation(OriginAIWorldV17*,uint64_t actor,uint64_t job);
uint32_t originai_v17_sanitation(OriginAIWorldV17*,uint64_t job,OriginAISanitationV17*);
uint32_t originai_v17_sanitation_service(OriginAIWorldV17*,uint64_t settlement,OriginAISanitationServiceV17*);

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
} OriginAICheckpointSlotV17;
typedef struct {
    OriginAICheckpointSlotV17 slots[2],selected;
    uint64_t prior_generation;
    uint32_t selected_present,selected_slot,invalid_peer,durability_uncertain;
} OriginAICheckpointReportV17;
uint32_t originai_v17_checkpoint_save(OriginAIWorldV17*,const uint8_t*,uint32_t,OriginAICheckpointReportV17*);
uint32_t originai_v17_checkpoint_load(const uint8_t*,uint32_t,OriginAIWorldV17**,OriginAICheckpointReportV17*);
uint32_t originai_v17_checkpoint_inspect(const uint8_t*,uint32_t,OriginAICheckpointReportV17*);

/* Cargo is a voluntary actor-owned nonperishable gift, not trade or forced labor.
 * Resource must be Wood, Stone or Fiber; 1..20 units. Driver's inventory
 * becomes reserved until physically accepted at the destination or restored.
 * Successful offer may still produce CarrierRefused, inspect job to determine.
 */
#define ORIGINAI_V17_CARGO_CARRIER_REFUSED 1u
#define ORIGINAI_V17_CARGO_OUTBOUND 2u
#define ORIGINAI_V17_CARGO_DELIVERED 3u
#define ORIGINAI_V17_CARGO_RECEIVER_REFUSED 4u
#define ORIGINAI_V17_CARGO_DESTINATION_FULL 5u
#define ORIGINAI_V17_CARGO_ABANDONED 6u
#define ORIGINAI_V17_CARGO_PARTICIPANT_ENDED 7u
typedef struct{
    uint64_t id,actor,receiver,source,destination;
    uint32_t resource,amount,posted_day,route_steps,consent,status,ended_present,ended_day;
    int32_t end_x,end_y;
    uint32_t receiver_present;
} OriginAICargoV17;
typedef struct{uint64_t delivered[6];} OriginAICargoTotalsV17;
uint32_t originai_v17_offer_cargo(OriginAIWorldV17*,uint64_t,uint64_t,uint32_t,uint32_t,uint64_t*);
uint32_t originai_v17_cancel_cargo(OriginAIWorldV17*,uint64_t);
uint32_t originai_v17_cargo_count(OriginAIWorldV17*,uint32_t*);
uint32_t originai_v17_cargo(OriginAIWorldV17*,uint64_t,OriginAICargoV17*);
uint32_t originai_v17_cargo_totals(OriginAIWorldV17*,OriginAICargoTotalsV17*);

/* Optional autonomous gifts. Disabled by default; disabling prevents new
 * observed-contact based offers but does not cancel already active deliveries.
 * Contact is a bounded remembered actual encounter, not a current remote lookup.
 * No direct API can inject contact or set an actor's consent.
 */
typedef struct{uint32_t enabled,remembered_contacts;} OriginAICargoAutonomyV17;
typedef struct{uint64_t peer,settlement;uint32_t observed_day,present;} OriginAICargoContactV17;
typedef struct{uint32_t autonomous,contact_present,contact_day;} OriginAICargoProvenanceV17;
uint32_t originai_v17_set_cargo_autonomy(OriginAIWorldV17*,uint32_t);
uint32_t originai_v17_cargo_autonomy(OriginAIWorldV17*,OriginAICargoAutonomyV17*);
uint32_t originai_v17_cargo_contact(OriginAIWorldV17*,uint64_t,OriginAICargoContactV17*);
uint32_t originai_v17_cargo_provenance(OriginAIWorldV17*,uint64_t,OriginAICargoProvenanceV17*);

/* Explicit synthetic evidence reserve; default and canonical strictly 100k.
 * Initial and simultaneous living cap remain 100k. Caller chooses a lifetime
 * record limit 100001..110000 once before simulated time starts. No device
 * RAM/serialization guarantee; Capacity remains an explicit possible result.
 */
#define ORIGINAI_V17_MAX_SYNTHETIC_RECORDS 110000u
typedef struct{uint32_t total_records,living,ready_births,initial_limit,living_limit,lifetime_limit,opted_in;} OriginAIRecordCapacityV17;
uint32_t originai_v17_create_reserved(uint64_t seed,uint32_t count,uint32_t record_limit,OriginAIWorldV17**);
uint32_t originai_v17_configure_record_limit(OriginAIWorldV17*,uint32_t);
uint32_t originai_v17_record_capacity(OriginAIWorldV17*,OriginAIRecordCapacityV17*);

/* Spatial-11 state, compact OAI12D dictionary wire. Optional autonomous
 * founding/local join disabled by default; actual vacancy lifecycle always
 * tracked in spatial11. No automatic enrollment, new people or removed stock.
 * Dates with present==0 are unknown/absent (not necessarily day0). Abandoned
 * means at least 30 observed days with no members, not destruction. */
#define ORIGINAI_V17_SETTLEMENT_OCCUPIED 1u
#define ORIGINAI_V17_SETTLEMENT_VACANT 2u
#define ORIGINAI_V17_SETTLEMENT_ABANDONED 3u
typedef struct{
    uint64_t settlement;
    uint32_t residents,status,founded_present,founded_day,autonomous_founder,empty_present,empty_since,
      abandoned_present,abandoned_since,last_abandoned_present,last_abandoned_day,last_reoccupied_present,last_reoccupied_day,abandonments,reoccupations;
} OriginAISettlementLifecycleV17;
typedef struct{uint32_t occupied,vacant,abandoned;} OriginAISettlementLifecycleCountsV17;
uint32_t originai_v17_set_settlement_autonomy(OriginAIWorldV17*,uint32_t);
uint32_t originai_v17_settlement_autonomy(OriginAIWorldV17*,uint32_t*);
uint32_t originai_v17_settlement_lifecycle(OriginAIWorldV17*,uint64_t,OriginAISettlementLifecycleV17*);
uint32_t originai_v17_settlement_lifecycle_counts(OriginAIWorldV17*,OriginAISettlementLifecycleCountsV17*);

/* Local storm inundation game proxy, not water depth or engineering.
 * 0 none; 1 mild; 2 substantial; 3 severe. An absent record for a known
 * settlement returns present=0 and zero totals (no fabricated history). */
typedef struct {
    uint64_t settlement,food_spoiled_total,crop_health_lost_total,structure_wear_total;
    uint32_t present,last_day,last_severity,affected_days,failed_crops_total;
    uint32_t last_food_spoiled,last_crop_health_lost,last_crop_failed,last_structure_wear;
} OriginAIInundationV17;
uint32_t originai_v17_inundation_at(OriginAIWorldV17 *world,int32_t x,int32_t y,uint32_t day,uint32_t *out);
uint32_t originai_v17_inundation_record(OriginAIWorldV17 *world,uint64_t settlement,OriginAIInundationV17 *out);
uint32_t originai_v17_inundation_record_count(OriginAIWorldV17 *world,uint32_t *out);

/* Abstract fictional game care. Only actual mutually willing adult
 * assistance consuming owned Medicine emits an aid event; no setter for
 * injury, willingness, treatment, or price. Latest 256 completed events,
 * lifetime totals retained. Missing donor record for known actor => present0. */
typedef struct {uint64_t total,oldest_event,newest_event;uint32_t donors,retained;} OriginAIMedicalAidSummaryV17;
typedef struct {
    uint64_t id,donor,patient;uint32_t day;int32_t x,y;
    uint32_t donor_before,injury_before,illness_before;
} OriginAIMedicalAidEventV17;
typedef struct {uint64_t actor,donated;uint32_t present,last_day;} OriginAIMedicalDonorV17;
typedef struct {
    uint64_t actor;uint32_t day,health,injury,illness,injury_recovered,illness_recovered,medicine_used;
} OriginAIMedicalVitalsV17;
uint32_t originai_v17_medical_aid_summary(OriginAIWorldV17*,OriginAIMedicalAidSummaryV17*);
uint32_t originai_v17_medical_aid_event(OriginAIWorldV17*,uint64_t id,OriginAIMedicalAidEventV17*);
uint32_t originai_v17_medical_donor(OriginAIWorldV17*,uint64_t actor,OriginAIMedicalDonorV17*);
uint32_t originai_v17_medical_vitals(OriginAIWorldV17*,uint64_t actor,OriginAIMedicalVitalsV17*);


/* Optional autonomous co-located proposals; default disabled. Uses the
 * original v6 reservation and independent maker/receiver valuation. No
 * price, currency, explicit force or implicit new market. Disable stops
 * new proposals, preserving existing pending contract/cancel semantics. */
typedef struct {uint32_t enabled,proposed,distinct_makers,pending,accepted,closed_without_exchange,history_limit;} OriginAIAutoBarterSummaryV17;
typedef struct {uint64_t offer;uint32_t autonomous,posted_day;int32_t x,y;} OriginAIAutoBarterProvenanceV17;
typedef struct {uint64_t maker;uint32_t present,last_offer_day;} OriginAIAutoBarterMakerV17;
uint32_t originai_v17_set_auto_barter(OriginAIWorldV17*,uint32_t enabled);
uint32_t originai_v17_auto_barter_summary(OriginAIWorldV17*,OriginAIAutoBarterSummaryV17*);
uint32_t originai_v17_auto_barter_provenance(OriginAIWorldV17*,uint64_t offer,OriginAIAutoBarterProvenanceV17*);
uint32_t originai_v17_auto_barter_maker(OriginAIWorldV17*,uint64_t maker,OriginAIAutoBarterMakerV17*);


/* Voluntary existing communal access, fictional normalized resources.
 * Totals arrays [Food, raw Water, processed PotableWater]. Policy defaults
 * disabled. Each actual issue event records whether that unit was consumed
 * in its actor step. Latest 256 events, cumulative totals retained.
 * Missing record for a known settlement returns present=0. No water-safety
 * or equitable-rationing claim; no command overriding actor ownership. */
enum {ORIGINAI_V17_RATION_FOOD=1,ORIGINAI_V17_RATION_RAW_WATER,ORIGINAI_V17_RATION_POTABLE_WATER};
typedef struct {uint64_t issued[3],consumed[3],oldest_event,newest_event;uint32_t enabled,settlements,retained;} OriginAIRationSummaryV17;
typedef struct {uint64_t settlement,issued[3],consumed[3];uint32_t present,last_day,issued_today[3],consumed_today[3];} OriginAIRationSettlementV17;
typedef struct {uint64_t id,actor,settlement;uint32_t day,kind,stock_before,consumed;} OriginAIRationEventV17;
uint32_t originai_v17_set_rationing(OriginAIWorldV17*,uint32_t enabled);
uint32_t originai_v17_ration_summary(OriginAIWorldV17*,OriginAIRationSummaryV17*);
uint32_t originai_v17_ration_settlement(OriginAIWorldV17*,uint64_t settlement,OriginAIRationSettlementV17*);
uint32_t originai_v17_ration_event(OriginAIWorldV17*,uint64_t id,OriginAIRationEventV17*);


/* Optional finite daily health protection, provisional game balance.
 * One actually built BasicShelter, up to four usable places by durability.
 * Claims are historical applied health benefit, not bed reservations or
 * guaranteed housing. At a day boundary availability refers to the next day.
 * No forced occupancy; capacity figures apply only when policy is enabled. */
typedef struct {uint64_t total_protected_days;uint32_t enabled,sites;} OriginAIShelterSummaryV17;
typedef struct {uint64_t settlement,total_protected_days,actors[4];uint32_t capacity_at_claim[4],present,last_day,claims,
    availability_day,capacity,used_today,remaining;} OriginAIShelterSiteV17;
uint32_t originai_v17_set_finite_shelter(OriginAIWorldV17*,uint32_t enabled);
uint32_t originai_v17_shelter_summary(OriginAIWorldV17*,OriginAIShelterSummaryV17*);
uint32_t originai_v17_shelter_site(OriginAIWorldV17*,uint64_t settlement,OriginAIShelterSiteV17*);


/* Optional transfer of fictional survey calibration via documented original
 * validated participant's actual arrived migration and voluntary local
 * demonstration. No direct setter for adoption. Real communal Stone+Fiber
 * consumed only at completion. Effect starts the following day. Existing
 * survey_technology query still identifies original local validated research. */
typedef struct {uint64_t attempts,refusals,closed;uint32_t enabled,sites,pending,adopted;} OriginAIDiffusionSummaryV17;
typedef struct {uint64_t settlement,refusals,source,research,carrier,learner;
    uint32_t present,attempts,closed,last_offer_day,pending,adopted,migration_started,arrived_day,demonstrated_day,traversed,learned_day,effective_day;
} OriginAIDiffusionSiteV17;
uint32_t originai_v17_set_survey_diffusion(OriginAIWorldV17*,uint32_t enabled);
uint32_t originai_v17_diffusion_summary(OriginAIWorldV17*,OriginAIDiffusionSummaryV17*);
uint32_t originai_v17_diffusion_site(OriginAIWorldV17*,uint64_t settlement,OriginAIDiffusionSiteV17*);
uint32_t originai_v17_effective_survey_days(OriginAIWorldV17*,uint64_t settlement,uint32_t day,uint32_t*);


#ifdef __cplusplus
}
#endif
#endif

