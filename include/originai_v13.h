#ifndef ORIGINAI_V13_H
#define ORIGINAI_V13_H
#include "originai_v4.h"
#ifdef __cplusplus
extern "C" {
#endif
/* Opaque v13 world; exclusive caller ownership, no internal pointers returned.
 * No API sets romantic choices, consent, conception, pregnancy or parentage.
 * Generic statuses 0..8 match v4; migration 9..12 match v4 categories.
 * All pregnancy/relationship events are abstract fictional simulation records. */
typedef struct OriginAIWorldV13 OriginAIWorldV13;
enum { ORIGINAI_V13_OK=0,ORIGINAI_V13_INVALID=1,ORIGINAI_V13_INTERNAL=2,ORIGINAI_V13_BUSY=3,ORIGINAI_V13_CAPACITY=4,
       ORIGINAI_V13_NO_ROUTE=5,ORIGINAI_V13_INSUFFICIENT=6,ORIGINAI_V13_UNRESOLVED_CANON=7,ORIGINAI_V13_BAD_SAVE=8,
       ORIGINAI_V13_NONSPATIAL_HISTORY=9,ORIGINAI_V13_UNSAFE_BOUNDARY=10,ORIGINAI_V13_ALREADY_MODERN=11,ORIGINAI_V13_NOT_CANONICAL=12 };
enum { ORIGINAI_V13_CANONICAL=0,ORIGINAI_V13_SYNTHETIC_REGION=1,ORIGINAI_V13_COMPACT=0,ORIGINAI_V13_JSON=1 };
enum { ORIGINAI_V13_INFANT=1,ORIGINAI_V13_YOUNG_CHILD,ORIGINAI_V13_CHILD,ORIGINAI_V13_ADOLESCENT,ORIGINAI_V13_ADULT,ORIGINAI_V13_ELDER };
enum { ORIGINAI_V13_GESTATIONAL=1,ORIGINAI_V13_DONOR=2,ORIGINAI_V13_ROLE_UNSPECIFIED=3 };
enum { ORIGINAI_V13_GATE_ELIGIBLE=1,ORIGINAI_V13_GATE_NOT_HUMAN,ORIGINAI_V13_GATE_NOT_ADULT,ORIGINAI_V13_GATE_NOT_LIVING,
       ORIGINAI_V13_GATE_CLOSE_KIN,ORIGINAI_V13_GATE_NOT_MUTUAL_LOVE,ORIGINAI_V13_GATE_NOT_SHARED_INTENT,ORIGINAI_V13_GATE_INCOMPATIBLE,
       ORIGINAI_V13_GATE_HEALTH_OR_NEEDS,ORIGINAI_V13_GATE_NOT_COLOCATED,ORIGINAI_V13_GATE_STALE_INTENT,ORIGINAI_V13_GATE_RECENT_COERCION };
enum { ORIGINAI_V13_PREGNANCY_ONGOING=1,ORIGINAI_V13_PREGNANCY_READY=2,ORIGINAI_V13_PREGNANCY_BORN=3,ORIGINAI_V13_PREGNANCY_LOST=4 };
enum { ORIGINAI_V13_EVENT_INTEREST=1,ORIGINAI_V13_EVENT_LOVE,ORIGINAI_V13_EVENT_PARENT_INTENT,ORIGINAI_V13_EVENT_GUARDIAN_ACCEPTED,
       ORIGINAI_V13_EVENT_GUARDIAN_REFUSED,ORIGINAI_V13_EVENT_CARE,ORIGINAI_V13_EVENT_COERCION_REFUSED,ORIGINAI_V13_EVENT_CONCEIVED,
       ORIGINAI_V13_EVENT_PREGNANCY_LOST,ORIGINAI_V13_EVENT_BIRTH,ORIGINAI_V13_EVENT_LIFE_ENDED,ORIGINAI_V13_EVENT_COMMITMENT };
typedef OriginAIPopulationV4 OriginAIPopulationV13;
typedef OriginAIEntityV4 OriginAIEntityV13;
typedef OriginAIChunkV4 OriginAIChunkV13;
typedef OriginAISettlementV4 OriginAISettlementV13;
typedef OriginAIExecutionV4 OriginAIExecutionV13;
typedef struct {
    uint64_t id,parents[2],guardians[2];
    uint32_t age,stage,role,romantic_drive,parenthood_drive,relationship_count,birth_present,birth_day,guardian_count,former_guardian_count;
} OriginAIHumanV13;
typedef struct {
    uint64_t peer;
    uint32_t meetings,attraction,affection,trust,first_contact,last_contact,choice,choice_day,parenthood,parenthood_day,mutual,commitment,commitment_day,mutual_commitment;
} OriginAIRomanceV13;
typedef struct {
    uint64_t id,gestator,donor,child;
    uint32_t present,status,conceived_day,due_day,updated_day,finished_day,risk,nutrition_deficits,intent_days[2],parent_ages[2];
} OriginAIPregnancyV13;
typedef struct {uint64_t id,actor,peer;uint32_t day,kind,amount;} OriginAIFamilyEventV13;
/* Coalesced total counts for all 12 event kinds; latest 256 event IDs retained. */
typedef struct {uint64_t counts[12],oldest_id,newest_id;uint32_t retained;} OriginAIFamilyEventsV13;
typedef struct {uint64_t attempts,failed,pregnancies;} OriginAIConceptionsV13;
typedef struct {OriginAIProgressV4 core;uint32_t births;uint64_t family_events;} OriginAIProgressV13;
typedef struct {
    uint32_t source_version,spatial_version,completed_day,pending_days,entity_records,initialized_positions;
    uint8_t source_hash[64],spatial_hash[64];
} OriginAIUpgradeV13;
uint32_t originai_v13_version(void);
uint32_t originai_v13_create(uint64_t seed,uint32_t mode,uint32_t count,OriginAIWorldV13 **out);
uint32_t originai_v13_close(OriginAIWorldV13 *world);
uint32_t originai_v13_population(OriginAIWorldV13 *world,OriginAIPopulationV13 *out);
uint32_t originai_v13_advance(OriginAIWorldV13 *world,uint32_t days,uint32_t budget,OriginAIProgressV13 *out);
uint32_t originai_v13_entity(OriginAIWorldV13 *world,uint64_t id,OriginAIEntityV13 *out);
uint32_t originai_v13_human(OriginAIWorldV13 *world,uint64_t id,OriginAIHumanV13 *out);
/* Neutral procedural parameters 0..100, not a medical or genetic-health score.
 * founder_lineage_mask records only which canonical founder roots contributed. */
typedef struct {uint64_t appearance_seed;uint32_t physical[8],temperament[5],founder_lineage_mask;} OriginAIHumanGenomeV13;
uint32_t originai_v13_genome(OriginAIWorldV13 *world,uint64_t id,OriginAIHumanGenomeV13 *out);
uint32_t originai_v13_bottleneck_unresolved(OriginAIWorldV13 *world,uint32_t *out);
uint32_t originai_v13_former_guardian(OriginAIWorldV13 *world,uint64_t actor,uint32_t index,uint64_t *out);
uint32_t originai_v13_romance(OriginAIWorldV13 *world,uint64_t id,uint32_t index,OriginAIRomanceV13 *out);
/* Eligibility query only; success is not conception, which requires actual
 * independent NPC interaction and deterministic probabilistic biological checks. */
uint32_t originai_v13_parenthood_gate(OriginAIWorldV13 *world,uint64_t a,uint64_t b,uint32_t *out);
uint32_t originai_v13_offer_guardianship(OriginAIWorldV13 *world,uint64_t adult,uint64_t child,uint32_t *reply);
/* Abusive directive is refused, causes bounded affect, never sets consent. */
uint32_t originai_v13_refuse_coercion(OriginAIWorldV13 *world,uint64_t a,uint64_t b);
uint32_t originai_v13_conceptions(OriginAIWorldV13 *world,OriginAIConceptionsV13 *out);
uint32_t originai_v13_pregnancy(OriginAIWorldV13 *world,uint64_t id,OriginAIPregnancyV13 *out);
uint32_t originai_v13_active_pregnancy(OriginAIWorldV13 *world,uint64_t actor,OriginAIPregnancyV13 *out);
uint32_t originai_v13_family_events(OriginAIWorldV13 *world,OriginAIFamilyEventsV13 *out);
uint32_t originai_v13_family_event(OriginAIWorldV13 *world,uint64_t event_id,OriginAIFamilyEventV13 *out);
uint32_t originai_v13_interest(OriginAIWorldV13 *world,uint32_t enabled,int32_t x,int32_t y,uint32_t detailed,uint32_t local,uint32_t settlement,uint32_t regional);
uint32_t originai_v13_gather(OriginAIWorldV13 *world,uint64_t actor,uint32_t r,uint32_t amount);
uint32_t originai_v13_transfer(OriginAIWorldV13 *world,uint64_t from,uint64_t to,uint32_t r,uint32_t amount);
uint32_t originai_v13_deposit(OriginAIWorldV13 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount);
uint32_t originai_v13_withdraw(OriginAIWorldV13 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount);
uint32_t originai_v13_build(OriginAIWorldV13 *world,uint64_t actor,uint64_t settlement,uint32_t kind);
uint32_t originai_v13_cancel_build(OriginAIWorldV13 *world,uint64_t actor,uint64_t settlement);
uint32_t originai_v13_spawn_synthetic(OriginAIWorldV13 *world,uint32_t kind,uint32_t detail,uint32_t age,int32_t x,int32_t y,uint64_t *out);
uint32_t originai_v13_retire_synthetic(OriginAIWorldV13 *world,uint64_t id);
uint32_t originai_v13_establish(OriginAIWorldV13 *world,uint64_t actor,const uint8_t *name,uint32_t len,uint64_t *out);
uint32_t originai_v13_invite(OriginAIWorldV13 *world,uint64_t settlement,uint64_t actor,uint32_t *accepted);
uint32_t originai_v13_leave(OriginAIWorldV13 *world,uint64_t actor);
uint32_t originai_v13_offer_travel(OriginAIWorldV13 *world,uint64_t actor,int32_t x,int32_t y,uint32_t *reply);
uint32_t originai_v13_offer_migration(OriginAIWorldV13 *world,uint64_t actor,uint64_t destination,uint32_t *reply);
uint32_t originai_v13_post_supply(OriginAIWorldV13 *world,uint64_t actor,uint64_t settlement,uint32_t r,uint32_t amount,uint32_t priority,uint64_t *out);
uint32_t originai_v13_cancel_supply(OriginAIWorldV13 *world,uint64_t actor,uint64_t task);
uint32_t originai_v13_abandon_task(OriginAIWorldV13 *world,uint64_t actor);
uint32_t originai_v13_chunk(OriginAIWorldV13 *world,int32_t x,int32_t y,OriginAIChunkV13 *out);
uint32_t originai_v13_settlement(OriginAIWorldV13 *world,uint64_t id,OriginAISettlementV13 *out);
uint32_t originai_v13_execution(OriginAIWorldV13 *world,OriginAIExecutionV13 *out);
uint32_t originai_v13_set_workers(OriginAIWorldV13 *world,uint32_t count); /* only1 */
uint32_t originai_v13_clear_caches(OriginAIWorldV13 *world);
uint32_t originai_v13_hash(OriginAIWorldV13 *world,uint8_t out[64]);
/* Compact format=0, plain=1. NULL buffer+capacity0 queries required size.
 * Too-small buffer unchanged, required size written. Explicit migration only. */
uint32_t originai_v13_save(OriginAIWorldV13 *world,uint32_t format,uint8_t *buffer,uint32_t capacity,uint32_t *out_len);
uint32_t originai_v13_load(const uint8_t *bytes,uint32_t len,OriginAIWorldV13 **out);
uint32_t originai_v13_migrate(const uint8_t *bytes,uint32_t len,OriginAIWorldV13 **out,OriginAIUpgradeV13 *receipt);
/* v6 indexed goods and recipes. IDs are zero-based and stable in this ABI.
 * No direct inventory mutation, forced labor or instant construction operation. */
#define ORIGINAI_V13_GOODS_COUNT 15u
enum {ORIGINAI_V13_HAND_TOOL=0,ORIGINAI_V13_SPLIT_TIMBER,ORIGINAI_V13_WOOD_OFFCUT,ORIGINAI_V13_DRESSED_STONE,
 ORIGINAI_V13_STONE_RUBBLE,ORIGINAI_V13_CORDAGE,ORIGINAI_V13_FIBER_RESIDUE,ORIGINAI_V13_TOOL_SCRAP,ORIGINAI_V13_FUEL,
 ORIGINAI_V13_AGGREGATE,ORIGINAI_V13_ORGANIC_WASTE,ORIGINAI_V13_COMPOST,ORIGINAI_V13_CROP_SEED,ORIGINAI_V13_POTABLE_WATER,ORIGINAI_V13_ASH};
enum {ORIGINAI_V13_RECIPE_TOOL=0,ORIGINAI_V13_RECIPE_SPLIT_TIMBER,ORIGINAI_V13_RECIPE_DRESS_STONE,ORIGINAI_V13_RECIPE_TWIST_FIBER,
 ORIGINAI_V13_RECIPE_RECOVER_FUEL,ORIGINAI_V13_RECIPE_RECOVER_AGGREGATE,ORIGINAI_V13_RECIPE_COMPOST,ORIGINAI_V13_RECIPE_RECOVER_TOOL_PARTS,
 ORIGINAI_V13_RECIPE_REPAIR_SHELTER,ORIGINAI_V13_RECIPE_REPAIR_STORAGE,ORIGINAI_V13_RECIPE_DEMOLISH_SHELTER,ORIGINAI_V13_RECIPE_DEMOLISH_STORAGE,
 ORIGINAI_V13_RECIPE_SELECT_SEED,ORIGINAI_V13_RECIPE_PLANT_CROP,ORIGINAI_V13_RECIPE_HARVEST_CROP,ORIGINAI_V13_RECIPE_TREAT_WATER,ORIGINAI_V13_RECIPE_HEAT_CAMP};
enum {ORIGINAI_V13_PROCESS_OPEN=1,ORIGINAI_V13_PROCESS_COMPLETE=2,ORIGINAI_V13_PROCESS_CANCELLED=3};
typedef struct {uint32_t raw[6],input[15],output[15],labor,skill,needs_tool,special;} OriginAIRecipeV13;
typedef struct {uint64_t id,settlement,worker;
 uint32_t recipe,state,priority,posted_day,progress,required,lease_until,refusals,releases,result_units,raw[6],goods[15];} OriginAIProcessingV13;
typedef struct {uint32_t amounts[15],tool_uses,food_exposure;uint64_t spoiled;} OriginAIGoodsV13;
typedef struct {uint64_t raw_processed[6],raw_spoiled[6],created[15],used[15],structural_inputs[6],structural_salvage[6],structural_discard[6],
 sown_seeds,failed_crops,cultivated_food,irrigation_water,potable_consumed;} OriginAIEconomyTotalsV13;
typedef struct {uint32_t present,durability,built_day,last_inspection,repairs,material[6];} OriginAIConditionV13;
typedef struct {uint32_t present,planted_day,last_growth_day,growth,moisture,health,fertility,irrigated,dry_days,ripe,yield_units;} OriginAICropV13;
typedef struct {uint32_t last_heat_day,heat_jobs,treatment_jobs;} OriginAIUtilityV13;
uint32_t originai_v13_recipe(OriginAIWorldV13*,uint32_t,OriginAIRecipeV13*);
uint32_t originai_v13_processing_count(OriginAIWorldV13*,uint32_t*);
uint32_t originai_v13_offer_processing(OriginAIWorldV13*,uint64_t actor,uint64_t settlement,uint32_t recipe,uint32_t priority,uint64_t* job);
uint32_t originai_v13_cancel_processing(OriginAIWorldV13*,uint64_t actor,uint64_t job);
uint32_t originai_v13_processing(OriginAIWorldV13*,uint64_t job,OriginAIProcessingV13*);
uint32_t originai_v13_goods(OriginAIWorldV13*,uint64_t settlement,OriginAIGoodsV13*);
uint32_t originai_v13_personal_goods(OriginAIWorldV13*,uint64_t actor,OriginAIGoodsV13*);
uint32_t originai_v13_withdraw_good(OriginAIWorldV13*,uint64_t actor,uint64_t settlement,uint32_t good,uint32_t amount);
uint32_t originai_v13_deposit_good(OriginAIWorldV13*,uint64_t actor,uint64_t settlement,uint32_t good,uint32_t amount);
uint32_t originai_v13_transfer_good(OriginAIWorldV13*,uint64_t from,uint64_t to,uint32_t good,uint32_t amount);
uint32_t originai_v13_economy_totals(OriginAIWorldV13*,OriginAIEconomyTotalsV13*);
uint32_t originai_v13_condition(OriginAIWorldV13*,uint64_t settlement,uint32_t kind,OriginAIConditionV13*);
uint32_t originai_v13_crop(OriginAIWorldV13*,uint64_t settlement,OriginAICropV13*);
uint32_t originai_v13_utilities(OriginAIWorldV13*,uint64_t settlement,OriginAIUtilityV13*);


/* Optional additive reciprocal barter. Receiver consent occurs only during
 * its autonomous daily step, never through a force-accept setter. */
enum {ORIGINAI_V13_BARTER_RAW=0,ORIGINAI_V13_BARTER_GOOD=1};
enum {ORIGINAI_V13_BARTER_PENDING=1,ORIGINAI_V13_BARTER_ACCEPTED,ORIGINAI_V13_BARTER_MAKER_REFUSED,
 ORIGINAI_V13_BARTER_RECEIVER_REFUSED,ORIGINAI_V13_BARTER_UNAVAILABLE,ORIGINAI_V13_BARTER_CANCELLED,
 ORIGINAI_V13_BARTER_EXPIRED,ORIGINAI_V13_BARTER_SEPARATED,ORIGINAI_V13_BARTER_PARTICIPANT_ENDED};
typedef struct {uint32_t kind,asset,amount;} OriginAIBarterLegV13;
typedef struct {uint64_t id,maker,receiver;OriginAIBarterLegV13 offered,requested;uint32_t posted_day,expires_day,resolved,resolved_day,status;} OriginAIBarterV13;
uint32_t originai_v13_barter_count(OriginAIWorldV13*,uint32_t*);
uint32_t originai_v13_offer_barter(OriginAIWorldV13*,uint64_t maker,uint64_t receiver,uint32_t offered_kind,uint32_t offered_asset,uint32_t offered_amount,uint32_t requested_kind,uint32_t requested_asset,uint32_t requested_amount,uint64_t* offer);
uint32_t originai_v13_cancel_barter(OriginAIWorldV13*,uint64_t maker,uint64_t offer);
uint32_t originai_v13_barter(OriginAIWorldV13*,uint64_t offer,OriginAIBarterV13*);


/* Community institutions, actual ballots and learned shared practice.
 * No C call elects a leader, casts a vote, assigns a belief or forces participation. */
enum {ORIGINAI_V13_POLICY_BALANCED=0,ORIGINAI_V13_POLICY_FOOD_RESERVE,ORIGINAI_V13_POLICY_WATER_RESERVE};
enum {ORIGINAI_V13_COUNCIL_FORMED=0,ORIGINAI_V13_COUNCIL_JOINED,ORIGINAI_V13_COUNCIL_DEPARTED,ORIGINAI_V13_ELECTION_OPENED,
 ORIGINAI_V13_ELECTED,ORIGINAI_V13_ELECTION_FAILED,ORIGINAI_V13_LEADER_ENDED,ORIGINAI_V13_POLICY_PROPOSED,ORIGINAI_V13_POLICY_ADOPTED,ORIGINAI_V13_POLICY_REJECTED};
enum {ORIGINAI_V13_PRACTICE_AID=0,ORIGINAI_V13_PRACTICE_TEACHING=1};
typedef struct {
 uint64_t settlement,organizer,leader;
 uint32_t formed_day,members,opted_out,term_ends,next_election,election_present,election_closes,candidates,election_votes,last_election_day,last_electorate;
 uint64_t last_winner;
 uint32_t last_votes,confidence,policy,policy_ballot_present,proposed_policy,policy_closes,policy_votes,last_policy_day,last_policy_adopted;
 uint64_t adopted_policies,rejected_policies;
 uint32_t present;
} OriginAICouncilV13;
typedef struct {uint64_t voter,candidate;uint32_t yes;} OriginAIVoteV13;
typedef struct {uint64_t id,settlement,actor;uint32_t day,kind,amount;} OriginAICouncilEventV13;
typedef struct {uint64_t counts[10],oldest,newest;uint32_t retained;} OriginAICouncilEventsV13;
typedef struct {uint64_t origin_settlement,learned_from;uint32_t level,evidence_days,transmissions,last_present,last_observed;} OriginAIPracticeV13;
typedef struct {OriginAIPracticeV13 practices[2];} OriginAIPersonCultureV13;
typedef struct {uint64_t participation_days[2],transmitted[2],cross_community_exposures[2];} OriginAICommunityCultureV13;
uint32_t originai_v13_form_council(OriginAIWorldV13*,uint64_t actor,uint64_t settlement);
uint32_t originai_v13_propose_policy(OriginAIWorldV13*,uint64_t actor,uint64_t settlement,uint32_t policy);
uint32_t originai_v13_request_council_exit(OriginAIWorldV13*,uint64_t actor,uint64_t settlement,uint32_t* accepted);
uint32_t originai_v13_council(OriginAIWorldV13*,uint64_t settlement,OriginAICouncilV13*);
uint32_t originai_v13_council_member(OriginAIWorldV13*,uint64_t settlement,uint32_t index,uint64_t* actor);
/* last=0 active vote, last=1 most recent completed vote; no vote insertion API. */
uint32_t originai_v13_election_vote(OriginAIWorldV13*,uint64_t settlement,uint32_t last,uint32_t index,OriginAIVoteV13*);
uint32_t originai_v13_policy_vote(OriginAIWorldV13*,uint64_t settlement,uint32_t last,uint32_t index,OriginAIVoteV13*);
uint32_t originai_v13_council_events(OriginAIWorldV13*,OriginAICouncilEventsV13*);
uint32_t originai_v13_council_event(OriginAIWorldV13*,uint64_t event,OriginAICouncilEventV13*);
uint32_t originai_v13_person_culture(OriginAIWorldV13*,uint64_t actor,OriginAIPersonCultureV13*);
uint32_t originai_v13_community_culture(OriginAIWorldV13*,uint64_t settlement,OriginAICommunityCultureV13*);


/* Reciprocal welcome agreement only: physical elected-leader contact and
 * actual local majority ratification, not a forced treaty or relocation. */
enum {ORIGINAI_V13_TREATY_PENDING=1,ORIGINAI_V13_TREATY_LEADER_REFUSED,ORIGINAI_V13_TREATY_REJECTED,
 ORIGINAI_V13_TREATY_RATIFIED,ORIGINAI_V13_TREATY_EXPIRED,ORIGINAI_V13_TREATY_DISSOLVED};
typedef struct {
 uint64_t id,settlements[2],leaders[2];int32_t contact_x,contact_y;
 uint32_t posted_day,closes_day,status,resolved_present,resolved_day,ratified_present,ratified_day,ends_day,electorate[2],votes[2],active;
} OriginAITreatyV13;
uint32_t originai_v13_treaty_count(OriginAIWorldV13*,uint32_t*);
uint32_t originai_v13_propose_welcome_treaty(OriginAIWorldV13*,uint64_t leader_a,uint64_t leader_b,uint64_t* treaty);
uint32_t originai_v13_treaty(OriginAIWorldV13*,uint64_t treaty,OriginAITreatyV13*);
uint32_t originai_v13_treaty_vote(OriginAIWorldV13*,uint64_t treaty,uint32_t side,uint32_t index,OriginAIVoteV13*);

/* Real bounded survey expeditions consume actor-owned daily supplies and
 * only report physically observed procedural raw-resource stock. Archived data
 * does not guarantee current stock. Research uses actual comparative trials. */
enum {ORIGINAI_V13_EXPEDITION_REFUSED=1,ORIGINAI_V13_EXPEDITION_OUTBOUND,ORIGINAI_V13_EXPEDITION_SURVEYING,
 ORIGINAI_V13_EXPEDITION_RETURNING,ORIGINAI_V13_EXPEDITION_COMPLETED,ORIGINAI_V13_EXPEDITION_ABANDONED,ORIGINAI_V13_EXPEDITION_PARTICIPANT_ENDED};
enum {ORIGINAI_V13_RESEARCH_OPEN=1,ORIGINAI_V13_RESEARCH_VALIDATED,ORIGINAI_V13_RESEARCH_FAILED,ORIGINAI_V13_RESEARCH_CANCELLED,ORIGINAI_V13_RESEARCH_EXPIRED};
typedef struct {uint64_t expedition,observer,settlement,available,capacity;int32_t x,y;uint32_t resource,terrain,day,present;} OriginAIObservationV13;
typedef struct {
 uint64_t id,actor,settlement;int32_t x,y;uint32_t resource,posted_day,route_steps,supply_required,initial_food,initial_water,
 consent,status,arrived_present,arrived_day,ended_present,ended_day,required_survey_days,survey_progress,food_used,water_used,aborted;
 OriginAIObservationV13 observation;
} OriginAIExpeditionV13;
typedef struct {
 uint64_t id,settlement,proposer,observations[2],lead,trial_workers[2],trial_samples[2],validator;
 uint32_t posted_day,status,progress,reserved[6],ended_present,ended_day,last_work_present,last_work_day,trial_present,refusals;
} OriginAIResearchV13;
typedef struct {uint64_t research;uint32_t learned_day,survey_days,present;} OriginAISurveyTechnologyV13;
uint32_t originai_v13_expedition_count(OriginAIWorldV13*,uint32_t*);
uint32_t originai_v13_offer_expedition(OriginAIWorldV13*,uint64_t actor,int32_t x,int32_t y,uint32_t resource,uint64_t* expedition);
uint32_t originai_v13_cancel_expedition(OriginAIWorldV13*,uint64_t actor);
uint32_t originai_v13_expedition(OriginAIWorldV13*,uint64_t expedition,OriginAIExpeditionV13*);
uint32_t originai_v13_archive_count(OriginAIWorldV13*,uint64_t settlement,uint32_t*);
uint32_t originai_v13_archive_observation(OriginAIWorldV13*,uint64_t settlement,uint32_t index,OriginAIObservationV13*);
uint32_t originai_v13_research_count(OriginAIWorldV13*,uint32_t*);
uint32_t originai_v13_propose_survey_research(OriginAIWorldV13*,uint64_t actor,uint64_t settlement,uint64_t first_expedition,uint64_t second_expedition,uint64_t* research);
uint32_t originai_v13_cancel_survey_research(OriginAIWorldV13*,uint64_t actor,uint64_t research);
uint32_t originai_v13_research(OriginAIWorldV13*,uint64_t research,OriginAIResearchV13*);
uint32_t originai_v13_survey_technology(OriginAIWorldV13*,uint64_t settlement,OriginAISurveyTechnologyV13*);

/* Optional strategic science priority, not a forced expedition/research.
 * Clearing stops future agenda proposals; existing expedition ownership remains. */
typedef struct {uint64_t settlement,proposer;int32_t target_x,target_y;uint32_t resource,configured_day,present;} OriginAIScienceAgendaV13;
uint32_t originai_v13_configure_science_agenda(OriginAIWorldV13*,uint64_t actor,uint64_t settlement,int32_t x,int32_t y,uint32_t resource);
uint32_t originai_v13_clear_science_agenda(OriginAIWorldV13*,uint64_t actor,uint64_t settlement);
uint32_t originai_v13_science_agenda(OriginAIWorldV13*,uint64_t settlement,OriginAIScienceAgendaV13*);

/* Optional emergent footpaths; no manual path creation or forced movement.
 * Counts reflect actual traversal; cost excludes dynamic weather penalty.
 * Present=0 for an untracked valid edge, enabled=0 before explicit enable. */
typedef struct {uint64_t traversals;int32_t from_x,from_y,to_x,to_y;uint32_t last_day,wear,present;} OriginAITrailEdgeV13;
typedef struct {uint64_t total_steps,omitted_steps;uint32_t recorded_edges,established_edges,enabled;} OriginAITrailSummaryV13;
uint32_t originai_v13_enable_footpaths(OriginAIWorldV13*);
uint32_t originai_v13_footpath_summary(OriginAIWorldV13*,OriginAITrailSummaryV13*);
uint32_t originai_v13_footpath(OriginAIWorldV13*,int32_t ax,int32_t ay,int32_t bx,int32_t by,OriginAITrailEdgeV13*);
uint32_t originai_v13_footpath_cost(OriginAIWorldV13*,int32_t ax,int32_t ay,int32_t bx,int32_t by,uint32_t* cost);

/* Biome support proxies 0..1000, not actual species populations. Effective
 * carrying capacity applies to new regeneration: physical stock may exceed it.
 * Ecology query is an engine projection, not automatic NPC knowledge. */
typedef struct {int32_t x,y;uint32_t day,known,vegetation,wildlife_support;uint64_t effective_capacity[6],available[6],harvested_since[6],damage[2],recovery[2];} OriginAIEcologyV13;
/* Fictional human game sickness only; no real pathogen or medical model. */
enum {ORIGINAI_V13_SUSCEPTIBLE=1,ORIGINAI_V13_EXPOSED,ORIGINAI_V13_INFECTIOUS,ORIGINAI_V13_RECOVERED};
enum {ORIGINAI_V13_EXPOSURE_NONE=0,ORIGINAI_V13_EXPOSURE_ENVIRONMENT,ORIGINAI_V13_EXPOSURE_LOCAL_CONTACT};
enum {ORIGINAI_V13_EVENT_ENV_EXPOSED=0,ORIGINAI_V13_EVENT_CONTACT_EXPOSED,ORIGINAI_V13_EVENT_INFECTIOUS,ORIGINAI_V13_EVENT_RECOVERED,
 ORIGINAI_V13_EVENT_IMMUNITY_ENDED,ORIGINAI_V13_EVENT_TREATED,ORIGINAI_V13_EVENT_EXPOSED_ENDED,ORIGINAI_V13_EVENT_INFECTIOUS_ENDED,ORIGINAI_V13_EVENT_RECOVERED_ENDED};
typedef struct {uint64_t actor,source_actor;int32_t exposed_x,exposed_y;uint32_t stage,case_present,source,exposed_day,infectious_present,infectious_day,recovered_present,recovered_day,immune_until,treated_days;} OriginAIDiseaseV13;
typedef struct {uint32_t stages[4];} OriginAIDiseasePopulationV13; /* S,E,I,R actual living humans */
typedef struct {uint64_t counts[9],oldest,newest;uint32_t retained;} OriginAIDiseaseEventsV13;
typedef struct {uint64_t id,actor,peer;uint32_t day,kind;} OriginAIDiseaseEventV13;
enum {ORIGINAI_V13_SANITATION_OPEN=1,ORIGINAI_V13_SANITATION_COMPLETED,ORIGINAI_V13_SANITATION_CANCELLED,ORIGINAI_V13_SANITATION_EXPIRED};
typedef struct {uint64_t id,settlement,proposer,worker;uint32_t posted_day,status,ended_present,ended_day,refusals;} OriginAISanitationV13;
typedef struct {uint64_t spent_total;uint32_t active,next_day_active,reserved;} OriginAISanitationServiceV13;
uint32_t originai_v13_ecology_cells(OriginAIWorldV13*,uint32_t*);
uint32_t originai_v13_ecology(OriginAIWorldV13*,int32_t chunk_x,int32_t chunk_y,OriginAIEcologyV13*);
uint32_t originai_v13_disease(OriginAIWorldV13*,uint64_t actor,OriginAIDiseaseV13*);
uint32_t originai_v13_disease_population(OriginAIWorldV13*,OriginAIDiseasePopulationV13*);
uint32_t originai_v13_disease_events(OriginAIWorldV13*,OriginAIDiseaseEventsV13*);
uint32_t originai_v13_disease_event(OriginAIWorldV13*,uint64_t event,OriginAIDiseaseEventV13*);
uint32_t originai_v13_sanitation_count(OriginAIWorldV13*,uint32_t*);
uint32_t originai_v13_offer_sanitation(OriginAIWorldV13*,uint64_t actor,uint64_t settlement,uint64_t* job);
uint32_t originai_v13_cancel_sanitation(OriginAIWorldV13*,uint64_t actor,uint64_t job);
uint32_t originai_v13_sanitation(OriginAIWorldV13*,uint64_t job,OriginAISanitationV13*);
uint32_t originai_v13_sanitation_service(OriginAIWorldV13*,uint64_t settlement,OriginAISanitationServiceV13*);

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
} OriginAICheckpointSlotV13;
typedef struct {
    OriginAICheckpointSlotV13 slots[2],selected;
    uint64_t prior_generation;
    uint32_t selected_present,selected_slot,invalid_peer,durability_uncertain;
} OriginAICheckpointReportV13;
uint32_t originai_v13_checkpoint_save(OriginAIWorldV13*,const uint8_t*,uint32_t,OriginAICheckpointReportV13*);
uint32_t originai_v13_checkpoint_load(const uint8_t*,uint32_t,OriginAIWorldV13**,OriginAICheckpointReportV13*);
uint32_t originai_v13_checkpoint_inspect(const uint8_t*,uint32_t,OriginAICheckpointReportV13*);

