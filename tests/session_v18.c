#include "originai_v18.h"
#include "originai_v17.h"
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
#define CHECK(x) do{if(!(x)){REPORT("FAIL demand cargo abi=%s line=%d\n",TEST_ABI,__LINE__);return 1;}}while(0)
static void fill(OriginAIWorldV18*w,uint64_t actor){
    OriginAIEntityV18 e;
    if(originai_v18_entity(w,actor,&e)!=0||e.life!=1)return;
    for(uint32_t r=ORIGINAI_V3_FOOD;r<=ORIGINAI_V3_WATER;r++)if(e.inventory[r]<10)(void)originai_v18_gather(w,actor,r,8);
}
static void travel(OriginAIWorldV18*w,uint64_t actor,int32_t x){
    uint32_t reply;(void)originai_v18_offer_travel(w,actor,x,0,&reply);
}
int originai_v18_probe(void){
    CHECK(originai_v18_version()==18);
    const uint8_t home[]="Home",neighbor[]="Neighbor";
    for(uint64_t seed=1;seed<=256;seed++){
        OriginAIWorldV18*w=NULL,*split=NULL;
        uint64_t source,peer,dest,task;
        CHECK(originai_v18_create(seed,ORIGINAI_V18_SYNTHETIC_REGION,1,&w)==0);
        CHECK(originai_v18_establish(w,1,home,4,&source)==0);
        CHECK(originai_v18_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,30,1,0,&peer)==0);
        if(originai_v18_establish(w,peer,neighbor,8,&dest)!=0){originai_v18_close(w);continue;}
        CHECK(originai_v18_post_supply(w,peer,dest,ORIGINAI_V3_WOOD,20,100,&task)==0);
        OriginAITaskDemandV18 d;OriginAIDemandCargoSummaryV18 summary;
        CHECK(originai_v18_demand_cargo_summary(w,&summary)==0&&!summary.enabled&&!summary.offers);
        CHECK(originai_v18_task_demand(w,1,&d)==0&&!d.present);
        CHECK(originai_v18_set_demand_cargo(w,2)==ORIGINAI_V18_INVALID&&originai_v18_set_demand_cargo(w,1)==0);
        CHECK(originai_v18_task_demand(w,1,&d)==0&&!d.present);
        fill(w,1);fill(w,peer);
        if(originai_v18_gather(w,1,ORIGINAI_V3_WOOD,12)!=0||originai_v18_gather(w,1,ORIGINAI_V3_STONE,20)!=0){originai_v18_close(w);continue;}
        OriginAIProgressV18 p;
        for(unsigned i=0;i<5;i++){
            travel(w,1,1);travel(w,peer,1);fill(w,1);fill(w,peer);
            CHECK(originai_v18_advance(w,1,UINT32_MAX,&p)==0);
            CHECK(originai_v18_task_demand(w,1,&d)==0);
            if(d.present)break;
        }
        if(!d.present||d.peer!=peer||d.task!=task){originai_v18_close(w);continue;}
        CHECK(d.source==source&&d.destination==dest&&d.resource==ORIGINAI_V3_WOOD&&d.observed_day&&d.remaining);
        uint64_t job=0;
        OriginAICargoV18 cargo;OriginAIDemandCargoLinkV18 link;
        for(unsigned i=0;i<29&&!job;i++){
            travel(w,1,0);travel(w,peer,1);fill(w,1);fill(w,peer);
            OriginAIEntityV18 e;CHECK(originai_v18_entity(w,1,&e)==0);
            if(e.x==0&&e.y==0&&e.inventory[ORIGINAI_V3_WOOD]<8)(void)originai_v18_gather(w,1,ORIGINAI_V3_WOOD,8);
            CHECK(originai_v18_advance(w,1,UINT32_MAX,&p)==0);
            uint32_t count;CHECK(originai_v18_cargo_count(w,&count)==0);
            for(uint64_t id=1;id<=count;id++){
                CHECK(originai_v18_cargo(w,id,&cargo)==0&&originai_v18_demand_cargo_link(w,id,&link)==0);
                if(link.present&&cargo.actor==1&&cargo.receiver==peer&&cargo.status==ORIGINAI_V18_CARGO_OUTBOUND){job=id;break;}
            }
        }
        if(!job){originai_v18_close(w);continue;}
        CHECK(link.demand.task==task&&cargo.resource==ORIGINAI_V3_WOOD&&cargo.amount<=4&&cargo.posted_day>link.demand.observed_day&&!link.credited_present);
        OriginAISupplyTaskV18 before,after;OriginAISettlementV18 prior,final;
        CHECK(originai_v18_supply_task(w,task,&before)==0&&originai_v18_settlement(w,dest,&prior)==0);
        uint32_t len=0;CHECK(originai_v18_save(w,ORIGINAI_V18_COMPACT,NULL,0,&len)==0);
        uint8_t*b=malloc(len);CHECK(b);CHECK(originai_v18_save(w,ORIGINAI_V18_COMPACT,b,len,&len)==0&&!memcmp(b,"OAI19D",6));
        OriginAIWorldV17*old=NULL;CHECK(originai_v17_load(b,len,&old)!=0&&old==NULL);
        CHECK(originai_v18_load(b,len,&split)==0);free(b);
        uint32_t days=0;
        for(;days<32;days++){
            CHECK(originai_v18_cargo(w,job,&cargo)==0);
            if(cargo.status!=ORIGINAI_V18_CARGO_OUTBOUND)break;
            CHECK(originai_v18_advance(w,1,UINT32_MAX,&p)==0);
        }
        CHECK(originai_v18_demand_cargo_link(w,job,&link)==0);
        if(cargo.status!=ORIGINAI_V18_CARGO_DELIVERED||!link.credited){originai_v18_close(split);originai_v18_close(w);continue;}
        CHECK(link.credited_present&&link.credited_day==cargo.ended_day&&link.credited<=cargo.amount);
        CHECK(originai_v18_supply_task(w,task,&after)==0&&after.progress>=before.progress+link.credited);
        CHECK(originai_v18_settlement(w,dest,&final)==0&&final.stock[ORIGINAI_V3_WOOD]>=prior.stock[ORIGINAI_V3_WOOD]+cargo.amount);
        CHECK(originai_v18_demand_cargo_summary(w,&summary)==0&&summary.delivered&&summary.credited[ORIGINAI_V3_WOOD]>=link.credited);
        CHECK(originai_v18_advance(split,days,1,&p)==0);
        while(p.core.pending_days)CHECK(originai_v18_advance(split,0,7,&p)==0);
        uint8_t hash[64],other[64];CHECK(originai_v18_hash(w,hash)==0&&originai_v18_hash(split,other)==0&&!memcmp(hash,other,64));
        REPORT("DEMAND_CARGO_V18_OK abi=%s hash=%.*s credited=%u\n",TEST_ABI,64,(const char*)hash,link.credited);
        CHECK(originai_v18_close(split)==0&&originai_v18_close(w)==0);return 0;
    }
    REPORT("FAIL no actual observed demand gift fixture abi=%s\n",TEST_ABI);return 1;
}
#ifndef __ANDROID__
int main(void){return originai_v18_probe();}
#endif

