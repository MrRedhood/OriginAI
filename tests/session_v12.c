#include "originai_v12.h"
#include "originai_v11.h"
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#ifdef __ANDROID__
#include <android/log.h>
#define REPORT(...) __android_log_print(ANDROID_LOG_INFO,"OriginAI",__VA_ARGS__)
#else
#define REPORT(...) printf(__VA_ARGS__)
#define TEST_ABI "host"
#endif
#define CHECK(x) do{if(!(x)){REPORT("FAIL spatial12 abi=%s line=%d\n",TEST_ABI,__LINE__);return 1;}}while(0)
int originai_v12_probe(void){
    OriginAIWorldV12 *w=NULL,*split=NULL;
    CHECK(originai_v12_version()==12&&originai_v12_create(7,ORIGINAI_V12_SYNTHETIC_REGION,1,&w)==0);
    int found=0;int32_t x=0,y=0;uint32_t day=0,sev=0;
    for(int32_t cx=-12;cx<=12&&!found;cx++)for(int32_t cy=-12;cy<=12&&!found;cy++){
        OriginAIChunkV12 c;
        CHECK(originai_v12_chunk(w,cx,cy,&c)==0);
        if(c.terrain!=9)continue;
        for(uint32_t d=1;d<=20;d++){
            CHECK(originai_v12_inundation_at(w,cx*32,cy*32,d,&sev)==0);
            if(sev){x=cx*32;y=cy*32;day=d;found=1;break;}
        }
    }
    CHECK(found&&sev<=3);
    uint32_t never=9;CHECK(originai_v12_inundation_at(w,0,0,day,&never)==0&&never==0);
    uint64_t founder=0,site=0;
    CHECK(originai_v12_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,24,x,y,&founder)==0);
    const uint8_t name[]="Coastal camp";
    CHECK(originai_v12_establish(w,founder,name,(uint32_t)sizeof(name)-1,&site)==0);
    CHECK(originai_v12_gather(w,founder,ORIGINAI_V3_FOOD,70)==0&&originai_v12_deposit(w,founder,site,ORIGINAI_V3_FOOD,70)==0);
    CHECK(originai_v12_leave(w,founder)==0&&originai_v12_retire_synthetic(w,founder)==0);
    // Existing origin synthetic human stays supplied through this short run.
    CHECK(originai_v12_gather(w,1,ORIGINAI_V3_FOOD,25)==0&&originai_v12_gather(w,1,ORIGINAI_V3_WATER,25)==0);
    OriginAIInundationV12 r;
    CHECK(originai_v12_inundation_record(w,site,&r)==0&&!r.present&&r.food_spoiled_total==0);
    CHECK(originai_v12_inundation_record(w,site,NULL)==ORIGINAI_V12_INVALID);
    uint32_t len=0;CHECK(originai_v12_save(w,ORIGINAI_V12_COMPACT,NULL,0,&len)==0);
    uint8_t *b=malloc(len);CHECK(b);
    CHECK(originai_v12_save(w,ORIGINAI_V12_COMPACT,b,len,&len)==0&&!memcmp(b,"OAI13D",6));
    CHECK(originai_v12_load(b,len,&split)==0);
    OriginAIWorldV11 *old=NULL;CHECK(originai_v11_load(b,len,&old)!=0&&old==NULL);free(b);
    OriginAIProgressV12 p;
    CHECK(originai_v12_advance(w,day,UINT32_MAX,&p)==0&&p.core.completed_day==day);
    CHECK(originai_v12_advance(split,day,1,&p)==0);
    while(p.core.pending_days){
        CHECK(originai_v12_advance(split,0,13,&p)==0);
    }
    uint8_t h[64],other[64];
    CHECK(originai_v12_hash(w,h)==0&&originai_v12_hash(split,other)==0&&!memcmp(h,other,64));
    CHECK(originai_v12_inundation_record(w,site,&r)==0&&r.present&&r.affected_days==1&&r.last_day==day&&r.last_severity==sev&&r.food_spoiled_total>0);
    uint32_t n;CHECK(originai_v12_inundation_record_count(w,&n)==0&&n==1);
    OriginAISettlementV12 s;OriginAIGoodsV12 g;
    CHECK(originai_v12_settlement(w,site,&s)==0&&originai_v12_goods(w,site,&g)==0);
    CHECK((uint64_t)s.stock[ORIGINAI_V3_FOOD]+g.spoiled==70&&g.amounts[10]==g.spoiled&&r.food_spoiled_total<=g.spoiled);
    CHECK(originai_v12_save(w,ORIGINAI_V12_COMPACT,NULL,0,&len)==0);
    b=malloc(len);CHECK(b&&originai_v12_save(w,ORIGINAI_V12_COMPACT,b,len,&len)==0);
    CHECK(originai_v12_close(split)==0);split=NULL;
    CHECK(originai_v12_load(b,len,&split)==0&&originai_v12_hash(split,other)==0&&!memcmp(h,other,64));free(b);
    CHECK(originai_v12_inundation_record(split,site,&r)==0&&r.present&&r.last_day==day);
    CHECK(originai_v12_close(w)==0&&originai_v12_close(split)==0);
    REPORT("INUNDATION_V12_OK abi=%s hash=%.*s\n",TEST_ABI,64,(const char*)h);
    return 0;
}

#ifndef __ANDROID__
int main(void){return originai_v12_probe();}
#endif