/* Cargo is a voluntary actor-owned nonperishable gift, not trade or forced labor.
 * Resource must be Wood, Stone or Fiber; 1..20 units. Driver's inventory
 * becomes reserved until physically accepted at the destination or restored.
 * Successful offer may still produce CarrierRefused, inspect job to determine.
 */
#define ORIGINAI_V13_CARGO_CARRIER_REFUSED 1u
#define ORIGINAI_V13_CARGO_OUTBOUND 2u
#define ORIGINAI_V13_CARGO_DELIVERED 3u
#define ORIGINAI_V13_CARGO_RECEIVER_REFUSED 4u
#define ORIGINAI_V13_CARGO_DESTINATION_FULL 5u
#define ORIGINAI_V13_CARGO_ABANDONED 6u
#define ORIGINAI_V13_CARGO_PARTICIPANT_ENDED 7u
typedef struct{
    uint64_t id,actor,receiver,source,destination;
    uint32_t resource,amount,posted_day,route_steps,consent,status,ended_present,ended_day;
    int32_t end_x,end_y;
    uint32_t receiver_present;
} OriginAICargoV13;
typedef struct{uint64_t delivered[6];} OriginAICargoTotalsV13;
uint32_t originai_v13_offer_cargo(OriginAIWorldV13*,uint64_t,uint64_t,uint32_t,uint32_t,uint64_t*);
uint32_t originai_v13_cancel_cargo(OriginAIWorldV13*,uint64_t);
uint32_t originai_v13_cargo_count(OriginAIWorldV13*,uint32_t*);
uint32_t originai_v13_cargo(OriginAIWorldV13*,uint64_t,OriginAICargoV13*);
uint32_t originai_v13_cargo_totals(OriginAIWorldV13*,OriginAICargoTotalsV13*);

