/* Standalone Android benchmark. All simulation is through the stable v20 C ABI.
 * The same measurement core can be exercised by a host CLI in CI. */
#define _POSIX_C_SOURCE 200809L
#include "originai_v20.h"
#include <inttypes.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/resource.h>
#include <time.h>
#ifdef __ANDROID__
#include <jni.h>
#endif
#ifndef TEST_ABI
#define TEST_ABI "host"
#endif
#define MAX_SAMPLES 200000u
#define MAX_CALLS 2000000u
#define MAX_SAVE (64u * 1024u * 1024u)
#define REPORT_SIZE 8192u
#define DICTIONARY_FORMAT 21u
#define SOIL_SEED 1u /* fixed positive native probe seed; confirmed below */

typedef bool (*cancel_fn)(void *);
typedef void (*progress_fn)(void *, uint32_t, uint32_t, uint32_t, uint64_t, uint64_t);
typedef struct { void *ctx; cancel_fn cancelled; progress_fn progress; } Observer;
typedef struct { uint32_t yield,fertility,health,planted,day; } SoilCropResult;
typedef struct { uint64_t ids[4],site;unsigned count; } SoilCamp;
typedef struct {
    const char *status, *stage;
    uint32_t api_status, version, population, days, budget, save_bytes, requested_record_limit, cargo_jobs, persistence_format, settlement_autonomy_requested, settlement_autonomy, inundation_count, coast_day, coast_severity, coast_food_remaining;
    uint64_t coast_site, coast_total_spoiled;
    int32_t coast_x,coast_y;
    OriginAIInundationV20 coast_record;
    OriginAIMedicalAidSummaryV20 medical;
    OriginAIMedicalAidEventV20 aid_event;
    OriginAIMedicalDonorV20 aid_donor;
    OriginAIMedicalVitalsV20 aid_patient;
    uint64_t aid_site;
    bool have_medical,have_aid_event,medical_reload_equal,is_medical;
    OriginAIAutoBarterSummaryV20 auto_barter;
    OriginAIAutoBarterProvenanceV20 barter_provenance;
    OriginAIAutoBarterMakerV20 barter_maker;
    OriginAIBarterV20 barter_offer;
    uint64_t barter_offer_id;
    uint32_t maker_wood,maker_stone,receiver_wood,receiver_stone;
    bool is_barter,have_auto_barter,have_barter_offer,barter_reload_equal;
    OriginAIRationSummaryV20 ration;
    OriginAIRationSettlementV20 ration_record;
    OriginAIRationEventV20 ration_event;
    OriginAISanitationServiceV20 ration_service;
    uint64_t ration_site,ration_cleanup,setup_calls,setup_work,setup_actor_steps,ration_potable_before,ration_potable_after,ration_used;
    uint32_t setup_days,ration_unreserved_before,ration_remaining;
    bool is_ration,have_ration,have_ration_event,ration_reload_equal;
    OriginAIShelterSummaryV20 shelter;
    OriginAIShelterSiteV20 shelter_record;
    uint64_t shelter_site;
    uint32_t shelter_joined,shelter_spawn_attempts,shelter_built;
    bool is_shelter,have_shelter,have_shelter_record,shelter_reload_equal;
    OriginAIDiffusionSummaryV20 diffusion;
    OriginAIDiffusionSiteV20 diffusion_record;
    uint64_t diffusion_source,diffusion_destination,diffusion_research,diffusion_carrier;
    uint32_t source_learned_day,diffusion_stone_before,diffusion_fiber_before,diffusion_stone_after,diffusion_fiber_after,diffusion_days_before,diffusion_days_after;
    bool is_diffusion,have_diffusion,have_diffusion_record,diffusion_reload_equal;
    OriginAIDemandCargoSummaryV20 demand_cargo;
    OriginAITaskDemandV20 demand_observation;
    OriginAIDemandCargoLinkV20 demand_link;
    OriginAICargoV20 demand_delivery;
    OriginAISupplyTaskV20 demand_task_before,demand_task_after;
    uint64_t demand_source,demand_peer,demand_destination,demand_task,demand_job;
    uint32_t demand_wood_before,demand_wood_after;
    bool is_demand,have_demand_cargo,have_demand_delivery,demand_reload_equal;
    OriginAIProficiencySummaryV20 proficiency;
    OriginAIWorkProfileV20 proficiency_before,proficiency_after;
    OriginAIGoodsV20 proficiency_goods_before,proficiency_goods_after,proficiency_control_goods;
    OriginAIEconomyTotalsV20 proficiency_cost_before,proficiency_cost_after,proficiency_control_cost;
    uint64_t proficiency_site,proficiency_job,control_calls,control_work,control_actor_steps,control_ns;
    uint32_t proficiency_jobs,control_completed_day;
    bool is_proficiency,have_proficiency,have_proficiency_result,proficiency_reload_equal;
    OriginAISoilSummaryV20 soil_summary;
    OriginAISoilSiteV20 soil_site;
    SoilCropResult soil_first,soil_second,soil_control_first,soil_control_second;
    uint64_t soil_site_id,soil_compost_used_before,soil_compost_used_after,soil_waste_used_before,soil_waste_used_after;
    uint64_t soil_control_calls,soil_control_work,soil_control_actor_steps,soil_control_ns;
    uint32_t soil_prior_fertility,soil_prior_amendments,soil_compost_produced;
    bool is_soil,have_soil,have_soil_result,soil_reload_equal;
    OriginAISettlementLifecycleCountsV20 lifecycle;
    uint64_t raw_payload_bytes, compressed_payload_bytes;
    bool payload_metrics, have_lifecycle, have_settlement_autonomy, lifecycle_reload_equal, have_inundation, inundation_reload_equal, have_coast_record;
    unsigned workers;
    uint64_t seed, init_ns, init_cpu_ns, sim_ns, sim_cpu_ns, save_query_ns,
        save_write_ns, load_ns, close_before_load_ns, work, actor_steps,
        aggregate_work, births, calls, samples, p50, p95, p99, max_ns,
        total_ns, total_cpu_ns;
    long rss_before, rss_after;
    bool initialized, sim_started, sim_complete, save_query_done, save_write_done,
        load_done, hash_verified, have_hash, have_population, have_execution,
        have_ecology, have_disease, have_rss_before, have_rss_after, have_capacity, have_cargo_jobs;
    OriginAIPopulationV20 pop;
    OriginAIExecutionV20 exec;
    uint32_t ecology_cells;
    OriginAIDiseasePopulationV20 disease;
    OriginAIRecordCapacityV20 capacity;
    char hash[65];
} Result;

static uint64_t now(clockid_t id) {
    struct timespec t;
    if (clock_gettime(id, &t) != 0) return 0;
    return (uint64_t)t.tv_sec * UINT64_C(1000000000) + (uint64_t)t.tv_nsec;
}
static uint64_t diff(uint64_t start, uint64_t end) {
    return end >= start ? end - start : 0;
}
static bool valid_hash(const uint8_t h[64]) {
    for (size_t i=0;i<64;i++)
        if (!((h[i]>='0'&&h[i]<='9')||(h[i]>='a'&&h[i]<='f'))) return false;
    return true;
}
static int cmp_ns(const void *a,const void *b) {
    uint64_t x=*(const uint64_t *)a, y=*(const uint64_t *)b;
    return (x>y)-(x<y);
}
static uint64_t quantile(const uint64_t *a,size_t n,size_t percent) {
    return n?a[((n-1)*percent)/100]:0;
}
/* Existing compact format trailer (documented in dictionary-save-format.md):
 * 8-byte magic, compressed stream, little-endian raw and compressed lengths,
 * SHA-256 of uncompressed payload. Read only the serialized envelope (no
 * internal world state); engine reload still authenticates lengths/checksum. */
static uint64_t read_u64le(const uint8_t *p){
    uint64_t v=0;for(unsigned i=0;i<8;i++)v|=(uint64_t)p[i]<<(8*i);return v;
}
static bool payload_metrics(const uint8_t *buf,uint32_t n,uint32_t format,uint64_t *raw,uint64_t *compressed){
    const char *magic="OAI21D";
    if(format!=DICTIONARY_FORMAT)return false;
    if(n<=56||memcmp(buf,magic,6)||buf[6]!=0||buf[7]!=1)return false;
    *raw=read_u64le(buf+n-48);*compressed=read_u64le(buf+n-40);
    return *raw>0&&*raw<=UINT64_C(536870912)&&*compressed==(uint64_t)n-56;
}
static bool stopped(Observer o) { return o.cancelled && o.cancelled(o.ctx); }
static bool is_population(uint32_t n) {
    return n==1 || n==64 || n==8 || n==4 || n==12 || n==21 || n==2 || n==3 || n==6 || n==5 || n==100 || n==1000 || n==10000 || n==100000;
}
static void seterr(Result *r,const char *stage,uint32_t status) {
    r->status="error";r->stage=stage;r->api_status=status;
}
static void setcancel(Result *r,const char *stage) {
    r->status="cancelled";r->stage=stage;
}
static void finish_observations(OriginAIWorldV20 *w, Result *r) {
    if (!w) return;
    r->have_population = originai_v20_population(w,&r->pop)==ORIGINAI_V20_OK;
    r->have_execution = originai_v20_execution(w,&r->exec)==ORIGINAI_V20_OK;
    r->have_ecology = originai_v20_ecology_cells(w,&r->ecology_cells)==ORIGINAI_V20_OK;
    r->have_disease = originai_v20_disease_population(w,&r->disease)==ORIGINAI_V20_OK;
    r->have_capacity = originai_v20_record_capacity(w,&r->capacity)==ORIGINAI_V20_OK;
    r->have_cargo_jobs = originai_v20_cargo_count(w,&r->cargo_jobs)==ORIGINAI_V20_OK;
    r->have_lifecycle = originai_v20_settlement_lifecycle_counts(w,&r->lifecycle)==ORIGINAI_V20_OK;
    r->have_settlement_autonomy = originai_v20_settlement_autonomy(w,&r->settlement_autonomy)==ORIGINAI_V20_OK;
    r->have_inundation = originai_v20_inundation_record_count(w,&r->inundation_count)==ORIGINAI_V20_OK;
    r->have_medical = originai_v20_medical_aid_summary(w,&r->medical)==ORIGINAI_V20_OK;
    r->have_auto_barter = originai_v20_auto_barter_summary(w,&r->auto_barter)==ORIGINAI_V20_OK;
    r->have_ration = originai_v20_ration_summary(w,&r->ration)==ORIGINAI_V20_OK;
    r->have_shelter = originai_v20_shelter_summary(w,&r->shelter)==ORIGINAI_V20_OK;
    r->have_diffusion = originai_v20_diffusion_summary(w,&r->diffusion)==ORIGINAI_V20_OK;
    r->have_demand_cargo = originai_v20_demand_cargo_summary(w,&r->demand_cargo)==ORIGINAI_V20_OK;
    r->have_proficiency = originai_v20_proficiency_summary(w,&r->proficiency)==ORIGINAI_V20_OK;
    r->have_soil = originai_v20_soil_summary(w,&r->soil_summary)==ORIGINAI_V20_OK;
}

/* Fixed, explicitly synthetic fixture: reproduce a real coastal storm
 * observation via public APIs. Food and waste obey the actual stock ledger;
 * no inundation event or loss is injected. The extra founder is retired. */
static uint32_t prepare_coast(OriginAIWorldV20 *w,Result *r){
    bool found=false;
    uint32_t e=0;
    for(int32_t cx=-12;cx<=12&&!found;cx++)for(int32_t cy=-12;cy<=12&&!found;cy++){
        OriginAIChunkV20 c={0};
        if((e=originai_v20_chunk(w,cx,cy,&c)))return e;
        if(c.terrain!=9)continue;
        for(uint32_t d=1;d<=20;d++){
            uint32_t sev=0;
            if((e=originai_v20_inundation_at(w,cx*32,cy*32,d,&sev)))return e;
            if(sev){
                if(sev>3)return ORIGINAI_V20_INTERNAL;
                r->coast_x=cx*32;r->coast_y=cy*32;r->coast_day=d;r->coast_severity=sev;found=true;break;
            }
        }
    }
    if(!found)return ORIGINAI_V20_NO_ROUTE;
    uint64_t founder=0;
    static const uint8_t name[]="Coastal camp";
    if((e=originai_v20_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,24,r->coast_x,r->coast_y,&founder)))return e;
    if((e=originai_v20_establish(w,founder,name,(uint32_t)sizeof(name)-1,&r->coast_site)))return e;
    if((e=originai_v20_gather(w,founder,ORIGINAI_V3_FOOD,70)))return e;
    if((e=originai_v20_deposit(w,founder,r->coast_site,ORIGINAI_V3_FOOD,70)))return e;
    if((e=originai_v20_leave(w,founder)))return e;
    if((e=originai_v20_retire_synthetic(w,founder)))return e;
    if((e=originai_v20_gather(w,1,ORIGINAI_V3_FOOD,25)))return e;
    if((e=originai_v20_gather(w,1,ORIGINAI_V3_WATER,25)))return e;
    OriginAIInundationV20 before={0};
    if((e=originai_v20_inundation_record(w,r->coast_site,&before)))return e;
    return before.present||before.food_spoiled_total?ORIGINAI_V20_INTERNAL:ORIGINAI_V20_OK;
}
static uint32_t inspect_coast(OriginAIWorldV20 *w,Result *r){
    uint32_t e=0;
    OriginAISettlementV20 s={0};
    OriginAIGoodsV20 g={0};
    if((e=originai_v20_inundation_record(w,r->coast_site,&r->coast_record)))return e;
    if((e=originai_v20_settlement(w,r->coast_site,&s)))return e;
    if((e=originai_v20_goods(w,r->coast_site,&g)))return e;
    r->coast_food_remaining=s.stock[ORIGINAI_V3_FOOD];r->coast_total_spoiled=g.spoiled;
    if(!r->coast_record.present||r->coast_record.affected_days!=1||
        r->coast_record.last_day!=r->coast_day||r->coast_record.last_severity!=r->coast_severity||
        !r->coast_record.food_spoiled_total||(uint64_t)r->coast_food_remaining+g.spoiled!=70||
        g.amounts[ORIGINAI_V20_ORGANIC_WASTE]!=g.spoiled||r->coast_record.food_spoiled_total>g.spoiled)return ORIGINAI_V20_INTERNAL;
    r->have_coast_record=true;
    return ORIGINAI_V20_OK;
}
static bool same_inundation(const OriginAIInundationV20 *a,const OriginAIInundationV20 *b){
    /* Compare fields individually; C struct padding is not authoritative data. */
    return a->settlement==b->settlement&&a->food_spoiled_total==b->food_spoiled_total&&
        a->crop_health_lost_total==b->crop_health_lost_total&&a->structure_wear_total==b->structure_wear_total&&
        a->present==b->present&&a->last_day==b->last_day&&a->last_severity==b->last_severity&&
        a->affected_days==b->affected_days&&a->failed_crops_total==b->failed_crops_total&&
        a->last_food_spoiled==b->last_food_spoiled&&a->last_crop_health_lost==b->last_crop_health_lost&&
        a->last_crop_failed==b->last_crop_failed&&a->last_structure_wear==b->last_structure_wear;
}
/* Fixed seed1 synthetic aid scenario: baseline 64 plus 12 adults gathered
 * near actual coast/wetland. All injury and aid choices are regular engine
 * events, never injected. Supplies are acquired through public resource APIs. */
