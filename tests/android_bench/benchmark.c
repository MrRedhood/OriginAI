/* Standalone Android benchmark. All simulation is through the stable v10 C ABI.
 * The same measurement core can be exercised by a host CLI in CI. */
#define _POSIX_C_SOURCE 200809L
#include "originai_v10.h"
#include "originai_dictionary_v11.h"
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
#define LEGACY_FORMAT 10u
#define DICTIONARY_FORMAT ORIGINAI_DICTIONARY_FORMAT_V11

typedef bool (*cancel_fn)(void *);
typedef void (*progress_fn)(void *, uint32_t, uint32_t, uint32_t, uint64_t, uint64_t);
typedef struct { void *ctx; cancel_fn cancelled; progress_fn progress; } Observer;
typedef struct {
    const char *status, *stage;
    uint32_t api_status, version, population, days, budget, save_bytes, requested_record_limit, cargo_jobs, persistence_format;
    OriginAIDictionaryPreflightV11 preflight;
    uint64_t raw_payload_bytes, compressed_payload_bytes;
    bool preflight_done, payload_metrics;
    unsigned workers;
    uint64_t seed, init_ns, init_cpu_ns, sim_ns, sim_cpu_ns, save_query_ns,
        save_write_ns, load_ns, close_before_load_ns, work, actor_steps,
        aggregate_work, births, calls, samples, p50, p95, p99, max_ns,
        total_ns, total_cpu_ns;
    long rss_before, rss_after;
    bool initialized, sim_started, sim_complete, save_query_done, save_write_done,
        load_done, hash_verified, have_hash, have_population, have_execution,
        have_ecology, have_disease, have_rss_before, have_rss_after, have_capacity, have_cargo_jobs;
    OriginAIPopulationV10 pop;
    OriginAIExecutionV10 exec;
    uint32_t ecology_cells;
    OriginAIDiseasePopulationV10 disease;
    OriginAIRecordCapacityV10 capacity;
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
    const char *magic=format==DICTIONARY_FORMAT?"OAI11D":"OAI10Z";
    if(n<=56||memcmp(buf,magic,6)||buf[6]!=0||buf[7]!=1)return false;
    *raw=read_u64le(buf+n-48);*compressed=read_u64le(buf+n-40);
    return *raw>0&&*raw<=UINT64_C(536870912)&&*compressed==(uint64_t)n-56;
}
static bool stopped(Observer o) { return o.cancelled && o.cancelled(o.ctx); }
static bool is_population(uint32_t n) {
    return n==5 || n==100 || n==1000 || n==10000 || n==100000;
}
static void seterr(Result *r,const char *stage,uint32_t status) {
    r->status="error";r->stage=stage;r->api_status=status;
}
static void setcancel(Result *r,const char *stage) {
    r->status="cancelled";r->stage=stage;
}
static void finish_observations(OriginAIWorldV10 *w, Result *r) {
    if (!w) return;
    r->have_population = originai_v10_population(w,&r->pop)==ORIGINAI_V10_OK;
    r->have_execution = originai_v10_execution(w,&r->exec)==ORIGINAI_V10_OK;
    r->have_ecology = originai_v10_ecology_cells(w,&r->ecology_cells)==ORIGINAI_V10_OK;
    r->have_disease = originai_v10_disease_population(w,&r->disease)==ORIGINAI_V10_OK;
    r->have_capacity = originai_v10_record_capacity(w,&r->capacity)==ORIGINAI_V10_OK;
    r->have_cargo_jobs = originai_v10_cargo_count(w,&r->cargo_jobs)==ORIGINAI_V10_OK;
}