/* Optional autonomous gifts. Disabled by default; disabling prevents new
 * observed-contact based offers but does not cancel already active deliveries.
 * Contact is a bounded remembered actual encounter, not a current remote lookup.
 * No direct API can inject contact or set an actor's consent.
 */
typedef struct{uint32_t enabled,remembered_contacts;} OriginAICargoAutonomyV13;
typedef struct{uint64_t peer,settlement;uint32_t observed_day,present;} OriginAICargoContactV13;
typedef struct{uint32_t autonomous,contact_present,contact_day;} OriginAICargoProvenanceV13;
uint32_t originai_v13_set_cargo_autonomy(OriginAIWorldV13*,uint32_t);
uint32_t originai_v13_cargo_autonomy(OriginAIWorldV13*,OriginAICargoAutonomyV13*);
uint32_t originai_v13_cargo_contact(OriginAIWorldV13*,uint64_t,OriginAICargoContactV13*);
uint32_t originai_v13_cargo_provenance(OriginAIWorldV13*,uint64_t,OriginAICargoProvenanceV13*);

/* Explicit synthetic evidence reserve; default and canonical strictly 100k.
 * Initial and simultaneous living cap remain 100k. Caller chooses a lifetime
 * record limit 100001..110000 once before simulated time starts. No device
 * RAM/serialization guarantee; Capacity remains an explicit possible result.
 */