static uint32_t prepare_medical(OriginAIWorldV20 *w,Result *r){
    bool found=false;int32_t x=0,y=0;uint32_t e=0;
    for(int32_t cx=-6;cx<=6&&!found;cx++)for(int32_t cy=-6;cy<=6&&!found;cy++){
        OriginAIChunkV20 c={0};
        if((e=originai_v20_chunk(w,cx,cy,&c)))return e;
        if(c.terrain==9||c.terrain==7){x=cx*32;y=cy*32;found=true;}
    }
    if(!found)return ORIGINAI_V20_NO_ROUTE;
    static const uint8_t name[]="Aid coast";
    for(unsigned j=0;j<12;j++){
        uint64_t actor=0;
        if((e=originai_v20_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,26,x,y,&actor)))return e;
        if(actor!=65+j)return ORIGINAI_V20_INTERNAL;
        if(j==0){if((e=originai_v20_establish(w,actor,name,(uint32_t)sizeof(name)-1,&r->aid_site)))return e;}
        else{uint32_t accepted=0;(void)originai_v20_invite(w,r->aid_site,actor,&accepted);}
    }
    return ORIGINAI_V20_OK;
}
static void supply_medical(OriginAIWorldV20 *w){
    for(uint64_t actor=2;actor<=76;actor+=2){
        OriginAIEntityV20 a={0};
        if(originai_v20_entity(w,actor,&a)||a.life!=ORIGINAI_V3_ALIVE)continue;
        if(a.inventory[ORIGINAI_V3_FOOD]<4)(void)originai_v20_gather(w,actor,ORIGINAI_V3_FOOD,6);
        if(a.inventory[ORIGINAI_V3_WATER]<4)(void)originai_v20_gather(w,actor,ORIGINAI_V3_WATER,6);
        if(a.inventory[ORIGINAI_V3_MEDICINE]<2)(void)originai_v20_gather(w,actor,ORIGINAI_V3_MEDICINE,4);
    }
}
static uint32_t inspect_medical(OriginAIWorldV20 *w,Result *r){
    uint32_t e;
    if(!r->medical.total||!r->medical.retained)return ORIGINAI_V20_INTERNAL;
    if((e=originai_v20_medical_aid_event(w,r->medical.newest_event,&r->aid_event)))return e;
    if((e=originai_v20_medical_donor(w,r->aid_event.donor,&r->aid_donor)))return e;
    if((e=originai_v20_medical_vitals(w,r->aid_event.patient,&r->aid_patient)))return e;
    if(r->aid_event.day!=r->days||r->aid_event.donor==r->aid_event.patient||r->aid_event.donor_before<2||
       (r->aid_event.injury_before<24&&r->aid_event.illness_before<24)||
       !r->aid_donor.present||!r->aid_donor.donated||r->aid_donor.last_day<r->aid_event.day||
       r->aid_patient.day!=r->aid_event.day||!r->aid_patient.medicine_used)return ORIGINAI_V20_INTERNAL;
    r->have_aid_event=true;
    return ORIGINAI_V20_OK;
}
static bool same_aid_summary(const OriginAIMedicalAidSummaryV20 *a,const OriginAIMedicalAidSummaryV20 *b){
    return a->total==b->total&&a->oldest_event==b->oldest_event&&a->newest_event==b->newest_event&&
        a->donors==b->donors&&a->retained==b->retained;
}
static bool same_aid_event(const OriginAIMedicalAidEventV20 *a,const OriginAIMedicalAidEventV20 *b){
    return a->id==b->id&&a->donor==b->donor&&a->patient==b->patient&&a->day==b->day&&a->x==b->x&&a->y==b->y&&
        a->donor_before==b->donor_before&&a->injury_before==b->injury_before&&a->illness_before==b->illness_before;
}
/* Real autonomous trade fixture, seed1. Goods enter ownership only by
 * public gather. The engine alone makes and accepts its barter proposal. */
static uint32_t prepare_barter(OriginAIWorldV20 *w){
    uint32_t e;
    if((e=originai_v20_gather(w,6,ORIGINAI_V3_WOOD,6)))return e;
    if((e=originai_v20_gather(w,7,ORIGINAI_V3_STONE,6)))return e;
    for(uint64_t a=1;a<=8;a++){
        if((e=originai_v20_gather(w,a,ORIGINAI_V3_FOOD,8)))return e;
        if((e=originai_v20_gather(w,a,ORIGINAI_V3_WATER,8)))return e;
    }
    return originai_v20_set_auto_barter(w,1);
}
static uint32_t find_barter_offer(OriginAIWorldV20 *w,Result *r){
    uint32_t count=0,e;
    if((e=originai_v20_barter_count(w,&count)))return e;
    for(uint64_t id=1;id<=count;id++){
        OriginAIBarterV20 o={0};
        OriginAIAutoBarterProvenanceV20 meta={0};
        if((e=originai_v20_barter(w,id,&o)))return e;
        if((e=originai_v20_auto_barter_provenance(w,id,&meta)))return e;
        if(meta.autonomous&&o.status==ORIGINAI_V20_BARTER_PENDING&&o.maker==6&&o.receiver==7){
            if(o.posted_day!=1||o.offered.kind!=ORIGINAI_V20_BARTER_RAW||o.offered.asset!=ORIGINAI_V3_WOOD||o.offered.amount!=1||
               o.requested.kind!=ORIGINAI_V20_BARTER_RAW||o.requested.asset!=ORIGINAI_V3_STONE||o.requested.amount!=1)return ORIGINAI_V20_INTERNAL;
            r->barter_offer_id=id;
            if((e=originai_v20_auto_barter_maker(w,6,&r->barter_maker)))return e;
            return r->barter_maker.present&&r->barter_maker.last_offer_day==1?ORIGINAI_V20_OK:ORIGINAI_V20_INTERNAL;
        }
    }
    return ORIGINAI_V20_INTERNAL;
}
static uint32_t inspect_barter(OriginAIWorldV20*w,Result*r){
    uint32_t e;
    OriginAIEntityV20 a={0},b={0};
    if(!r->barter_offer_id)return ORIGINAI_V20_INTERNAL;
    if((e=originai_v20_barter(w,r->barter_offer_id,&r->barter_offer)))return e;
    if((e=originai_v20_auto_barter_provenance(w,r->barter_offer_id,&r->barter_provenance)))return e;
    if((e=originai_v20_entity(w,6,&a)))return e;
    if((e=originai_v20_entity(w,7,&b)))return e;
    r->maker_wood=a.inventory[ORIGINAI_V3_WOOD];r->maker_stone=a.inventory[ORIGINAI_V3_STONE];
    r->receiver_wood=b.inventory[ORIGINAI_V3_WOOD];r->receiver_stone=b.inventory[ORIGINAI_V3_STONE];
    if(!r->auto_barter.enabled||r->auto_barter.accepted!=1||!r->barter_provenance.autonomous||
       r->barter_offer.status!=ORIGINAI_V20_BARTER_ACCEPTED||!r->barter_offer.resolved||r->barter_offer.resolved_day!=2||
       r->maker_wood!=5||r->maker_stone!=1||r->receiver_wood!=1||r->receiver_stone!=5)return ORIGINAI_V20_INTERNAL;
    r->have_barter_offer=true;return ORIGINAI_V20_OK;
}
static bool same_barter_summary(const OriginAIAutoBarterSummaryV20*a,const OriginAIAutoBarterSummaryV20*b){
    return a->enabled==b->enabled&&a->proposed==b->proposed&&a->distinct_makers==b->distinct_makers&&a->pending==b->pending&&
        a->accepted==b->accepted&&a->closed_without_exchange==b->closed_without_exchange&&a->history_limit==b->history_limit;
}
static bool same_barter_offer(const OriginAIBarterV20*a,const OriginAIBarterV20*b){
    return a->id==b->id&&a->maker==b->maker&&a->receiver==b->receiver&&a->offered.kind==b->offered.kind&&
        a->offered.asset==b->offered.asset&&a->offered.amount==b->offered.amount&&a->requested.kind==b->requested.kind&&
        a->requested.asset==b->requested.asset&&a->requested.amount==b->requested.amount&&a->posted_day==b->posted_day&&
        a->expires_day==b->expires_day&&a->resolved==b->resolved&&a->resolved_day==b->resolved_day&&a->status==b->status;
}
/* Explicit synthetic ration fixture. Manufacture two fictional processed
 * water units through actual voluntary processing tasks, then reserve one
 * for sanitation. Rationing must consume only the remaining owned stock. */
static uint32_t setup_advance_day(OriginAIWorldV20 *w,Result*r,uint32_t budget,Observer o){
    OriginAIProgressV20 p={0};uint32_t queued=1;
    do{
        if(stopped(o))return ORIGINAI_V20_BUSY;
        if(r->setup_calls>=100000)return ORIGINAI_V20_CAPACITY;
        uint32_t e=originai_v20_advance(w,queued,budget,&p);
        if(e)return e;
        if(p.core.work_used>budget||(p.core.pending_days&&!p.core.work_used))return ORIGINAI_V20_INTERNAL;
        r->setup_calls++;r->setup_work+=p.core.work_used;r->setup_actor_steps+=p.core.actor_steps;
        queued=0;
    }while(p.core.pending_days);
    if(p.core.completed_day!=r->setup_days+1)return ORIGINAI_V20_INTERNAL;
    r->setup_days=p.core.completed_day;
    if(o.progress)o.progress(o.ctx,r->setup_days,0,0,r->setup_calls,r->setup_work);
    return ORIGINAI_V20_OK;
}
static uint32_t ration_finish(OriginAIWorldV20*w,Result*r,uint64_t job,uint32_t budget,Observer o){
    OriginAIProcessingV20 j={0};
    for(unsigned i=0;i<180;i++){
        uint32_t e=originai_v20_processing(w,job,&j);if(e)return e;
        if(j.state==ORIGINAI_V20_PROCESS_COMPLETE)return j.progress==j.required?ORIGINAI_V20_OK:ORIGINAI_V20_INTERNAL;
        if(j.state!=ORIGINAI_V20_PROCESS_OPEN)return ORIGINAI_V20_INTERNAL;
        if((e=setup_advance_day(w,r,budget,o)))return e;
    }return ORIGINAI_V20_CAPACITY;
}
static uint32_t prepare_ration(OriginAIWorldV20*w,Result*r,uint32_t budget,Observer o){
    uint32_t e;uint64_t job=0;
    static const uint8_t name[]="Camp";
    if((e=originai_v20_establish(w,1,name,4,&r->ration_site)))return e;
    for(uint64_t id=2;id<=4;id++){
        uint32_t accepted;
        if((e=originai_v20_invite(w,r->ration_site,id,&accepted)))return e;
    }
    const uint32_t raw[4]={ORIGINAI_V3_WOOD,ORIGINAI_V3_STONE,ORIGINAI_V3_FIBER,ORIGINAI_V3_WATER};
    const uint32_t amount[4]={5,1,1,2};
    for(unsigned i=0;i<4;i++){
        if((e=originai_v20_gather(w,1,raw[i],amount[i])))return e;
        if((e=originai_v20_deposit(w,1,r->ration_site,raw[i],amount[i])))return e;
    }
    const uint32_t recipes[]={ORIGINAI_V20_RECIPE_TOOL,ORIGINAI_V20_RECIPE_SPLIT_TIMBER,ORIGINAI_V20_RECIPE_SPLIT_TIMBER,ORIGINAI_V20_RECIPE_RECOVER_FUEL,ORIGINAI_V20_RECIPE_TREAT_WATER};
    for(unsigned i=0;i<sizeof(recipes)/sizeof(recipes[0]);i++){
        bool offered=false;
        for(uint64_t actor=1;actor<=4&&!offered;actor++)if(!originai_v20_offer_processing(w,actor,r->ration_site,recipes[i],100,&job))offered=true;
        if(!offered)return ORIGINAI_V20_INTERNAL;
        if((e=ration_finish(w,r,job,budget,o)))return e;
    }
    OriginAIGoodsV20 g={0};
    if((e=originai_v20_goods(w,r->ration_site,&g)))return e;
    if(g.amounts[ORIGINAI_V20_POTABLE_WATER]!=2)return ORIGINAI_V20_INTERNAL;
    for(unsigned i=0;i<8&&!r->ration_cleanup;i++){
        for(uint64_t actor=1;actor<=4&&!r->ration_cleanup;actor++){
            uint64_t id=0;if(!originai_v20_offer_sanitation(w,actor,r->ration_site,&id))r->ration_cleanup=id;
        }
        if(!r->ration_cleanup&&(e=setup_advance_day(w,r,budget,o)))return e;
    }
    if(!r->ration_cleanup)return ORIGINAI_V20_INTERNAL;
    if((e=originai_v20_goods(w,r->ration_site,&g)))return e;
    if(g.amounts[ORIGINAI_V20_POTABLE_WATER]!=1)return ORIGINAI_V20_INTERNAL;
    r->ration_unreserved_before=g.amounts[ORIGINAI_V20_POTABLE_WATER];
    OriginAIEconomyTotalsV20 before={0};
    if((e=originai_v20_economy_totals(w,&before)))return e;
    r->ration_potable_before=before.potable_consumed;
    return originai_v20_set_rationing(w,1);
}
static uint32_t inspect_ration(OriginAIWorldV20*w,Result*r){
    uint32_t e;
    OriginAIGoodsV20 g={0};OriginAIEconomyTotalsV20 after={0};
    if((e=originai_v20_goods(w,r->ration_site,&g)))return e;
    if((e=originai_v20_economy_totals(w,&after)))return e;
    if((e=originai_v20_sanitation_service(w,r->ration_site,&r->ration_service)))return e;
    if((e=originai_v20_ration_settlement(w,r->ration_site,&r->ration_record)))return e;
    r->ration_remaining=g.amounts[ORIGINAI_V20_POTABLE_WATER];
    r->ration_potable_after=after.potable_consumed;r->ration_used=after.used[ORIGINAI_V20_POTABLE_WATER];
    if(!r->ration.enabled||r->ration.issued[2]!=1||r->ration.consumed[2]!=1||r->ration_remaining!=0||
        r->ration_potable_after!=r->ration_potable_before+1||r->ration_service.spent_total+r->ration_service.reserved!=1||
        r->ration_used!=r->ration_potable_after+r->ration_service.spent_total||!r->ration_record.present||
        r->ration_record.issued[2]!=1||r->ration_record.consumed[2]!=1)return ORIGINAI_V20_INTERNAL;
    for(uint64_t id=r->ration.oldest_event;id<=r->ration.newest_event;id++){
        OriginAIRationEventV20 ev={0};
        if((e=originai_v20_ration_event(w,id,&ev)))return e;
        if(ev.kind==ORIGINAI_V20_RATION_POTABLE_WATER&&ev.settlement==r->ration_site&&ev.consumed&&ev.stock_before==1&&ev.day==r->days){
            r->ration_event=ev;r->have_ration_event=true;return ORIGINAI_V20_OK;
        }
    }
    return ORIGINAI_V20_INTERNAL;
}
static bool same_ration_summary(const OriginAIRationSummaryV20*a,const OriginAIRationSummaryV20*b){
    return a->enabled==b->enabled&&a->settlements==b->settlements&&a->retained==b->retained&&a->oldest_event==b->oldest_event&&
        a->newest_event==b->newest_event&&!memcmp(a->issued,b->issued,sizeof(a->issued))&&!memcmp(a->consumed,b->consumed,sizeof(a->consumed));
}
static bool same_ration_event(const OriginAIRationEventV20*a,const OriginAIRationEventV20*b){
    return a->id==b->id&&a->actor==b->actor&&a->settlement==b->settlement&&a->day==b->day&&a->kind==b->kind&&a->stock_before==b->stock_before&&a->consumed==b->consumed;
}
static bool same_ration_record(const OriginAIRationSettlementV20*a,const OriginAIRationSettlementV20*b){
    return a->settlement==b->settlement&&a->present==b->present&&a->last_day==b->last_day&&
        !memcmp(a->issued,b->issued,sizeof(a->issued))&&!memcmp(a->consumed,b->consumed,sizeof(a->consumed))&&
        !memcmp(a->issued_today,b->issued_today,sizeof(a->issued_today))&&!memcmp(a->consumed_today,b->consumed_today,sizeof(a->consumed_today));
}
/* Real built-shelter test: public gathered resources, voluntary invitations,
 * actual construction progress, no direct insertion of a completed structure.
 * Only this explicitly synthetic fixture enables finite daily protection. */
