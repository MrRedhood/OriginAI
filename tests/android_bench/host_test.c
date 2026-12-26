/* Exercise JNI measurement core's boundaries without relying on an emulator. */
#define main benchmark_cli_main
#include "benchmark.c"
#undef main
#include <assert.h>
typedef struct { unsigned checks; unsigned stop_at; } Stop;
static bool cancel_after(void *ctx){Stop *s=ctx;return ++s->checks>=s->stop_at;}
int main(void){
    Result a=run(1000,2,4096,12345,0,DICTIONARY_FORMAT,(Observer){0});
    Result b=run(1000,2,256,12345,0,DICTIONARY_FORMAT,(Observer){0});
    assert(!strcmp(a.status,"passed")&&!strcmp(b.status,"passed"));
    assert(a.calls<b.calls&&b.calls>1&&a.hash_verified&&b.hash_verified);
    assert(!strcmp(a.hash,b.hash)&&a.work==b.work&&a.pop.living_entities==b.pop.living_entities);
    Stop s={0,3};
    Result c=run(1000,10,256,12345,0,DICTIONARY_FORMAT,(Observer){&s,cancel_after,NULL});
    assert(!strcmp(c.status,"cancelled")&&c.calls==1&&!c.sim_complete&&!c.save_write_done);
    Result invalid=run(999,2,4096,12345,0,DICTIONARY_FORMAT,(Observer){0});
    assert(!strcmp(invalid.status,"error")&&!strcmp(invalid.stage,"parameters")&&!invalid.initialized);
    Result founder=run(5,2,256,12345,0,DICTIONARY_FORMAT,(Observer){0});
    assert(!strcmp(founder.status,"passed")&&founder.pop.living_humans==5&&founder.hash_verified);
    Result reserve=run(1000,2,4096,12345,110000,DICTIONARY_FORMAT,(Observer){0});
    assert(!strcmp(reserve.status,"passed")&&reserve.hash_verified&&reserve.capacity.opted_in&&reserve.capacity.lifetime_limit==110000);
    assert(reserve.capacity.initial_limit==100000&&reserve.capacity.living_limit==100000);
    Result denied=run(5,2,4096,12345,110000,DICTIONARY_FORMAT,(Observer){0});
    assert(!strcmp(denied.status,"error")&&!denied.initialized);
    Result legacy=run(1000,2,4096,12345,0,LEGACY_FORMAT,(Observer){0});
    assert(!strcmp(legacy.status,"passed")&&legacy.hash_verified&&legacy.payload_metrics&&a.payload_metrics);
    assert(!strcmp(a.hash,legacy.hash)&&a.work==legacy.work);
    assert(a.preflight_done&&a.preflight.result==0&&!legacy.preflight_done);
    assert(a.preflight.raw_bytes==a.raw_payload_bytes&&a.preflight.compressed_bytes==a.compressed_payload_bytes&&a.preflight.container_bytes==a.save_bytes);
    assert(a.raw_payload_bytes<legacy.raw_payload_bytes&&a.compressed_payload_bytes+56==a.save_bytes&&legacy.compressed_payload_bytes+56==legacy.save_bytes);
    Result wrong_format=run(1000,2,4096,12345,0,12,(Observer){0});
    assert(!strcmp(wrong_format.status,"error")&&!wrong_format.initialized);
    printf("OAI11D %u-byte container, raw %" PRIu64 " vs OAI10Z %u-byte container, raw %" PRIu64 "; equal hash.\n",
        a.save_bytes,a.raw_payload_bytes,legacy.save_bytes,legacy.raw_payload_bytes);
    assert(a.version==10&&b.version==10&&founder.version==10&&a.capacity.lifetime_limit==100000&&!a.capacity.opted_in);
    printf("ABI10 harness host boundaries passed; deterministic hash %s (calls %" PRIu64 " vs %" PRIu64 "); cancellation after %" PRIu64 " call.\n",a.hash,a.calls,b.calls,c.calls);
    return 0;
}
