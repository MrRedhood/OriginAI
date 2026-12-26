/* Standalone Android benchmark. All simulation is through the stable v14 C ABI.
 * The same measurement core can be exercised by a host CLI in CI. */
#define _POSIX_C_SOURCE 200809L
#include "originai_v14.h"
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
#define DICTIONARY_FORMAT 15u

typedef bool (*cancel_fn)(void *);
typedef void (*progress_fn)(void *, uint32_t, uint32_t, uint32_t, uint64_t, uint64_t);
typedef struct { void *ctx; cancel_fn cancelled; progress_fn progress; } Observer;
typedef struct {
    const char *status, *stage;
    uint32_t api_status, version, population, days, budget, save_bytes, requested_record_limit, cargo_jobs, persistence_format, settlement_autonomy_requested, settlement_autonomy, inundation_count, coast_day, coast_severity, coast_food_remaining;
    uint64_t coast_site, coast_total_spoiled;
    int32_t coast_x,coast_y;
    OriginAIInundationV14 coast_record;
    OriginAIMedicalAidSummaryV14 medical;
    OriginAIMedicalAidEventV14 aid_event;
    OriginAIMedicalDonorV14 aid_donor;
    OriginAIMedicalVitalsV14 aid_patient;
    uint64_t aid_site;
    bool have_medical,have_aid_event,medical_reload_equal,is_medical;
    OriginAIAutoBarterSummaryV14 auto_barter;
    OriginAIAutoBarterProvenanceV14 barter_provenance;
    OriginAIAutoBarterMakerV14 barter_maker;
    OriginAIBarterV14 barter_offer;
    uint64_t barter_offer_id;
    uint32_t maker_wood,maker_stone,receiver_wood,receiver_stone;
    bool is_barter,have_auto_barter,have_barter_offer,barter_reload_equal;
    OriginAISettlementLifecycleCountsV14 lifecycle;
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
    OriginAIPopulationV14 pop;
    OriginAIExecutionV14 exec;
    uint32_t ecology_cells;
    OriginAIDiseasePopulationV14 disease;
    OriginAIRecordCapacityV14 capacity;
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
    const char *magic="OAI15D";
    if(format!=DICTIONARY_FORMAT)return false;
    if(n<=56||memcmp(buf,magic,6)||buf[6]!=0||buf[7]!=1)return false;
    *raw=read_u64le(buf+n-48);*compressed=read_u64le(buf+n-40);
    return *raw>0&&*raw<=UINT64_C(536870912)&&*compressed==(uint64_t)n-56;
}
static bool stopped(Observer o) { return o.cancelled && o.cancelled(o.ctx); }
static bool is_population(uint32_t n) {
    return n==1 || n==64 || n==8 || n==5 || n==100 || n==1000 || n==10000 || n==100000;
}
static void seterr(Result *r,const char *stage,uint32_t status) {
    r->status="error";r->stage=stage;r->api_status=status;
}
static void setcancel(Result *r,const char *stage) {
    r->status="cancelled";r->stage=stage;
}
static void finish_observations(OriginAIWorldV14 *w, Result *r) {
    if (!w) return;
    r->have_population = originai_v14_population(w,&r->pop)==ORIGINAI_V14_OK;
    r->have_execution = originai_v14_execution(w,&r->exec)==ORIGINAI_V14_OK;
    r->have_ecology = originai_v14_ecology_cells(w,&r->ecology_cells)==ORIGINAI_V14_OK;
    r->have_disease = originai_v14_disease_population(w,&r->disease)==ORIGINAI_V14_OK;
    r->have_capacity = originai_v14_record_capacity(w,&r->capacity)==ORIGINAI_V14_OK;
    r->have_cargo_jobs = originai_v14_cargo_count(w,&r->cargo_jobs)==ORIGINAI_V14_OK;
    r->have_lifecycle = originai_v14_settlement_lifecycle_counts(w,&r->lifecycle)==ORIGINAI_V14_OK;
    r->have_settlement_autonomy = originai_v14_settlement_autonomy(w,&r->settlement_autonomy)==ORIGINAI_V14_OK;
    r->have_inundation = originai_v14_inundation_record_count(w,&r->inundation_count)==ORIGINAI_V14_OK;
    r->have_medical = originai_v14_medical_aid_summary(w,&r->medical)==ORIGINAI_V14_OK;
    r->have_auto_barter = originai_v14_auto_barter_summary(w,&r->auto_barter)==ORIGINAI_V14_OK;
}

/* Fixed, explicitly synthetic fixture: reproduce a real coastal storm
 * observation via public APIs. Food and waste obey the actual stock ledger;
 * no inundation event or loss is injected. The extra founder is retired. */
