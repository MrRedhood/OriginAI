#include "originai_v15.h"
#include "originai_v14.h"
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
#define CHECK(x) do{if(!(x)){REPORT("FAIL ration abi=%s line=%d\n",TEST_ABI,__LINE__);return 1;}}while(0)
static int raw_probe(uint8_t hash[64]){
    OriginAIWorldV15*w=NULL,*split=NULL;uint64_t site;
    CHECK(originai_v15_create(7,ORIGINAI_V15_SYNTHETIC_REGION,1,&w)==0);
    const uint8_t name[]="Stock";
    CHECK(originai_v15_establish(w,1,name,5,&site)==0);
    for(uint32_t r=ORIGINAI_V3_FOOD;r<=ORIGINAI_V3_WATER;r++){
        CHECK(originai_v15_gather(w,1,r,5)==0&&originai_v15_deposit(w,1,site,r,5)==0);
    }
    OriginAIRationSummaryV15 s;CHECK(originai_v15_ration_summary(w,&s)==0&&!s.enabled&&!s.retained);
    CHECK(originai_v15_ration_summary(w,NULL)==ORIGINAI_V15_INVALID);
    CHECK(originai_v15_set_rationing(w,2)==ORIGINAI_V15_INVALID&&originai_v15_set_rationing(w,1)==0);
    uint32_t len=0;CHECK(originai_v15_save(w,ORIGINAI_V15_COMPACT,NULL,0,&len)==0);
    uint8_t*b=malloc(len);CHECK(b);
    CHECK(originai_v15_save(w,ORIGINAI_V15_COMPACT,b,len,&len)==0&&!memcmp(b,"OAI16D",6));
    OriginAIWorldV14*old=NULL;CHECK(originai_v14_load(b,len,&old)!=0&&old==NULL);
    CHECK(originai_v15_load(b,len,&split)==0);free(b);
    OriginAIProgressV15 p;
    CHECK(originai_v15_advance(w,1,UINT32_MAX,&p)==0&&p.core.completed_day==1);
    CHECK(originai_v15_ration_summary(w,&s)==0&&s.enabled&&s.issued[0]==1&&s.issued[1]==1&&s.issued[2]==0&&s.consumed[0]==1&&s.consumed[1]==1&&s.retained==2);
    OriginAIRationSettlementV15 record;
    CHECK(originai_v15_ration_settlement(w,site,&record)==0&&record.present&&record.issued_today[0]==1&&record.consumed_today[1]==1);
    OriginAISettlementV15 st;CHECK(originai_v15_settlement(w,site,&st)==0&&st.stock[ORIGINAI_V3_FOOD]==4&&st.stock[ORIGINAI_V3_WATER]==4);
    for(uint64_t id=1;id<=2;id++){
        OriginAIRationEventV15 e;CHECK(originai_v15_ration_event(w,id,&e)==0&&e.actor==1&&e.settlement==site&&e.day==1&&e.stock_before==5&&e.consumed&&e.kind==id);
    }
    CHECK(originai_v15_advance(split,1,1,&p)==0);
    while(p.core.pending_days)CHECK(originai_v15_advance(split,0,3,&p)==0);
    uint8_t other[64];CHECK(originai_v15_hash(w,hash)==0&&originai_v15_hash(split,other)==0&&!memcmp(hash,other,64));
    CHECK(originai_v15_close(split)==0&&originai_v15_close(w)==0);
    return 0;
}
static int finish(OriginAIWorldV15*w,uint64_t job){
    OriginAIProcessingV15 j;OriginAIProgressV15 p;
    for(unsigned i=0;i<180;i++){
        CHECK(originai_v15_processing(w,job,&j)==0);
        if(j.state==ORIGINAI_V15_PROCESS_COMPLETE){CHECK(j.progress==j.required);return 0;}
        CHECK(j.state==ORIGINAI_V15_PROCESS_OPEN);
        CHECK(originai_v15_advance(w,1,UINT32_MAX,&p)==0);
    }return 1;
}
static int potable_probe(uint8_t hash[64]){
    OriginAIWorldV15*w=NULL;uint64_t camp,job;
    CHECK(originai_v15_create(7,ORIGINAI_V15_SYNTHETIC_REGION,4,&w)==0);
    const uint8_t name[]="Camp";
    CHECK(originai_v15_establish(w,1,name,4,&camp)==0);
    for(uint64_t id=2;id<=4;id++){
        uint32_t accepted;CHECK(originai_v15_invite(w,camp,id,&accepted)==0);
    }
    uint32_t raw[4]={ORIGINAI_V3_WOOD,ORIGINAI_V3_STONE,ORIGINAI_V3_FIBER,ORIGINAI_V3_WATER};
    uint32_t amount[4]={5,1,1,2};
    for(unsigned i=0;i<4;i++)CHECK(originai_v15_gather(w,1,raw[i],amount[i])==0&&originai_v15_deposit(w,1,camp,raw[i],amount[i])==0);
    uint32_t recipes[]={ORIGINAI_V15_RECIPE_TOOL,ORIGINAI_V15_RECIPE_SPLIT_TIMBER,ORIGINAI_V15_RECIPE_SPLIT_TIMBER,ORIGINAI_V15_RECIPE_RECOVER_FUEL,ORIGINAI_V15_RECIPE_TREAT_WATER};
    for(unsigned i=0;i<sizeof(recipes)/sizeof(recipes[0]);i++){
        int offered=0;
        for(uint64_t actor=1;actor<=4&&!offered;actor++){
            if(originai_v15_offer_processing(w,actor,camp,recipes[i],100,&job)==0)offered=1;
        }
        CHECK(offered&&finish(w,job)==0);
    }
    OriginAIGoodsV15 g;CHECK(originai_v15_goods(w,camp,&g)==0&&g.amounts[ORIGINAI_V15_POTABLE_WATER]==2);
    uint64_t cleanup=0;OriginAIProgressV15 p;
    for(unsigned i=0;i<8&&!cleanup;i++){
        for(uint64_t actor=1;actor<=4&&!cleanup;actor++){
            uint64_t id=0;if(originai_v15_offer_sanitation(w,actor,camp,&id)==0)cleanup=id;
        }
        if(!cleanup)CHECK(originai_v15_advance(w,1,UINT32_MAX,&p)==0);
    }
    CHECK(cleanup&&originai_v15_goods(w,camp,&g)==0&&g.amounts[ORIGINAI_V15_POTABLE_WATER]==1);
    OriginAIEconomyTotalsV15 before,after;
    CHECK(originai_v15_economy_totals(w,&before)==0&&originai_v15_set_rationing(w,1)==0);
    CHECK(originai_v15_advance(w,1,UINT32_MAX,&p)==0);
    OriginAIRationSummaryV15 s;CHECK(originai_v15_ration_summary(w,&s)==0&&s.issued[2]==1&&s.consumed[2]==1);
    CHECK(originai_v15_goods(w,camp,&g)==0&&g.amounts[ORIGINAI_V15_POTABLE_WATER]==0);
    CHECK(originai_v15_economy_totals(w,&after)==0&&after.potable_consumed==before.potable_consumed+1);
    OriginAISanitationServiceV15 service;
    CHECK(originai_v15_sanitation_service(w,camp,&service)==0&&service.spent_total+service.reserved==1);
    CHECK(after.used[ORIGINAI_V15_POTABLE_WATER]==after.potable_consumed+service.spent_total);
    CHECK(originai_v15_hash(w,hash)==0&&originai_v15_close(w)==0);return 0;
}
int originai_v15_probe(void){
    CHECK(originai_v15_version()==15);
    uint8_t raw[64],potable[64];CHECK(raw_probe(raw)==0&&potable_probe(potable)==0);
    REPORT("RATIONS_V15_OK abi=%s raw=%.*s potable=%.*s\n",TEST_ABI,64,(const char*)raw,64,(const char*)potable);
    return 0;
}


#ifndef __ANDROID__
int main(void){return originai_v15_probe();}
#endif
