#ifndef ORIGINAI_V11_H
#define ORIGINAI_V11_H
#include "originai_v4.h"
#ifdef __cplusplus
extern "C" {
#endif
/* Opaque v11 world; exclusive caller ownership, no internal pointers returned.
 * No API sets romantic choices, consent, conception, pregnancy or parentage.
 * Generic statuses 0..8 match v4; migration 9..12 match v4 categories.
 * All pregnancy/relationship events are abstract fictional simulation records. */
typedef struct OriginAIWorldV11 OriginAIWorldV11;
enum { ORIGINAI_V11_OK=0,ORIGINAI_V11_INVALID=1,ORIGINAI_V11_INTERNAL=2,ORIGINAI_V11_BUSY=3,ORIGINAI_V11_CAPACITY=4,
       ORIGINAI_V11_NO_ROUTE=5,ORIGINAI_V11_INSUFFICIENT=6,ORIGINAI_V11_UNRESOLVED_CANON=7,ORIGINAI_V11_BAD_SAVE=8,
       ORIGINAI_V11_NONSPATIAL_HISTORY=9,ORIGINAI_V11_UNSAFE_BOUNDARY=10,ORIGINAI_V11_ALREADY_MODERN=11,ORIGINAI_V11_NOT_CANONICAL=12 };
enum { ORIGINAI_V11_CANONICAL=0,ORIGINAI_V11_SYNTHETIC_REGION=1,ORIGINAI_V11_COMPACT=0,ORIGINAI_V11_JSON=1 };
enum { ORIGINAI_V11_INFANT=1,ORIGINAI_V11_YOUNG_CHILD,ORIGINAI_V11_CHILD,ORIGINAI_V11_ADOLESCENT,ORIGINAI_V11_ADULT,ORIGINAI_V11_ELDER };
enum { ORIGINAI_V11_GESTATIONAL=1,ORIGINAI_V11_DONOR=2,ORIGINAI_V11_ROLE_UNSPECIFIED=3 };
enum { ORIGINAI_V11_GATE_ELIGIBLE=1,ORIGINAI_V11_GATE_NOT_HUMAN,ORIGINAI_V11_GATE_NOT_ADULT,ORIGINAI_V11_GATE_NOT_LIVING,
       ORIGINAI_V11_GATE_CLOSE_KIN,ORIGINAI_V11_GATE_NOT_MUTUAL_LOVE,ORIGINAI_V11_GATE_NOT_SHARED_INTENT,ORIGINAI_V11_GATE_INCOMPATIBLE,
       ORIGINAI_V11_GATE_HEALTH_OR_NEEDS,ORIGINAI_V11_GATE_NOT_COLOCATED,ORIGINAI_V11_GATE_STALE_INTENT,ORIGINAI_V11_GATE_RECENT_COERCION };
enum { ORIGINAI_V11_PREGNANCY_ONGOING=1,ORIGINAI_V11_PREGNANCY_READY=2,ORIGINAI_V11_PREGNANCY_BORN=3,ORIGINAI_V11_PREGNANCY_LOST=4 };
enum { ORIGINAI_V11_EVENT_INTEREST=1,ORIGINAI_V11_EVENT_LOVE,ORIGINAI_V11_EVENT_PARENT_INTENT,ORIGINAI_V11_EVENT_GUARDIAN_ACCEPTED,
       ORIGINAI_V11_EVENT_GUARDIAN_REFUSED,ORIGINAI_V11_EVENT_CARE,ORIGINAI_V11_EVENT_COERCION_REFUSED,ORIGINAI_V11_EVENT_CONCEIVED,
       ORIGINAI_V11_EVENT_PREGNANCY_LOST,ORIGINAI_V11_EVENT_BIRTH,ORIGINAI_V11_EVENT_LIFE_ENDED,ORIGINAI_V11_EVENT_COMMITMENT };
typedef OriginAIPopulationV4 OriginAIPopulationV11;
typedef OriginAIEntityV4 OriginAIEntityV11;
typedef OriginAIChunkV4 OriginAIChunkV11;
typedef OriginAISettlementV4 OriginAISettlementV11;
typedef OriginAIExecutionV4 OriginAIExecutionV11;
typedef struct {
    uint64_t id,parents[2],guardians[2];
    uint32_t age,stage,role,romantic_drive,parenthood_drive,relationship_count,birth_present,birth_day,guardian_count,former_guardian_count;
} OriginAIHumanV11;
typedef struct {
    uint64_t peer;
    uint32_t meetings,attraction,affection,trust,first_contact,last_contact,choice,choice_day,parenthood,parenthood_day,mutual,commitment,commitment_day,mutual_commitment;
} OriginAIRomanceV11;
typedef struct {
    uint64_t id,gestator,donor,child;
    uint32_t present,status,conceived_day,due_day,updated_day,finished_day,risk,nutrition_deficits,intent_days[2],parent_ages[2];
} OriginAIPregnancyV11;
typedef struct {uint64_t id,actor,peer;uint32_t day,kind,amount;} OriginAIFamilyEventV11;
/* Coalesced total counts for all 12 event kinds; latest 256 event IDs retained. */
typedef struct {uint64_t counts[12],oldest_id,newest_id;uint32_t retained;} OriginAIFamilyEventsV11;
typedef struct {uint64_t attempts,failed,pregnancies;} OriginAIConceptionsV11;
typedef struct {OriginAIProgressV4 core;uint32_t births;uint64_t family_events;} OriginAIProgressV11;
typedef struct {
    uint32_t source_version,spatial_version,completed_day,pending_days,entity_records,initialized_positions;
    uint8_t source_hash[64],spatial_hash[64];
} OriginAIUpgradeV11;
uint32_t originai_v11_version(void);
uint32_t originai_v11_create(uint64_t seed,uint32_t mode,uint32_t count,OriginAIWorldV11 **out);
uint32_t originai_v11_close(OriginAIWorldV11 *world);
uint32_t originai_v11_population(OriginAIWorldV11 *world,OriginAIPopulationV11 *out);
uint32_t originai_v11_advance(OriginAIWorldV11 *world,uint32_t days,uint32_t budget,OriginAIProgressV11 *out);
uint32_t originai_v11_entity(OriginAIWorldV11 *world,uint64_t id,OriginAIEntityV11 *out);
uint32_t originai_v11_human(OriginAIWorldV11 *world,uint64_t id,OriginAIHumanV11 *out);
/* Neutral procedural parameters 0..100, not a medical or genetic-health score.
 * founder_lineage_mask records only which canonical founder roots contributed. */
typedef struct {uint64_t appearance_seed;uint32_t physical[8],temperament[5],founder_lineage_mask;} OriginAIHumanGenomeV11;
uint32_t originai_v11_genome(OriginAIWorldV11 *world,uint64_t id,OriginAIHumanGenomeV11 *out);
uint32_t originai_v11_bottleneck_unresolved(OriginAIWorldV11 *world,uint32_t *out);
uint32_t originai_v11_former_guardian(OriginAIWorldV11 *world,uint64_t actor,uint32_t index,uint64_t *out);
uint32_t originai_v11_romance(OriginAIWorldV11 *world,uint64_t id,uint32_t index,OriginAIRomanceV11 *out);
/* Eligibility query only; success is not conception, which requires actual
 * independent NPC interaction and deterministic probabilistic biological checks. */
uint32_t originai_v11_parenthood_gate(OriginAIWorldV11 *world,uint64_t a,uint64_t b,uint32_t *out);
uint32_t originai_v11_offer_guardianship(OriginAIWorldV11 *world,uint64_t adult,uint64_t child,uint32_t *reply);
/* Abusive directive is refused, causes bounded affect, never sets consent. */
uint32_t originai_v11_refuse_coercion(OriginAIWorldV11 *world,uint64_t a,uint64_t b);
uint32_t originai_v11_conceptions(OriginAIWorldV11 *world,OriginAIConceptionsV11 *out);
uint32_t originai_v11_pregnancy(OriginAIWorldV11 *world,uint64_t id,OriginAIPregnancyV11 *out);
uint32_t originai_v11_active_pregnancy(OriginAIWorldV11 *world,uint64_t actor,OriginAIPregnancyV11 *out);
uint32_t originai_v11_family_events(OriginAIWorldV11 *world,OriginAIFamilyEventsV11 *out);
uint32_t originai_v11_family_event(OriginAIWorldV11 *world,uint64_t event_id,OriginAIFamilyEventV11 *out);
uint32_t originai_v11_interest(OriginAIWorldV11 *world,uint32_t enabled,int32_t x,int32_t y,uint32_t detailed,uint32_t local,uint32_t settlement,uint32_t regional);
uint32_t originai_v11_gather(OriginAIWorldV11 *world,uint64_t actor,uint32_t r,uint32_t amount);
uint32_t originai_v11_transfer(OriginAIWorldV11 *world,uint64_t from,uint64_t to,uint32_t r,uint32_t amount);
uint32_t originai_v11_deposit(OriginAIWorldV11 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount);
uint32_t originai_v11_withdraw(OriginAIWorldV11 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount);
uint32_t originai_v11_build(OriginAIWorldV11 *world,uint64_t actor,uint64_t settlement,uint32_t kind);
uint32_t originai_v11_cancel_build(OriginAIWorldV11 *world,uint64_t actor,uint64_t settlement);
uint32_t originai_v11_spawn_synthetic(OriginAIWorldV11 *world,uint32_t kind,uint32_t detail,uint32_t age,int32_t x,int32_t y,uint64_t *out);
uint32_t originai_v11_retire_synthetic(OriginAIWorldV11 *world,uint64_t id);
uint32_t originai_v11_establish(OriginAIWorldV11 *world,uint64_t actor,const uint8_t *name,uint32_t len,uint64_t *out);
uint32_t originai_v11_invite(OriginAIWorldV11 *world,uint64_t settlement,uint64_t actor,uint32_t *accepted);
uint32_t originai_v11_leave(OriginAIWorldV11 *world,uint64_t actor);
uint32_t originai_v11_offer_travel(OriginAIWorldV11 *world,uint64_t actor,int32_t x,int32_t y,uint32_t *reply);
uint32_t originai_v11_offer_migration(OriginAIWorldV11 *world,uint64_t actor,uint64_t destination,uint32_t *reply);
uint32_t originai_v11_post_supply(OriginAIWorldV11 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount,uint32_t priority,uint64_t *out);
uint32_t originai_v11_cancel_supply(OriginAIWorldV11 *world,uint64_t actor,uint64_t task);
uint32_t originai_v11_abandon_task(OriginAIWorldV11 *world,uint64_t actor);
uint32_t originai_v11_chunk(OriginAIWorldV11 *world,int32_t x,int32_t y,OriginAIChunkV11 *out);
uint32_t originai_v11_settlement(OriginAIWorldV11 *world,uint64_t id,OriginAISettlementV11 *out);
uint32_t originai_v11_execution(OriginAIWorldV11 *world,OriginAIExecutionV11 *out);
uint32_t originai_v11_set_workers(OriginAIWorldV11 *world,uint32_t count); /* only1 */
uint32_t originai_v11_clear_caches(OriginAIWorldV11 *world);
uint32_t originai_v11_hash(OriginAIWorldV11 *world,uint8_t out[64]);
/* Compact format=0, plain=1. NULL buffer+capacity0 queries required size.
 * Too-small buffer unchanged, required size written. Explicit migration only. */
uint32_t originai_v11_save(OriginAIWorldV11 *world,uint32_t format,uint8_t *buffer,uint32_t capacity,uint32_t *out_len);
uint32_t originai_v11_load(const uint8_t *bytes,uint32_t len,OriginAIWorldV11 **out);
uint32_t originai_v11_migrate(const uint8_t *bytes,uint32_t len,OriginAIWorldV11 **out,OriginAIUpgradeV11 *receipt);
/* v6 indexed goods and recipes. IDs are zero-based and stable in this ABI.
 * No direct inventory mutation, forced labor or instant construction operation. */
#define ORIGINAI_V11_GOODS_COUNT 15u
enum {ORIGINAI_V11_HAND_TOOL=0,ORIGINAI_V11_SPLIT_TIMBER,ORIGINAI_V11_WOOD_OFFCUT,ORIGINAI_V11_DRESSED_STONE,
 ORIGINAI_V11_STONE_RUBBLE,ORIGINAI_V11_CORDAGE,ORIGINAI_V11_FIBER_RESIDUE,ORIGINAI_V11_TOOL_SCRAP,ORIGINAI_V11_FUEL,
 ORIGINAI_V11_AGGREGATE,ORIGINAI_V11_ORGANIC_WASTE,ORIGINAI_V11_COMPOST,ORIGINAI_V11_CROP_SEED,ORIGINAI_V11_POTABLE_WATER,ORIGINAI_V11_ASH};
enum {ORIGINAI_V11_RECIPE_TOOL=0,ORIGINAI_V11_RECIPE_SPLIT_TIMBER,ORIGINAI_V11_RECIPE_DRESS_STONE,ORIGINAI_V11_RECIPE_TWIST_FIBER,
 ORIGINAI_V11_RECIPE_RECOVER_FUEL,ORIGINAI_V11_RECIPE_RECOVER_AGGREGATE,ORIGINAI_V11_RECIPE_COMPOST,ORIGINAI_V11_RECIPE_RECOVER_TOOL_PARTS,
 ORIGINAI_V11_RECIPE_REPAIR_SHELTER,ORIGINAI_V11_RECIPE_REPAIR_STORAGE,ORIGINAI_V11_RECIPE_DEMOLISH_SHELTER,ORIGINAI_V11_RECIPE_DEMOLISH_STORAGE,
 ORIGINAI_V11_RECIPE_SELECT_SEED,ORIGINAI_V11_RECIPE_PLANT_CROP,ORIGINAI_V11_RECIPE_HARVEST_CROP,ORIGINAI_V11_RECIPE_TREAT_WATER,ORIGINAI_V11_RECIPE_HEAT_CAMP};
enum {ORIGINAI_V11_PROCESS_OPEN=1,ORIGINAI_V11_PROCESS_COMPLETE=2,ORIGINAI_V11_PROCESS_CANCELLED=3};
typedef struct {uint32_t raw[6],input[15],output[15],labor,skill,needs_tool,special;} OriginAIRecipeV11;
typedef struct {uint64_t id,settlement,worker;
 uint32_t recipe,state,priority,posted_day,progress,required,lease_until,refusals,releases,result_units,raw[6],goods[15];} OriginAIProcessingV11;
typedef struct {uint32_t amounts[15],tool_uses,food_exposure;uint64_t spoiled;} OriginAIGoodsV11;
typedef struct {uint64_t raw_processed[6],raw_spoiled[6],created[15],used[15],structural_inputs[6],structural_salvage[6],structural_discard[6],
 sown_seeds,failed_crops,cultivated_food,irrigation_water,potable_consumed;} OriginAIEconomyTotalsV11;
typedef struct {uint32_t present,durability,built_day,last_inspection,repairs,material[6];} OriginAIConditionV11;
typedef struct {uint32_t present,planted_day,last_growth_day,growth,moisture,health,fertility,irrigated,dry_days,ripe,yield_units;} OriginAICropV11;
typedef struct {uint32_t last_heat_day,heat_jobs,treatment_jobs;} OriginAIUtilityV11;
uint32_t originai_v11_recipe(OriginAIWorldV11*,uint32_t,OriginAIRecipeV11*);
uint32_t originai_v11_processing_count(OriginAIWorldV11*,uint32_t*);
uint32_t originai_v11_offer_processing(OriginAIWorldV11*,uint64_t actor,uint64_t settlement,uint32_t recipe,uint32_t priority,uint64_t* job);
uint32_t originai_v11_cancel_processing(OriginAIWorldV11*,uint64_t actor,uint64_t job);
uint32_t originai_v11_processing(OriginAIWorldV11*,uint64_t job,OriginAIProcessingV11*);
uint32_t originai_v11_goods(OriginAIWorldV11*,uint64_t settlement,OriginAIGoodsV11*);
uint32_t originai_v11_personal_goods(OriginAIWorldV11*,uint64_t actor,OriginAIGoodsV11*);
uint32_t originai_v11_withdraw_good(OriginAIWorldV11*,uint64_t actor,uint64_t settlement,uint32_t good,uint32_t amount);
uint32_t originai_v11_deposit_good(OriginAIWorldV11*,uint64_t actor,uint64_t settlement,uint32_t good,uint32_t amount);
uint32_t originai_v11_transfer_good(OriginAIWorldV11*,uint64_t from,uint64_t to,uint32_t good,uint32_t amount);
uint32_t originai_v11_economy_totals(OriginAIWorldV11*,OriginAIEconomyTotalsV11*);
uint32_t originai_v11_condition(OriginAIWorldV11*,uint64_t settlement,uint32_t kind,OriginAIConditionV11*);
uint32_t originai_v11_crop(OriginAIWorldV11*,uint64_t settlement,OriginAICropV11*);
uint32_t originai_v11_utilities(OriginAIWorldV11*,uint64_t settlement,OriginAIUtilityV11*);


/* Optional additive reciprocal barter. Receiver consent occurs only during
 * its autonomous daily step, never through a force-accept setter. */
enum {ORIGINAI_V11_BARTER_RAW=0,ORIGINAI_V11_BARTER_GOOD=1};
enum {ORIGINAI_V11_BARTER_PENDING=1,ORIGINAI_V11_BARTER_ACCEPTED,ORIGINAI_V11_BARTER_MAKER_REFUSED,
 ORIGINAI_V11_BARTER_RECEIVER_REFUSED,ORIGINAI_V11_BARTER_UNAVAILABLE,ORIGINAI_V11_BARTER_CANCELLED,
 ORIGINAI_V11_BARTER_EXPIRED,ORIGINAI_V11_BARTER_SEPARATED,ORIGINAI_V11_BARTER_PARTICIPANT_ENDED};
typedef struct {uint32_t kind,asset,amount;} OriginAIBarterLegV11;
typedef struct {uint64_t id,maker,receiver;OriginAIBarterLegV11 offered,requested;uint32_t posted_day,expires_day,resolved,resolved_day,status;} OriginAIBarterV11;
uint32_t originai_v11_barter_count(OriginAIWorldV11*,uint32_t*);
uint32_t originai_v11_offer_barter(OriginAIWorldV11*,uint64_t maker,uint64_t receiver,uint32_t offered_kind,uint32_t offered_asset,uint32_t offered_amount,uint32_t requested_kind,uint32_t requested_asset,uint32_t requested_amount,uint64_t* offer);
uint32_t originai_v11_cancel_barter(OriginAIWorldV11*,uint64_t maker,uint64_t offer);
uint32_t originai_v11_barter(OriginAIWorldV11*,uint64_t offer,OriginAIBarterV11*);


/* Community institutions, actual ballots and learned shared practice.
 * No C call elects a leader, casts a vote, assigns a belief or forces participation. */
enum {ORIGINAI_V11_POLICY_BALANCED=0,ORIGINAI_V11_POLICY_FOOD_RESERVE,ORIGINAI_V11_POLICY_WATER_RESERVE};
enum {ORIGINAI_V11_COUNCIL_FORMED=0,ORIGINAI_V11_COUNCIL_JOINED,ORIGINAI_V11_COUNCIL_DEPARTED,ORIGINAI_V11_ELECTION_OPENED,
 ORIGINAI_V11_ELECTED,ORIGINAI_V11_ELECTION_FAILED,ORIGINAI_V11_LEADER_ENDED,ORIGINAI_V11_POLICY_PROPOSED,ORIGINAI_V11_POLICY_ADOPTED,ORIGINAI_V11_POLICY_REJECTED};
enum {ORIGINAI_V11_PRACTICE_AID=0,ORIGINAI_V11_PRACTICE_TEACHING=1};
typedef struct {
 uint64_t settlement,organizer,leader;
 uint32_t formed_day,members,opted_out,term_ends,next_election,election_present,election_closes,candidates,election_votes,last_election_day,last_electorate;
 uint64_t last_winner;
 uint32_t last_votes,confidence,policy,policy_ballot_present,proposed_policy,policy_closes,policy_votes,last_policy_day,last_policy_adopted;
 uint64_t adopted_policies,rejected_policies;
 uint32_t present;
} OriginAICouncilV11;
typedef struct {uint64_t voter,candidate;uint32_t yes;} OriginAIVoteV11;
typedef struct {uint64_t id,settlement,actor;uint32_t day,kind,amount;} OriginAICouncilEventV11;
typedef struct {uint64_t counts[10],oldest,newest;uint32_t retained;} OriginAICouncilEventsV11;
typedef struct {uint64_t origin_settlement,learned_from;uint32_t level,evidence_days,transmissions,last_present,last_observed;} OriginAIPracticeV11;
typedef struct {OriginAIPracticeV11 practices[2];} OriginAIPersonCultureV11;
typedef struct {uint64_t participation_days[2],transmitted[2],cross_community_exposures[2];} OriginAICommunityCultureV11;
uint32_t originai_v11_form_council(OriginAIWorldV11*,uint64_t actor,uint64_t settlement);
uint32_t originai_v11_propose_policy(OriginAIWorldV11*,uint64_t actor,uint64_t settlement,uint32_t policy);
uint32_t originai_v11_request_council_exit(OriginAIWorldV11*,uint64_t actor,uint64_t settlement,uint32_t* accepted);
uint32_t originai_v11_council(OriginAIWorldV11*,uint64_t settlement,OriginAICouncilV11*);
uint32_t originai_v11_council_member(OriginAIWorldV11*,uint64_t settlement,uint32_t index,uint64_t* actor);
/* last=0 active vote, last=1 most recent completed vote; no vote insertion API. */
uint32_t originai_v11_election_vote(OriginAIWorldV11*,uint64_t settlement,uint32_t last,uint32_t index,OriginAIVoteV11*);
uint32_t originai_v11_policy_vote(OriginAIWorldV11*,uint64_t settlement,uint32_t last,uint32_t index,OriginAIVoteV11*);
uint32_t originai_v11_council_events(OriginAIWorldV11*,OriginAICouncilEventsV11*);
uint32_t originai_v11_council_event(OriginAIWorldV11*,uint64_t event,OriginAICouncilEventV11*);
uint32_t originai_v11_person_culture(OriginAIWorldV11*,uint64_t actor,OriginAIPersonCultureV11*);
uint32_t originai_v11_community_culture(OriginAIWorldV11*,uint64_t settlement,OriginAICommunityCultureV11*);


/* Reciprocal welcome agreement only: physical elected-leader contact and
 * actual local majority ratification, not a forced treaty or relocation. */
enum {ORIGINAI_V11_TREATY_PENDING=1,ORIGINAI_V11_TREATY_LEADER_REFUSED,ORIGINAI_V11_TREATY_REJECTED,
 ORIGINAI_V11_TREATY_RATIFIED,ORIGINAI_V11_TREATY_EXPIRED,ORIGINAI_V11_TREATY_DISSOLVED};
typedef struct {
 uint64_t id,settlements[2],leaders[2];int32_t contact_x,contact_y;
 uint32_t posted_day,closes_day,status,resolved_present,resolved_day,ratified_present,ratified_day,ends_day,electorate[2],votes[2],active;
} OriginAITreatyV11;
uint32_t originai_v11_treaty_count(OriginAIWorldV11*,uint32_t*);
uint32_t originai_v11_propose_welcome_treaty(OriginAIWorldV11*,uint64_t leader_a,uint64_t leader_b,uint64_t* treaty);
uint32_t originai_v11_treaty(OriginAIWorldV11*,uint64_t treaty,OriginAITreatyV11*);
uint32_t originai_v11_treaty_vote(OriginAIWorldV11*,uint64_t treaty,uint32_t side,uint32_t index,OriginAIVoteV11*);

/* Real bounded survey expeditions consume actor-owned daily supplies and
 * only report physically observed procedural raw-resource stock. Archived data
 * does not guarantee current stock. Research uses actual comparative trials. */
enum {ORIGINAI_V11_EXPEDITION_REFUSED=1,ORIGINAI_V11_EXPEDITION_OUTBOUND,ORIGINAI_V11_EXPEDITION_SURVEYING,
 ORIGINAI_V11_EXPEDITION_RETURNING,ORIGINAI_V11_EXPEDITION_COMPLETED,ORIGINAI_V11_EXPEDITION_ABANDONED,ORIGINAI_V11_EXPEDITION_PARTICIPANT_ENDED};
enum {ORIGINAI_V11_RESEARCH_OPEN=1,ORIGINAI_V11_RESEARCH_VALIDATED,ORIGINAI_V11_RESEARCH_FAILED,ORIGINAI_V11_RESEARCH_CANCELLED,ORIGINAI_V11_RESEARCH_EXPIRED};
typedef struct {uint64_t expedition,observer,settlement,available,capacity;int32_t x,y;uint32_t resource,terrain,day,present;} OriginAIObservationV11;
typedef struct {
 uint64_t id,actor,settlement;int32_t x,y;uint32_t resource,posted_day,route_steps,supply_required,initial_food,initial_water,
 consent,status,arrived_present,arrived_day,ended_present,ended_day,required_survey_days,survey_progress,food_used,water_used,aborted;
 OriginAIObservationV11 observation;
} OriginAIExpeditionV11;
typedef struct {
 uint64_t id,settlement,proposer,observations[2],lead,trial_workers[2],trial_samples[2],validator;
 uint32_t posted_day,status,progress,reserved[6],ended_present,ended_day,last_work_present,last_work_day,trial_present,refusals;
} OriginAIResearchV11;
typedef struct {uint64_t research;uint32_t learned_day,survey_days,present;} OriginAISurveyTechnologyV11;
uint32_t originai_v11_expedition_count(OriginAIWorldV11*,uint32_t*);
uint32_t originai_v11_offer_expedition(OriginAIWorldV11*,uint64_t actor,int32_t x,int32_t y,uint32_t resource,uint64_t* expedition);
uint32_t originai_v11_cancel_expedition(OriginAIWorldV11*,uint64_t actor);
uint32_t originai_v11_expedition(OriginAIWorldV11*,uint64_t expedition,OriginAIExpeditionV11*);
uint32_t originai_v11_archive_count(OriginAIWorldV11*,uint64_t settlement,uint32_t*);
uint32_t originai_v11_archive_observation(OriginAIWorldV11*,uint64_t settlement,uint32_t index,OriginAIObservationV11*);
uint32_t originai_v11_research_count(OriginAIWorldV11*,uint32_t*);
uint32_t originai_v11_propose_survey_research(OriginAIWorldV11*,uint64_t actor,uint64_t settlement,uint64_t first_expedition,uint64_t second_expedition,uint64_t* research);
uint32_t originai_v11_cancel_survey_research(OriginAIWorldV11*,uint64_t actor,uint64_t research);
uint32_t originai_v11_research(OriginAIWorldV11*,uint64_t research,OriginAIResearchV11*);
uint32_t originai_v11_survey_technology(OriginAIWorldV11*,uint64_t settlement,OriginAISurveyTechnologyV11*);

/* Optional strategic science priority, not a forced expedition/research.
 * Clearing stops future agenda proposals; existing expedition ownership remains. */
typedef struct {uint64_t settlement,proposer;int32_t target_x,target_y;uint32_t resource,configured_day,present;} OriginAIScienceAgendaV11;
uint32_t originai_v11_configure_science_agenda(OriginAIWorldV11*,uint64_t actor,uint64_t settlement,int32_t x,int32_t y,uint32_t resource);
uint32_t originai_v11_clear_science_agenda(OriginAIWorldV11*,uint64_t actor,uint64_t settlement);
uint32_t originai_v11_science_agenda(OriginAIWorldV11*,uint64_t settlement,OriginAIScienceAgendaV11*);

/* Optional emergent footpaths; no manual path creation or forced movement.
 * Counts reflect actual traversal; cost excludes dynamic weather penalty.
 * Present=0 for an untracked valid edge, enabled=0 before explicit enable. */
typedef struct {uint64_t traversals;int32_t from_x,from_y,to_x,to_y;uint32_t last_day,wear,present;} OriginAITrailEdgeV11;
typedef struct {uint64_t total_steps,omitted_steps;uint32_t recorded_edges,established_edges,enabled;} OriginAITrailSummaryV11;
uint32_t originai_v11_enable_footpaths(OriginAIWorldV11*);
uint32_t originai_v11_footpath_summary(OriginAIWorldV11*,OriginAITrailSummaryV11*);
uint32_t originai_v11_footpath(OriginAIWorldV11*,int32_t ax,int32_t ay,int32_t bx,int32_t by,OriginAITrailEdgeV11*);
uint32_t originai_v11_footpath_cost(OriginAIWorldV11*,int32_t ax,int32_t ay,int32_t bx,int32_t by,uint32_t* cost);

/* Biome support proxies 0..1000, not actual species populations. Effective
 * carrying capacity applies to new regeneration: physical stock may exceed it.
 * Ecology query is an engine projection, not automatic NPC knowledge. */
typedef struct {int32_t x,y;uint32_t day,known,vegetation,wildlife_support;uint64_t effective_capacity[6],available[6],harvested_since[6],damage[2],recovery[2];} OriginAIEcologyV11;
/* Fictional human game sickness only; no real pathogen or medical model. */
enum {ORIGINAI_V11_SUSCEPTIBLE=1,ORIGINAI_V11_EXPOSED,ORIGINAI_V11_INFECTIOUS,ORIGINAI_V11_RECOVERED};
enum {ORIGINAI_V11_EXPOSURE_NONE=0,ORIGINAI_V11_EXPOSURE_ENVIRONMENT,ORIGINAI_V11_EXPOSURE_LOCAL_CONTACT};
enum {ORIGINAI_V11_EVENT_ENV_EXPOSED=0,ORIGINAI_V11_EVENT_CONTACT_EXPOSED,ORIGINAI_V11_EVENT_INFECTIOUS,ORIGINAI_V11_EVENT_RECOVERED,
 ORIGINAI_V11_EVENT_IMMUNITY_ENDED,ORIGINAI_V11_EVENT_TREATED,ORIGINAI_V11_EVENT_EXPOSED_ENDED,ORIGINAI_V11_EVENT_INFECTIOUS_ENDED,ORIGINAI_V11_EVENT_RECOVERED_ENDED};
typedef struct {uint64_t actor,source_actor;int32_t exposed_x,exposed_y;uint32_t stage,case_present,source,exposed_day,infectious_present,infectious_day,recovered_present,recovered_day,immune_until,treated_days;} OriginAIDiseaseV11;
typedef struct {uint32_t stages[4];} OriginAIDiseasePopulationV11; /* S,E,I,R actual living humans */
typedef struct {uint64_t counts[9],oldest,newest;uint32_t retained;} OriginAIDiseaseEventsV11;
typedef struct {uint64_t id,actor,peer;uint32_t day,kind;} OriginAIDiseaseEventV11;
enum {ORIGINAI_V11_SANITATION_OPEN=1,ORIGINAI_V11_SANITATION_COMPLETED,ORIGINAI_V11_SANITATION_CANCELLED,ORIGINAI_V11_SANITATION_EXPIRED};
typedef struct {uint64_t id,settlement,proposer,worker;uint32_t posted_day,status,ended_present,ended_day,refusals;} OriginAISanitationV11;
typedef struct {uint64_t spent_total;uint32_t active,next_day_active,reserved;} OriginAISanitationServiceV11;
uint32_t originai_v11_ecology_cells(OriginAIWorldV11*,uint32_t*);
uint32_t originai_v11_ecology(OriginAIWorldV11*,int32_t chunk_x,int32_t chunk_y,OriginAIEcologyV11*);
uint32_t originai_v11_disease(OriginAIWorldV11*,uint64_t actor,OriginAIDiseaseV11*);
uint32_t originai_v11_disease_population(OriginAIWorldV11*,OriginAIDiseasePopulationV11*);
uint32_t originai_v11_disease_events(OriginAIWorldV11*,OriginAIDiseaseEventsV11*);
uint32_t originai_v11_disease_event(OriginAIWorldV11*,uint64_t event,OriginAIDiseaseEventV11*);
uint32_t originai_v11_sanitation_count(OriginAIWorldV11*,uint32_t*);
uint32_t originai_v11_offer_sanitation(OriginAIWorldV11*,uint64_t actor,uint64_t settlement,uint64_t* job);
uint32_t originai_v11_cancel_sanitation(OriginAIWorldV11*,uint64_t actor,uint64_t job);
uint32_t originai_v11_sanitation(OriginAIWorldV11*,uint64_t job,OriginAISanitationV11*);
uint32_t originai_v11_sanitation_service(OriginAIWorldV11*,uint64_t settlement,OriginAISanitationServiceV11*);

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
} OriginAICheckpointSlotV11;
typedef struct {
    OriginAICheckpointSlotV11 slots[2],selected;
    uint64_t prior_generation;
    uint32_t selected_present,selected_slot,invalid_peer,durability_uncertain;
} OriginAICheckpointReportV11;
uint32_t originai_v11_checkpoint_save(OriginAIWorldV11*,const uint8_t*,uint32_t,OriginAICheckpointReportV11*);
uint32_t originai_v11_checkpoint_load(const uint8_t*,uint32_t,OriginAIWorldV11**,OriginAICheckpointReportV11*);
uint32_t originai_v11_checkpoint_inspect(const uint8_t*,uint32_t,OriginAICheckpointReportV11*);