static uint32_t prepare_shelter(OriginAIWorldV20*w,Result*r,uint32_t budget,Observer o){
    uint32_t e;OriginAISettlementV20 st={0};
    static const uint8_t name[]="Camp";
    if((e=originai_v20_establish(w,1,name,4,&r->shelter_site)))return e;
    for(uint64_t id=2;id<=4;id++){uint32_t accepted;if((e=originai_v20_invite(w,r->shelter_site,id,&accepted)))return e;}
    const uint32_t raw[]={ORIGINAI_V3_WOOD,ORIGINAI_V3_STONE,ORIGINAI_V3_FIBER};
    const uint32_t amount[]={10,4,2};
    for(unsigned i=0;i<3;i++){
        if((e=originai_v20_gather(w,1,raw[i],amount[i])))return e;
        if((e=originai_v20_deposit(w,1,r->shelter_site,raw[i],amount[i])))return e;
    }
    if((e=originai_v20_build(w,1,r->shelter_site,ORIGINAI_V3_SHELTER)))return e;
    for(unsigned i=0;i<150;i++){
        if((e=originai_v20_settlement(w,r->shelter_site,&st)))return e;
        if(st.shelter)break;
        if((e=setup_advance_day(w,r,budget,o)))return e;
    }
    if(!st.shelter||st.project_kind)return ORIGINAI_V20_INTERNAL;
    r->shelter_built=1;
    for(unsigned i=0;i<24&&r->shelter_joined<8;i++){
        if(stopped(o))return ORIGINAI_V20_BUSY;
        uint64_t actor=0;uint32_t accepted=0;
        if((e=originai_v20_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,25,st.x,st.y,&actor)))return e;
        if((e=originai_v20_invite(w,r->shelter_site,actor,&accepted)))return e;
        r->shelter_spawn_attempts++;r->shelter_joined+=accepted;
    }
    if(r->shelter_joined!=8)return ORIGINAI_V20_INTERNAL;
    OriginAIShelterSummaryV20 summary={0};OriginAIShelterSiteV20 site={0};
    if((e=originai_v20_shelter_summary(w,&summary)))return e;
    if((e=originai_v20_shelter_site(w,r->shelter_site,&site)))return e;
    if(summary.enabled||summary.total_protected_days||site.present||site.capacity!=4)return ORIGINAI_V20_INTERNAL;
    OriginAIPopulationV20 pop={0};
    if((e=originai_v20_population(w,&pop)))return e;
    r->population=pop.living_entities;
    return originai_v20_set_finite_shelter(w,1);
}
static uint32_t inspect_shelter(OriginAIWorldV20*w,Result*r){
    uint32_t e;
    if((e=originai_v20_shelter_site(w,r->shelter_site,&r->shelter_record)))return e;
    if(!r->shelter.enabled||!r->shelter.total_protected_days||r->shelter.total_protected_days>12||
       !r->shelter_record.present||!r->shelter_record.claims||r->shelter_record.claims>4||
       r->shelter_record.total_protected_days!=r->shelter.total_protected_days||r->shelter_record.used_today!=0)return ORIGINAI_V20_INTERNAL;
    for(uint32_t i=0;i<r->shelter_record.claims;i++){
        if(!r->shelter_record.actors[i]||r->shelter_record.capacity_at_claim[i]<=i||r->shelter_record.capacity_at_claim[i]>4)return ORIGINAI_V20_INTERNAL;
        for(uint32_t j=0;j<i;j++)if(r->shelter_record.actors[i]==r->shelter_record.actors[j])return ORIGINAI_V20_INTERNAL;
    }
    r->have_shelter_record=true;return ORIGINAI_V20_OK;
}
static bool same_shelter_summary(const OriginAIShelterSummaryV20*a,const OriginAIShelterSummaryV20*b){
    return a->enabled==b->enabled&&a->sites==b->sites&&a->total_protected_days==b->total_protected_days;
}
static bool same_shelter_record(const OriginAIShelterSiteV20*a,const OriginAIShelterSiteV20*b){
    return a->settlement==b->settlement&&a->total_protected_days==b->total_protected_days&&a->present==b->present&&
        a->last_day==b->last_day&&a->claims==b->claims&&a->availability_day==b->availability_day&&a->capacity==b->capacity&&
        a->used_today==b->used_today&&a->remaining==b->remaining&&!memcmp(a->actors,b->actors,sizeof(a->actors))&&
        !memcmp(a->capacity_at_claim,b->capacity_at_claim,sizeof(a->capacity_at_claim));
}
/* Fixed synthetic seed1 method-transfer case. Origin research and destination
 * demonstration use authentic public APIs and material ledgers. Carrier2 is
 * verified as an original research participant; migration is accepted by the
 * autonomous actor rather than forced. */
static uint32_t prepare_diffusion(OriginAIWorldV20*w,Result*r,uint32_t budget,Observer o){
    uint32_t e;uint64_t actor,actors[10]={1};unsigned members=1;
    static const uint8_t source_name[]="Camp",dest_name[]="Receiving";
    if((e=originai_v20_establish(w,1,source_name,4,&r->diffusion_source)))return e;
    for(unsigned n=0;n<9;n++){
        uint32_t accepted=0;
        if((e=originai_v20_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,22+n,0,0,&actor)))return e;
        if((e=originai_v20_invite(w,r->diffusion_source,actor,&accepted)))return e;
        if(accepted)actors[members++]=actor;
    }
    bool configured=false;
    for(unsigned n=0;n<members&&!configured;n++){
        actor=actors[n];
        if(!originai_v20_configure_science_agenda(w,actor,r->diffusion_source,2,0,ORIGINAI_V3_STONE)){
            if((e=originai_v20_gather(w,actor,ORIGINAI_V3_STONE,2)))return e;
            if((e=originai_v20_gather(w,actor,ORIGINAI_V3_FIBER,2)))return e;
            if((e=originai_v20_deposit(w,actor,r->diffusion_source,ORIGINAI_V3_STONE,2)))return e;
            if((e=originai_v20_deposit(w,actor,r->diffusion_source,ORIGINAI_V3_FIBER,2)))return e;
            configured=true;
        }
    }
    if(!configured)return ORIGINAI_V20_INTERNAL;
    OriginAISurveyTechnologyV20 tech={0};OriginAIResearchV20 research={0};
    for(unsigned n=0;n<70;n++){
        if((e=setup_advance_day(w,r,budget,o)))return e;
        if((e=originai_v20_survey_technology(w,r->diffusion_source,&tech)))return e;
        if(tech.present)break;
    }
    if(!tech.present)return ORIGINAI_V20_INTERNAL;
    r->diffusion_research=tech.research;r->source_learned_day=tech.learned_day;r->diffusion_carrier=2;
    if((e=originai_v20_research(w,tech.research,&research)))return e;
    if(research.status!=ORIGINAI_V20_RESEARCH_VALIDATED||
       (research.lead!=2&&research.validator!=2&&research.trial_workers[0]!=2&&research.trial_workers[1]!=2))return ORIGINAI_V20_INTERNAL;
    uint64_t founder=0;
    if((e=originai_v20_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,25,4,0,&founder)))return e;
    if((e=originai_v20_establish(w,founder,dest_name,9,&r->diffusion_destination)))return e;
    for(unsigned i=0;i<10;i++){
        uint32_t accepted;
        if((e=originai_v20_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,25,4,0,&actor)))return e;
        if((e=originai_v20_invite(w,r->diffusion_destination,actor,&accepted)))return e;
    }
    for(unsigned k=0;k<2;k++){
        uint32_t res=k?ORIGINAI_V3_FIBER:ORIGINAI_V3_STONE;
        if((e=originai_v20_gather(w,founder,res,2)))return e;
        if((e=originai_v20_deposit(w,founder,r->diffusion_destination,res,2)))return e;
    }
    OriginAISettlementV20 stock={0};
    if((e=originai_v20_settlement(w,r->diffusion_destination,&stock)))return e;
    r->diffusion_stone_before=stock.stock[ORIGINAI_V3_STONE];r->diffusion_fiber_before=stock.stock[ORIGINAI_V3_FIBER];
    bool accepted=false;
    for(unsigned d=0;d<4;d++){
        uint32_t reply;
        if((e=originai_v20_offer_migration(w,r->diffusion_carrier,r->diffusion_destination,&reply)))return e;
        if(reply==ORIGINAI_V4_MIGRATION_ACCEPTED){accepted=true;break;}
        if((e=setup_advance_day(w,r,budget,o)))return e;
    }
    if(!accepted)return ORIGINAI_V20_INTERNAL;
    OriginAIDiffusionSummaryV20 summary={0};
    if((e=originai_v20_diffusion_summary(w,&summary)))return e;
    if(summary.enabled||summary.adopted)return ORIGINAI_V20_INTERNAL;
    OriginAIPopulationV20 pop={0};
    if((e=originai_v20_population(w,&pop)))return e;
    r->population=pop.living_entities;
    return originai_v20_set_survey_diffusion(w,1);
}
static uint32_t inspect_diffusion(OriginAIWorldV20*w,Result*r){
    uint32_t e;OriginAISettlementV20 st={0};OriginAISurveyTechnologyV20 orig={0};
    if((e=originai_v20_diffusion_site(w,r->diffusion_destination,&r->diffusion_record)))return e;
    const OriginAIDiffusionSiteV20 *s=&r->diffusion_record;
    if(!r->diffusion.enabled||!r->diffusion.adopted||!s->adopted||s->source!=r->diffusion_source||
       s->carrier!=r->diffusion_carrier||s->research!=r->diffusion_research||s->learner==s->carrier||!s->learner||
       !(s->migration_started<s->arrived_day&&s->arrived_day<s->demonstrated_day&&s->demonstrated_day<s->learned_day&&s->effective_day==s->learned_day+1))return ORIGINAI_V20_INTERNAL;
    if((e=originai_v20_settlement(w,r->diffusion_destination,&st)))return e;
    if((e=originai_v20_survey_technology(w,r->diffusion_destination,&orig)))return e;
    if((e=originai_v20_effective_survey_days(w,r->diffusion_destination,s->learned_day,&r->diffusion_days_before)))return e;
    if((e=originai_v20_effective_survey_days(w,r->diffusion_destination,s->effective_day,&r->diffusion_days_after)))return e;
    r->diffusion_stone_after=st.stock[ORIGINAI_V3_STONE];r->diffusion_fiber_after=st.stock[ORIGINAI_V3_FIBER];
    if(r->diffusion_stone_before!=2||r->diffusion_fiber_before!=2||r->diffusion_stone_after!=1||r->diffusion_fiber_after!=1||
       orig.present||r->diffusion_days_before!=2||r->diffusion_days_after!=1)return ORIGINAI_V20_INTERNAL;
    r->have_diffusion_record=true;return ORIGINAI_V20_OK;
}
static bool same_diffusion_summary(const OriginAIDiffusionSummaryV20*a,const OriginAIDiffusionSummaryV20*b){
    return a->attempts==b->attempts&&a->refusals==b->refusals&&a->closed==b->closed&&a->enabled==b->enabled&&a->sites==b->sites&&a->pending==b->pending&&a->adopted==b->adopted;
}
static bool same_diffusion_site(const OriginAIDiffusionSiteV20*a,const OriginAIDiffusionSiteV20*b){
    return a->settlement==b->settlement&&a->refusals==b->refusals&&a->source==b->source&&a->research==b->research&&a->carrier==b->carrier&&a->learner==b->learner&&
        a->present==b->present&&a->attempts==b->attempts&&a->closed==b->closed&&a->last_offer_day==b->last_offer_day&&a->pending==b->pending&&a->adopted==b->adopted&&
        a->migration_started==b->migration_started&&a->arrived_day==b->arrived_day&&a->demonstrated_day==b->demonstrated_day&&a->traversed==b->traversed&&
        a->learned_day==b->learned_day&&a->effective_day==b->effective_day;
}
/* Fixed seed3 synthetic observed-demand cargo: two real settlements, actual
 * supply task, voluntary travel/contact, owned gathered wood, and autonomous
 * reservation/consent. Only actual delivery may credit the open task. */
static void demand_fill(OriginAIWorldV20*w,uint64_t actor){
    OriginAIEntityV20 e={0};
    if(originai_v20_entity(w,actor,&e)||e.life!=ORIGINAI_V3_ALIVE)return;
    for(uint32_t res=ORIGINAI_V3_FOOD;res<=ORIGINAI_V3_WATER;res++)if(e.inventory[res]<10)(void)originai_v20_gather(w,actor,res,8);
}
static void demand_travel(OriginAIWorldV20*w,uint64_t actor,int32_t x){
    uint32_t reply=0;(void)originai_v20_offer_travel(w,actor,x,0,&reply);
}
static uint32_t prepare_demand(OriginAIWorldV20*w,Result*r,uint32_t budget,Observer o){
    uint32_t e;static const uint8_t home[]="Home",neighbor[]="Neighbor";
    if((e=originai_v20_establish(w,1,home,4,&r->demand_source)))return e;
    if((e=originai_v20_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,30,1,0,&r->demand_peer)))return e;
    if((e=originai_v20_establish(w,r->demand_peer,neighbor,8,&r->demand_destination)))return e;
    if((e=originai_v20_post_supply(w,r->demand_peer,r->demand_destination,ORIGINAI_V3_WOOD,20,100,&r->demand_task)))return e;
    OriginAIDemandCargoSummaryV20 summary={0};
    if((e=originai_v20_demand_cargo_summary(w,&summary)))return e;
    if((e=originai_v20_task_demand(w,1,&r->demand_observation)))return e;
    if(summary.enabled||summary.offers||r->demand_observation.present)return ORIGINAI_V20_INTERNAL;
    if((e=originai_v20_set_demand_cargo(w,1)))return e;
    if((e=originai_v20_task_demand(w,1,&r->demand_observation)))return e;
    if(r->demand_observation.present)return ORIGINAI_V20_INTERNAL;
    demand_fill(w,1);demand_fill(w,r->demand_peer);
    if((e=originai_v20_gather(w,1,ORIGINAI_V3_WOOD,12)))return e;
    if((e=originai_v20_gather(w,1,ORIGINAI_V3_STONE,20)))return e;
    for(unsigned i=0;i<5;i++){
        demand_travel(w,1,1);demand_travel(w,r->demand_peer,1);
        demand_fill(w,1);demand_fill(w,r->demand_peer);
        if((e=setup_advance_day(w,r,budget,o)))return e;
        if((e=originai_v20_task_demand(w,1,&r->demand_observation)))return e;
        if(r->demand_observation.present)break;
    }
    const OriginAITaskDemandV20*d=&r->demand_observation;
    if(!d->present||d->peer!=r->demand_peer||d->task!=r->demand_task||d->source!=r->demand_source||
       d->destination!=r->demand_destination||d->resource!=ORIGINAI_V3_WOOD||!d->observed_day||!d->remaining)return ORIGINAI_V20_INTERNAL;
    OriginAICargoV20 cargo={0};OriginAIDemandCargoLinkV20 link={0};
    for(unsigned i=0;i<29&&!r->demand_job;i++){
        demand_travel(w,1,0);demand_travel(w,r->demand_peer,1);
        demand_fill(w,1);demand_fill(w,r->demand_peer);
        OriginAIEntityV20 actor={0};
        if((e=originai_v20_entity(w,1,&actor)))return e;
        if(actor.x==0&&actor.y==0&&actor.inventory[ORIGINAI_V3_WOOD]<8)(void)originai_v20_gather(w,1,ORIGINAI_V3_WOOD,8);
        if((e=setup_advance_day(w,r,budget,o)))return e;
        uint32_t count=0;if((e=originai_v20_cargo_count(w,&count)))return e;
        for(uint64_t id=1;id<=count;id++){
            if((e=originai_v20_cargo(w,id,&cargo)))return e;
            if((e=originai_v20_demand_cargo_link(w,id,&link)))return e;
            if(link.present&&cargo.actor==1&&cargo.receiver==r->demand_peer&&cargo.status==ORIGINAI_V20_CARGO_OUTBOUND){r->demand_job=id;break;}
        }
    }
    if(!r->demand_job||link.demand.task!=r->demand_task||cargo.resource!=ORIGINAI_V3_WOOD||cargo.amount>4||
       cargo.posted_day<=link.demand.observed_day||link.credited_present)return ORIGINAI_V20_INTERNAL;
    OriginAISettlementV20 prior={0};
    if((e=originai_v20_supply_task(w,r->demand_task,&r->demand_task_before)))return e;
    if((e=originai_v20_settlement(w,r->demand_destination,&prior)))return e;
    r->demand_wood_before=prior.stock[ORIGINAI_V3_WOOD];
    OriginAIPopulationV20 pop={0};if((e=originai_v20_population(w,&pop)))return e;
    r->population=pop.living_entities;
    return ORIGINAI_V20_OK;
}
static uint32_t inspect_demand(OriginAIWorldV20*w,Result*r){
    uint32_t e;OriginAISettlementV20 final={0};
    if((e=originai_v20_cargo(w,r->demand_job,&r->demand_delivery)))return e;
    if((e=originai_v20_demand_cargo_link(w,r->demand_job,&r->demand_link)))return e;
    if((e=originai_v20_supply_task(w,r->demand_task,&r->demand_task_after)))return e;
    if((e=originai_v20_settlement(w,r->demand_destination,&final)))return e;
    r->demand_wood_after=final.stock[ORIGINAI_V3_WOOD];
    const OriginAICargoV20*c=&r->demand_delivery;const OriginAIDemandCargoLinkV20*l=&r->demand_link;
    if(!r->demand_cargo.enabled||!r->demand_cargo.delivered||c->status!=ORIGINAI_V20_CARGO_DELIVERED||!l->credited_present||
       !l->credited||l->credited_day!=c->ended_day||l->credited>c->amount||l->demand.task!=r->demand_task||
       r->demand_task_after.progress<r->demand_task_before.progress+l->credited||
       r->demand_wood_after<r->demand_wood_before+c->amount||r->demand_cargo.credited[ORIGINAI_V3_WOOD]<l->credited)return ORIGINAI_V20_INTERNAL;
    r->have_demand_delivery=true;return ORIGINAI_V20_OK;
}
static bool same_demand_summary(const OriginAIDemandCargoSummaryV20*a,const OriginAIDemandCargoSummaryV20*b){
    return a->enabled==b->enabled&&a->contacts==b->contacts&&a->offers==b->offers&&a->pending==b->pending&&
        a->delivered==b->delivered&&a->closed_without_delivery==b->closed_without_delivery&&!memcmp(a->credited,b->credited,sizeof(a->credited));
}
static bool same_demand_contact(const OriginAITaskDemandV20*a,const OriginAITaskDemandV20*b){
    return a->observer==b->observer&&a->peer==b->peer&&a->source==b->source&&a->destination==b->destination&&a->task==b->task&&
        a->present==b->present&&a->resource==b->resource&&a->remaining==b->remaining&&a->priority==b->priority&&a->observed_day==b->observed_day;
}
static bool same_demand_link(const OriginAIDemandCargoLinkV20*a,const OriginAIDemandCargoLinkV20*b){
    return a->cargo==b->cargo&&a->present==b->present&&a->credited==b->credited&&a->credited_present==b->credited_present&&
        a->credited_day==b->credited_day&&same_demand_contact(&a->demand,&b->demand);
}
/* Fixed seed1 synthetic workshop; the worker acquires actual processing
 * practice from three completed tool jobs. A real compact snapshot forks the
 * policy-off control at identical pre-job state. No skill/credential setter. */
