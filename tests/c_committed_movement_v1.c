/* Actual occupied local cells; no planned-route reconstruction. */
#include "originai_v20.h"
#include <assert.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
_Static_assert(offsetof(OriginAICommittedMovementV1,cells)==16,"movement layout");
_Static_assert(sizeof(OriginAICommittedMovementV1)==120,"movement receipt size");
static void equal_hash(OriginAIWorldV20 *a,OriginAIWorldV20 *b){
    uint8_t x[64],y[64];assert(!originai_v20_hash(a,x)&&!originai_v20_hash(b,y)&&!memcmp(x,y,64));
}
static uint8_t *snapshot(OriginAIWorldV20 *w,uint32_t *n){
    *n=0;assert(!originai_v20_save(w,ORIGINAI_V20_COMPACT,NULL,0,n)&&*n);
    uint8_t *p=malloc(*n);assert(p);assert(!originai_v20_save(w,ORIGINAI_V20_COMPACT,p,*n,n));return p;
}
static void complete(OriginAIWorldV20 *w,uint32_t budget){
    OriginAIPopulationV20 p;assert(!originai_v20_population(w,&p));
    while(p.pending_days){OriginAIProgressV20 r;assert(!originai_v20_advance(w,0,budget,&r));assert(!originai_v20_population(w,&p));}
}
static void day(OriginAIWorldV20 *w,uint32_t budget){
    OriginAIProgressV20 r;assert(!originai_v20_advance(w,1,budget,&r));complete(w,budget);
}
static void expect_absent(OriginAIWorldV20 *w,uint64_t id){
    OriginAICommittedMovementV1 r,unchanged;memset(&unchanged,0xA5,sizeof unchanged);r=unchanged;
    assert(originai_v20_committed_movement_v1(w,id,&r)==ORIGINAI_V20_INVALID&&!memcmp(&r,&unchanged,sizeof r));
}
static void check_trace(OriginAIWorldV20 *w,uint64_t id,OriginAICommittedMovementV1 *r){
    OriginAIEntityV20 e;OriginAIPopulationV20 p;
    assert(!originai_v20_entity(w,id,&e)&&!originai_v20_population(w,&p));
    assert(!originai_v20_committed_movement_v1(w,id,r)&&r->id==id&&r->day==p.completed_day);
    assert(r->count>=1&&r->count<=ORIGINAI_COMMITTED_MOVEMENT_V1_MAX_CELLS);
    for(uint32_t i=1;i<r->count;i++){
        int64_t dx=(int64_t)r->cells[i].x-r->cells[i-1].x,dy=(int64_t)r->cells[i].y-r->cells[i-1].y;
        assert(llabs(dx)+llabs(dy)==1);
    }
    assert(r->cells[r->count-1].x==e.x&&r->cells[r->count-1].y==e.y);
    for(uint32_t i=r->count;i<ORIGINAI_COMMITTED_MOVEMENT_V1_MAX_CELLS;i++)assert(!r->cells[i].x&&!r->cells[i].y);
}
int main(void){
    OriginAIWorldV20 *a=NULL,*b=NULL;
    assert(!originai_v20_create(20261227,ORIGINAI_V20_CANONICAL,5,&a));
    assert(!originai_v20_create(20261227,ORIGINAI_V20_CANONICAL,5,&b));
    assert(originai_v20_observe_movement_v1(a,999)==ORIGINAI_V20_INVALID);
    assert(!originai_v20_observe_movement_v1(a,1));
    expect_absent(a,1);expect_absent(b,1);equal_hash(a,b);
    uint32_t offer_a,offer_b;
    assert(!originai_v20_offer_travel(a,1,-20,0,&offer_a)&&offer_a==1);
    assert(!originai_v20_offer_travel(b,1,-20,0,&offer_b)&&offer_b==offer_a);
    equal_hash(a,b);
    OriginAIProgressV20 p;
    assert(!originai_v20_advance(a,1,1,&p)&&p.core.pending_days);
    assert(!originai_v20_advance(b,1,1,&p)&&p.core.pending_days);
    OriginAICommittedMovementV1 r,s,unchanged;
    memset(&unchanged,0xA5,sizeof unchanged);r=unchanged;
    assert(originai_v20_committed_movement_v1(a,1,&r)==ORIGINAI_V20_BUSY&&!memcmp(&r,&unchanged,sizeof r));
    assert(originai_v20_observe_movement_v1(a,2)==ORIGINAI_V20_BUSY);
    equal_hash(a,b);
    /* A partial-day checkpoint cannot persist any observer or history. */
    uint32_t n,m;uint8_t *bytes=snapshot(a,&n),*other=snapshot(b,&m);
    assert(n==m&&!memcmp(bytes,other,n));free(other);
    OriginAIWorldV20 *partial=NULL;assert(!originai_v20_load(bytes,n,&partial));free(bytes);
    assert(originai_v20_committed_movement_v1(partial,1,&r)==ORIGINAI_V20_BUSY&&!memcmp(&r,&unchanged,sizeof r));
    complete(a,1);complete(b,512);complete(partial,32);
    equal_hash(a,b);equal_hash(a,partial);expect_absent(partial,1);assert(!originai_v20_close(partial));
    check_trace(a,1,&r);
    assert(r.day==1&&r.count==12&&r.cells[0].x==0&&r.cells[0].y==0&&r.cells[11].x==-11&&r.cells[11].y==0);
    for(uint32_t i=0;i<r.count;i++)assert(r.cells[i].x==-(int32_t)i&&r.cells[i].y==0);
    for(unsigned i=0;i<128;i++){check_trace(a,1,&s);assert(!memcmp(&r,&s,sizeof r));}
    assert(originai_v20_committed_movement_v1(a,1,NULL)==ORIGINAI_V20_INVALID);
    expect_absent(b,1);equal_hash(a,b);
    /* Exact completed snapshots are also identical with observation enabled. */
    bytes=snapshot(a,&n);other=snapshot(b,&m);assert(n==m&&!memcmp(bytes,other,n));free(other);
    OriginAIWorldV20 *loaded=NULL;assert(!originai_v20_load(bytes,n,&loaded));free(bytes);
    equal_hash(loaded,a);expect_absent(loaded,1);assert(!originai_v20_observe_movement_v1(loaded,1));expect_absent(loaded,1);
    assert(!originai_v20_close(loaded));
    assert(!originai_v20_observe_movement_v1(a,1));check_trace(a,1,&s);assert(!memcmp(&s,&r,sizeof r));
    assert(!originai_v20_observe_movement_v1(a,2));expect_absent(a,1);expect_absent(a,2);
    day(a,1);day(b,512);equal_hash(a,b);check_trace(a,2,&s);assert(s.day==2);expect_absent(a,1);
    /* Disarm during an active day clears presentation only; no missed trace is invented. */
    assert(!originai_v20_advance(a,1,1,&p)&&p.core.pending_days);
    assert(!originai_v20_observe_movement_v1(a,0));complete(a,1);day(b,512);
    equal_hash(a,b);expect_absent(a,2);
    uint8_t hash[64];assert(!originai_v20_hash(a,hash));
    printf("COMMITTED_MOVEMENT_V1 occupied=%u cells end=%d,%d final_day3_hash=%.*s\n",r.count,r.cells[11].x,r.cells[11].y,64,hash);
    assert(!originai_v20_close(a)&&!originai_v20_close(b));
    OriginAIWorldV20 *retired=NULL;assert(!originai_v20_create(17,ORIGINAI_V20_SYNTHETIC_REGION,5,&retired));
    assert(!originai_v20_observe_movement_v1(retired,1));day(retired,512);check_trace(retired,1,&s);
    assert(!originai_v20_retire_synthetic(retired,1));expect_absent(retired,1);
    assert(originai_v20_observe_movement_v1(retired,1)==ORIGINAI_V20_INVALID);
    assert(!originai_v20_close(retired));
    return 0;
}