/* Cargo is a voluntary actor-owned nonperishable gift, not trade or forced labor.
 * Resource must be Wood, Stone or Fiber; 1..20 units. Driver's inventory
 * becomes reserved until physically accepted at the destination or restored.
 * Successful offer may still produce CarrierRefused, inspect job to determine.
 */
#define ORIGINAI_V11_CARGO_CARRIER_REFUSED 1u
#define ORIGINAI_V11_CARGO_OUTBOUND 2u
#define ORIGINAI_V11_CARGO_DELIVERED 3u
#define ORIGINAI_V11_CARGO_RECEIVER_REFUSED 4u
#define ORIGINAI_V11_CARGO_DESTINATION_FULL 5u
#define ORIGINAI_V11_CARGO_ABANDONED 6u
#define ORIGINAI_V11_CARGO_PARTICIPANT_ENDED 7u
typedef struct{
    uint64_t id,actor,receiver,source,destination;
    uint32_t resource,amount,posted_day,route_steps,consent,status,ended_present,ended_day;
    int32_t end_x,end_y;
    uint32_t receiver_present;
} OriginAICargoV11;
typedef struct{uint64_t delivered[6];} OriginAICargoTotalsV11;
uint32_t originai_v11_offer_cargo(OriginAIWorldV11*,uint64_t,uint64_t,uint32_t,uint32_t,uint64_t*);
uint32_t originai_v11_cancel_cargo(OriginAIWorldV11*,uint64_t);
uint32_t originai_v11_cargo_count(OriginAIWorldV11*,uint32_t*);
uint32_t originai_v11_cargo(OriginAIWorldV11*,uint64_t,OriginAICargoV11*);
uint32_t originai_v11_cargo_totals(OriginAIWorldV11*,OriginAICargoTotalsV11*);