static void proficiency_feed(OriginAIWorldV20*w){
    OriginAIEntityV20 e={0};
    if(originai_v20_entity(w,1,&e)||e.life!=ORIGINAI_V3_ALIVE)return;
    for(uint32_t i=ORIGINAI_V3_FOOD;i<=ORIGINAI_V3_WATER;i++)if(e.inventory[i]<8)(void)originai_v20_gather(w,1,i,8);
}
static uint32_t proficiency_supply_day(OriginAIWorldV20*w){
    OriginAIEntityV20 e={0};uint32_t status=originai_v20_entity(w,1,&e);
    if(status)return status;
    if(e.life!=ORIGINAI_V3_ALIVE)return ORIGINAI_V20_INTERNAL;
    if(e.x||e.y){uint32_t reply;(void)originai_v20_offer_travel(w,1,0,0,&reply);}
    proficiency_feed(w);return ORIGINAI_V20_OK;
}
static uint32_t proficiency_post(OriginAIWorldV20*w,uint64_t site,uint32_t recipe,uint64_t*job){
    OriginAIRecipeV20 def={0};OriginAIEntityV20 actor={0};uint32_t e;
    if((e=originai_v20_recipe(w,recipe,&def)))return e;
    if((e=originai_v20_entity(w,1,&actor)))return e;
    if(actor.x||actor.y)return ORIGINAI_V20_INTERNAL;
    for(uint32_t i=0;i<6;i++)if(def.raw[i]){
        if((e=originai_v20_gather(w,1,i,def.raw[i])))return e;
        if((e=originai_v20_deposit(w,1,site,i,def.raw[i])))return e;
    }
    return originai_v20_offer_processing(w,1,site,recipe,100,job);
}
static uint32_t proficiency_finish(OriginAIWorldV20*w,Result*r,uint64_t job,uint32_t budget,Observer o){
    OriginAIProcessingV20 j={0};uint32_t e;
    for(unsigned i=0;i<40;i++){
        if((e=originai_v20_processing(w,job,&j)))return e;
        if(j.state==ORIGINAI_V20_PROCESS_COMPLETE)return ORIGINAI_V20_OK;
        if(j.state!=ORIGINAI_V20_PROCESS_OPEN)return ORIGINAI_V20_INTERNAL;
        if((e=proficiency_supply_day(w)))return e;
        if((e=setup_advance_day(w,r,budget,o)))return e;
    }
    if((e=originai_v20_processing(w,job,&j)))return e;
    return j.state==ORIGINAI_V20_PROCESS_COMPLETE?ORIGINAI_V20_OK:ORIGINAI_V20_CAPACITY;
}
static uint32_t prepare_proficiency(OriginAIWorldV20*w,Result*r,uint32_t budget,Observer o){
    uint32_t e;uint64_t job=0;static const uint8_t name[]="Workshop";
    if((e=originai_v20_establish(w,1,name,8,&r->proficiency_site)))return e;
    OriginAIProficiencySummaryV20 summary={0};OriginAIWorkProfileV20 initial={0};
    if((e=originai_v20_proficiency_summary(w,&summary)))return e;
    if((e=originai_v20_work_profile(w,1,&initial)))return e;
    if(summary.enabled||summary.profiles||initial.present)return ORIGINAI_V20_INTERNAL;
    if((e=originai_v20_set_work_proficiency(w,1)))return e;
    proficiency_feed(w);
    for(unsigned i=0;i<3;i++){
        if((e=proficiency_post(w,r->proficiency_site,ORIGINAI_V20_RECIPE_TOOL,&job)))return e;
        if((e=proficiency_finish(w,r,job,budget,o)))return e;
        r->proficiency_jobs++;
    }
    if((e=originai_v20_work_profile(w,1,&r->proficiency_before)))return e;
    if(!r->proficiency_before.present||r->proficiency_before.days[0]!=6||r->proficiency_before.work[0]!=6)return ORIGINAI_V20_INTERNAL;
    for(unsigned i=1;i<5;i++)if(r->proficiency_before.days[i]||r->proficiency_before.work[i])return ORIGINAI_V20_INTERNAL;
    proficiency_feed(w);
    if((e=setup_advance_day(w,r,budget,o)))return e;
    if((e=proficiency_post(w,r->proficiency_site,ORIGINAI_V20_RECIPE_SPLIT_TIMBER,&r->proficiency_job)))return e;
    if((e=originai_v20_goods(w,r->proficiency_site,&r->proficiency_goods_before)))return e;
    if((e=originai_v20_economy_totals(w,&r->proficiency_cost_before)))return e;
    uint32_t size=0;
    if((e=originai_v20_save(w,ORIGINAI_V20_COMPACT,NULL,0,&size)))return e;
    if(!size||size>MAX_SAVE)return ORIGINAI_V20_CAPACITY;
    uint8_t*buf=malloc(size);if(!buf)return ORIGINAI_V20_CAPACITY;
    OriginAIWorldV20*control=NULL;
    uint64_t started=now(CLOCK_MONOTONIC);
    e=originai_v20_save(w,ORIGINAI_V20_COMPACT,buf,size,&size);
    if(!e)e=originai_v20_load(buf,size,&control);
    free(buf);
    if(e)return e;
    Result c={0};c.setup_days=r->setup_days;
    if(!(e=originai_v20_set_work_proficiency(control,0)))e=proficiency_finish(control,&c,r->proficiency_job,budget,o);
    if(!e)e=originai_v20_goods(control,r->proficiency_site,&r->proficiency_control_goods);
    if(!e)e=originai_v20_economy_totals(control,&r->proficiency_control_cost);
    OriginAIPopulationV20 pop={0};if(!e)e=originai_v20_population(control,&pop);
    uint32_t close_code=originai_v20_close(control);
    r->control_ns=diff(started,now(CLOCK_MONOTONIC));r->control_calls=c.setup_calls;r->control_work=c.setup_work;r->control_actor_steps=c.setup_actor_steps;
    r->control_completed_day=pop.completed_day;
    return e?e:close_code;
}
static uint32_t inspect_proficiency(OriginAIWorldV20*w,Result*r){
    uint32_t e;
    if((e=originai_v20_work_profile(w,1,&r->proficiency_after)))return e;
    if((e=originai_v20_goods(w,r->proficiency_site,&r->proficiency_goods_after)))return e;
    if((e=originai_v20_economy_totals(w,&r->proficiency_cost_after)))return e;
    const OriginAIWorkProfileV20*p=&r->proficiency_after;
    const OriginAIGoodsV20*a=&r->proficiency_goods_after,*b=&r->proficiency_goods_before,*c=&r->proficiency_control_goods;
    if(!r->proficiency.enabled||r->proficiency.bonus[0]!=1||!p->present||p->days[0]!=7||p->work[0]!=8||p->last_units!=2||
       p->last_job!=r->proficiency_job||r->days>=r->control_completed_day||a->tool_uses+1!=b->tool_uses||a->tool_uses!=c->tool_uses||
       memcmp(a->amounts,c->amounts,sizeof(a->amounts))||a->amounts[ORIGINAI_V20_SPLIT_TIMBER]!=b->amounts[ORIGINAI_V20_SPLIT_TIMBER]+1||
       r->proficiency_cost_after.raw_processed[ORIGINAI_V3_WOOD]!=r->proficiency_cost_before.raw_processed[ORIGINAI_V3_WOOD]+2||
       memcmp(r->proficiency_cost_after.raw_processed,r->proficiency_control_cost.raw_processed,sizeof(r->proficiency_cost_after.raw_processed)))return ORIGINAI_V20_INTERNAL;
    r->have_proficiency_result=true;return ORIGINAI_V20_OK;
}
static bool same_proficiency_summary(const OriginAIProficiencySummaryV20*a,const OriginAIProficiencySummaryV20*b){
    return a->enabled==b->enabled&&a->profiles==b->profiles&&!memcmp(a->days,b->days,sizeof(a->days))&&!memcmp(a->work,b->work,sizeof(a->work))&&!memcmp(a->bonus,b->bonus,sizeof(a->bonus));
}
static bool same_work_profile(const OriginAIWorkProfileV20*a,const OriginAIWorkProfileV20*b){
    return a->actor==b->actor&&a->last_job==b->last_job&&a->present==b->present&&a->last_day==b->last_day&&a->last_domain==b->last_domain&&a->last_units==b->last_units&&
        !memcmp(a->days,b->days,sizeof(a->days))&&!memcmp(a->work,b->work,sizeof(a->work));
}
/* Fixed synthetic soil fixture. Paired crop cycles use actual food, seeds,
 * water and processing jobs. The policy-off control keeps its own simulation;
 * actual organic waste is recycled into Compost, never inserted into stock. */
