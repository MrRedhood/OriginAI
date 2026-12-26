#define _POSIX_C_SOURCE 200809L
#include "originai.h"
#include <inttypes.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/resource.h>
#include <time.h>
#ifdef __ANDROID__
#include <android/log.h>
#include <android/native_activity.h>
#define REPORT(...) __android_log_print(ANDROID_LOG_INFO, "OriginAI", __VA_ARGS__)
#else
#define REPORT(...) printf(__VA_ARGS__)
#define TEST_ABI "host"
#endif

_Static_assert(sizeof(OriginAIResultV2) == 56, "v2 result layout");
_Static_assert(offsetof(OriginAIResultV2, state_hash) == 24, "v2 hash offset");
#define CHECK(x) do { if (!(x)) { REPORT("FAIL %s line %d",TEST_ABI,__LINE__); return 1; } } while(0)

static int probe(void) {
    struct timespec begin,end;
    struct rusage usage;
    CHECK(clock_gettime(CLOCK_MONOTONIC,&begin)==0);
    CHECK(originai_abi_version()==1);
    OriginAISessionV2 a,b;
    uint8_t *bytes=malloc(ORIGINAI_SAVE_CAPACITY);
    CHECK(bytes && originai_init_v2(&a,12345).status==0);
    OriginAIResultV2 r=originai_advance_v2(&a,365,31);
    CHECK(!r.status && r.day==31 && r.advanced==31 && r.pending==334);
    CHECK(originai_save_v2(&a,bytes,4).status==ORIGINAI_INVALID);
    r=originai_save_v2(&a,bytes,ORIGINAI_SAVE_CAPACITY);
    CHECK(!r.status && r.written>0 && r.written<=ORIGINAI_SAVE_CAPACITY);
    CHECK(originai_load_v2(&b,bytes,r.written-1).status==ORIGINAI_INVALID);
    OriginAIResultV2 loaded=originai_load_v2(&b,bytes,r.written);
    CHECK(!loaded.status && loaded.pending==334 && !memcmp(loaded.state_hash,r.state_hash,32));
    free(bytes);
    r=originai_advance_v2(&b,0,334);
    CHECK(!r.status && r.day==365 && r.living==5 && !r.pending && r.advanced==334);
    CHECK(!originai_close_v2(&a));
    CHECK(!originai_init_v2(&a,12345).status);
    OriginAIResultV2 full=originai_advance_v2(&a,365,365);
    CHECK(!full.status && !memcmp(full.state_hash,r.state_hash,32));
    char hash[65];
    for(size_t i=0;i<32;i++) snprintf(hash+2*i,3,"%02x",(unsigned)r.state_hash[i]);
    CHECK(!strcmp(hash,"17a7011fb430185a823933692e378ecfce038bb534024b850404880955e7dfea"));
    CHECK(originai_order_v2(&a,366,1,ORIGINAI_REST).status==0);
    CHECK(originai_order_v2(&a,366,1,ORIGINAI_GATHER).status==ORIGINAI_INVALID);
    CHECK(!originai_close_v2(&a) && !originai_close_v2(&b));
    CHECK(!clock_gettime(CLOCK_MONOTONIC,&end) && !getrusage(RUSAGE_SELF,&usage));
    int64_t ns=(int64_t)(end.tv_sec-begin.tv_sec)*1000000000LL+end.tv_nsec-begin.tv_nsec;
    REPORT("PASS abi=%s elapsed_ns=%" PRId64 " peak_rss_kib=%ld hash=%s\n",TEST_ABI,ns,usage.ru_maxrss,hash);
    return 0;
}
#ifdef __ANDROID__
int originai_v3_probe(void);
int originai_v4_probe(void);
int originai_v5_probe(void);
int originai_v9_probe(void);
int originai_v10_probe(void);
int originai_dictionary_v11_probe(void);
int originai_v11_probe(void);
int originai_v12_probe(void);
int originai_v13_probe(void);
int originai_v14_probe(void);
int originai_v15_probe(void);
int originai_v16_probe(void);
int originai_v17_probe(void);
int originai_v20_probe(void);
int originai_v19_probe(void);
int originai_v18_probe(void);
int originai_v8_probe(void);
int originai_v7_probe(void);
int originai_v6_probe(void);
void ANativeActivity_onCreate(ANativeActivity *activity,void *saved,size_t length) {
    (void)saved;
    (void)length;
    if(!activity->internalDataPath || setenv("ORIGINAI_CHECKPOINT_DIR",activity->internalDataPath,1)!=0) { REPORT("FAIL checkpoint app-private storage unavailable\n"); abort(); }
    if(originai_v20_probe() || originai_v19_probe() || originai_v18_probe() || originai_v17_probe() || originai_v16_probe() || originai_v15_probe() || originai_v14_probe() || originai_v13_probe() || originai_v12_probe() || originai_v11_probe() || originai_dictionary_v11_probe() || originai_v10_probe() || originai_v9_probe() || originai_v8_probe() || originai_v7_probe() || originai_v6_probe() || originai_v5_probe() || originai_v4_probe() || originai_v3_probe() || probe()) abort();
    ANativeActivity_finish(activity);
}
#else
int main(void) {return probe();}
#endif
