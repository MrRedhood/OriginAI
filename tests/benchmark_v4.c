/* Standalone headless C consumer. Run on Android through adb or an authorized
 * native shell; output is JSON suitable for saving as a benchmark report. */
#define _POSIX_C_SOURCE 200809L
#include "originai_v4.h"
#include <errno.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/resource.h>
#include <time.h>
#ifdef __ANDROID__
#include <sys/system_properties.h>
#endif
#ifndef TEST_ABI
#define TEST_ABI "host"
#endif
static uint64_t now_ns(void) {
    struct timespec t;
    if(clock_gettime(CLOCK_MONOTONIC,&t)) abort();
    return (uint64_t)t.tv_sec*1000000000ULL+(uint64_t)t.tv_nsec;
}
static int compare(const void *a,const void *b) {
    uint64_t x=*(const uint64_t*)a,y=*(const uint64_t*)b;
    return (x>y)-(x<y);
}
static uint32_t number(const char *s,uint32_t lower,uint32_t upper) {
    char *end=NULL;
    errno=0;
    unsigned long n=strtoul(s,&end,10);
    if(errno || !s[0] || !end || *end || n<lower || n>upper) {
        fprintf(stderr,"invalid numeric argument: %s\n",s);exit(2);
    }
    return (uint32_t)n;
}
#define TRY(x) do {uint32_t e=(x);if(e){fprintf(stderr,"%s failed: %" PRIu32 "\n",#x,e);goto fail;}}while(0)
static uint64_t percentile(uint64_t *times,size_t n,size_t pct) {
    return n?times[((n-1)*pct)/100]:0;
}
int main(int argc,char **argv) {
    if(argc>5){fprintf(stderr,"usage: %s [population 5..100000] [days 1..365] [budget 1..1000000] [workers 1]\n",argv[0]);return 2;}
    uint32_t count=argc>1?number(argv[1],5,100000):1000;
    uint32_t days=argc>2?number(argv[2],1,365):30;
    uint32_t budget=argc>3?number(argv[3],1,1000000):4096;
    uint32_t workers=argc>4?number(argv[4],1,64):1;
    OriginAIWorldV4 *w=NULL,*copy=NULL;
    uint8_t *save=NULL,hash[64],loaded_hash[64];
    const size_t maximum=100000;uint64_t *times=calloc(maximum,sizeof(*times));
    if(!times)return 1;
    size_t samples=0,calls=0;
    uint64_t started=now_ns(),work=0,elapsed=0,save_ns=0,load_ns=0,max_ns=0;
    struct rusage usage;
    OriginAIPopulationV4 pop;OriginAIProgressV4 progress;
    OriginAISummaryV4 planet;OriginAIExecutionV4 exec;
    uint32_t bytes=0;
    TRY(originai_v4_create(12345,count==5?ORIGINAI_V4_CANONICAL:ORIGINAI_V4_SYNTHETIC_REGION,count,&w));
    TRY(originai_v4_set_workers(w,workers));
    TRY(originai_v4_interest(w,1,0,0,32,64,320,720));
    uint64_t init_ns=now_ns()-started;started=now_ns();
    do {
        uint64_t t=now_ns();
        TRY(originai_v4_advance(w,calls?0:days,budget,&progress));
        uint64_t ns=now_ns()-t;
        if(samples<maximum)times[samples++]=ns;
        if(ns>max_ns)max_ns=ns;
        work+=progress.work_used;++calls;
        if(progress.pending_days && progress.work_used==0){fprintf(stderr,"no progress\n");goto fail;}
        if(calls>100000000){fprintf(stderr,"safety call limit\n");goto fail;}
    }while(progress.pending_days);
    elapsed=now_ns()-started;
    TRY(originai_v4_population(w,&pop));
    TRY(originai_v4_summary(w,ORIGINAI_V4_PLANET,0,0,0,&planet));
    TRY(originai_v4_execution(w,&exec));
    TRY(originai_v4_hash(w,hash));
    started=now_ns();TRY(originai_v4_save(w,ORIGINAI_V4_COMPACT,NULL,0,&bytes));
    if(!bytes || !(save=malloc(bytes)))goto fail;
    TRY(originai_v4_save(w,ORIGINAI_V4_COMPACT,save,bytes,&bytes));save_ns=now_ns()-started;
    started=now_ns();TRY(originai_v4_load(save,bytes,&copy));load_ns=now_ns()-started;
    TRY(originai_v4_hash(copy,loaded_hash));
    if(memcmp(hash,loaded_hash,64)){fprintf(stderr,"save/load hash mismatch\n");goto fail;}
    qsort(times,samples,sizeof(*times),compare);
    if(getrusage(RUSAGE_SELF,&usage))goto fail;
    int api=0;
#ifdef __ANDROID__
    char value[PROP_VALUE_MAX]={0};
    if(__system_property_get("ro.build.version.sdk",value)>0)api=atoi(value);
#endif
    printf("{\"abi\":\"%s\",\"api\":%d,\"population_initial\":%u,\"living\":%u,\"days\":%u,\"budget\":%u,\"workers\":%u,"
      "\"init_ns\":%"PRIu64",\"simulation_ns\":%"PRIu64",\"call_count\":%zu,\"latency_samples\":%zu,"
      "\"median_ns\":%"PRIu64",\"p95_ns\":%"PRIu64",\"p99_ns\":%"PRIu64",\"max_ns\":%"PRIu64","
      "\"work_units\":%"PRIu64",\"peak_rss_kib\":%ld,\"save_bytes\":%u,\"save_ns\":%"PRIu64",\"load_ns\":%"PRIu64","
      "\"regions\":%u,\"settlements\":%u,\"chunks\":%u,\"tiers\":[%u,%u,%u,%u,%u],\"hash\":\"%.*s\",\"save_load_hash_equal\":true}\n",
      TEST_ABI,api,count,pop.living_entities,pop.completed_day,budget,exec.workers,init_ns,elapsed,calls,samples,
      percentile(times,samples,50),percentile(times,samples,95),percentile(times,samples,99),max_ns,
      work,usage.ru_maxrss,bytes,save_ns,load_ns,planet.regions,planet.settlements,exec.loaded_chunks,
      pop.tiers[0],pop.tiers[1],pop.tiers[2],pop.tiers[3],pop.tiers[4],64,(const char*)hash);
    originai_v4_close(copy);originai_v4_close(w);free(save);free(times);return 0;
fail:
    if(copy)originai_v4_close(copy);
    if(w)originai_v4_close(w);
    free(save);free(times);return 1;
}
