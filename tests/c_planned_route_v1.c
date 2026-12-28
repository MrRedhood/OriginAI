/* Actual queued local route only, no inferred occupied path. */
#include "originai_v20.h"
#include <assert.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
_Static_assert(offsetof(OriginAIPlannedRouteV1,cells)==40,"route layout");
_Static_assert(sizeof(OriginAIPlannedRouteV1)==808,"route size");
static void same_hash(OriginAIWorldV20 *a,OriginAIWorldV20 *b){
    uint8_t x[64],y[64];assert(!originai_v20_hash(a,x)&&!originai_v20_hash(b,y)&&!memcmp(x,y,64));
}
static void validate(OriginAIWorldV20 *w,uint64_t id,OriginAIPlannedRouteV1 *r){
    OriginAIEntityV20 e;OriginAIPopulationV20 p;
    assert(!originai_v20_entity(w,id,&e)&&!originai_v20_population(w,&p));
    assert(!originai_v20_planned_route_v1(w,id,r)&&r->id==id&&r->day==p.completed_day&&r->reserved==0);
    assert(r->current_x==e.x&&r->current_y==e.y&&r->has_destination==e.has_destination&&r->count<=ORIGINAI_PLANNED_ROUTE_V1_MAX_CELLS);
    assert((r->count>0)==(r->has_destination!=0));
    int32_t x=e.x,y=e.y;
    for(uint32_t i=0;i<r->count;i++){
        int64_t dx=(int64_t)r->cells[i].x-x,dy=(int64_t)r->cells[i].y-y;
        assert(llabs(dx)+llabs(dy)==1);
        x=r->cells[i].x;y=r->cells[i].y;
        assert(x>=-20000000&&x<20000000&&y>=-20000000&&y<20000000);
    }
    if(r->count)assert(x==r->destination_x&&y==r->destination_y&&x==e.destination_x&&y==e.destination_y);
    else assert(!r->destination_x&&!r->destination_y);
    for(uint32_t i=r->count;i<ORIGINAI_PLANNED_ROUTE_V1_MAX_CELLS;i++)assert(!r->cells[i].x&&!r->cells[i].y);
}
int main(void){
    OriginAIWorldV20 *a=NULL,*b=NULL;
    assert(!originai_v20_create(20261227,ORIGINAI_V20_CANONICAL,5,&a));
    assert(!originai_v20_create(20261227,ORIGINAI_V20_CANONICAL,5,&b));
    OriginAIPlannedRouteV1 r,s,unchanged;
    memset(&unchanged,0xA5,sizeof unchanged);r=unchanged;
    assert(originai_v20_planned_route_v1(a,0,&r)==ORIGINAI_V20_INVALID&&!memcmp(&r,&unchanged,sizeof r));
    assert(originai_v20_planned_route_v1(a,1,NULL)==ORIGINAI_V20_INVALID);
    validate(a,1,&r);assert(!r.count);same_hash(a,b);
    /* Real voluntary offers only. Never force route installation. */
    const int targets[][2]={{-20,0},{20,0},{0,-20},{0,20},{-12,0},{12,0},{0,-12},{0,12}};
    uint32_t accepted=0;
    for(unsigned i=0;i<sizeof targets/sizeof targets[0];i++){
        uint32_t x=0,y=0;
        uint32_t sa=originai_v20_offer_travel(a,1,targets[i][0],targets[i][1],&x);
        uint32_t sb=originai_v20_offer_travel(b,1,targets[i][0],targets[i][1],&y);
        assert(sa==sb&&x==y);same_hash(a,b);
        if(!sa&&x==1){accepted=1;break;}
    }
    assert(accepted);validate(a,1,&r);assert(r.count>=12);
    uint32_t initial_count=r.count;
    for(unsigned i=0;i<128;i++){validate(a,1,&s);assert(!memcmp(&r,&s,sizeof r));}
    same_hash(a,b);
    /* Existing compact snapshot retains exact stored route. */
    uint32_t n=0;assert(!originai_v20_save(a,ORIGINAI_V20_COMPACT,NULL,0,&n)&&n);
    uint8_t *bytes=malloc(n);assert(bytes);assert(!originai_v20_save(a,ORIGINAI_V20_COMPACT,bytes,n,&n));
    OriginAIWorldV20 *loaded=NULL;assert(!originai_v20_load(bytes,n,&loaded));free(bytes);
    validate(loaded,1,&s);assert(!memcmp(&s,&r,sizeof r));same_hash(loaded,a);
    assert(!originai_v20_close(loaded));
    OriginAIProgressV20 p;
    assert(!originai_v20_advance(a,1,1,&p)&&p.core.pending_days);
    s=unchanged;assert(originai_v20_planned_route_v1(a,1,&s)==ORIGINAI_V20_BUSY&&!memcmp(&s,&unchanged,sizeof s));
    while(p.core.pending_days)assert(!originai_v20_advance(a,0,1,&p));
    assert(!originai_v20_advance(b,1,512,&p));while(p.core.pending_days)assert(!originai_v20_advance(b,0,512,&p));
    same_hash(a,b);validate(a,1,&s);assert(s.day==1);
    uint8_t hash[64];assert(!originai_v20_hash(a,hash));
    printf("PLANNED_ROUTE_V1 actual initial=%u remaining=%u current=%d,%d state=%.*s\n",initial_count,s.count,s.current_x,s.current_y,64,hash);
    assert(!originai_v20_close(a)&&!originai_v20_close(b));
    return 0;
}