#define ORIGINAI_V13_MAX_SYNTHETIC_RECORDS 110000u
typedef struct{uint32_t total_records,living,ready_births,initial_limit,living_limit,lifetime_limit,opted_in;} OriginAIRecordCapacityV13;
uint32_t originai_v13_create_reserved(uint64_t seed,uint32_t count,uint32_t record_limit,OriginAIWorldV13**);
uint32_t originai_v13_configure_record_limit(OriginAIWorldV13*,uint32_t);
uint32_t originai_v13_record_capacity(OriginAIWorldV13*,OriginAIRecordCapacityV13*);

/* Spatial-11 state, compact OAI12D dictionary wire. Optional autonomous
 * founding/local join disabled by default; actual vacancy lifecycle always
 * tracked in spatial11. No automatic enrollment, new people or removed stock.
 * Dates with present==0 are unknown/absent (not necessarily day0). Abandoned
 * means at least 30 observed days with no members, not destruction. */
#define ORIGINAI_V13_SETTLEMENT_OCCUPIED 1u
#define ORIGINAI_V13_SETTLEMENT_VACANT 2u
#define ORIGINAI_V13_SETTLEMENT_ABANDONED 3u
typedef struct{
    uint64_t settlement;
    uint32_t residents,status,founded_present,founded_day,autonomous_founder,empty_present,empty_since,
      abandoned_present,abandoned_since,last_abandoned_present,last_abandoned_day,last_reoccupied_present,last_reoccupied_day,abandonments,reoccupations;
} OriginAISettlementLifecycleV13;
typedef struct{uint32_t occupied,vacant,abandoned;} OriginAISettlementLifecycleCountsV13;
uint32_t originai_v13_set_settlement_autonomy(OriginAIWorldV13*,uint32_t);
uint32_t originai_v13_settlement_autonomy(OriginAIWorldV13*,uint32_t*);
uint32_t originai_v13_settlement_lifecycle(OriginAIWorldV13*,uint64_t,OriginAISettlementLifecycleV13*);
uint32_t originai_v13_settlement_lifecycle_counts(OriginAIWorldV13*,OriginAISettlementLifecycleCountsV13*);