/* Optional autonomous gifts. Disabled by default; disabling prevents new
 * observed-contact based offers but does not cancel already active deliveries.
 * Contact is a bounded remembered actual encounter, not a current remote lookup.
 * No direct API can inject contact or set an actor's consent.
 */
typedef struct{uint32_t enabled,remembered_contacts;} OriginAICargoAutonomyV11;
typedef struct{uint64_t peer,settlement;uint32_t observed_day,present;} OriginAICargoContactV11;
typedef struct{uint32_t autonomous,contact_present,contact_day;} OriginAICargoProvenanceV11;
uint32_t originai_v11_set_cargo_autonomy(OriginAIWorldV11*,uint32_t);
uint32_t originai_v11_cargo_autonomy(OriginAIWorldV11*,OriginAICargoAutonomyV11*);
uint32_t originai_v11_cargo_contact(OriginAIWorldV11*,uint64_t,OriginAICargoContactV11*);
uint32_t originai_v11_cargo_provenance(OriginAIWorldV11*,uint64_t,OriginAICargoProvenanceV11*);

/* Explicit synthetic evidence reserve; default and canonical strictly 100k.
 * Initial and simultaneous living cap remain 100k. Caller chooses a lifetime
 * record limit 100001..110000 once before simulated time starts. No device
 * RAM/serialization guarantee; Capacity remains an explicit possible result.
 */