static uint64_t soil_farmer(OriginAIWorldV20*w,const SoilCamp*c){
    for(unsigned i=0;i<c->count;i++){
        OriginAIEntityV20 e={0};
        if(!originai_v20_entity(w,c->ids[i],&e)&&e.life==ORIGINAI_V3_ALIVE&&!e.x&&!e.y)return c->ids[i];
    }return 0;
}
static uint32_t soil_job(OriginAIWorldV20*w,Result*r,const SoilCamp*c,uint32_t recipe,uint64_t*out,uint32_t budget,Observer o){
    uint64_t a=soil_farmer(w,c);uint32_t e;
    if(!a)return ORIGINAI_V20_INTERNAL;
    if((e=originai_v20_offer_processing(w,a,c->site,recipe,100,out)))return e;
    OriginAIProcessingV20 j={0};
    for(unsigned n=0;n<60;n++){
        if((e=originai_v20_processing(w,*out,&j)))return e;
        if(j.state==ORIGINAI_V20_PROCESS_COMPLETE)return ORIGINAI_V20_OK;
        if(j.state!=ORIGINAI_V20_PROCESS_OPEN)return ORIGINAI_V20_INTERNAL;
        if((e=setup_advance_day(w,r,budget,o)))return e;
    }
    return ORIGINAI_V20_CAPACITY;
}
static uint32_t soil_cycle(OriginAIWorldV20*w,Result*r,const SoilCamp*c,SoilCropResult*out,uint32_t budget,Observer o){
    uint64_t a=soil_farmer(w,c),job=0;uint32_t e;
    if(!a)return ORIGINAI_V20_INTERNAL;
    if((e=originai_v20_gather(w,a,ORIGINAI_V3_FOOD,2)))return e;
    if((e=originai_v20_deposit(w,a,c->site,ORIGINAI_V3_FOOD,2)))return e;
    OriginAISettlementV20 st={0};
    if((e=originai_v20_settlement(w,c->site,&st)))return e;
    if(st.stock[ORIGINAI_V3_WATER]<40){
        uint32_t n=40-st.stock[ORIGINAI_V3_WATER];
        if(!originai_v20_gather(w,a,ORIGINAI_V3_WATER,n))(void)originai_v20_deposit(w,a,c->site,ORIGINAI_V3_WATER,n);
    }
    if((e=soil_job(w,r,c,ORIGINAI_V20_RECIPE_SELECT_SEED,&job,budget,o)))return e;
    if((e=soil_job(w,r,c,ORIGINAI_V20_RECIPE_PLANT_CROP,&job,budget,o)))return e;
    OriginAICropV20 crop={0};
    if((e=originai_v20_crop(w,c->site,&crop)))return e;
    if(!crop.present)return ORIGINAI_V20_INTERNAL;
    out->fertility=crop.fertility;out->planted=crop.planted_day;
    for(unsigned n=0;n<85;n++){
        if((e=originai_v20_crop(w,c->site,&crop)))return e;
        if(!crop.present)return ORIGINAI_V20_INTERNAL;
        if(crop.ripe)break;
        if((e=setup_advance_day(w,r,budget,o)))return e;
    }
    if(!crop.ripe)return ORIGINAI_V20_INTERNAL;
    out->health=crop.health;
    if((e=soil_job(w,r,c,ORIGINAI_V20_RECIPE_HARVEST_CROP,&job,budget,o)))return e;
    OriginAIProcessingV20 j={0};OriginAIPopulationV20 pop={0};
    if((e=originai_v20_processing(w,job,&j)))return e;
    if((e=originai_v20_population(w,&pop)))return e;
    out->yield=j.result_units;out->day=pop.completed_day;
    return ORIGINAI_V20_OK;
}
static uint32_t prepare_soil(OriginAIWorldV20*w,Result*r,uint32_t budget,Observer o){
    static const uint8_t name[]="Farm";SoilCamp c={.ids={1,0,0,0},.count=1,.site=0};uint32_t e;
    if((e=originai_v20_establish(w,1,name,4,&c.site)))return e;
    r->soil_site_id=c.site;OriginAISoilSiteV20 soil={0};
    if((e=originai_v20_soil_site(w,c.site,&soil)))return e;
    if(soil.present||!soil.supported)return ORIGINAI_V20_INTERNAL;
    for(uint64_t id=2;id<=4;id++){
        uint32_t accepted=0;if((e=originai_v20_invite(w,c.site,id,&accepted)))return e;
        if(accepted)c.ids[c.count++]=id;
    }
    uint32_t size=0;if((e=originai_v20_save(w,ORIGINAI_V20_COMPACT,NULL,0,&size)))return e;
    if(!size||size>MAX_SAVE)return ORIGINAI_V20_CAPACITY;
    uint8_t*b=malloc(size);if(!b)return ORIGINAI_V20_CAPACITY;
    OriginAIWorldV20*control=NULL;uint64_t started=now(CLOCK_MONOTONIC);
    e=originai_v20_save(w,ORIGINAI_V20_COMPACT,b,size,&size);
    if(!e)e=originai_v20_load(b,size,&control);
    free(b);if(e)return e;
    Result cr={0};uint64_t control_time=0,ct=now(CLOCK_MONOTONIC);
    control_time=diff(started,ct);
    if(!(e=originai_v20_set_soil_care(w,1)))e=soil_cycle(w,r,&c,&r->soil_first,budget,o);
    if(!e){ct=now(CLOCK_MONOTONIC);e=soil_cycle(control,&cr,&c,&r->soil_control_first,budget,o);control_time+=diff(ct,now(CLOCK_MONOTONIC));}
    if(!e)e=soil_cycle(w,r,&c,&r->soil_second,budget,o);
    if(!e){ct=now(CLOCK_MONOTONIC);e=soil_cycle(control,&cr,&c,&r->soil_control_second,budget,o);control_time+=diff(ct,now(CLOCK_MONOTONIC));}
    if(!e){
        OriginAISoilSiteV20 absent={0};e=originai_v20_soil_site(control,c.site,&absent);
        if(!e&&absent.present)e=ORIGINAI_V20_INTERNAL;
    }
    uint32_t closed=originai_v20_close(control);r->soil_control_ns=control_time;r->soil_control_calls=cr.setup_calls;
    r->soil_control_work=cr.setup_work;r->soil_control_actor_steps=cr.setup_actor_steps;
    if(e||closed)return e?e:closed;
    if(r->soil_first.yield!=r->soil_control_first.yield||r->soil_first.day!=r->soil_control_first.day||
       r->soil_second.yield>=r->soil_control_second.yield||r->soil_second.fertility>=r->soil_control_second.fertility||
       r->soil_second.health!=r->soil_control_second.health||r->soil_second.planted!=r->soil_control_second.planted||
       r->soil_second.day!=r->soil_control_second.day)return ORIGINAI_V20_INTERNAL;
    if((e=originai_v20_soil_site(w,c.site,&soil)))return e;
    if(!soil.present||soil.harvests!=2||soil.current>=soil.base||!soil.depleted)return ORIGINAI_V20_INTERNAL;
    if((e=originai_v20_set_soil_care(w,0)))return e;
    OriginAIGoodsV20 goods={0};OriginAIEconomyTotalsV20 before={0},after={0};
    if((e=originai_v20_goods(w,c.site,&goods)))return e;
    if((e=originai_v20_economy_totals(w,&before)))return e;
    uint64_t compost=0;
    if(goods.amounts[ORIGINAI_V20_ORGANIC_WASTE]<2)return ORIGINAI_V20_INTERNAL;
    if((e=soil_job(w,r,&c,ORIGINAI_V20_RECIPE_COMPOST,&compost,budget,o)))return e;
    if((e=originai_v20_goods(w,c.site,&goods)))return e;
    if((e=originai_v20_economy_totals(w,&after)))return e;
    if(goods.amounts[ORIGINAI_V20_COMPOST]!=2||after.used[ORIGINAI_V20_ORGANIC_WASTE]!=before.used[ORIGINAI_V20_ORGANIC_WASTE]+2)return ORIGINAI_V20_INTERNAL;
    r->soil_compost_produced=goods.amounts[ORIGINAI_V20_COMPOST];r->soil_waste_used_before=before.used[ORIGINAI_V20_ORGANIC_WASTE];
    r->soil_waste_used_after=after.used[ORIGINAI_V20_ORGANIC_WASTE];r->soil_compost_used_before=after.used[ORIGINAI_V20_COMPOST];
    if((e=originai_v20_soil_site(w,c.site,&soil)))return e;
    r->soil_prior_fertility=soil.current;r->soil_prior_amendments=soil.amendments;
    OriginAIPopulationV20 pop={0};if((e=originai_v20_population(w,&pop)))return e;r->population=pop.living_entities;
    return originai_v20_set_soil_care(w,1);
}
static uint32_t inspect_soil(OriginAIWorldV20*w,Result*r){
    uint32_t e;OriginAIEconomyTotalsV20 after={0};
    if((e=originai_v20_soil_site(w,r->soil_site_id,&r->soil_site)))return e;
    if((e=originai_v20_economy_totals(w,&after)))return e;
    r->soil_compost_used_after=after.used[ORIGINAI_V20_COMPOST];
    const OriginAISoilSiteV20*s=&r->soil_site;
    if(!r->soil_summary.enabled||!s->present||s->current<=r->soil_prior_fertility||s->amendments<=r->soil_prior_amendments||
       !s->last_amender||!s->last_amend_gain||s->last_amend_gain>6||
       r->soil_compost_used_after!=r->soil_compost_used_before+s->amendments-r->soil_prior_amendments)return ORIGINAI_V20_INTERNAL;
    r->have_soil_result=true;return ORIGINAI_V20_OK;
}
static bool same_soil_summary(const OriginAISoilSummaryV20*a,const OriginAISoilSummaryV20*b){
    return a->enabled==b->enabled&&a->sites==b->sites&&a->harvests==b->harvests&&a->depleted==b->depleted&&
        a->natural_recovered==b->natural_recovered&&a->compost_used==b->compost_used&&a->compost_recovered==b->compost_recovered;
}
static bool same_soil_site(const OriginAISoilSiteV20*a,const OriginAISoilSiteV20*b){
    return a->settlement==b->settlement&&a->depleted==b->depleted&&a->natural_recovered==b->natural_recovered&&
        a->compost_recovered==b->compost_recovered&&a->last_amender==b->last_amender&&a->supported==b->supported&&a->present==b->present&&
        a->base==b->base&&a->current==b->current&&a->last_day==b->last_day&&a->plant_present==b->plant_present&&
        a->planted_day==b->planted_day&&a->planted_fertility==b->planted_fertility&&a->fallow_present==b->fallow_present&&a->fallow_anchor==b->fallow_anchor&&
        a->harvests==b->harvests&&a->harvest_present==b->harvest_present&&a->last_harvest_day==b->last_harvest_day&&a->amendments==b->amendments&&
        a->amend_present==b->amend_present&&a->last_amend_day==b->last_amend_day&&a->last_amend_gain==b->last_amend_gain;
}
/* No retained world pointers, global benchmark state or fabricated metrics. */
static Result run(uint32_t count,uint32_t days,uint32_t budget,uint64_t seed,uint32_t record_limit,uint32_t settlement_autonomy,Observer o) {
    Result r={0};r.status="error";r.stage="parameters";
    if(count==1)seed=7;
    if(count==64){seed=1;r.is_medical=true;}
    if(count==8){seed=1;r.is_barter=true;}
    if(count==4){seed=7;r.is_ration=true;}
    if(count==12){seed=7;r.is_shelter=true;}
    if(count==21){seed=1;r.is_diffusion=true;}
    if(count==2){seed=3;r.is_demand=true;}
    if(count==3){seed=1;r.is_proficiency=true;}
    if(count==6){seed=SOIL_SEED;r.is_soil=true;}
    r.population=r.is_medical?76:count;r.days=days;r.budget=budget;r.seed=seed;r.requested_record_limit=record_limit;
    r.version=originai_v20_version();
    r.persistence_format=DICTIONARY_FORMAT;
    r.settlement_autonomy_requested=settlement_autonomy;
    r.workers=1;
    OriginAIWorldV20 *w=NULL,*copy=NULL;
    uint8_t *save=NULL, h[64], restored[64];
    uint64_t *times=NULL;
    OriginAIProgressV20 p={0};
    struct rusage usage;
    const uint64_t total_started=now(CLOCK_MONOTONIC), cpu_started=now(CLOCK_PROCESS_CPUTIME_ID);
    uint64_t sim_started=0,sim_cpu=0,t=0,c=0,report_time=0;
    uint32_t queued=days;
    if (getrusage(RUSAGE_SELF,&usage)==0) {
        r.have_rss_before=true;r.rss_before=usage.ru_maxrss;
    }
    if (!is_population(count)||days<1||days>365||budget<256||budget>65536||r.version!=20||settlement_autonomy>1||
        ((count==1||r.is_medical||r.is_barter||r.is_ration||r.is_shelter||r.is_diffusion||r.is_demand||r.is_proficiency||r.is_soil)&&(record_limit||settlement_autonomy))||
        (record_limit&&(count==5||record_limit<=100000||record_limit>ORIGINAI_V20_MAX_SYNTHETIC_RECORDS))) {
        seterr(&r,"parameters",0);goto done;
    }
    times=calloc(MAX_SAMPLES,sizeof(*times));
    if (!times) {seterr(&r,"latency_allocation",0);goto done;}
    if (stopped(o)) {setcancel(&r,"before_create");goto done;}
#define ABI_TRY(expr,stage_name) do { \
    uint32_t code=(expr);if(code!=ORIGINAI_V20_OK){seterr(&r,stage_name,code);goto done;} \
} while(0)
    t=now(CLOCK_MONOTONIC);c=now(CLOCK_PROCESS_CPUTIME_ID);
    if(record_limit){
        ABI_TRY(originai_v20_create_reserved(seed,count,record_limit,&w),"create_reserved");
    }else{
        ABI_TRY(originai_v20_create(seed,count==5?ORIGINAI_V20_CANONICAL:ORIGINAI_V20_SYNTHETIC_REGION,r.is_shelter||r.is_soil?4:r.is_diffusion||r.is_demand||r.is_proficiency?1:count,&w),"create");
    }
    ABI_TRY(originai_v20_set_workers(w,1),"set_workers");
    ABI_TRY(originai_v20_set_settlement_autonomy(w,settlement_autonomy),"settlement_autonomy");
    if(!r.is_medical&&!r.is_barter&&!r.is_ration&&!r.is_shelter&&!r.is_diffusion&&!r.is_demand&&!r.is_proficiency&&!r.is_soil){ABI_TRY(originai_v20_interest(w,1,0,0,32,64,320,720),"configure_interest");}
    if(count==1){
        ABI_TRY(prepare_coast(w,&r),"coastal_fixture_setup");
        r.days=days=r.coast_day;queued=days;
    }
    if(r.is_medical){
        ABI_TRY(prepare_medical(w,&r),"medical_fixture_setup");
        /* Fixed search horizon, daily bounded steps; stop after actual aid. */
        r.days=days=100;queued=1;
    }
    if(r.is_barter){
        ABI_TRY(prepare_barter(w),"barter_fixture_setup");
        r.days=days=2;queued=1;
    }
    if(r.is_ration){
        uint32_t e=prepare_ration(w,&r,budget,o);
        if(stopped(o)){setcancel(&r,"ration_fixture_setup");goto done;}
        if(e){seterr(&r,"ration_fixture_setup",e);goto done;}
        r.days=days=r.setup_days+1;queued=1;
    }
    if(r.is_shelter){
        uint32_t e=prepare_shelter(w,&r,budget,o);
        if(stopped(o)){setcancel(&r,"shelter_fixture_setup");goto done;}
        if(e){seterr(&r,"shelter_fixture_setup",e);goto done;}
        r.days=days=r.setup_days+3;queued=3;
    }
    if(r.is_diffusion){
        uint32_t e=prepare_diffusion(w,&r,budget,o);
        if(stopped(o)){setcancel(&r,"diffusion_fixture_setup");goto done;}
        if(e){seterr(&r,"diffusion_fixture_setup",e);goto done;}
        r.days=days=r.setup_days+24;queued=1;
    }
    if(r.is_demand){
        uint32_t e=prepare_demand(w,&r,budget,o);
        if(stopped(o)){setcancel(&r,"demand_fixture_setup");goto done;}
        if(e){seterr(&r,"demand_fixture_setup",e);goto done;}
        r.days=days=r.setup_days+32;queued=1;
    }
    if(r.is_proficiency){
        uint32_t e=prepare_proficiency(w,&r,budget,o);
        if(stopped(o)){setcancel(&r,"proficiency_fixture_setup");goto done;}
        if(e){seterr(&r,"proficiency_fixture_setup",e);goto done;}
        r.population=1;r.days=days=r.setup_days+40;queued=1;
    }
    if(r.is_soil){
        uint32_t e=prepare_soil(w,&r,budget,o);
        if(stopped(o)){setcancel(&r,"soil_fixture_setup");goto done;}
        if(e){seterr(&r,"soil_fixture_setup",e);goto done;}
        r.days=days=r.setup_days+20;queued=1;
    }
    r.init_ns=diff(t,now(CLOCK_MONOTONIC));
    r.init_cpu_ns=diff(c,now(CLOCK_PROCESS_CPUTIME_ID));r.initialized=true;
    sim_started=now(CLOCK_MONOTONIC);sim_cpu=now(CLOCK_PROCESS_CPUTIME_ID);r.sim_started=true;
    if(o.progress) o.progress(o.ctx,(r.is_ration||r.is_shelter||r.is_diffusion||r.is_demand||r.is_proficiency||r.is_soil)?r.setup_days:0,r.is_ration?1:r.is_shelter?3:days,0,0,0);
    for(;;) {
        if(stopped(o)){setcancel(&r,"simulation");goto done;}
        if(r.calls>=MAX_CALLS){seterr(&r,"step_limit",0);goto done;}
        if(r.is_medical&&queued)supply_medical(w);
        if(r.is_proficiency&&queued){ABI_TRY(proficiency_supply_day(w),"proficiency_daily_supply");}
        t=now(CLOCK_MONOTONIC);
        uint32_t code=originai_v20_advance(w,queued,budget,&p);
        uint64_t elapsed=diff(t,now(CLOCK_MONOTONIC));
        r.calls++;
        if(r.samples<MAX_SAMPLES)times[r.samples++]=elapsed;
        if(elapsed>r.max_ns)r.max_ns=elapsed;
        if(code!=ORIGINAI_V20_OK){seterr(&r,"advance",code);goto done;}
        queued=0;
        r.work+=p.core.work_used;r.actor_steps+=p.core.actor_steps;
        r.aggregate_work+=p.core.aggregate_work;r.births+=p.births;
        if(p.core.work_used>budget){seterr(&r,"work_budget_exceeded",0);goto done;}
        if(p.core.pending_days&&p.core.work_used==0){seterr(&r,"scheduler_stalled",0);goto done;}
        uint64_t current=now(CLOCK_MONOTONIC);
        if(o.progress&&(!report_time||diff(report_time,current)>=UINT64_C(250000000)||p.core.pending_days==0)){
            report_time=current;
            o.progress(o.ctx,p.core.completed_day,p.core.pending_days,p.core.in_progress_day,r.calls,r.work);
        }
        if(!p.core.pending_days){
            if(r.is_medical){
                ABI_TRY(originai_v20_medical_aid_summary(w,&r.medical),"medical_day_summary");
                if(r.medical.total){
                    r.days=days=p.core.completed_day;
                    break;
                }
                OriginAIPopulationV20 current_population={0};
                ABI_TRY(originai_v20_population(w,&current_population),"medical_day_population");
                if(p.core.completed_day>=days||current_population.game_over){seterr(&r,"medical_event_not_observed",ORIGINAI_V20_INTERNAL);goto done;}
                queued=1; /* supply once, only before the next logical day */
            }else if(r.is_barter&&p.core.completed_day==1){
                ABI_TRY(find_barter_offer(w,&r),"autonomous_barter_pending");
                queued=1;
            }else if(r.is_diffusion){
                OriginAIDiffusionSiteV20 site={0};
                ABI_TRY(originai_v20_diffusion_site(w,r.diffusion_destination,&site),"diffusion_day_site");
                if(site.adopted){r.days=days=p.core.completed_day;break;}
                OriginAIPopulationV20 pop={0};
                ABI_TRY(originai_v20_population(w,&pop),"diffusion_day_population");
                if(p.core.completed_day>=days||pop.game_over){seterr(&r,"diffusion_not_observed",ORIGINAI_V20_INTERNAL);goto done;}
                queued=1;
            }else if(r.is_demand){
                OriginAICargoV20 cargo={0};
                ABI_TRY(originai_v20_cargo(w,r.demand_job,&cargo),"demand_day_delivery");
                if(cargo.status!=ORIGINAI_V20_CARGO_OUTBOUND){r.days=days=p.core.completed_day;break;}
                OriginAIPopulationV20 pop={0};
                ABI_TRY(originai_v20_population(w,&pop),"demand_day_population");
                if(p.core.completed_day>=days||pop.game_over){seterr(&r,"demand_delivery_not_observed",ORIGINAI_V20_INTERNAL);goto done;}
                queued=1;
            }else if(r.is_proficiency){
                OriginAIProcessingV20 j={0};
                ABI_TRY(originai_v20_processing(w,r.proficiency_job,&j),"proficiency_day_processing");
                if(j.state==ORIGINAI_V20_PROCESS_COMPLETE){r.days=days=p.core.completed_day;break;}
                if(j.state!=ORIGINAI_V20_PROCESS_OPEN||p.core.completed_day>=days){seterr(&r,"proficiency_job_not_completed",ORIGINAI_V20_INTERNAL);goto done;}
                queued=1;
            }else if(r.is_soil){
                OriginAISoilSiteV20 soil={0};
                ABI_TRY(originai_v20_soil_site(w,r.soil_site_id,&soil),"soil_day_amendment");
                if(soil.amendments>r.soil_prior_amendments){r.days=days=p.core.completed_day;break;}
                if(p.core.completed_day>=days){seterr(&r,"soil_amendment_not_observed",ORIGINAI_V20_INTERNAL);goto done;}
                queued=1;
            }else break;
        }
    }
    r.sim_complete=true;
    r.sim_ns=diff(sim_started,now(CLOCK_MONOTONIC));r.sim_cpu_ns=diff(sim_cpu,now(CLOCK_PROCESS_CPUTIME_ID));
    finish_observations(w,&r);
    if(!r.have_population||!r.have_execution||!r.have_ecology||!r.have_disease||!r.have_capacity||!r.have_cargo_jobs||!r.have_lifecycle||!r.have_settlement_autonomy||!r.have_inundation||!r.have_medical||!r.have_auto_barter||!r.have_ration||!r.have_shelter||!r.have_diffusion||!r.have_demand_cargo||!r.have_proficiency||!r.have_soil){
        seterr(&r,"summary",0);goto done;
    }
    if(r.exec.workers!=1||r.pop.pending_days||
       (r.pop.completed_day<days&&!r.pop.game_over)||r.pop.completed_day>days){
        seterr(&r,"invalid_completion",0);goto done;
    }
    {
        uint64_t tiers=0,disease=0;
        for(size_t i=0;i<5;i++)tiers+=r.pop.tiers[i];
        for(size_t i=0;i<4;i++)disease+=r.disease.stages[i];
        if(tiers!=r.pop.living_entities||disease!=r.pop.living_humans||
           r.capacity.total_records!=r.pop.total_records||r.capacity.living!=r.pop.living_entities||
           r.capacity.initial_limit!=100000||r.capacity.living_limit!=100000||
           r.capacity.lifetime_limit!=(record_limit?record_limit:100000)||r.capacity.opted_in!=(record_limit!=0)||r.settlement_autonomy!=settlement_autonomy){
            seterr(&r,"population_reconciliation",0);goto done;
        }
    }
    if(r.is_soil){ABI_TRY(inspect_soil(w,&r),"soil_compost_conservation");}
    if(r.is_proficiency){ABI_TRY(inspect_proficiency(w,&r),"proficiency_cost_and_speed");}
    if(r.is_demand){ABI_TRY(inspect_demand(w,&r),"observed_demand_cargo_credit");}
    if(r.is_diffusion){ABI_TRY(inspect_diffusion(w,&r),"survey_diffusion_materials");}
    if(r.is_shelter){ABI_TRY(inspect_shelter(w,&r),"finite_shelter_claims");}
    if(r.is_ration){ABI_TRY(inspect_ration(w,&r),"communal_ration_conservation");}
    if(r.is_barter){ABI_TRY(inspect_barter(w,&r),"autonomous_barter_exchange");}
    if(r.is_medical){ABI_TRY(inspect_medical(w,&r),"medical_aid_observation");}
    if(count==1){
        ABI_TRY(inspect_coast(w,&r),"coastal_inundation_conservation");
        if(r.inundation_count!=1){seterr(&r,"coastal_inundation_count",ORIGINAI_V20_INTERNAL);goto done;}
    }
    if(stopped(o)){setcancel(&r,"before_hash");goto done;}
    ABI_TRY(originai_v20_hash(w,h),"state_hash");
    if(!valid_hash(h)){seterr(&r,"invalid_hash",0);goto done;}
    memcpy(r.hash,h,64);r.hash[64]='\0';r.have_hash=true;
    if(stopped(o)){setcancel(&r,"before_save");goto done;}
    t=now(CLOCK_MONOTONIC);
    ABI_TRY(originai_v20_save(w,ORIGINAI_V20_COMPACT,NULL,0,&r.save_bytes),"save_size");
    r.save_query_ns=diff(t,now(CLOCK_MONOTONIC));r.save_query_done=true;
    if(!r.save_bytes||r.save_bytes>MAX_SAVE){seterr(&r,"save_capacity",0);goto done;}
    if(stopped(o)){setcancel(&r,"before_save_write");goto done;}
    save=malloc(r.save_bytes);
    if(!save){seterr(&r,"save_allocation",0);goto done;}
    t=now(CLOCK_MONOTONIC);
    uint32_t expected_size=r.save_bytes;
    ABI_TRY(originai_v20_save(w,ORIGINAI_V20_COMPACT,save,expected_size,&r.save_bytes),"save_write");
    if(r.save_bytes!=expected_size||
       !payload_metrics(save,r.save_bytes,DICTIONARY_FORMAT,&r.raw_payload_bytes,&r.compressed_payload_bytes)){
        seterr(&r,"invalid_save_metrics",ORIGINAI_V20_BAD_SAVE);goto done;
    }
    r.payload_metrics=true;
    r.save_write_ns=diff(t,now(CLOCK_MONOTONIC));r.save_write_done=true;
    if(stopped(o)){setcancel(&r,"before_load");goto done;}
    /* Drop the original world before load to avoid unnecessarily doubling live
       simulation memory on a constrained device. Keep only its checked hash. */
    t=now(CLOCK_MONOTONIC);
    {
        uint32_t code=originai_v20_close(w);
        w=NULL; /* exclusive handle may never be closed twice */
        if(code!=ORIGINAI_V20_OK){seterr(&r,"close_before_load",code);goto done;}
    }
    r.close_before_load_ns=diff(t,now(CLOCK_MONOTONIC));
    t=now(CLOCK_MONOTONIC);
    ABI_TRY(originai_v20_load(save,r.save_bytes,&copy),"load");
    r.load_ns=diff(t,now(CLOCK_MONOTONIC));r.load_done=true;
    if(stopped(o)){setcancel(&r,"before_reload_hash");goto done;}
    ABI_TRY(originai_v20_hash(copy,restored),"reload_hash");
    if(!valid_hash(restored)||memcmp(h,restored,64)!=0){seterr(&r,"save_load_hash_mismatch",0);goto done;}
    {
        OriginAISettlementLifecycleCountsV20 reloaded={0};
        uint32_t enabled=0;
        ABI_TRY(originai_v20_settlement_lifecycle_counts(copy,&reloaded),"reload_lifecycle");
        ABI_TRY(originai_v20_settlement_autonomy(copy,&enabled),"reload_autonomy");
        if(reloaded.occupied!=r.lifecycle.occupied||reloaded.vacant!=r.lifecycle.vacant||
           reloaded.abandoned!=r.lifecycle.abandoned||enabled!=r.settlement_autonomy){
            seterr(&r,"reload_lifecycle_mismatch",ORIGINAI_V20_BAD_SAVE);goto done;
        }
        r.lifecycle_reload_equal=true;
        uint32_t n=0;
        ABI_TRY(originai_v20_inundation_record_count(copy,&n),"reload_inundation_count");
        if(n!=r.inundation_count){seterr(&r,"reload_inundation_count_mismatch",ORIGINAI_V20_BAD_SAVE);goto done;}
        if(count==1){
            OriginAIInundationV20 actual={0};
            ABI_TRY(originai_v20_inundation_record(copy,r.coast_site,&actual),"reload_coastal_record");
            if(!same_inundation(&r.coast_record,&actual)){seterr(&r,"reload_coastal_record_mismatch",ORIGINAI_V20_BAD_SAVE);goto done;}
        }
        r.inundation_reload_equal=true;
        OriginAIMedicalAidSummaryV20 medical_restored={0};
        ABI_TRY(originai_v20_medical_aid_summary(copy,&medical_restored),"reload_medical_summary");
        if(!same_aid_summary(&r.medical,&medical_restored)){seterr(&r,"reload_medical_summary_mismatch",ORIGINAI_V20_BAD_SAVE);goto done;}
        if(r.is_medical){
            OriginAIMedicalAidEventV20 event_restored={0};
            OriginAIMedicalDonorV20 donor_restored={0};
            OriginAIMedicalVitalsV20 patient_restored={0};
            ABI_TRY(originai_v20_medical_aid_event(copy,r.aid_event.id,&event_restored),"reload_medical_event");
            ABI_TRY(originai_v20_medical_donor(copy,r.aid_event.donor,&donor_restored),"reload_medical_donor");
            ABI_TRY(originai_v20_medical_vitals(copy,r.aid_event.patient,&patient_restored),"reload_medical_patient");
            if(!same_aid_event(&r.aid_event,&event_restored)||
               donor_restored.actor!=r.aid_donor.actor||donor_restored.donated!=r.aid_donor.donated||donor_restored.present!=r.aid_donor.present||donor_restored.last_day!=r.aid_donor.last_day||
               patient_restored.actor!=r.aid_patient.actor||patient_restored.day!=r.aid_patient.day||patient_restored.health!=r.aid_patient.health||
               patient_restored.injury!=r.aid_patient.injury||patient_restored.illness!=r.aid_patient.illness||
               patient_restored.injury_recovered!=r.aid_patient.injury_recovered||patient_restored.illness_recovered!=r.aid_patient.illness_recovered||
               patient_restored.medicine_used!=r.aid_patient.medicine_used){
                seterr(&r,"reload_medical_event_mismatch",ORIGINAI_V20_BAD_SAVE);goto done;
            }
        }
        r.medical_reload_equal=true;
        OriginAIAutoBarterSummaryV20 barter_restored={0};
        ABI_TRY(originai_v20_auto_barter_summary(copy,&barter_restored),"reload_barter_summary");
        if(!same_barter_summary(&r.auto_barter,&barter_restored)){seterr(&r,"reload_barter_summary_mismatch",ORIGINAI_V20_BAD_SAVE);goto done;}
        if(r.is_barter){
            OriginAIBarterV20 offer_restored={0};
            OriginAIAutoBarterProvenanceV20 meta_restored={0};
            OriginAIAutoBarterMakerV20 maker_restored={0};
            ABI_TRY(originai_v20_barter(copy,r.barter_offer_id,&offer_restored),"reload_barter_offer");
            ABI_TRY(originai_v20_auto_barter_provenance(copy,r.barter_offer_id,&meta_restored),"reload_barter_provenance");
            ABI_TRY(originai_v20_auto_barter_maker(copy,6,&maker_restored),"reload_barter_maker");
            if(!same_barter_offer(&r.barter_offer,&offer_restored)||meta_restored.offer!=r.barter_provenance.offer||
               meta_restored.autonomous!=r.barter_provenance.autonomous||meta_restored.posted_day!=r.barter_provenance.posted_day||
               meta_restored.x!=r.barter_provenance.x||meta_restored.y!=r.barter_provenance.y||
               maker_restored.maker!=r.barter_maker.maker||maker_restored.present!=r.barter_maker.present||
               maker_restored.last_offer_day!=r.barter_maker.last_offer_day){seterr(&r,"reload_barter_offer_mismatch",ORIGINAI_V20_BAD_SAVE);goto done;}
        }
        r.barter_reload_equal=true;
        OriginAIRationSummaryV20 ration_restored={0};
        ABI_TRY(originai_v20_ration_summary(copy,&ration_restored),"reload_ration_summary");
        if(!same_ration_summary(&r.ration,&ration_restored)){seterr(&r,"reload_ration_summary_mismatch",ORIGINAI_V20_BAD_SAVE);goto done;}
        if(r.is_ration){
            OriginAIRationEventV20 event_restored={0};
            OriginAIRationSettlementV20 record_restored={0};
            ABI_TRY(originai_v20_ration_event(copy,r.ration_event.id,&event_restored),"reload_ration_event");
            ABI_TRY(originai_v20_ration_settlement(copy,r.ration_site,&record_restored),"reload_ration_settlement");
            if(!same_ration_event(&r.ration_event,&event_restored)||!same_ration_record(&r.ration_record,&record_restored)){
                seterr(&r,"reload_ration_event_mismatch",ORIGINAI_V20_BAD_SAVE);goto done;
            }
        }
        r.ration_reload_equal=true;
        OriginAIShelterSummaryV20 shelter_restored={0};
        ABI_TRY(originai_v20_shelter_summary(copy,&shelter_restored),"reload_shelter_summary");
        if(!same_shelter_summary(&r.shelter,&shelter_restored)){seterr(&r,"reload_shelter_summary_mismatch",ORIGINAI_V20_BAD_SAVE);goto done;}
        if(r.is_shelter){
            OriginAIShelterSiteV20 site_restored={0};
            ABI_TRY(originai_v20_shelter_site(copy,r.shelter_site,&site_restored),"reload_shelter_site");
            if(!same_shelter_record(&r.shelter_record,&site_restored)){seterr(&r,"reload_shelter_site_mismatch",ORIGINAI_V20_BAD_SAVE);goto done;}
        }
        r.shelter_reload_equal=true;
        OriginAIDiffusionSummaryV20 diff_restored={0};
        ABI_TRY(originai_v20_diffusion_summary(copy,&diff_restored),"reload_diffusion_summary");
        if(!same_diffusion_summary(&r.diffusion,&diff_restored)){seterr(&r,"reload_diffusion_summary_mismatch",ORIGINAI_V20_BAD_SAVE);goto done;}
        if(r.is_diffusion){
            OriginAIDiffusionSiteV20 dsite={0};uint32_t before=0,after=0;
            ABI_TRY(originai_v20_diffusion_site(copy,r.diffusion_destination,&dsite),"reload_diffusion_site");
            ABI_TRY(originai_v20_effective_survey_days(copy,r.diffusion_destination,dsite.learned_day,&before),"reload_survey_before");
            ABI_TRY(originai_v20_effective_survey_days(copy,r.diffusion_destination,dsite.effective_day,&after),"reload_survey_after");
            if(!same_diffusion_site(&r.diffusion_record,&dsite)||before!=r.diffusion_days_before||after!=r.diffusion_days_after){
                seterr(&r,"reload_diffusion_site_mismatch",ORIGINAI_V20_BAD_SAVE);goto done;
            }
        }
        r.diffusion_reload_equal=true;
        OriginAIDemandCargoSummaryV20 demand_restored={0};
        ABI_TRY(originai_v20_demand_cargo_summary(copy,&demand_restored),"reload_demand_summary");
        if(!same_demand_summary(&r.demand_cargo,&demand_restored)){seterr(&r,"reload_demand_summary_mismatch",ORIGINAI_V20_BAD_SAVE);goto done;}
        if(r.is_demand){
            OriginAIDemandCargoLinkV20 link={0};OriginAISupplyTaskV20 task={0};OriginAICargoV20 cargo={0};OriginAISettlementV20 dest={0};
            ABI_TRY(originai_v20_demand_cargo_link(copy,r.demand_job,&link),"reload_demand_link");
            ABI_TRY(originai_v20_supply_task(copy,r.demand_task,&task),"reload_demand_task");
            ABI_TRY(originai_v20_cargo(copy,r.demand_job,&cargo),"reload_demand_cargo");
            ABI_TRY(originai_v20_settlement(copy,r.demand_destination,&dest),"reload_demand_destination");
            if(!same_demand_link(&r.demand_link,&link)||task.id!=r.demand_task_after.id||task.progress!=r.demand_task_after.progress||
                cargo.id!=r.demand_delivery.id||cargo.status!=r.demand_delivery.status||cargo.amount!=r.demand_delivery.amount||
                dest.stock[ORIGINAI_V3_WOOD]!=r.demand_wood_after){seterr(&r,"reload_demand_details_mismatch",ORIGINAI_V20_BAD_SAVE);goto done;}
        }
        r.demand_reload_equal=true;
        OriginAIProficiencySummaryV20 prof_restored={0};
        ABI_TRY(originai_v20_proficiency_summary(copy,&prof_restored),"reload_proficiency_summary");
        if(!same_proficiency_summary(&r.proficiency,&prof_restored)){seterr(&r,"reload_proficiency_summary_mismatch",ORIGINAI_V20_BAD_SAVE);goto done;}
        if(r.is_proficiency){
            OriginAIWorkProfileV20 profile={0};
            ABI_TRY(originai_v20_work_profile(copy,1,&profile),"reload_work_profile");
            if(!same_work_profile(&r.proficiency_after,&profile)){seterr(&r,"reload_work_profile_mismatch",ORIGINAI_V20_BAD_SAVE);goto done;}
        }
        r.proficiency_reload_equal=true;
        OriginAISoilSummaryV20 soil_restored={0};
        ABI_TRY(originai_v20_soil_summary(copy,&soil_restored),"reload_soil_summary");
        if(!same_soil_summary(&r.soil_summary,&soil_restored)){seterr(&r,"reload_soil_summary_mismatch",ORIGINAI_V20_BAD_SAVE);goto done;}
        if(r.is_soil){
            OriginAISoilSiteV20 site_restored={0};
            ABI_TRY(originai_v20_soil_site(copy,r.soil_site_id,&site_restored),"reload_soil_site");
            if(!same_soil_site(&r.soil_site,&site_restored)){seterr(&r,"reload_soil_site_mismatch",ORIGINAI_V20_BAD_SAVE);goto done;}
        }
        r.soil_reload_equal=true;
    }
    r.hash_verified=true;r.status=r.pop.completed_day==days?"passed":"game_over";r.stage="finished";
 done:
    if(r.sim_started&&!r.sim_complete){
        r.sim_ns=diff(sim_started,now(CLOCK_MONOTONIC));r.sim_cpu_ns=diff(sim_cpu,now(CLOCK_PROCESS_CPUTIME_ID));
        /* A cancelled/error run still reports the observed partial population,
           but it never claims that the state is a completed benchmark. */
        finish_observations(w,&r);
    }
    if(copy){uint32_t e=originai_v20_close(copy);if(e&&r.hash_verified)seterr(&r,"close_reloaded",e);}
    if(w){uint32_t e=originai_v20_close(w);if(e&&!strcmp(r.status,"passed"))seterr(&r,"close_world",e);}
    free(save);
    if(times&&r.samples){
        qsort(times,(size_t)r.samples,sizeof(*times),cmp_ns);
        r.p50=quantile(times,(size_t)r.samples,50);r.p95=quantile(times,(size_t)r.samples,95);r.p99=quantile(times,(size_t)r.samples,99);
    }
    free(times);
    if(getrusage(RUSAGE_SELF,&usage)==0){r.have_rss_after=true;r.rss_after=usage.ru_maxrss;}
    r.total_ns=diff(total_started,now(CLOCK_MONOTONIC));r.total_cpu_ns=diff(cpu_started,now(CLOCK_PROCESS_CPUTIME_ID));
    return r;