/* Local storm inundation game proxy, not water depth or engineering.
 * 0 none; 1 mild; 2 substantial; 3 severe. An absent record for a known
 * settlement returns present=0 and zero totals (no fabricated history). */
typedef struct {
    uint64_t settlement,food_spoiled_total,crop_health_lost_total,structure_wear_total;
    uint32_t present,last_day,last_severity,affected_days,failed_crops_total;
    uint32_t last_food_spoiled,last_crop_health_lost,last_crop_failed,last_structure_wear;
} OriginAIInundationV13;
uint32_t originai_v13_inundation_at(OriginAIWorldV13 *world,int32_t x,int32_t y,uint32_t day,uint32_t *out);
uint32_t originai_v13_inundation_record(OriginAIWorldV13 *world,uint64_t settlement,OriginAIInundationV13 *out);
uint32_t originai_v13_inundation_record_count(OriginAIWorldV13 *world,uint32_t *out);

/* Abstract fictional game care. Only actual mutually willing adult
 * assistance consuming owned Medicine emits an aid event; no setter for
 * injury, willingness, treatment, or price. Latest 256 completed events,
 * lifetime totals retained. Missing donor record for known actor => present0. */
typedef struct {uint64_t total,oldest_event,newest_event;uint32_t donors,retained;} OriginAIMedicalAidSummaryV13;
typedef struct {
    uint64_t id,donor,patient;uint32_t day;int32_t x,y;
    uint32_t donor_before,injury_before,illness_before;
} OriginAIMedicalAidEventV13;
typedef struct {uint64_t actor,donated;uint32_t present,last_day;} OriginAIMedicalDonorV13;
typedef struct {
    uint64_t actor;uint32_t day,health,injury,illness,injury_recovered,illness_recovered,medicine_used;
} OriginAIMedicalVitalsV13;
uint32_t originai_v13_medical_aid_summary(OriginAIWorldV13*,OriginAIMedicalAidSummaryV13*);
uint32_t originai_v13_medical_aid_event(OriginAIWorldV13*,uint64_t id,OriginAIMedicalAidEventV13*);
uint32_t originai_v13_medical_donor(OriginAIWorldV13*,uint64_t actor,OriginAIMedicalDonorV13*);
uint32_t originai_v13_medical_vitals(OriginAIWorldV13*,uint64_t actor,OriginAIMedicalVitalsV13*);


#ifdef __cplusplus
}
#endif
#endif