/* No retained world pointers, global benchmark state or fabricated metrics. */
static Result run(uint32_t count,uint32_t days,uint32_t budget,uint64_t seed,uint32_t record_limit,uint32_t persistence_format,Observer o) {
    Result r={0};r.status="error";r.stage="parameters";
    r.population=count;r.days=days;r.budget=budget;r.seed=seed;r.requested_record_limit=record_limit;
    r.version=originai_v10_version();
    r.persistence_format=persistence_format;
    r.workers=1;
    OriginAIWorldV10 *w=NULL,*copy=NULL;
    uint8_t *save=NULL, h[64], restored[64];
    uint64_t *times=NULL;
    OriginAIProgressV10 p={0};
    struct rusage usage;
    const uint64_t total_started=now(CLOCK_MONOTONIC), cpu_started=now(CLOCK_PROCESS_CPUTIME_ID);
    uint64_t sim_started=0,sim_cpu=0,t=0,c=0,report_time=0;
    uint32_t queued=days;
    if (getrusage(RUSAGE_SELF,&usage)==0) {
        r.have_rss_before=true;r.rss_before=usage.ru_maxrss;
    }
    if (!is_population(count)||days<1||days>365||budget<256||budget>65536||r.version!=10||originai_v10_dictionary_format_v11()!=DICTIONARY_FORMAT||
        (persistence_format!=LEGACY_FORMAT&&persistence_format!=DICTIONARY_FORMAT)||
        (record_limit&&(count==5||record_limit<=100000||record_limit>ORIGINAI_V10_MAX_SYNTHETIC_RECORDS))) {
        seterr(&r,"parameters",0);goto done;
    }
    times=calloc(MAX_SAMPLES,sizeof(*times));
    if (!times) {seterr(&r,"latency_allocation",0);goto done;}
    if (stopped(o)) {setcancel(&r,"before_create");goto done;}
#define ABI_TRY(expr,stage_name) do { \
    uint32_t code=(expr);if(code!=ORIGINAI_V10_OK){seterr(&r,stage_name,code);goto done;} \
} while(0)
    t=now(CLOCK_MONOTONIC);c=now(CLOCK_PROCESS_CPUTIME_ID);
    if(record_limit){
        ABI_TRY(originai_v10_create_reserved(seed,count,record_limit,&w),"create_reserved");
    }else{
        ABI_TRY(originai_v10_create(seed,count==5?ORIGINAI_V10_CANONICAL:ORIGINAI_V10_SYNTHETIC_REGION,count,&w),"create");
    }
    ABI_TRY(originai_v10_set_workers(w,1),"set_workers");
    ABI_TRY(originai_v10_interest(w,1,0,0,32,64,320,720),"configure_interest");
    r.init_ns=diff(t,now(CLOCK_MONOTONIC));
    r.init_cpu_ns=diff(c,now(CLOCK_PROCESS_CPUTIME_ID));r.initialized=true;
    sim_started=now(CLOCK_MONOTONIC);sim_cpu=now(CLOCK_PROCESS_CPUTIME_ID);r.sim_started=true;
    if(o.progress) o.progress(o.ctx,0,days,0,0,0);
    for(;;) {
        if(stopped(o)){setcancel(&r,"simulation");goto done;}
        if(r.calls>=MAX_CALLS){seterr(&r,"step_limit",0);goto done;}
        t=now(CLOCK_MONOTONIC);
        uint32_t code=originai_v10_advance(w,queued,budget,&p);
        uint64_t elapsed=diff(t,now(CLOCK_MONOTONIC));
        r.calls++;
        if(r.samples<MAX_SAMPLES)times[r.samples++]=elapsed;
        if(elapsed>r.max_ns)r.max_ns=elapsed;
        if(code!=ORIGINAI_V10_OK){seterr(&r,"advance",code);goto done;}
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
        if(!p.core.pending_days)break;
    }
    r.sim_complete=true;
    r.sim_ns=diff(sim_started,now(CLOCK_MONOTONIC));r.sim_cpu_ns=diff(sim_cpu,now(CLOCK_PROCESS_CPUTIME_ID));
    finish_observations(w,&r);
    if(!r.have_population||!r.have_execution||!r.have_ecology||!r.have_disease||!r.have_capacity||!r.have_cargo_jobs){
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
           r.capacity.lifetime_limit!=(record_limit?record_limit:100000)||r.capacity.opted_in!=(record_limit!=0)){
            seterr(&r,"population_reconciliation",0);goto done;
        }
    }
    if(stopped(o)){setcancel(&r,"before_hash");goto done;}
    ABI_TRY(originai_v10_hash(w,h),"state_hash");
    if(!valid_hash(h)){seterr(&r,"invalid_hash",0);goto done;}
    memcpy(r.hash,h,64);r.hash[64]='\0';r.have_hash=true;
    if(stopped(o)){setcancel(&r,"before_save");goto done;}
    t=now(CLOCK_MONOTONIC);
    if(persistence_format==DICTIONARY_FORMAT){
        /* Preflight streams the real encoded payload and provides exact counts
         * without constructing expanded canonical JSON or allocating a save. */
        ABI_TRY(originai_v10_dictionary_preflight_v11(w,&r.preflight),"dictionary_preflight");
        r.preflight_done=true;
        r.save_query_ns=diff(t,now(CLOCK_MONOTONIC));
        if(r.preflight.result!=0){seterr(&r,"dictionary_preflight_limit",r.preflight.result==4?ORIGINAI_V10_BAD_SAVE:ORIGINAI_V10_CAPACITY);goto done;}
        if(r.preflight.container_bytes>MAX_SAVE||r.preflight.container_bytes>UINT32_MAX){
            seterr(&r,"save_capacity",ORIGINAI_V10_CAPACITY);goto done;
        }
        r.save_bytes=(uint32_t)r.preflight.container_bytes;
    }else{
        ABI_TRY(originai_v10_save(w,ORIGINAI_V10_COMPACT,NULL,0,&r.save_bytes),"save_size");
    }
    r.save_query_ns=diff(t,now(CLOCK_MONOTONIC));r.save_query_done=true;
    if(!r.save_bytes||r.save_bytes>MAX_SAVE){seterr(&r,"save_capacity",0);goto done;}
    if(stopped(o)){setcancel(&r,"before_save_write");goto done;}
    save=malloc(r.save_bytes);
    if(!save){seterr(&r,"save_allocation",0);goto done;}
    t=now(CLOCK_MONOTONIC);
    uint32_t expected_size=r.save_bytes;
    if(persistence_format==DICTIONARY_FORMAT){
        ABI_TRY(originai_v10_dictionary_save_v11(w,save,expected_size,&r.save_bytes),"dictionary_save");
    }else{
        ABI_TRY(originai_v10_save(w,ORIGINAI_V10_COMPACT,save,expected_size,&r.save_bytes),"save_write");
    }
    if(r.save_bytes!=expected_size||
       !payload_metrics(save,r.save_bytes,persistence_format,&r.raw_payload_bytes,&r.compressed_payload_bytes)||
       (persistence_format==DICTIONARY_FORMAT&&
        (r.raw_payload_bytes!=r.preflight.raw_bytes||r.compressed_payload_bytes!=r.preflight.compressed_bytes))){
        seterr(&r,"invalid_save_metrics",ORIGINAI_V10_BAD_SAVE);goto done;
    }
    r.payload_metrics=true;
    r.save_write_ns=diff(t,now(CLOCK_MONOTONIC));r.save_write_done=true;
    if(stopped(o)){setcancel(&r,"before_load");goto done;}
    /* Drop the original world before load to avoid unnecessarily doubling live
       simulation memory on a constrained device. Keep only its checked hash. */
    t=now(CLOCK_MONOTONIC);
    {
        uint32_t code=originai_v10_close(w);
        w=NULL; /* exclusive handle may never be closed twice */
        if(code!=ORIGINAI_V10_OK){seterr(&r,"close_before_load",code);goto done;}
    }
    r.close_before_load_ns=diff(t,now(CLOCK_MONOTONIC));
    t=now(CLOCK_MONOTONIC);
    if(persistence_format==DICTIONARY_FORMAT){
        ABI_TRY(originai_v10_dictionary_load_v11(save,r.save_bytes,&copy),"dictionary_load");
    }else{
        ABI_TRY(originai_v10_load(save,r.save_bytes,&copy),"load");
    }
    r.load_ns=diff(t,now(CLOCK_MONOTONIC));r.load_done=true;
    if(stopped(o)){setcancel(&r,"before_reload_hash");goto done;}
    ABI_TRY(originai_v10_hash(copy,restored),"reload_hash");
    if(!valid_hash(restored)||memcmp(h,restored,64)!=0){seterr(&r,"save_load_hash_mismatch",0);goto done;}
    r.hash_verified=true;r.status=r.pop.completed_day==days?"passed":"game_over";r.stage="finished";
 done:
    if(r.sim_started&&!r.sim_complete){
        r.sim_ns=diff(sim_started,now(CLOCK_MONOTONIC));r.sim_cpu_ns=diff(sim_cpu,now(CLOCK_PROCESS_CPUTIME_ID));
        /* A cancelled/error run still reports the observed partial population,
           but it never claims that the state is a completed benchmark. */
        finish_observations(w,&r);
    }
    if(copy){uint32_t e=originai_v10_close(copy);if(e&&r.hash_verified)seterr(&r,"close_reloaded",e);}
    if(w){uint32_t e=originai_v10_close(w);if(e&&!strcmp(r.status,"passed"))seterr(&r,"close_world",e);}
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
    char vals[28][32], hash[68];
    if(r.have_hash)snprintf(hash,sizeof(hash),"\"%s\"",r.hash);
    else strcpy(hash,"null");
    char population[512],execution[256],disease[160],capacity[256],preflight[256];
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
    if(r.preflight_done)snprintf(preflight,sizeof(preflight),
        "{\"result\":%u,\"wire_raw_bytes\":%s,\"compressed_payload_bytes\":%s,\"container_bytes\":%s}",
        r.preflight.result,optional_u64(vals[18],r.preflight.result==0,r.preflight.raw_bytes),
        optional_u64(vals[19],r.preflight.result==0,r.preflight.compressed_bytes),
        optional_u64(vals[20],r.preflight.result==0,r.preflight.container_bytes));
    else strcpy(preflight,"null");
    int n=snprintf(out,REPORT_SIZE,
        "{\"schema\":\"originai.android.benchmark.v1\",\"abi_version\":%u,\"abi\":\"%s\",\"status\":\"%s\",\"stage\":\"%s\",\"api_status\":%u,"
        "\"scenario\":\"%s\",\"population_initial\":%u,\"requested_days\":%u,\"work_budget\":%u,\"workers_requested\":%u,\"seed\":%"PRIu64","
        "\"interest\":{\"detailed\":32,\"local\":64,\"settlement\":320,\"regional\":720},"
        "\"initialization_ns\":%s,\"initialization_cpu_ns\":%s,\"simulation_ns\":%s,\"simulation_cpu_ns\":%s,\"simulation_finished\":%s,"
        "\"call_count\":%"PRIu64",\"latency_samples\":%"PRIu64",\"latency_samples_truncated\":%s,\"p50_ns\":%s,\"p95_ns\":%s,\"p99_ns\":%s,\"max_ns\":%s,"
        "\"work_units\":%"PRIu64",\"actor_steps\":%"PRIu64",\"aggregate_work\":%"PRIu64",\"births\":%"PRIu64","
        "\"peak_rss_before_kib\":%s,\"peak_rss_kib\":%s,\"rss_scope\":\"process_lifetime_high_water\",\"cpu_scope\":\"process_all_threads\","
        "\"save_bytes\":%s,\"save_size_query_ns\":%s,\"save_write_ns\":%s,\"save_total_ns\":%s,\"close_before_load_ns\":%s,\"load_ns\":%s,"
        "\"persistence_format\":\"%s\",\"persistence_format_version\":%u,\"raw_payload_kind\":\"%s\",\"raw_payload_bytes\":%s,\"compressed_payload_bytes\":%s,\"dictionary_wire_raw_bytes\":%s,\"canonical_json_raw_bytes\":%s,\"dictionary_preflight\":%s,"
        "\"state_hash\":%s,\"save_load_hash_equal\":%s,\"population\":%s,\"execution\":%s,\"ecology_cells\":%s,\"fictional_disease_stages\":%s,"
        "\"requested_record_limit\":%u,\"record_capacity\":%s,\"cargo_job_records\":%s,\"total_ns\":%"PRIu64",\"total_cpu_ns\":%"PRIu64",\"engine_only_not_rendering\":true}",
        r.version,TEST_ABI,r.status,r.stage,r.api_status,r.population==5?"canonical_five":"synthetic_shared_region",
        r.population,r.days,r.budget,r.workers,r.seed,
        optional_u64(vals[0],r.initialized,r.init_ns),optional_u64(vals[1],r.initialized,r.init_cpu_ns),
        optional_u64(vals[2],r.sim_started,r.sim_ns),optional_u64(vals[3],r.sim_started,r.sim_cpu_ns),r.sim_complete?"true":"false",
        r.calls,r.samples,r.calls>r.samples?"true":"false",
        optional_u64(vals[4],r.samples>0,r.p50),optional_u64(vals[5],r.samples>0,r.p95),optional_u64(vals[6],r.samples>0,r.p99),optional_u64(vals[7],r.calls>0,r.max_ns),
        r.work,r.actor_steps,r.aggregate_work,r.births,
        optional_long(vals[8],r.have_rss_before,r.rss_before),optional_long(vals[9],r.have_rss_after,r.rss_after),
        optional_u64(vals[10],r.save_query_done,r.save_bytes),optional_u64(vals[11],r.save_query_done,r.save_query_ns),optional_u64(vals[12],r.save_write_done,r.save_write_ns),
        optional_u64(vals[13],r.save_query_done&&r.save_write_done,r.save_query_ns+r.save_write_ns),optional_u64(vals[14],r.load_done,r.close_before_load_ns),optional_u64(vals[15],r.load_done,r.load_ns),
        r.persistence_format==DICTIONARY_FORMAT?"OAI11D":r.persistence_format==LEGACY_FORMAT?"OAI10Z":"invalid",
        r.persistence_format,r.persistence_format==DICTIONARY_FORMAT?"dictionary_json":r.persistence_format==LEGACY_FORMAT?"canonical_json":"invalid",
        optional_u64(vals[21],r.payload_metrics,r.raw_payload_bytes),optional_u64(vals[22],r.payload_metrics,r.compressed_payload_bytes),
        optional_u64(vals[23],r.payload_metrics&&r.persistence_format==DICTIONARY_FORMAT,r.raw_payload_bytes),
        optional_u64(vals[24],r.payload_metrics&&r.persistence_format==LEGACY_FORMAT,r.raw_payload_bytes),preflight,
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
    JNIEnv *env,jclass cls,jint population,jint days,jint budget,jlong seed,jint record_limit,jint persistence_format,jobject callback) {
    (void)cls;
    if(!callback)return NULL;
    jclass k=(*env)->GetObjectClass(env,callback);
    if(!k)return NULL;
    JObserver j={env,callback,(*env)->GetMethodID(env,k,"shouldCancel","()Z"),NULL};
    if(j.cancel)j.progress=(*env)->GetMethodID(env,k,"onProgress","(IIIJJ)V");
    (*env)->DeleteLocalRef(env,k);
    if(!j.cancel||!j.progress||(*env)->ExceptionCheck(env))return NULL;
    Result r=run((uint32_t)population,(uint32_t)days,(uint32_t)budget,(uint64_t)seed,(uint32_t)record_limit,(uint32_t)persistence_format,(Observer){&j,jcancel,jprogress});
    if((*env)->ExceptionCheck(env))return NULL;
    char report[REPORT_SIZE];render(r,report);
    return (*env)->NewStringUTF(env,report);
}
#else
/* The host fixture uses exactly the same core and JSON writer, not a mock. */
int main(int argc,char **argv) {
    if(argc!=4&&argc!=5&&argc!=6){fprintf(stderr,"usage: %s POPULATION DAYS BUDGET [RECORD_LIMIT] [FORMAT_10_OR_11]\n",argv[0]);return 2;}
    uint32_t population=(uint32_t)strtoul(argv[1],NULL,10),days=(uint32_t)strtoul(argv[2],NULL,10),budget=(uint32_t)strtoul(argv[3],NULL,10);
    uint32_t record_limit=argc>=5?(uint32_t)strtoul(argv[4],NULL,10):0;
    uint32_t persistence_format=argc==6?(uint32_t)strtoul(argv[5],NULL,10):DICTIONARY_FORMAT;
    Result r=run(population,days,budget,12345,record_limit,persistence_format,(Observer){0});
    char report[REPORT_SIZE];render(r,report);puts(report);
    return strcmp(r.status,"passed")?1:0;
}
#endif
