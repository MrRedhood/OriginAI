#include "originai_v14.h"
#include "originai_v13.h"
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
#define CHECK(x) do{if(!(x)){REPORT("FAIL auto barter abi=%s line=%d\n",TEST_ABI,__LINE__);return 1;}}while(0)
int originai_v14_probe(void){
    CHECK(originai_v14_version()==14);
    for(uint64_t seed=1;seed<=256;seed++){
        OriginAIWorldV14*w=NULL,*split=NULL;
        CHECK(originai_v14_create(seed,ORIGINAI_V14_SYNTHETIC_REGION,8,&w)==0);
        OriginAIAutoBarterSummaryV14 s;
        CHECK(originai_v14_auto_barter_summary(w,&s)==0&&!s.enabled&&!s.proposed&&s.history_limit==10000);
        CHECK(originai_v14_set_auto_barter(w,2)==ORIGINAI_V14_INVALID&&originai_v14_auto_barter_summary(w,NULL)==ORIGINAI_V14_INVALID);
        CHECK(originai_v14_gather(w,6,ORIGINAI_V3_WOOD,6)==0&&originai_v14_gather(w,7,ORIGINAI_V3_STONE,6)==0);
        for(uint64_t a=1;a<=8;a++){
            CHECK(originai_v14_gather(w,a,ORIGINAI_V3_FOOD,8)==0);
            CHECK(originai_v14_gather(w,a,ORIGINAI_V3_WATER,8)==0);
        }
        CHECK(originai_v14_set_auto_barter(w,1)==0);
        OriginAIProgressV14 p;
        // No player-issued barter offer in this sequence.
        CHECK(originai_v14_advance(w,1,UINT32_MAX,&p)==0&&p.core.completed_day==1);
        uint32_t count;CHECK(originai_v14_barter_count(w,&count)==0);
        uint64_t offer=0;
        for(uint64_t id=1;id<=count;id++){
            OriginAIBarterV14 o;OriginAIAutoBarterProvenanceV14 meta;
            CHECK(originai_v14_barter(w,id,&o)==0&&originai_v14_auto_barter_provenance(w,id,&meta)==0);
            if(meta.autonomous&&o.status==ORIGINAI_V14_BARTER_PENDING&&o.maker==6&&o.receiver==7){
                offer=id;
                CHECK(o.posted_day==1&&o.offered.kind==ORIGINAI_V14_BARTER_RAW&&o.offered.asset==ORIGINAI_V3_WOOD&&o.offered.amount==1);
                CHECK(o.requested.kind==ORIGINAI_V14_BARTER_RAW&&o.requested.asset==ORIGINAI_V3_STONE&&o.requested.amount==1);break;
            }
        }
        if(!offer){CHECK(originai_v14_close(w)==0);continue;}
        OriginAIAutoBarterMakerV14 maker;
        CHECK(originai_v14_auto_barter_maker(w,6,&maker)==0&&maker.present&&maker.last_offer_day==1);
        uint32_t len=0;CHECK(originai_v14_save(w,ORIGINAI_V14_COMPACT,NULL,0,&len)==0);
        uint8_t*b=malloc(len);CHECK(b);
        CHECK(originai_v14_save(w,ORIGINAI_V14_COMPACT,b,len,&len)==0&&!memcmp(b,"OAI15D",6));
        OriginAIWorldV13*old=NULL;CHECK(originai_v13_load(b,len,&old)!=0&&old==NULL);
        CHECK(originai_v14_load(b,len,&split)==0);free(b);
        CHECK(originai_v14_advance(w,1,UINT32_MAX,&p)==0);
        OriginAIBarterV14 o;
        CHECK(originai_v14_barter(w,offer,&o)==0);
        OriginAIEntityV14 a,c;
        CHECK(originai_v14_entity(w,6,&a)==0&&originai_v14_entity(w,7,&c)==0);
        if(o.status!=ORIGINAI_V14_BARTER_ACCEPTED||a.inventory[ORIGINAI_V3_WOOD]!=5||a.inventory[ORIGINAI_V3_STONE]!=1||
            c.inventory[ORIGINAI_V3_WOOD]!=1||c.inventory[ORIGINAI_V3_STONE]!=5){
            CHECK(originai_v14_close(split)==0&&originai_v14_close(w)==0);continue;
        }
        CHECK(o.resolved&&o.resolved_day==2&&originai_v14_auto_barter_summary(w,&s)==0&&s.accepted==1);
        CHECK(originai_v14_advance(split,1,1,&p)==0);
        while(p.core.pending_days)CHECK(originai_v14_advance(split,0,3,&p)==0);
        uint8_t h[64],r[64];CHECK(originai_v14_hash(w,h)==0&&originai_v14_hash(split,r)==0&&!memcmp(h,r,64));
        CHECK(originai_v14_close(w)==0&&originai_v14_close(split)==0);
        REPORT("AUTO_BARTER_V14_OK abi=%s hash=%.*s\n",TEST_ABI,64,(const char*)h);return 0;
    }
    REPORT("FAIL no actual later autonomous local barter fixture\n");return 1;
}


#ifndef __ANDROID__
int main(void){return originai_v14_probe();}
#endif
