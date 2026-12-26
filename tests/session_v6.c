#define _POSIX_C_SOURCE 200809L
#include "originai_v5.h"
#include "originai_v6.h"
#include <inttypes.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/resource.h>
#include <time.h>
#ifdef __ANDROID__
#include <android/log.h>
#define REPORT(...) __android_log_print(ANDROID_LOG_INFO,"OriginAI",__VA_ARGS__)
#else
#define REPORT(...) printf(__VA_ARGS__)
#define TEST_ABI "host"
#endif
#define CHECK(x) do{if(!(x)){REPORT("FAIL v6 abi=%s line=%d\n",TEST_ABI,__LINE__);return 1;}}while(0)
_Static_assert(offsetof(OriginAIProcessingV6,recipe)==24,"processing field ABI");
_Static_assert(sizeof(OriginAIConditionV6)==44,"condition ABI");
_Static_assert(sizeof(OriginAICropV6)==44,"crop ABI");
static int finish(OriginAIWorldV6*w,uint64_t job){
    OriginAIProcessingV6 j;
    OriginAIProgressV6 p;
    for(unsigned i=0;i<180;i++){
        CHECK(originai_v6_processing(w,job,&j)==0);
        if(j.state==ORIGINAI_V6_PROCESS_COMPLETE){CHECK(j.progress==j.required&&!j.worker);return 0;}
        CHECK(j.state==ORIGINAI_V6_PROCESS_OPEN);
        CHECK(originai_v6_advance(w,1,UINT32_MAX,&p)==0);
    }
    REPORT("FAIL v6 job did not finish\n");return 1;
}
int originai_v6_probe(void){
    struct timespec begin,end;
    struct rusage usage;
    CHECK(clock_gettime(CLOCK_MONOTONIC,&begin)==0);
    CHECK(originai_v6_version()==6&&originai_v5_version()==5);
    OriginAIWorldV6 *w=NULL,*copy=NULL;
    CHECK(originai_v6_create(7,ORIGINAI_V6_SYNTHETIC_REGION,4,&w)==0);
    uint64_t camp,job;
    uint32_t accepted,count;
    const uint8_t name[]="Camp";
    CHECK(originai_v6_establish(w,1,name,4,&camp)==0&&camp>0);
    for(uint64_t id=2;id<=4;id++){CHECK(originai_v6_invite(w,camp,id,&accepted)==0);}
    uint32_t r[3]={ORIGINAI_V3_WOOD,ORIGINAI_V3_STONE,ORIGINAI_V3_FIBER};
    uint32_t n[3]={3,1,1};
    for(unsigned i=0;i<3;i++){CHECK(originai_v6_gather(w,1,r[i],n[i])==0);CHECK(originai_v6_deposit(w,1,camp,r[i],n[i])==0);}
    OriginAIRecipeV6 recipe;
    CHECK(originai_v6_recipe(w,ORIGINAI_V6_RECIPE_TOOL,&recipe)==0&&recipe.output[ORIGINAI_V6_HAND_TOOL]==1);
    CHECK(originai_v6_recipe(w,999,&recipe)==ORIGINAI_V6_INVALID);
    CHECK(originai_v6_offer_processing(w,1,camp,ORIGINAI_V6_RECIPE_TOOL,100,&job)==0&&job==1);
    CHECK(originai_v6_withdraw(w,1,camp,ORIGINAI_V3_STONE,1)==ORIGINAI_V6_INSUFFICIENT);
    CHECK(originai_v6_cancel_processing(w,1,job)==0);
    CHECK(originai_v6_offer_processing(w,1,camp,ORIGINAI_V6_RECIPE_TOOL,100,&job)==0&&job==2);
    CHECK(finish(w,job)==0);
    OriginAIGoodsV6 goods;
    CHECK(originai_v6_goods(w,camp,&goods)==0&&goods.amounts[ORIGINAI_V6_HAND_TOOL]==1&&goods.tool_uses==8);
    /* Find an actual onsite live member from the small explicit fixture. */
    OriginAISettlementV6 settlement;
    CHECK(originai_v6_settlement(w,camp,&settlement)==0);
    uint64_t actor=0;
    for(uint64_t id=1;id<=4&&!actor;id++){
        OriginAIEntityV6 e;
        CHECK(originai_v6_entity(w,id,&e)==0);
        if(e.life==1&&e.x==settlement.x&&e.y==settlement.y)actor=id;
    }
    CHECK(actor!=0);
    CHECK(originai_v6_offer_processing(w,actor,camp,ORIGINAI_V6_RECIPE_SPLIT_TIMBER,100,&job)==0);
    CHECK(finish(w,job)==0);
    CHECK(originai_v6_goods(w,camp,&goods)==0&&goods.amounts[ORIGINAI_V6_SPLIT_TIMBER]==1&&goods.amounts[ORIGINAI_V6_WOOD_OFFCUT]==1&&goods.tool_uses==7);
    CHECK(originai_v6_processing_count(w,&count)==0&&count==3);
    OriginAIEconomyTotalsV6 totals;
    CHECK(originai_v6_economy_totals(w,&totals)==0&&totals.raw_processed[ORIGINAI_V3_WOOD]==3&&totals.created[ORIGINAI_V6_HAND_TOOL]==1&&totals.created[ORIGINAI_V6_SPLIT_TIMBER]==1);
    OriginAIConditionV6 condition;OriginAICropV6 crop;OriginAIUtilityV6 utility;
    CHECK(originai_v6_condition(w,camp,1,&condition)==0&&!condition.present);
    CHECK(originai_v6_crop(w,camp,&crop)==0&&!crop.present);
    CHECK(originai_v6_utilities(w,camp,&utility)==0&&!utility.heat_jobs&&!utility.treatment_jobs);
    uint8_t before[64],after[64];uint32_t size;
    CHECK(originai_v6_hash(w,before)==0&&originai_v6_save(w,ORIGINAI_V6_COMPACT,NULL,0,&size)==0);
    uint8_t *buf=malloc(size);
    CHECK(buf!=NULL);memset(buf,0xA5,size);
    CHECK(originai_v6_save(w,ORIGINAI_V6_COMPACT,buf,size-1,&size)==ORIGINAI_V6_CAPACITY&&buf[0]==0xA5);
    CHECK(originai_v6_save(w,ORIGINAI_V6_COMPACT,buf,size,&size)==0);
    CHECK(!memcmp(buf,"OAI6Z",5));
    CHECK(originai_v6_load(buf,size,&copy)==0&&originai_v6_hash(copy,after)==0&&!memcmp(before,after,64));
    OriginAIWorldV5 *old=NULL;
    CHECK(originai_v5_load(buf,size,&old)==ORIGINAI_V5_BAD_SAVE&&old==NULL);
    free(buf);
    CHECK(originai_v6_close(copy)==0&&originai_v6_close(w)==0);
    CHECK(originai_v5_create(7,ORIGINAI_V5_CANONICAL,5,&old)==0);
    CHECK(originai_v5_save(old,ORIGINAI_V5_COMPACT,NULL,0,&size)==0);
    buf=malloc(size);CHECK(buf!=NULL);
    CHECK(originai_v5_save(old,ORIGINAI_V5_COMPACT,buf,size,&size)==0);
    OriginAIUpgradeV6 receipt;w=NULL;
    CHECK(originai_v6_migrate(buf,size,&w,&receipt)==0&&receipt.source_version==5&&receipt.spatial_version==6);
    CHECK(originai_v5_hash(old,after)==0&&!memcmp(after,receipt.source_hash,64));
    free(buf);CHECK(originai_v5_close(old)==0&&originai_v6_close(w)==0);
    /* Independent local barter: actual reserved raw stock returns on cancellation;
       a separate deterministic receiver-step test uses a fresh small world. */
    CHECK(originai_v6_create(7,ORIGINAI_V6_SYNTHETIC_REGION,2,&w)==0);
    CHECK(originai_v6_gather(w,1,ORIGINAI_V3_WOOD,5)==0&&originai_v6_gather(w,2,ORIGINAI_V3_STONE,5)==0);
    uint64_t offer;
    CHECK(originai_v6_offer_barter(w,1,2,ORIGINAI_V6_BARTER_RAW,ORIGINAI_V3_WOOD,2,ORIGINAI_V6_BARTER_RAW,ORIGINAI_V3_STONE,2,&offer)==0&&offer==1);
    OriginAIBarterV6 trade;
    CHECK(originai_v6_barter(w,offer,&trade)==0&&trade.status==ORIGINAI_V6_BARTER_PENDING&&trade.offered.amount==2);
    OriginAIEntityV6 entity;
    CHECK(originai_v6_entity(w,1,&entity)==0&&entity.inventory[ORIGINAI_V3_WOOD]==3);
    CHECK(originai_v6_cancel_barter(w,1,offer)==0);
    CHECK(originai_v6_barter(w,offer,&trade)==0&&trade.status==ORIGINAI_V6_BARTER_CANCELLED&&trade.resolved);
    CHECK(originai_v6_entity(w,1,&entity)==0&&entity.inventory[ORIGINAI_V3_WOOD]==5);
    CHECK(originai_v6_barter_count(w,&count)==0&&count==1);
    CHECK(originai_v6_close(w)==0);
    unsigned traded=0;
    for(uint64_t seed=1;seed<=32&&!traded;seed++){
        CHECK(originai_v6_create(seed,ORIGINAI_V6_SYNTHETIC_REGION,2,&w)==0);
        CHECK(originai_v6_gather(w,1,ORIGINAI_V3_WOOD,5)==0&&originai_v6_gather(w,2,ORIGINAI_V3_STONE,5)==0);
        CHECK(originai_v6_offer_barter(w,1,2,0,ORIGINAI_V3_WOOD,2,0,ORIGINAI_V3_STONE,2,&offer)==0);
        OriginAIProgressV6 p;
        CHECK(originai_v6_advance(w,1,UINT32_MAX,&p)==0);
        CHECK(originai_v6_barter(w,offer,&trade)==0);
        if(trade.status==ORIGINAI_V6_BARTER_ACCEPTED){
            CHECK(originai_v6_entity(w,1,&entity)==0&&entity.inventory[ORIGINAI_V3_WOOD]==3&&entity.inventory[ORIGINAI_V3_STONE]==2);
            CHECK(originai_v6_entity(w,2,&entity)==0&&entity.inventory[ORIGINAI_V3_WOOD]==2&&entity.inventory[ORIGINAI_V3_STONE]==3);
            traded=1;
        }
        CHECK(originai_v6_close(w)==0);
    }
    CHECK(traded);


    CHECK(clock_gettime(CLOCK_MONOTONIC,&end)==0&&getrusage(RUSAGE_SELF,&usage)==0);
    int64_t elapsed=(int64_t)(end.tv_sec-begin.tv_sec)*1000000000LL+end.tv_nsec-begin.tv_nsec;
    REPORT("V6_OK abi=%s elapsed_ns=%" PRId64 " peak_rss_kib=%ld hash=%.*s\n",TEST_ABI,elapsed,usage.ru_maxrss,64,(const char*)before);
    return 0;
}
#ifndef __ANDROID__
int main(void){return originai_v6_probe();}
#endif