#undef ABI_TRY
}

/* Render optional metrics as JSON null, not a fictitious measured zero. */
static const char *optional_u64(char out[32],bool valid,uint64_t value) {
    if(!valid)return "null";
    snprintf(out,32,"%"PRIu64,value);return out;
}
static const char *optional_long(char out[32],bool valid,long value) {
    if(!valid)return "null";
    snprintf(out,32,"%ld",value);return out;
}
static void render(Result r,char out[REPORT_SIZE]) {
    char vals[30][32], hash[68];
    if(r.have_hash)snprintf(hash,sizeof(hash),"\"%s\"",r.hash);
    else strcpy(hash,"null");
    char population[512],execution[256],disease[160],capacity[256],lifecycle[256],coastal[768],medical[256],aid[768],barter_summary[384],barter_offer[640],ration_summary[384],ration_event[768],shelter_summary[256],shelter_site[768],diffusion_summary[256],diffusion_site[768],demand_summary[384],demand_delivery[768],proficiency_summary[512],proficiency_result[1024],soil_summary[384],soil_result[1280];
    if(r.have_population)snprintf(population,sizeof(population),
        "{\"records\":%u,\"living_entities\":%u,\"living_humans\":%u,\"completed_day\":%u,\"pending_days\":%u,\"game_over\":%s,\"tiers\":[%u,%u,%u,%u,%u]}",
        r.pop.total_records,r.pop.living_entities,r.pop.living_humans,r.pop.completed_day,r.pop.pending_days,r.pop.game_over?"true":"false",
        r.pop.tiers[0],r.pop.tiers[1],r.pop.tiers[2],r.pop.tiers[3],r.pop.tiers[4]);
    else strcpy(population,"null");
    if(r.have_execution)snprintf(execution,sizeof(execution),
        "{\"workers\":%u,\"parallel_supported\":%u,\"route_cache_entries\":%u,\"route_cache_limit\":%u,\"loaded_chunks\":%u,\"chunk_cache_limit\":%u}",
        r.exec.workers,r.exec.parallel_supported,r.exec.route_cache_entries,r.exec.route_cache_limit,r.exec.loaded_chunks,r.exec.chunk_cache_limit);
    else strcpy(execution,"null");
    if(r.have_disease)snprintf(disease,sizeof(disease),"[%u,%u,%u,%u]",r.disease.stages[0],r.disease.stages[1],r.disease.stages[2],r.disease.stages[3]);
    else strcpy(disease,"null");
    if(r.have_capacity)snprintf(capacity,sizeof(capacity),
        "{\"records\":%u,\"living\":%u,\"ready_births\":%u,\"initial_limit\":%u,\"living_limit\":%u,\"lifetime_limit\":%u,\"opted_in\":%s}",
        r.capacity.total_records,r.capacity.living,r.capacity.ready_births,r.capacity.initial_limit,r.capacity.living_limit,
        r.capacity.lifetime_limit,r.capacity.opted_in?"true":"false");
    else strcpy(capacity,"null");
    if(r.have_lifecycle)snprintf(lifecycle,sizeof(lifecycle),
        "{\"occupied\":%u,\"vacant\":%u,\"abandoned\":%u}",
        r.lifecycle.occupied,r.lifecycle.vacant,r.lifecycle.abandoned);
    else strcpy(lifecycle,"null");
    if(r.have_coast_record)snprintf(coastal,sizeof(coastal),
        "{\"site\":%"PRIu64",\"x\":%d,\"y\":%d,\"storm_day\":%u,\"severity\":%u,\"affected_days\":%u,\"initial_food\":70,\"remaining_food\":%u,\"storage_spoiled_total\":%"PRIu64",\"inundation_food_spoiled_total\":%"PRIu64",\"crop_health_lost_total\":%"PRIu64",\"structure_wear_total\":%"PRIu64",\"failed_crops_total\":%u,\"food_conserved\":true}",
        r.coast_site,r.coast_x,r.coast_y,r.coast_day,r.coast_severity,r.coast_record.affected_days,
        r.coast_food_remaining,r.coast_total_spoiled,r.coast_record.food_spoiled_total,
        r.coast_record.crop_health_lost_total,r.coast_record.structure_wear_total,r.coast_record.failed_crops_total);
    else strcpy(coastal,"null");
    if(r.have_medical)snprintf(medical,sizeof(medical),
        "{\"total\":%"PRIu64",\"oldest_event\":%"PRIu64",\"newest_event\":%"PRIu64",\"donors\":%u,\"retained\":%u}",
        r.medical.total,r.medical.oldest_event,r.medical.newest_event,r.medical.donors,r.medical.retained);
    else strcpy(medical,"null");
    if(r.have_aid_event)snprintf(aid,sizeof(aid),
        "{\"id\":%"PRIu64",\"day\":%u,\"donor\":%"PRIu64",\"patient\":%"PRIu64",\"x\":%d,\"y\":%d,\"medicine_owned_before\":%u,\"injury_before\":%u,\"illness_before\":%u,\"donor_total_aid\":%"PRIu64",\"patient_health\":%u,\"patient_injury\":%u,\"patient_illness\":%u,\"medicine_used\":%u,\"injury_recovered\":%u,\"illness_recovered\":%u}",
        r.aid_event.id,r.aid_event.day,r.aid_event.donor,r.aid_event.patient,r.aid_event.x,r.aid_event.y,r.aid_event.donor_before,
        r.aid_event.injury_before,r.aid_event.illness_before,r.aid_donor.donated,r.aid_patient.health,r.aid_patient.injury,
        r.aid_patient.illness,r.aid_patient.medicine_used,r.aid_patient.injury_recovered,r.aid_patient.illness_recovered);
    else strcpy(aid,"null");
    if(r.have_auto_barter)snprintf(barter_summary,sizeof(barter_summary),
        "{\"enabled\":%u,\"proposed\":%u,\"distinct_makers\":%u,\"pending\":%u,\"accepted\":%u,\"closed_without_exchange\":%u,\"history_limit\":%u}",
        r.auto_barter.enabled,r.auto_barter.proposed,r.auto_barter.distinct_makers,r.auto_barter.pending,r.auto_barter.accepted,
        r.auto_barter.closed_without_exchange,r.auto_barter.history_limit);
    else strcpy(barter_summary,"null");
    if(r.have_barter_offer)snprintf(barter_offer,sizeof(barter_offer),
        "{\"offer\":%"PRIu64",\"maker\":%"PRIu64",\"receiver\":%"PRIu64",\"autonomous\":true,\"posted_day\":%u,\"resolved_day\":%u,\"accepted\":true,\"offered_asset\":%u,\"offered_amount\":%u,\"requested_asset\":%u,\"requested_amount\":%u,\"maker_wood\":%u,\"maker_stone\":%u,\"receiver_wood\":%u,\"receiver_stone\":%u,\"resources_conserved\":true}",
        r.barter_offer.id,r.barter_offer.maker,r.barter_offer.receiver,r.barter_offer.posted_day,r.barter_offer.resolved_day,
        r.barter_offer.offered.asset,r.barter_offer.offered.amount,r.barter_offer.requested.asset,r.barter_offer.requested.amount,
        r.maker_wood,r.maker_stone,r.receiver_wood,r.receiver_stone);
    else strcpy(barter_offer,"null");
    if(r.have_ration)snprintf(ration_summary,sizeof(ration_summary),
        "{\"enabled\":%u,\"issued\":[%"PRIu64",%"PRIu64",%"PRIu64"],\"consumed\":[%"PRIu64",%"PRIu64",%"PRIu64"],\"oldest_event\":%"PRIu64",\"newest_event\":%"PRIu64",\"settlements\":%u,\"retained\":%u}",
        r.ration.enabled,r.ration.issued[0],r.ration.issued[1],r.ration.issued[2],r.ration.consumed[0],r.ration.consumed[1],r.ration.consumed[2],
        r.ration.oldest_event,r.ration.newest_event,r.ration.settlements,r.ration.retained);
    else strcpy(ration_summary,"null");
    if(r.have_ration_event)snprintf(ration_event,sizeof(ration_event),
        "{\"id\":%"PRIu64",\"actor\":%"PRIu64",\"settlement\":%"PRIu64",\"day\":%u,\"kind\":%u,\"stock_before\":%u,\"consumed\":true,\"manufactured_units\":2,\"unreserved_before\":%u,\"unreserved_after\":%u,\"sanitation_reserved\":%u,\"sanitation_spent\":%"PRIu64",\"potable_consumed_before\":%"PRIu64",\"potable_consumed_after\":%"PRIu64",\"processed_water_used_total\":%"PRIu64",\"reserve_conserved\":true,\"setup_days\":%u,\"setup_work\":%"PRIu64",\"setup_calls\":%"PRIu64",\"setup_actor_steps\":%"PRIu64"}",
        r.ration_event.id,r.ration_event.actor,r.ration_event.settlement,r.ration_event.day,r.ration_event.kind,r.ration_event.stock_before,
        r.ration_unreserved_before,r.ration_remaining,r.ration_service.reserved,r.ration_service.spent_total,r.ration_potable_before,
        r.ration_potable_after,r.ration_used,r.setup_days,r.setup_work,r.setup_calls,r.setup_actor_steps);
    else strcpy(ration_event,"null");
    if(r.have_shelter)snprintf(shelter_summary,sizeof(shelter_summary),
        "{\"enabled\":%u,\"sites\":%u,\"total_protected_days\":%"PRIu64"}",
        r.shelter.enabled,r.shelter.sites,r.shelter.total_protected_days);
    else strcpy(shelter_summary,"null");
    if(r.have_shelter_record)snprintf(shelter_site,sizeof(shelter_site),
        "{\"site\":%"PRIu64",\"built\":true,\"accepted_invites\":%u,\"spawn_attempts\":%u,\"baseline_people\":4,\"claims\":%u,\"last_day\":%u,\"availability_day\":%u,\"capacity\":%u,\"used_today\":%u,\"remaining\":%u,\"total_protected_days\":%"PRIu64",\"actors\":[%"PRIu64",%"PRIu64",%"PRIu64",%"PRIu64"],\"capacity_at_claim\":[%u,%u,%u,%u],\"unique_claims_within_capacity\":true,\"setup_days\":%u,\"setup_calls\":%"PRIu64",\"setup_work\":%"PRIu64",\"setup_actor_steps\":%"PRIu64",\"observed_days\":3}",
        r.shelter_site,r.shelter_joined,r.shelter_spawn_attempts,r.shelter_record.claims,r.shelter_record.last_day,r.shelter_record.availability_day,
        r.shelter_record.capacity,r.shelter_record.used_today,r.shelter_record.remaining,r.shelter_record.total_protected_days,
        r.shelter_record.actors[0],r.shelter_record.actors[1],r.shelter_record.actors[2],r.shelter_record.actors[3],
        r.shelter_record.capacity_at_claim[0],r.shelter_record.capacity_at_claim[1],r.shelter_record.capacity_at_claim[2],r.shelter_record.capacity_at_claim[3],
        r.setup_days,r.setup_calls,r.setup_work,r.setup_actor_steps);
    else strcpy(shelter_site,"null");
    if(r.have_diffusion)snprintf(diffusion_summary,sizeof(diffusion_summary),
        "{\"enabled\":%u,\"sites\":%u,\"pending\":%u,\"adopted\":%u,\"attempts\":%"PRIu64",\"refusals\":%"PRIu64",\"closed\":%"PRIu64"}",
        r.diffusion.enabled,r.diffusion.sites,r.diffusion.pending,r.diffusion.adopted,r.diffusion.attempts,r.diffusion.refusals,r.diffusion.closed);
    else strcpy(diffusion_summary,"null");
    if(r.have_diffusion_record)snprintf(diffusion_site,sizeof(diffusion_site),
        "{\"destination\":%"PRIu64",\"source\":%"PRIu64",\"research\":%"PRIu64",\"carrier\":%"PRIu64",\"learner\":%"PRIu64",\"source_learned_day\":%u,\"migration_started\":%u,\"arrived_day\":%u,\"demonstrated_day\":%u,\"traversed\":%u,\"learned_day\":%u,\"effective_day\":%u,\"stone_before\":%u,\"fiber_before\":%u,\"stone_after\":%u,\"fiber_after\":%u,\"survey_days_before\":%u,\"survey_days_after\":%u,\"original_local_research\":false,\"material_conserved\":true,\"setup_days\":%u,\"setup_calls\":%"PRIu64",\"setup_work\":%"PRIu64",\"setup_actor_steps\":%"PRIu64"}",
        r.diffusion_destination,r.diffusion_source,r.diffusion_research,r.diffusion_record.carrier,r.diffusion_record.learner,
        r.source_learned_day,r.diffusion_record.migration_started,r.diffusion_record.arrived_day,r.diffusion_record.demonstrated_day,
        r.diffusion_record.traversed,r.diffusion_record.learned_day,r.diffusion_record.effective_day,r.diffusion_stone_before,r.diffusion_fiber_before,
        r.diffusion_stone_after,r.diffusion_fiber_after,r.diffusion_days_before,r.diffusion_days_after,
        r.setup_days,r.setup_calls,r.setup_work,r.setup_actor_steps);
    else strcpy(diffusion_site,"null");
    if(r.have_demand_cargo)snprintf(demand_summary,sizeof(demand_summary),
        "{\"enabled\":%u,\"contacts\":%u,\"offers\":%u,\"pending\":%u,\"delivered\":%u,\"closed_without_delivery\":%u,\"credited\":[%"PRIu64",%"PRIu64",%"PRIu64",%"PRIu64",%"PRIu64",%"PRIu64"]}",
        r.demand_cargo.enabled,r.demand_cargo.contacts,r.demand_cargo.offers,r.demand_cargo.pending,r.demand_cargo.delivered,
        r.demand_cargo.closed_without_delivery,r.demand_cargo.credited[0],r.demand_cargo.credited[1],r.demand_cargo.credited[2],
        r.demand_cargo.credited[3],r.demand_cargo.credited[4],r.demand_cargo.credited[5]);
    else strcpy(demand_summary,"null");
    if(r.have_demand_delivery)snprintf(demand_delivery,sizeof(demand_delivery),
        "{\"source\":%"PRIu64",\"destination\":%"PRIu64",\"observer\":%"PRIu64",\"peer\":%"PRIu64",\"task\":%"PRIu64",\"job\":%"PRIu64",\"observed_day\":%u,\"posted_day\":%u,\"delivered_day\":%u,\"credited_day\":%u,\"resource\":%u,\"amount\":%u,\"credited\":%u,\"task_progress_before\":%u,\"task_progress_after\":%u,\"destination_wood_before\":%u,\"destination_wood_after\":%u,\"delivered\":true,\"matching_task_credit\":true,\"setup_days\":%u,\"setup_calls\":%"PRIu64",\"setup_work\":%"PRIu64",\"setup_actor_steps\":%"PRIu64"}",
        r.demand_source,r.demand_destination,r.demand_observation.observer,r.demand_peer,r.demand_task,r.demand_job,
        r.demand_link.demand.observed_day,r.demand_delivery.posted_day,r.demand_delivery.ended_day,r.demand_link.credited_day,
        r.demand_delivery.resource,r.demand_delivery.amount,r.demand_link.credited,r.demand_task_before.progress,r.demand_task_after.progress,
        r.demand_wood_before,r.demand_wood_after,r.setup_days,r.setup_calls,r.setup_work,r.setup_actor_steps);
    else strcpy(demand_delivery,"null");
    if(r.have_proficiency)snprintf(proficiency_summary,sizeof(proficiency_summary),
        "{\"enabled\":%u,\"profiles\":%u,\"days\":[%"PRIu64",%"PRIu64",%"PRIu64",%"PRIu64",%"PRIu64"],\"work\":[%"PRIu64",%"PRIu64",%"PRIu64",%"PRIu64",%"PRIu64"],\"bonus\":[%"PRIu64",%"PRIu64",%"PRIu64",%"PRIu64",%"PRIu64"]}",
        r.proficiency.enabled,r.proficiency.profiles,r.proficiency.days[0],r.proficiency.days[1],r.proficiency.days[2],r.proficiency.days[3],r.proficiency.days[4],
        r.proficiency.work[0],r.proficiency.work[1],r.proficiency.work[2],r.proficiency.work[3],r.proficiency.work[4],
        r.proficiency.bonus[0],r.proficiency.bonus[1],r.proficiency.bonus[2],r.proficiency.bonus[3],r.proficiency.bonus[4]);
    else strcpy(proficiency_summary,"null");
    if(r.have_proficiency_result)snprintf(proficiency_result,sizeof(proficiency_result),
        "{\"site\":%"PRIu64",\"worker\":1,\"job\":%"PRIu64",\"prior_real_jobs\":%u,\"craft_days_before\":%u,\"craft_work_before\":%u,\"craft_days_after\":%u,\"craft_work_after\":%u,\"last_units\":%u,\"experienced_completed_day\":%u,\"generic_completed_day\":%u,\"tool_uses_before\":%u,\"tool_uses_after\":%u,\"generic_tool_uses_after\":%u,\"wood_processed_delta\":%"PRIu64",\"split_timber_created\":%u,\"same_inputs_cost_and_outputs\":true,\"setup_days\":%u,\"setup_calls\":%"PRIu64",\"setup_work\":%"PRIu64",\"setup_actor_steps\":%"PRIu64",\"generic_control_calls\":%"PRIu64",\"generic_control_work\":%"PRIu64",\"generic_control_actor_steps\":%"PRIu64",\"generic_control_ns\":%"PRIu64"}",
        r.proficiency_site,r.proficiency_job,r.proficiency_jobs,r.proficiency_before.days[0],r.proficiency_before.work[0],
        r.proficiency_after.days[0],r.proficiency_after.work[0],r.proficiency_after.last_units,r.days,r.control_completed_day,
        r.proficiency_goods_before.tool_uses,r.proficiency_goods_after.tool_uses,r.proficiency_control_goods.tool_uses,
        r.proficiency_cost_after.raw_processed[ORIGINAI_V3_WOOD]-r.proficiency_cost_before.raw_processed[ORIGINAI_V3_WOOD],
        r.proficiency_goods_after.amounts[ORIGINAI_V20_SPLIT_TIMBER]-r.proficiency_goods_before.amounts[ORIGINAI_V20_SPLIT_TIMBER],
        r.setup_days,r.setup_calls,r.setup_work,r.setup_actor_steps,r.control_calls,r.control_work,r.control_actor_steps,r.control_ns);
    else strcpy(proficiency_result,"null");
    if(r.have_soil)snprintf(soil_summary,sizeof(soil_summary),
        "{\"enabled\":%u,\"sites\":%u,\"harvests\":%"PRIu64",\"depleted\":%"PRIu64",\"natural_recovered\":%"PRIu64",\"compost_used\":%"PRIu64",\"compost_recovered\":%"PRIu64"}",
        r.soil_summary.enabled,r.soil_summary.sites,r.soil_summary.harvests,r.soil_summary.depleted,r.soil_summary.natural_recovered,r.soil_summary.compost_used,r.soil_summary.compost_recovered);
    else strcpy(soil_summary,"null");
    if(r.have_soil_result)snprintf(soil_result,sizeof(soil_result),
        "{\"site\":%"PRIu64",\"first_yield\":%u,\"control_first_yield\":%u,\"second_yield\":%u,\"control_second_yield\":%u,\"second_fertility\":%u,\"control_second_fertility\":%u,\"second_health\":%u,\"control_second_health\":%u,\"second_planted\":%u,\"control_second_planted\":%u,\"second_harvest_day\":%u,\"control_second_harvest_day\":%u,\"base_fertility\":%u,\"before_amendment\":%u,\"after_amendment\":%u,\"harvests\":%u,\"amendments_before\":%u,\"amendments_after\":%u,\"amender\":%"PRIu64",\"amend_gain\":%u,\"compost_produced\":%u,\"waste_used_before\":%"PRIu64",\"waste_used_after\":%"PRIu64",\"compost_used_before\":%"PRIu64",\"compost_used_after\":%"PRIu64",\"material_conserved\":true,\"setup_days\":%u,\"setup_calls\":%"PRIu64",\"setup_work\":%"PRIu64",\"setup_actor_steps\":%"PRIu64",\"control_calls\":%"PRIu64",\"control_work\":%"PRIu64",\"control_actor_steps\":%"PRIu64",\"control_ns\":%"PRIu64"}",
        r.soil_site_id,r.soil_first.yield,r.soil_control_first.yield,r.soil_second.yield,r.soil_control_second.yield,r.soil_second.fertility,r.soil_control_second.fertility,
        r.soil_second.health,r.soil_control_second.health,r.soil_second.planted,r.soil_control_second.planted,r.soil_second.day,r.soil_control_second.day,
        r.soil_site.base,r.soil_prior_fertility,r.soil_site.current,r.soil_site.harvests,r.soil_prior_amendments,r.soil_site.amendments,
        r.soil_site.last_amender,r.soil_site.last_amend_gain,r.soil_compost_produced,r.soil_waste_used_before,r.soil_waste_used_after,
        r.soil_compost_used_before,r.soil_compost_used_after,r.setup_days,r.setup_calls,r.setup_work,r.setup_actor_steps,
        r.soil_control_calls,r.soil_control_work,r.soil_control_actor_steps,r.soil_control_ns);
    else strcpy(soil_result,"null");
    int n=snprintf(out,REPORT_SIZE,
        "{\"schema\":\"originai.android.benchmark.v1\",\"abi_version\":%u,\"abi\":\"%s\",\"status\":\"%s\",\"stage\":\"%s\",\"api_status\":%u,"
        "\"scenario\":\"%s\",\"population_initial\":%u,\"requested_days\":%u,\"work_budget\":%u,\"workers_requested\":%u,\"seed\":%"PRIu64","
        "\"interest\":%s,"
        "\"initialization_ns\":%s,\"initialization_cpu_ns\":%s,\"simulation_ns\":%s,\"simulation_cpu_ns\":%s,\"simulation_finished\":%s,"
        "\"call_count\":%"PRIu64",\"latency_samples\":%"PRIu64",\"latency_samples_truncated\":%s,\"p50_ns\":%s,\"p95_ns\":%s,\"p99_ns\":%s,\"max_ns\":%s,"
        "\"work_units\":%"PRIu64",\"actor_steps\":%"PRIu64",\"aggregate_work\":%"PRIu64",\"births\":%"PRIu64","
        "\"peak_rss_before_kib\":%s,\"peak_rss_kib\":%s,\"rss_scope\":\"process_lifetime_high_water\",\"cpu_scope\":\"process_all_threads\","
        "\"save_bytes\":%s,\"save_size_query_ns\":%s,\"save_write_ns\":%s,\"save_total_ns\":%s,\"close_before_load_ns\":%s,\"load_ns\":%s,"
        "\"persistence_format\":\"%s\",\"persistence_format_version\":%u,\"raw_payload_kind\":\"%s\",\"raw_payload_bytes\":%s,\"compressed_payload_bytes\":%s,\"dictionary_wire_raw_bytes\":%s,\"canonical_json_raw_bytes\":null,\"settlement_autonomy_requested\":%u,\"settlement_autonomy_enabled\":%s,\"settlement_lifecycle\":%s,\"lifecycle_save_load_equal\":%s,\"inundation_record_count\":%s,\"inundation_save_load_equal\":%s,\"coastal_inundation\":%s,\"medical_aid\":%s,\"medical_aid_save_load_equal\":%s,\"medical_aid_event\":%s,\"auto_barter\":%s,\"auto_barter_save_load_equal\":%s,\"autonomous_barter_offer\":%s,\"ration\":%s,\"ration_save_load_equal\":%s,\"communal_ration_event\":%s,\"finite_shelter\":%s,\"finite_shelter_save_load_equal\":%s,\"finite_shelter_site\":%s,\"survey_diffusion\":%s,\"survey_diffusion_save_load_equal\":%s,\"survey_diffusion_site\":%s,\"demand_cargo\":%s,\"demand_cargo_save_load_equal\":%s,\"observed_demand_delivery\":%s,\"work_proficiency\":%s,\"work_proficiency_save_load_equal\":%s,\"work_proficiency_comparison\":%s,\"soil_care\":%s,\"soil_save_load_equal\":%s,\"soil_comparison\":%s,"
        "\"state_hash\":%s,\"save_load_hash_equal\":%s,\"population\":%s,\"execution\":%s,\"ecology_cells\":%s,\"fictional_disease_stages\":%s,"
        "\"requested_record_limit\":%u,\"record_capacity\":%s,\"cargo_job_records\":%s,\"total_ns\":%"PRIu64",\"total_cpu_ns\":%"PRIu64",\"engine_only_not_rendering\":true}",
        r.version,TEST_ABI,r.status,r.stage,r.api_status,r.is_soil?"synthetic_soil_care":r.is_proficiency?"synthetic_work_proficiency":r.is_demand?"synthetic_observed_demand_cargo":r.is_diffusion?"synthetic_survey_diffusion":r.is_shelter?"synthetic_finite_shelter":r.is_ration?"synthetic_communal_ration":r.is_barter?"synthetic_autonomous_barter":r.is_medical?"synthetic_medical_aid":r.population==5?"canonical_five":r.population==1?"synthetic_coastal_inundation":"synthetic_shared_region",
        r.population,r.days,r.budget,r.workers,r.seed,(r.is_medical||r.is_barter||r.is_ration||r.is_shelter||r.is_diffusion||r.is_demand||r.is_proficiency||r.is_soil)?"null":"{\"detailed\":32,\"local\":64,\"settlement\":320,\"regional\":720}",
        optional_u64(vals[0],r.initialized,r.init_ns),optional_u64(vals[1],r.initialized,r.init_cpu_ns),
        optional_u64(vals[2],r.sim_started,r.sim_ns),optional_u64(vals[3],r.sim_started,r.sim_cpu_ns),r.sim_complete?"true":"false",
        r.calls,r.samples,r.calls>r.samples?"true":"false",
        optional_u64(vals[4],r.samples>0,r.p50),optional_u64(vals[5],r.samples>0,r.p95),optional_u64(vals[6],r.samples>0,r.p99),optional_u64(vals[7],r.calls>0,r.max_ns),
        r.work,r.actor_steps,r.aggregate_work,r.births,
        optional_long(vals[8],r.have_rss_before,r.rss_before),optional_long(vals[9],r.have_rss_after,r.rss_after),
        optional_u64(vals[10],r.save_query_done,r.save_bytes),optional_u64(vals[11],r.save_query_done,r.save_query_ns),optional_u64(vals[12],r.save_write_done,r.save_write_ns),
        optional_u64(vals[13],r.save_query_done&&r.save_write_done,r.save_query_ns+r.save_write_ns),optional_u64(vals[14],r.load_done,r.close_before_load_ns),optional_u64(vals[15],r.load_done,r.load_ns),
        "OAI21D",r.persistence_format,"dictionary_json",
        optional_u64(vals[21],r.payload_metrics,r.raw_payload_bytes),optional_u64(vals[22],r.payload_metrics,r.compressed_payload_bytes),
        optional_u64(vals[23],r.payload_metrics,r.raw_payload_bytes),
        r.settlement_autonomy_requested,optional_u64(vals[24],r.have_settlement_autonomy,r.settlement_autonomy),lifecycle,
        r.lifecycle_reload_equal?"true":r.load_done?"false":"null",
        optional_u64(vals[25],r.have_inundation,r.inundation_count),
        r.inundation_reload_equal?"true":r.load_done?"false":"null",coastal,
        medical,r.medical_reload_equal?"true":r.load_done?"false":"null",aid,
        barter_summary,r.barter_reload_equal?"true":r.load_done?"false":"null",barter_offer,
        ration_summary,r.ration_reload_equal?"true":r.load_done?"false":"null",ration_event,
        shelter_summary,r.shelter_reload_equal?"true":r.load_done?"false":"null",shelter_site,
        diffusion_summary,r.diffusion_reload_equal?"true":r.load_done?"false":"null",diffusion_site,
        demand_summary,r.demand_reload_equal?"true":r.load_done?"false":"null",demand_delivery,
        proficiency_summary,r.proficiency_reload_equal?"true":r.load_done?"false":"null",proficiency_result,
        soil_summary,r.soil_reload_equal?"true":r.load_done?"false":"null",soil_result,
        hash,r.hash_verified?"true":r.load_done?"false":"null",population,execution,optional_u64(vals[16],r.have_ecology,r.ecology_cells),disease,r.requested_record_limit,capacity,optional_u64(vals[17],r.have_cargo_jobs,r.cargo_jobs),r.total_ns,r.total_cpu_ns);
    if(n<0||(size_t)n>=REPORT_SIZE)strcpy(out,"{\"schema\":\"originai.android.benchmark.v1\",\"status\":\"error\",\"stage\":\"report_overflow\"}");
}

