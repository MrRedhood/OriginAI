#include "originai_v16.h"
#include "originai_v15.h"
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
#define CHECK(x) do{if(!(x)){REPORT("FAIL shelter abi=%s line=%d\n",TEST_ABI,__LINE__);return 1;}}while(0)
int originai_v16_probe(void){
    CHECK(originai_v16_version()==16);
    OriginAIWorldV16*w=NULL,*split=NULL;uint64_t camp;
    CHECK(originai_v16_create(7,ORIGINAI_V16_SYNTHETIC_REGION,4,&w)==0);
    const uint8_t name[]="Camp";
    CHECK(originai_v16_establish(w,1,name,4,&camp)==0);
    for(uint64_t id=2;id<=4;id++){uint32_t accepted;CHECK(originai_v16_invite(w,camp,id,&accepted)==0);}
    uint32_t raw[]={ORIGINAI_V3_WOOD,ORIGINAI_V3_STONE,ORIGINAI_V3_FIBER};
    uint32_t amount[]={10,4,2};
    for(unsigned i=0;i<3;i++)CHECK(originai_v16_gather(w,1,raw[i],amount[i])==0&&originai_v16_deposit(w,1,camp,raw[i],amount[i])==0);
    CHECK(originai_v16_build(w,1,camp,ORIGINAI_V3_SHELTER)==0);
    OriginAISettlementV16 st;OriginAIProgressV16 p;
    for(unsigned i=0;i<150;i++){
        CHECK(originai_v16_settlement(w,camp,&st)==0);
        if(st.shelter)break;
        CHECK(originai_v16_advance(w,1,UINT32_MAX,&p)==0);
    }
    CHECK(st.shelter&&st.project_kind==0);
    unsigned joined=0;
    for(unsigned i=0;i<24&&joined<8;i++){
        uint64_t actor;uint32_t accepted;
        CHECK(originai_v16_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,25,st.x,st.y,&actor)==0);
        CHECK(originai_v16_invite(w,camp,actor,&accepted)==0);
        joined+=accepted;
    }
    CHECK(joined==8);
    OriginAIShelterSummaryV16 summary;OriginAIShelterSiteV16 site;
    CHECK(originai_v16_shelter_summary(w,&summary)==0&&!summary.enabled&&!summary.total_protected_days);
    CHECK(originai_v16_shelter_site(w,camp,&site)==0&&!site.present&&site.capacity==4);
    CHECK(originai_v16_shelter_site(w,camp,NULL)==ORIGINAI_V16_INVALID);
    CHECK(originai_v16_set_finite_shelter(w,2)==ORIGINAI_V16_INVALID&&originai_v16_set_finite_shelter(w,1)==0);
    uint32_t len=0;CHECK(originai_v16_save(w,ORIGINAI_V16_COMPACT,NULL,0,&len)==0);
    uint8_t*b=malloc(len);CHECK(b);
    CHECK(originai_v16_save(w,ORIGINAI_V16_COMPACT,b,len,&len)==0&&!memcmp(b,"OAI17D",6));
    OriginAIWorldV15*old=NULL;CHECK(originai_v15_load(b,len,&old)!=0&&old==NULL);
    CHECK(originai_v16_load(b,len,&split)==0);free(b);
    CHECK(originai_v16_advance(w,3,UINT32_MAX,&p)==0&&p.core.pending_days==0);
    CHECK(originai_v16_advance(split,3,1,&p)==0);
    while(p.core.pending_days)CHECK(originai_v16_advance(split,0,7,&p)==0);
    CHECK(originai_v16_shelter_summary(w,&summary)==0&&summary.enabled&&summary.total_protected_days>0&&summary.total_protected_days<=12);
    CHECK(originai_v16_shelter_site(w,camp,&site)==0&&site.present&&site.claims>0&&site.claims<=4&&site.used_today==0);
    for(uint32_t i=0;i<site.claims;i++){
        CHECK(site.actors[i]&&site.capacity_at_claim[i]>i&&site.capacity_at_claim[i]<=4);
        for(uint32_t j=0;j<i;j++)CHECK(site.actors[i]!=site.actors[j]);
    }
    uint8_t hash[64],other[64];CHECK(originai_v16_hash(w,hash)==0&&originai_v16_hash(split,other)==0&&!memcmp(hash,other,64));
    REPORT("SHELTER_V16_OK abi=%s hash=%.*s claims=%u total=%llu\n",TEST_ABI,64,(const char*)hash,site.claims,(unsigned long long)summary.total_protected_days);
    CHECK(originai_v16_close(split)==0&&originai_v16_close(w)==0);return 0;
}
#ifndef __ANDROID__
int main(void){return originai_v16_probe();}
#endif

