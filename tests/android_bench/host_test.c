/* Exercise JNI measurement core's boundaries without relying on an emulator. */
#define main benchmark_cli_main
#include "benchmark.c"
#undef main
#include <assert.h>
typedef struct { unsigned checks; unsigned stop_at; } Stop;
static bool cancel_after(void *ctx){Stop *s=ctx;return ++s->checks>=s->stop_at;}
int main(void){
    Result a=run(1000,2,4096,12345,0,0,(Observer){0});
    Result b=run(1000,2,256,12345,0,0,(Observer){0});
    assert(!strcmp(a.status,"passed")&&!strcmp(b.status,"passed"));
    assert(a.calls<b.calls&&b.calls>1&&a.hash_verified&&b.hash_verified);
    assert(!strcmp(a.hash,b.hash)&&a.work==b.work&&a.pop.living_entities==b.pop.living_entities);
    Stop s={0,3};
    Result c=run(1000,10,256,12345,0,0,(Observer){&s,cancel_after,NULL});
    assert(!strcmp(c.status,"cancelled")&&c.calls==1&&!c.sim_complete&&!c.save_write_done);
    Result invalid=run(999,2,4096,12345,0,0,(Observer){0});
    assert(!strcmp(invalid.status,"error")&&!strcmp(invalid.stage,"parameters")&&!invalid.initialized);
    Result founder=run(5,2,256,12345,0,0,(Observer){0});
    assert(!strcmp(founder.status,"passed")&&founder.pop.living_humans==5&&founder.hash_verified);
    Result reserve=run(1000,2,4096,12345,110000,0,(Observer){0});
    assert(!strcmp(reserve.status,"passed")&&reserve.hash_verified&&reserve.capacity.opted_in&&reserve.capacity.lifetime_limit==110000);
    assert(reserve.capacity.initial_limit==100000&&reserve.capacity.living_limit==100000);
    Result denied=run(5,2,4096,12345,110000,0,(Observer){0});
    assert(!strcmp(denied.status,"error")&&!denied.initialized);
    Result autonomy=run(100,30,4096,12345,0,1,(Observer){0});
    Result autonomy_sliced=run(100,30,256,12345,0,1,(Observer){0});
    assert(!strcmp(autonomy.status,"passed")&&autonomy.hash_verified&&autonomy.lifecycle_reload_equal&&autonomy.settlement_autonomy==1);
    assert(!strcmp(autonomy_sliced.status,"passed")&&autonomy_sliced.hash_verified&&autonomy_sliced.lifecycle_reload_equal);
    assert(!strcmp(autonomy.hash,autonomy_sliced.hash)&&autonomy.settlement_autonomy==autonomy_sliced.settlement_autonomy);
    assert(autonomy.lifecycle.occupied==autonomy_sliced.lifecycle.occupied&&autonomy.lifecycle.vacant==autonomy_sliced.lifecycle.vacant&&autonomy.lifecycle.abandoned==autonomy_sliced.lifecycle.abandoned);
    Result wrong_autonomy=run(1000,2,4096,12345,0,2,(Observer){0});
    assert(!strcmp(wrong_autonomy.status,"error")&&!wrong_autonomy.initialized);
    assert(a.version==11&&b.version==11&&founder.version==11&&a.capacity.lifetime_limit==100000&&!a.capacity.opted_in);
    assert(a.persistence_format==12&&a.payload_metrics&&a.compressed_payload_bytes+56==a.save_bytes&&a.lifecycle_reload_equal&&a.settlement_autonomy==0);
    printf("OAI12D %u-byte container, raw %" PRIu64 "; lifecycle %u occupied/%u vacant/%u abandoned; enabled run %u/%u/%u.\n",
        a.save_bytes,a.raw_payload_bytes,a.lifecycle.occupied,a.lifecycle.vacant,a.lifecycle.abandoned,
        autonomy.lifecycle.occupied,autonomy.lifecycle.vacant,autonomy.lifecycle.abandoned);
    printf("ABI11 harness host boundaries passed; deterministic hash %s (calls %" PRIu64 " vs %" PRIu64 "); cancellation after %" PRIu64 " call.\n",a.hash,a.calls,b.calls,c.calls);
    return 0;
}
