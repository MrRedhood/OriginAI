#include "originai_v19.h"
#include "originai_v18.h"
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
#define CHECK(x) do{if(!(x)){REPORT("FAIL proficiency abi=%s line=%d\n",TEST_ABI,__LINE__);return 1;}}while(0)
static void feed(OriginAIWorldV19*w){
    OriginAIEntityV19 e;
    if(originai_v19_entity(w,1,&e)!=0||e.life!=1)return;
    for(uint32_t r=ORIGINAI_V3_FOOD;r<=ORIGINAI_V3_WATER;r++)if(e.inventory[r]<8)(void)originai_v19_gather(w,1,r,8);
}
static int finish(OriginAIWorldV19*w,uint64_t job,uint32_t budget){
    OriginAIProcessingV19 j;OriginAIProgressV19 p;
    for(unsigned i=0;i<40;i++){
        if(originai_v19_processing(w,job,&j)!=0)return 0;
        if(j.state==ORIGINAI_V19_PROCESS_COMPLETE)return 1;
        if(j.state!=ORIGINAI_V19_PROCESS_OPEN)return 0;
        OriginAIEntityV19 e;if(originai_v19_entity(w,1,&e)!=0||e.life!=1)return 0;
        if(e.x||e.y){uint32_t reply;(void)originai_v19_offer_travel(w,1,0,0,&reply);}
        feed(w);
        if(originai_v19_advance(w,1,budget,&p)!=0)return 0;
        while(p.core.pending_days)if(originai_v19_advance(w,0,budget,&p)!=0)return 0;
    }
    return originai_v19_processing(w,job,&j)==0&&j.state==ORIGINAI_V19_PROCESS_COMPLETE;
}
static int post(OriginAIWorldV19*w,uint64_t site,uint32_t recipe,uint64_t*job){
    OriginAIRecipeV19 r;OriginAIEntityV19 e;
    if(originai_v19_recipe(w,recipe,&r)!=0||originai_v19_entity(w,1,&e)!=0||e.x||e.y)return 0;
    for(uint32_t i=0;i<6;i++)if(r.raw[i]&&(originai_v19_gather(w,1,i,r.raw[i])!=0||originai_v19_deposit(w,1,site,i,r.raw[i])!=0))return 0;
    return originai_v19_offer_processing(w,1,site,recipe,100,job)==0;
}
static uint8_t* save(OriginAIWorldV19*w,uint32_t*len){
    *len=0;if(originai_v19_save(w,ORIGINAI_V19_COMPACT,NULL,0,len)!=0)return NULL;
    uint8_t*b=malloc(*len);if(!b)return NULL;
    if(originai_v19_save(w,ORIGINAI_V19_COMPACT,b,*len,len)!=0){free(b);return NULL;}return b;
}
int originai_v19_probe(void){
    CHECK(originai_v19_version()==19);
    const uint8_t name[]="Workshop";
    for(uint64_t seed=1;seed<=96;seed++){
        OriginAIWorldV19*w=NULL;uint64_t site,job;
        CHECK(originai_v19_create(seed,ORIGINAI_V19_SYNTHETIC_REGION,1,&w)==0);
        CHECK(originai_v19_establish(w,1,name,8,&site)==0);
        OriginAIProficiencySummaryV19 sum;OriginAIWorkProfileV19 profile;
        CHECK(originai_v19_proficiency_summary(w,&sum)==0&&!sum.enabled&&!sum.profiles);
        CHECK(originai_v19_work_profile(w,1,&profile)==0&&!profile.present);
        CHECK(originai_v19_set_work_proficiency(w,2)==ORIGINAI_V19_INVALID&&originai_v19_set_work_proficiency(w,1)==0);
        uint32_t domain;
        CHECK(originai_v19_recipe_domain(w,ORIGINAI_V19_RECIPE_SPLIT_TIMBER,&domain)==0&&domain==ORIGINAI_V19_MATERIAL_CRAFT);
        CHECK(originai_v19_recipe_domain(w,ORIGINAI_V19_RECIPE_SELECT_SEED,&domain)==0&&domain==ORIGINAI_V19_AGRICULTURE);
        feed(w);unsigned made=0;
        for(unsigned i=0;i<3;i++){
            if(!post(w,site,ORIGINAI_V19_RECIPE_TOOL,&job)||!finish(w,job,UINT32_MAX))break;
            made++;
        }
        if(made!=3){originai_v19_close(w);continue;}
        CHECK(originai_v19_work_profile(w,1,&profile)==0&&profile.present&&profile.days[0]==6&&profile.work[0]==6);
        for(unsigned k=1;k<5;k++)CHECK(!profile.days[k]&&!profile.work[k]);
        uint32_t base_len;uint8_t*base=save(w,&base_len);CHECK(base);CHECK(originai_v19_close(w)==0);
        for(unsigned delay=0;delay<4;delay++){
            OriginAIWorldV19*experienced=NULL,*generic=NULL,*split=NULL;
            CHECK(originai_v19_load(base,base_len,&experienced)==0);
            OriginAIProgressV19 progress;
            int waiting=1;
            for(unsigned i=0;i<delay;i++){feed(experienced);if(originai_v19_advance(experienced,1,UINT32_MAX,&progress)!=0){waiting=0;break;}}
            if(!waiting||!post(experienced,site,ORIGINAI_V19_RECIPE_SPLIT_TIMBER,&job)){originai_v19_close(experienced);continue;}
            OriginAIGoodsV19 before,after,other_goods;OriginAIEconomyTotalsV19 e0,e1,e2;
            CHECK(originai_v19_goods(experienced,site,&before)==0&&originai_v19_economy_totals(experienced,&e0)==0);
            uint32_t len;uint8_t*buf=save(experienced,&len);CHECK(buf&&!memcmp(buf,"OAI20D",6));
            OriginAIWorldV18*old=NULL;CHECK(originai_v18_load(buf,len,&old)!=0&&old==NULL);
            CHECK(originai_v19_load(buf,len,&generic)==0&&originai_v19_load(buf,len,&split)==0);free(buf);
            CHECK(originai_v19_set_work_proficiency(generic,0)==0);
            if(!finish(experienced,job,UINT32_MAX)||!finish(generic,job,UINT32_MAX)){originai_v19_close(experienced);originai_v19_close(generic);originai_v19_close(split);continue;}
            OriginAIPopulationV19 a,b;CHECK(originai_v19_population(experienced,&a)==0&&originai_v19_population(generic,&b)==0);
            if(a.completed_day>=b.completed_day){originai_v19_close(experienced);originai_v19_close(generic);originai_v19_close(split);continue;}
            CHECK(originai_v19_work_profile(experienced,1,&profile)==0&&profile.days[0]==7&&profile.work[0]==8&&profile.last_units==2&&profile.last_job==job);
            CHECK(originai_v19_proficiency_summary(experienced,&sum)==0&&sum.bonus[0]==1);
            CHECK(originai_v19_goods(experienced,site,&after)==0&&originai_v19_goods(generic,site,&other_goods)==0);
            CHECK(after.tool_uses+1==before.tool_uses&&after.tool_uses==other_goods.tool_uses&&!memcmp(after.amounts,other_goods.amounts,sizeof(after.amounts)));
            CHECK(after.amounts[ORIGINAI_V19_SPLIT_TIMBER]==before.amounts[ORIGINAI_V19_SPLIT_TIMBER]+1);
            CHECK(originai_v19_economy_totals(experienced,&e1)==0&&originai_v19_economy_totals(generic,&e2)==0);
            CHECK(e1.raw_processed[ORIGINAI_V3_WOOD]==e0.raw_processed[ORIGINAI_V3_WOOD]+2&&!memcmp(e1.raw_processed,e2.raw_processed,sizeof(e1.raw_processed)));
            CHECK(finish(split,job,1));
            uint8_t hash[64],other[64];CHECK(originai_v19_hash(experienced,hash)==0&&originai_v19_hash(split,other)==0&&!memcmp(hash,other,64));
            REPORT("PROFICIENCY_V19_OK abi=%s hash=%.*s experienced_day=%u generic_day=%u\n",TEST_ABI,64,(const char*)hash,a.completed_day,b.completed_day);
            CHECK(originai_v19_close(experienced)==0&&originai_v19_close(generic)==0&&originai_v19_close(split)==0);free(base);return 0;
        }
        free(base);
    }
    REPORT("FAIL no real trained processing speedup abi=%s\n",TEST_ABI);return 1;
}
#ifndef __ANDROID__
int main(void){return originai_v19_probe();}
#endif