static uint32_t prepare_coast(OriginAIWorldV14 *w,Result *r){
    bool found=false;
    uint32_t e=0;
    for(int32_t cx=-12;cx<=12&&!found;cx++)for(int32_t cy=-12;cy<=12&&!found;cy++){
        OriginAIChunkV14 c={0};
        if((e=originai_v14_chunk(w,cx,cy,&c)))return e;
        if(c.terrain!=9)continue;
        for(uint32_t d=1;d<=20;d++){
            uint32_t sev=0;
            if((e=originai_v14_inundation_at(w,cx*32,cy*32,d,&sev)))return e;
            if(sev){
                if(sev>3)return ORIGINAI_V14_INTERNAL;
                r->coast_x=cx*32;r->coast_y=cy*32;r->coast_day=d;r->coast_severity=sev;found=true;break;
            }
        }
    }
    if(!found)return ORIGINAI_V14_NO_ROUTE;
    uint64_t founder=0;
    static const uint8_t name[]="Coastal camp";
    if((e=originai_v14_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,24,r->coast_x,r->coast_y,&founder)))return e;
    if((e=originai_v14_establish(w,founder,name,(uint32_t)sizeof(name)-1,&r->coast_site)))return e;
    if((e=originai_v14_gather(w,founder,ORIGINAI_V3_FOOD,70)))return e;
    if((e=originai_v14_deposit(w,founder,r->coast_site,ORIGINAI_V3_FOOD,70)))return e;
    if((e=originai_v14_leave(w,founder)))return e;
    if((e=originai_v14_retire_synthetic(w,founder)))return e;
    if((e=originai_v14_gather(w,1,ORIGINAI_V3_FOOD,25)))return e;
    if((e=originai_v14_gather(w,1,ORIGINAI_V3_WATER,25)))return e;
    OriginAIInundationV14 before={0};
    if((e=originai_v14_inundation_record(w,r->coast_site,&before)))return e;
    return before.present||before.food_spoiled_total?ORIGINAI_V14_INTERNAL:ORIGINAI_V14_OK;
}
static uint32_t inspect_coast(OriginAIWorldV14 *w,Result *r){
    uint32_t e=0;
    OriginAISettlementV14 s={0};
    OriginAIGoodsV14 g={0};
    if((e=originai_v14_inundation_record(w,r->coast_site,&r->coast_record)))return e;
    if((e=originai_v14_settlement(w,r->coast_site,&s)))return e;
    if((e=originai_v14_goods(w,r->coast_site,&g)))return e;
    r->coast_food_remaining=s.stock[ORIGINAI_V3_FOOD];r->coast_total_spoiled=g.spoiled;
    if(!r->coast_record.present||r->coast_record.affected_days!=1||
        r->coast_record.last_day!=r->coast_day||r->coast_record.last_severity!=r->coast_severity||
        !r->coast_record.food_spoiled_total||(uint64_t)r->coast_food_remaining+g.spoiled!=70||
        g.amounts[ORIGINAI_V14_ORGANIC_WASTE]!=g.spoiled||r->coast_record.food_spoiled_total>g.spoiled)return ORIGINAI_V14_INTERNAL;
    r->have_coast_record=true;
    return ORIGINAI_V14_OK;
}
static bool same_inundation(const OriginAIInundationV14 *a,const OriginAIInundationV14 *b){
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
static uint32_t prepare_medical(OriginAIWorldV14 *w,Result *r){
    bool found=false;int32_t x=0,y=0;uint32_t e=0;
    for(int32_t cx=-6;cx<=6&&!found;cx++)for(int32_t cy=-6;cy<=6&&!found;cy++){
        OriginAIChunkV14 c={0};
        if((e=originai_v14_chunk(w,cx,cy,&c)))return e;
        if(c.terrain==9||c.terrain==7){x=cx*32;y=cy*32;found=true;}
    }
    if(!found)return ORIGINAI_V14_NO_ROUTE;
    static const uint8_t name[]="Aid coast";
    for(unsigned j=0;j<12;j++){
        uint64_t actor=0;
        if((e=originai_v14_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,26,x,y,&actor)))return e;
        if(actor!=65+j)return ORIGINAI_V14_INTERNAL;
        if(j==0){if((e=originai_v14_establish(w,actor,name,(uint32_t)sizeof(name)-1,&r->aid_site)))return e;}
        else{uint32_t accepted=0;(void)originai_v14_invite(w,r->aid_site,actor,&accepted);}
    }
    return ORIGINAI_V14_OK;
}
static void supply_medical(OriginAIWorldV14 *w){
    for(uint64_t actor=2;actor<=76;actor+=2){
        OriginAIEntityV14 a={0};
        if(originai_v14_entity(w,actor,&a)||a.life!=ORIGINAI_V3_ALIVE)continue;
        if(a.inventory[ORIGINAI_V3_FOOD]<4)(void)originai_v14_gather(w,actor,ORIGINAI_V3_FOOD,6);
        if(a.inventory[ORIGINAI_V3_WATER]<4)(void)originai_v14_gather(w,actor,ORIGINAI_V3_WATER,6);
        if(a.inventory[ORIGINAI_V3_MEDICINE]<2)(void)originai_v14_gather(w,actor,ORIGINAI_V3_MEDICINE,4);
    }
}
static uint32_t inspect_medical(OriginAIWorldV14 *w,Result *r){
    uint32_t e;
    if(!r->medical.total||!r->medical.retained)return ORIGINAI_V14_INTERNAL;
    if((e=originai_v14_medical_aid_event(w,r->medical.newest_event,&r->aid_event)))return e;
    if((e=originai_v14_medical_donor(w,r->aid_event.donor,&r->aid_donor)))return e;
    if((e=originai_v14_medical_vitals(w,r->aid_event.patient,&r->aid_patient)))return e;
    if(r->aid_event.day!=r->days||r->aid_event.donor==r->aid_event.patient||r->aid_event.donor_before<2||
       (r->aid_event.injury_before<24&&r->aid_event.illness_before<24)||
       !r->aid_donor.present||!r->aid_donor.donated||r->aid_donor.last_day<r->aid_event.day||
       r->aid_patient.day!=r->aid_event.day||!r->aid_patient.medicine_used)return ORIGINAI_V14_INTERNAL;
    r->have_aid_event=true;
    return ORIGINAI_V14_OK;
}
static bool same_aid_summary(const OriginAIMedicalAidSummaryV14 *a,const OriginAIMedicalAidSummaryV14 *b){
    return a->total==b->total&&a->oldest_event==b->oldest_event&&a->newest_event==b->newest_event&&
        a->donors==b->donors&&a->retained==b->retained;
}
static bool same_aid_event(const OriginAIMedicalAidEventV14 *a,const OriginAIMedicalAidEventV14 *b){
    return a->id==b->id&&a->donor==b->donor&&a->patient==b->patient&&a->day==b->day&&a->x==b->x&&a->y==b->y&&
        a->donor_before==b->donor_before&&a->injury_before==b->injury_before&&a->illness_before==b->illness_before;
}
/* Real autonomous trade fixture, seed1. Goods enter ownership only by
 * public gather. The engine alone makes and accepts its barter proposal. */