#ifdef __ANDROID__
typedef struct { JNIEnv *env; jobject callback; jmethodID cancel,progress; } JObserver;
static bool jcancel(void *ctx) {
    JObserver *j=ctx;
    if((*j->env)->ExceptionCheck(j->env))return true;
    jboolean cancel=(*j->env)->CallBooleanMethod(j->env,j->callback,j->cancel);
    return (*j->env)->ExceptionCheck(j->env)||cancel==JNI_TRUE;
}
static void jprogress(void *ctx,uint32_t completed,uint32_t pending,uint32_t in_progress,uint64_t calls,uint64_t work) {
    JObserver *j=ctx;
    if(!(*j->env)->ExceptionCheck(j->env))
        (*j->env)->CallVoidMethod(j->env,j->callback,j->progress,(jint)completed,(jint)pending,(jint)in_progress,(jlong)calls,(jlong)work);
}
/* No native handle reaches Java; one exclusive world lives within this call. */
JNIEXPORT jstring JNICALL Java_org_originai_benchmark_MainActivity_runNative(
    JNIEnv *env,jclass cls,jint population,jint days,jint budget,jlong seed,jint record_limit,jint settlement_autonomy,jobject callback) {
    (void)cls;
    if(!callback)return NULL;
    jclass k=(*env)->GetObjectClass(env,callback);
    if(!k)return NULL;
    JObserver j={env,callback,(*env)->GetMethodID(env,k,"shouldCancel","()Z"),NULL};
    if(j.cancel)j.progress=(*env)->GetMethodID(env,k,"onProgress","(IIIJJ)V");
    (*env)->DeleteLocalRef(env,k);
    if(!j.cancel||!j.progress||(*env)->ExceptionCheck(env))return NULL;
    Result r=run((uint32_t)population,(uint32_t)days,(uint32_t)budget,(uint64_t)seed,(uint32_t)record_limit,(uint32_t)settlement_autonomy,(Observer){&j,jcancel,jprogress});
    if((*env)->ExceptionCheck(env))return NULL;
    char report[REPORT_SIZE];render(r,report);
    return (*env)->NewStringUTF(env,report);
}
#else
/* The host fixture uses exactly the same core and JSON writer, not a mock. */
int main(int argc,char **argv) {
    if(argc!=4&&argc!=5&&argc!=6){fprintf(stderr,"usage: %s POPULATION DAYS BUDGET [RECORD_LIMIT] [SETTLEMENT_AUTONOMY_0_OR_1]\n",argv[0]);return 2;}
    uint32_t population=(uint32_t)strtoul(argv[1],NULL,10),days=(uint32_t)strtoul(argv[2],NULL,10),budget=(uint32_t)strtoul(argv[3],NULL,10);
    uint32_t record_limit=argc>=5?(uint32_t)strtoul(argv[4],NULL,10):0;
    uint32_t settlement_autonomy=argc==6?(uint32_t)strtoul(argv[5],NULL,10):0;
    Result r=run(population,days,budget,12345,record_limit,settlement_autonomy,(Observer){0});
    char report[REPORT_SIZE];render(r,report);puts(report);
    return strcmp(r.status,"passed")?1:0;
}
#endif