#define ORIGINAI_V11_MAX_SYNTHETIC_RECORDS 110000u
typedef struct{uint32_t total_records,living,ready_births,initial_limit,living_limit,lifetime_limit,opted_in;} OriginAIRecordCapacityV11;
uint32_t originai_v11_create_reserved(uint64_t seed,uint32_t count,uint32_t record_limit,OriginAIWorldV11**);
uint32_t originai_v11_configure_record_limit(OriginAIWorldV11*,uint32_t);
uint32_t originai_v11_record_capacity(OriginAIWorldV11*,OriginAIRecordCapacityV11*);

/* Spatial-11 state, compact OAI12D dictionary wire. Optional autonomous
 * founding/local join disabled by default; actual vacancy lifecycle always
 * tracked in spatial11. No automatic enrollment, new people or removed stock.
 * Dates with present==0 are unknown/absent (not necessarily day0). Abandoned
 * means at least 30 observed days with no members, not destruction. */
#define ORIGINAI_V11_SETTLEMENT_OCCUPIED 1u
#define ORIGINAI_V11_SETTLEMENT_VACANT 2u
#define ORIGINAI_V11_SETTLEMENT_ABANDONED 3u
typedef struct{
    uint64_t settlement;
    uint32_t residents,status,founded_present,founded_day,autonomous_founder,empty_present,empty_since,
      abandoned_present,abandoned_since,last_abandoned_present,last_abandoned_day,last_reoccupied_present,last_reoccupied_day,abandonments,reoccupations;
} OriginAISettlementLifecycleV11;
typedef struct{uint32_t occupied,vacant,abandoned;} OriginAISettlementLifecycleCountsV11;
uint32_t originai_v11_set_settlement_autonomy(OriginAIWorldV11*,uint32_t);
uint32_t originai_v11_settlement_autonomy(OriginAIWorldV11*,uint32_t*);
uint32_t originai_v11_settlement_lifecycle(OriginAIWorldV11*,uint64_t,OriginAISettlementLifecycleV11*);
uint32_t originai_v11_settlement_lifecycle_counts(OriginAIWorldV11*,OriginAISettlementLifecycleCountsV11*);

#ifdef __cplusplus
}
#endif
#endif