static uint32_t prepare_barter(OriginAIWorldV14 *w){
    uint32_t e;
    if((e=originai_v14_gather(w,6,ORIGINAI_V3_WOOD,6)))return e;
    if((e=originai_v14_gather(w,7,ORIGINAI_V3_STONE,6)))return e;
    for(uint64_t a=1;a<=8;a++){
        if((e=originai_v14_gather(w,a,ORIGINAI_V3_FOOD,8)))return e;
        if((e=originai_v14_gather(w,a,ORIGINAI_V3_WATER,8)))return e;
    }
    return originai_v14_set_auto_barter(w,1);
}
static uint32_t find_barter_offer(OriginAIWorldV14 *w,Result *r){
    uint32_t count=0,e;
    if((e=originai_v14_barter_count(w,&count)))return e;
    for(uint64_t id=1;id<=count;id++){
        OriginAIBarterV14 o={0};
        OriginAIAutoBarterProvenanceV14 meta={0};
        if((e=originai_v14_barter(w,id,&o)))return e;
        if((e=originai_v14_auto_barter_provenance(w,id,&meta)))return e;
        if(meta.autonomous&&o.status==ORIGINAI_V14_BARTER_PENDING&&o.maker==6&&o.receiver==7){
            if(o.posted_day!=1||o.offered.kind!=ORIGINAI_V14_BARTER_RAW||o.offered.asset!=ORIGINAI_V3_WOOD||o.offered.amount!=1||
               o.requested.kind!=ORIGINAI_V14_BARTER_RAW||o.requested.asset!=ORIGINAI_V3_STONE||o.requested.amount!=1)return ORIGINAI_V14_INTERNAL;
            r->barter_offer_id=id;
            if((e=originai_v14_auto_barter_maker(w,6,&r->barter_maker)))return e;
            return r->barter_maker.present&&r->barter_maker.last_offer_day==1?ORIGINAI_V14_OK:ORIGINAI_V14_INTERNAL;
        }
    }
    return ORIGINAI_V14_INTERNAL;
}
static uint32_t inspect_barter(OriginAIWorldV14*w,Result*r){
    uint32_t e;
    OriginAIEntityV14 a={0},b={0};
    if(!r->barter_offer_id)return ORIGINAI_V14_INTERNAL;
    if((e=originai_v14_barter(w,r->barter_offer_id,&r->barter_offer)))return e;
    if((e=originai_v14_auto_barter_provenance(w,r->barter_offer_id,&r->barter_provenance)))return e;
    if((e=originai_v14_entity(w,6,&a)))return e;
    if((e=originai_v14_entity(w,7,&b)))return e;
    r->maker_wood=a.inventory[ORIGINAI_V3_WOOD];r->maker_stone=a.inventory[ORIGINAI_V3_STONE];
    r->receiver_wood=b.inventory[ORIGINAI_V3_WOOD];r->receiver_stone=b.inventory[ORIGINAI_V3_STONE];
    if(!r->auto_barter.enabled||r->auto_barter.accepted!=1||!r->barter_provenance.autonomous||
       r->barter_offer.status!=ORIGINAI_V14_BARTER_ACCEPTED||!r->barter_offer.resolved||r->barter_offer.resolved_day!=2||
       r->maker_wood!=5||r->maker_stone!=1||r->receiver_wood!=1||r->receiver_stone!=5)return ORIGINAI_V14_INTERNAL;
    r->have_barter_offer=true;return ORIGINAI_V14_OK;
}
static bool same_barter_summary(const OriginAIAutoBarterSummaryV14*a,const OriginAIAutoBarterSummaryV14*b){
    return a->enabled==b->enabled&&a->proposed==b->proposed&&a->distinct_makers==b->distinct_makers&&a->pending==b->pending&&
        a->accepted==b->accepted&&a->closed_without_exchange==b->closed_without_exchange&&a->history_limit==b->history_limit;
}
static bool same_barter_offer(const OriginAIBarterV14*a,const OriginAIBarterV14*b){
    return a->id==b->id&&a->maker==b->maker&&a->receiver==b->receiver&&a->offered.kind==b->offered.kind&&
        a->offered.asset==b->offered.asset&&a->offered.amount==b->offered.amount&&a->requested.kind==b->requested.kind&&
        a->requested.asset==b->requested.asset&&a->requested.amount==b->requested.amount&&a->posted_day==b->posted_day&&
        a->expires_day==b->expires_day&&a->resolved==b->resolved&&a->resolved_day==b->resolved_day&&a->status==b->status;
}
/* No retained world pointers, global benchmark state or fabricated metrics. */
static Result run(uint32_t count,uint32_t days,uint32_t budget,uint64_t seed,uint32_t record_limit,uint32_t settlement_autonomy,Observer o) {
    Result r={0};r.status="error";r.stage="parameters";
    if(count==1)seed=7;
    if(count==64){seed=1;r.is_medical=true;}
    if(count==8){seed=1;r.is_barter=true;}
    r.population=r.is_medical?76:count;r.days=days;r.budget=budget;r.seed=seed;r.requested_record_limit=record_limit;
    r.version=originai_v14_version();
    r.persistence_format=DICTIONARY_FORMAT;
    r.settlement_autonomy_requested=settlement_autonomy;
    r.workers=1;
    OriginAIWorldV14 *w=NULL,*copy=NULL;
    uint8_t *save=NULL, h[64], restored[64];
    uint64_t *times=NULL;
    OriginAIProgressV14 p={0};
    struct rusage usage;
    const uint64_t total_started=now(CLOCK_MONOTONIC), cpu_started=now(CLOCK_PROCESS_CPUTIME_ID);
    uint64_t sim_started=0,sim_cpu=0,t=0,c=0,report_time=0;
    uint32_t queued=days;
    if (getrusage(RUSAGE_SELF,&usage)==0) {
        r.have_rss_before=true;r.rss_before=usage.ru_maxrss;
    }
    if (!is_population(count)||days<1||days>365||budget<256||budget>65536||r.version!=14||settlement_autonomy>1||
        ((count==1||r.is_medical||r.is_barter)&&(record_limit||settlement_autonomy))||
        (record_limit&&(count==5||record_limit<=100000||record_limit>ORIGINAI_V14_MAX_SYNTHETIC_RECORDS))) {
        seterr(&r,"parameters",0);goto done;
    }
    times=calloc(MAX_SAMPLES,sizeof(*times));
    if (!times) {seterr(&r,"latency_allocation",0);goto done;}
    if (stopped(o)) {setcancel(&r,"before_create");goto done;}
#define ABI_TRY(expr,stage_name) do { \
    uint32_t code=(expr);if(code!=ORIGINAI_V14_OK){seterr(&r,stage_name,code);goto done;} \
} while(0)
    t=now(CLOCK_MONOTONIC);c=now(CLOCK_PROCESS_CPUTIME_ID);
    if(record_limit){
        ABI_TRY(originai_v14_create_reserved(seed,count,record_limit,&w),"create_reserved");
    }else{
        ABI_TRY(originai_v14_create(seed,count==5?ORIGINAI_V14_CANONICAL:ORIGINAI_V14_SYNTHETIC_REGION,count,&w),"create");
    }
    ABI_TRY(originai_v14_set_workers(w,1),"set_workers");
    ABI_TRY(originai_v14_set_settlement_autonomy(w,settlement_autonomy),"settlement_autonomy");
    if(!r.is_medical&&!r.is_barter){ABI_TRY(originai_v14_interest(w,1,0,0,32,64,320,720),"configure_interest");}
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
    r.init_ns=diff(t,now(CLOCK_MONOTONIC));
    r.init_cpu_ns=diff(c,now(CLOCK_PROCESS_CPUTIME_ID));r.initialized=true;
    sim_started=now(CLOCK_MONOTONIC);sim_cpu=now(CLOCK_PROCESS_CPUTIME_ID);r.sim_started=true;
    if(o.progress) o.progress(o.ctx,0,days,0,0,0);
    for(;;) {
        if(stopped(o)){setcancel(&r,"simulation");goto done;}
        if(r.calls>=MAX_CALLS){seterr(&r,"step_limit",0);goto done;}
        if(r.is_medical&&queued)supply_medical(w);
        t=now(CLOCK_MONOTONIC);
        uint32_t code=originai_v14_advance(w,queued,budget,&p);
        uint64_t elapsed=diff(t,now(CLOCK_MONOTONIC));
        r.calls++;
        if(r.samples<MAX_SAMPLES)times[r.samples++]=elapsed;
        if(elapsed>r.max_ns)r.max_ns=elapsed;
        if(code!=ORIGINAI_V14_OK){seterr(&r,"advance",code);goto done;}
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
                ABI_TRY(originai_v14_medical_aid_summary(w,&r.medical),"medical_day_summary");
                if(r.medical.total){
                    r.days=days=p.core.completed_day;
                    break;
                }
                OriginAIPopulationV14 current_population={0};
                ABI_TRY(originai_v14_population(w,&current_population),"medical_day_population");
                if(p.core.completed_day>=days||current_population.game_over){seterr(&r,"medical_event_not_observed",ORIGINAI_V14_INTERNAL);goto done;}
                queued=1; /* supply once, only before the next logical day */
            }else if(r.is_barter&&p.core.completed_day==1){
                ABI_TRY(find_barter_offer(w,&r),"autonomous_barter_pending");
                queued=1;
            }else break;
        }
    }
    r.sim_complete=true;
    r.sim_ns=diff(sim_started,now(CLOCK_MONOTONIC));r.sim_cpu_ns=diff(sim_cpu,now(CLOCK_PROCESS_CPUTIME_ID));
    finish_observations(w,&r);
    if(!r.have_population||!r.have_execution||!r.have_ecology||!r.have_disease||!r.have_capacity||!r.have_cargo_jobs||!r.have_lifecycle||!r.have_settlement_autonomy||!r.have_inundation||!r.have_medical||!r.have_auto_barter){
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
    if(r.is_barter){ABI_TRY(inspect_barter(w,&r),"autonomous_barter_exchange");}
    if(r.is_medical){ABI_TRY(inspect_medical(w,&r),"medical_aid_observation");}
    if(count==1){
        ABI_TRY(inspect_coast(w,&r),"coastal_inundation_conservation");
        if(r.inundation_count!=1){seterr(&r,"coastal_inundation_count",ORIGINAI_V14_INTERNAL);goto done;}
    }
    if(stopped(o)){setcancel(&r,"before_hash");goto done;}
    ABI_TRY(originai_v14_hash(w,h),"state_hash");
    if(!valid_hash(h)){seterr(&r,"invalid_hash",0);goto done;}
    memcpy(r.hash,h,64);r.hash[64]='\0';r.have_hash=true;
    if(stopped(o)){setcancel(&r,"before_save");goto done;}
    t=now(CLOCK_MONOTONIC);
    ABI_TRY(originai_v14_save(w,ORIGINAI_V14_COMPACT,NULL,0,&r.save_bytes),"save_size");
    r.save_query_ns=diff(t,now(CLOCK_MONOTONIC));r.save_query_done=true;
    if(!r.save_bytes||r.save_bytes>MAX_SAVE){seterr(&r,"save_capacity",0);goto done;}
    if(stopped(o)){setcancel(&r,"before_save_write");goto done;}
    save=malloc(r.save_bytes);
    if(!save){seterr(&r,"save_allocation",0);goto done;}
    t=now(CLOCK_MONOTONIC);
    uint32_t expected_size=r.save_bytes;
    ABI_TRY(originai_v14_save(w,ORIGINAI_V14_COMPACT,save,expected_size,&r.save_bytes),"save_write");
    if(r.save_bytes!=expected_size||
       !payload_metrics(save,r.save_bytes,DICTIONARY_FORMAT,&r.raw_payload_bytes,&r.compressed_payload_bytes)){
        seterr(&r,"invalid_save_metrics",ORIGINAI_V14_BAD_SAVE);goto done;
    }
    r.payload_metrics=true;
    r.save_write_ns=diff(t,now(CLOCK_MONOTONIC));r.save_write_done=true;
    if(stopped(o)){setcancel(&r,"before_load");goto done;}
    /* Drop the original world before load to avoid unnecessarily doubling live
       simulation memory on a constrained device. Keep only its checked hash. */
    t=now(CLOCK_MONOTONIC);
    {
        uint32_t code=originai_v14_close(w);
        w=NULL; /* exclusive handle may never be closed twice */
        if(code!=ORIGINAI_V14_OK){seterr(&r,"close_before_load",code);goto done;}
    }
    r.close_before_load_ns=diff(t,now(CLOCK_MONOTONIC));
    t=now(CLOCK_MONOTONIC);
    ABI_TRY(originai_v14_load(save,r.save_bytes,&copy),"load");
    r.load_ns=diff(t,now(CLOCK_MONOTONIC));r.load_done=true;
    if(stopped(o)){setcancel(&r,"before_reload_hash");goto done;}
    ABI_TRY(originai_v14_hash(copy,restored),"reload_hash");
    if(!valid_hash(restored)||memcmp(h,restored,64)!=0){seterr(&r,"save_load_hash_mismatch",0);goto done;}
    {
        OriginAISettlementLifecycleCountsV14 reloaded={0};
        uint32_t enabled=0;
        ABI_TRY(originai_v14_settlement_lifecycle_counts(copy,&reloaded),"reload_lifecycle");
        ABI_TRY(originai_v14_settlement_autonomy(copy,&enabled),"reload_autonomy");
        if(reloaded.occupied!=r.lifecycle.occupied||reloaded.vacant!=r.lifecycle.vacant||
           reloaded.abandoned!=r.lifecycle.abandoned||enabled!=r.settlement_autonomy){
            seterr(&r,"reload_lifecycle_mismatch",ORIGINAI_V14_BAD_SAVE);goto done;
        }
        r.lifecycle_reload_equal=true;
        uint32_t n=0;
        ABI_TRY(originai_v14_inundation_record_count(copy,&n),"reload_inundation_count");
        if(n!=r.inundation_count){seterr(&r,"reload_inundation_count_mismatch",ORIGINAI_V14_BAD_SAVE);goto done;}
        if(count==1){
            OriginAIInundationV14 actual={0};
            ABI_TRY(originai_v14_inundation_record(copy,r.coast_site,&actual),"reload_coastal_record");
            if(!same_inundation(&r.coast_record,&actual)){seterr(&r,"reload_coastal_record_mismatch",ORIGINAI_V14_BAD_SAVE);goto done;}
        }
        r.inundation_reload_equal=true;
        OriginAIMedicalAidSummaryV14 medical_restored={0};
        ABI_TRY(originai_v14_medical_aid_summary(copy,&medical_restored),"reload_medical_summary");
        if(!same_aid_summary(&r.medical,&medical_restored)){seterr(&r,"reload_medical_summary_mismatch",ORIGINAI_V14_BAD_SAVE);goto done;}
        if(r.is_medical){
            OriginAIMedicalAidEventV14 event_restored={0};
            OriginAIMedicalDonorV14 donor_restored={0};
            OriginAIMedicalVitalsV14 patient_restored={0};
            ABI_TRY(originai_v14_medical_aid_event(copy,r.aid_event.id,&event_restored),"reload_medical_event");
            ABI_TRY(originai_v14_medical_donor(copy,r.aid_event.donor,&donor_restored),"reload_medical_donor");
            ABI_TRY(originai_v14_medical_vitals(copy,r.aid_event.patient,&patient_restored),"reload_medical_patient");
            if(!same_aid_event(&r.aid_event,&event_restored)||
               donor_restored.actor!=r.aid_donor.actor||donor_restored.donated!=r.aid_donor.donated||donor_restored.present!=r.aid_donor.present||donor_restored.last_day!=r.aid_donor.last_day||
               patient_restored.actor!=r.aid_patient.actor||patient_restored.day!=r.aid_patient.day||patient_restored.health!=r.aid_patient.health||
               patient_restored.injury!=r.aid_patient.injury||patient_restored.illness!=r.aid_patient.illness||
               patient_restored.injury_recovered!=r.aid_patient.injury_recovered||patient_restored.illness_recovered!=r.aid_patient.illness_recovered||
               patient_restored.medicine_used!=r.aid_patient.medicine_used){
                seterr(&r,"reload_medical_event_mismatch",ORIGINAI_V14_BAD_SAVE);goto done;
            }
        }
        r.medical_reload_equal=true;
        OriginAIAutoBarterSummaryV14 barter_restored={0};
        ABI_TRY(originai_v14_auto_barter_summary(copy,&barter_restored),"reload_barter_summary");
        if(!same_barter_summary(&r.auto_barter,&barter_restored)){seterr(&r,"reload_barter_summary_mismatch",ORIGINAI_V14_BAD_SAVE);goto done;}
        if(r.is_barter){
            OriginAIBarterV14 offer_restored={0};
            OriginAIAutoBarterProvenanceV14 meta_restored={0};
            OriginAIAutoBarterMakerV14 maker_restored={0};
            ABI_TRY(originai_v14_barter(copy,r.barter_offer_id,&offer_restored),"reload_barter_offer");
            ABI_TRY(originai_v14_auto_barter_provenance(copy,r.barter_offer_id,&meta_restored),"reload_barter_provenance");
            ABI_TRY(originai_v14_auto_barter_maker(copy,6,&maker_restored),"reload_barter_maker");
            if(!same_barter_offer(&r.barter_offer,&offer_restored)||meta_restored.offer!=r.barter_provenance.offer||
               meta_restored.autonomous!=r.barter_provenance.autonomous||meta_restored.posted_day!=r.barter_provenance.posted_day||
               meta_restored.x!=r.barter_provenance.x||meta_restored.y!=r.barter_provenance.y||
               maker_restored.maker!=r.barter_maker.maker||maker_restored.present!=r.barter_maker.present||
               maker_restored.last_offer_day!=r.barter_maker.last_offer_day){seterr(&r,"reload_barter_offer_mismatch",ORIGINAI_V14_BAD_SAVE);goto done;}
        }
        r.barter_reload_equal=true;
    }
    r.hash_verified=true;r.status=r.pop.completed_day==days?"passed":"game_over";r.stage="finished";
 done:
    if(r.sim_started&&!r.sim_complete){
        r.sim_ns=diff(sim_started,now(CLOCK_MONOTONIC));r.sim_cpu_ns=diff(sim_cpu,now(CLOCK_PROCESS_CPUTIME_ID));
        /* A cancelled/error run still reports the observed partial population,
           but it never claims that the state is a completed benchmark. */
        finish_observations(w,&r);
    }
    if(copy){uint32_t e=originai_v14_close(copy);if(e&&r.hash_verified)seterr(&r,"close_reloaded",e);}
    if(w){uint32_t e=originai_v14_close(w);if(e&&!strcmp(r.status,"passed"))seterr(&r,"close_world",e);}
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
    char population[512],execution[256],disease[160],capacity[256],lifecycle[256],coastal[768],medical[256],aid[768],barter_summary[384],barter_offer[640];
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
    int n=snprintf(out,REPORT_SIZE,
        "{\"schema\":\"originai.android.benchmark.v1\",\"abi_version\":%u,\"abi\":\"%s\",\"status\":\"%s\",\"stage\":\"%s\",\"api_status\":%u,"
        "\"scenario\":\"%s\",\"population_initial\":%u,\"requested_days\":%u,\"work_budget\":%u,\"workers_requested\":%u,\"seed\":%"PRIu64","
        "\"interest\":%s,"
        "\"initialization_ns\":%s,\"initialization_cpu_ns\":%s,\"simulation_ns\":%s,\"simulation_cpu_ns\":%s,\"simulation_finished\":%s,"
        "\"call_count\":%"PRIu64",\"latency_samples\":%"PRIu64",\"latency_samples_truncated\":%s,\"p50_ns\":%s,\"p95_ns\":%s,\"p99_ns\":%s,\"max_ns\":%s,"
        "\"work_units\":%"PRIu64",\"actor_steps\":%"PRIu64",\"aggregate_work\":%"PRIu64",\"births\":%"PRIu64","
        "\"peak_rss_before_kib\":%s,\"peak_rss_kib\":%s,\"rss_scope\":\"process_lifetime_high_water\",\"cpu_scope\":\"process_all_threads\","
        "\"save_bytes\":%s,\"save_size_query_ns\":%s,\"save_write_ns\":%s,\"save_total_ns\":%s,\"close_before_load_ns\":%s,\"load_ns\":%s,"
        "\"persistence_format\":\"%s\",\"persistence_format_version\":%u,\"raw_payload_kind\":\"%s\",\"raw_payload_bytes\":%s,\"compressed_payload_bytes\":%s,\"dictionary_wire_raw_bytes\":%s,\"canonical_json_raw_bytes\":null,\"settlement_autonomy_requested\":%u,\"settlement_autonomy_enabled\":%s,\"settlement_lifecycle\":%s,\"lifecycle_save_load_equal\":%s,\"inundation_record_count\":%s,\"inundation_save_load_equal\":%s,\"coastal_inundation\":%s,\"medical_aid\":%s,\"medical_aid_save_load_equal\":%s,\"medical_aid_event\":%s,\"auto_barter\":%s,\"auto_barter_save_load_equal\":%s,\"autonomous_barter_offer\":%s,"
        "\"state_hash\":%s,\"save_load_hash_equal\":%s,\"population\":%s,\"execution\":%s,\"ecology_cells\":%s,\"fictional_disease_stages\":%s,"
        "\"requested_record_limit\":%u,\"record_capacity\":%s,\"cargo_job_records\":%s,\"total_ns\":%"PRIu64",\"total_cpu_ns\":%"PRIu64",\"engine_only_not_rendering\":true}",
        r.version,TEST_ABI,r.status,r.stage,r.api_status,r.is_barter?"synthetic_autonomous_barter":r.is_medical?"synthetic_medical_aid":r.population==5?"canonical_five":r.population==1?"synthetic_coastal_inundation":"synthetic_shared_region",
        r.population,r.days,r.budget,r.workers,r.seed,(r.is_medical||r.is_barter)?"null":"{\"detailed\":32,\"local\":64,\"settlement\":320,\"regional\":720}",
        optional_u64(vals[0],r.initialized,r.init_ns),optional_u64(vals[1],r.initialized,r.init_cpu_ns),
        optional_u64(vals[2],r.sim_started,r.sim_ns),optional_u64(vals[3],r.sim_started,r.sim_cpu_ns),r.sim_complete?"true":"false",
        r.calls,r.samples,r.calls>r.samples?"true":"false",
        optional_u64(vals[4],r.samples>0,r.p50),optional_u64(vals[5],r.samples>0,r.p95),optional_u64(vals[6],r.samples>0,r.p99),optional_u64(vals[7],r.calls>0,r.max_ns),
        r.work,r.actor_steps,r.aggregate_work,r.births,
        optional_long(vals[8],r.have_rss_before,r.rss_before),optional_long(vals[9],r.have_rss_after,r.rss_after),
        optional_u64(vals[10],r.save_query_done,r.save_bytes),optional_u64(vals[11],r.save_query_done,r.save_query_ns),optional_u64(vals[12],r.save_write_done,r.save_write_ns),
        optional_u64(vals[13],r.save_query_done&&r.save_write_done,r.save_query_ns+r.save_write_ns),optional_u64(vals[14],r.load_done,r.close_before_load_ns),optional_u64(vals[15],r.load_done,r.load_ns),
        "OAI15D",r.persistence_format,"dictionary_json",
        optional_u64(vals[21],r.payload_metrics,r.raw_payload_bytes),optional_u64(vals[22],r.payload_metrics,r.compressed_payload_bytes),
        optional_u64(vals[23],r.payload_metrics,r.raw_payload_bytes),
        r.settlement_autonomy_requested,optional_u64(vals[24],r.have_settlement_autonomy,r.settlement_autonomy),lifecycle,
        r.lifecycle_reload_equal?"true":r.load_done?"false":"null",
        optional_u64(vals[25],r.have_inundation,r.inundation_count),
        r.inundation_reload_equal?"true":r.load_done?"false":"null",coastal,
        medical,r.medical_reload_equal?"true":r.load_done?"false":"null",aid,
        barter_summary,r.barter_reload_equal?"true":r.load_done?"false":"null",barter_offer,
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
