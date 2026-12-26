#define _POSIX_C_SOURCE 200809L
#include "originai_v6.h"
#include "originai_v7.h"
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
#define CHECK(x) do{if(!(x)){REPORT("FAIL v7 abi=%s line=%d\n",TEST_ABI,__LINE__);return 1;}}while(0)
_Static_assert(offsetof(OriginAICouncilV7,leader)==16,"council leader ABI");
_Static_assert(offsetof(OriginAIPracticeV7,level)==16,"practice ABI");
/* Insert as a static helper before originai_v7_probe and call CHECK(treaty_probe()==0).
 * A bounded deterministic fixture, no direct setters or forced voting. */
static int treaty_probe(void){
    const uint8_t west[]="West",east[]="East";
    for(uint64_t seed=1;seed<=80;seed++){
        OriginAIWorldV7*w=NULL;
        CHECK(originai_v7_create(seed,ORIGINAI_V7_SYNTHETIC_REGION,1,&w)==0);
        uint64_t camps[2],actor,founder;
        uint32_t accepted;
        CHECK(originai_v7_establish(w,1,west,4,&camps[0])==0);
        for(unsigned n=0;n<7;n++){
            CHECK(originai_v7_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,22+n,0,0,&actor)==0);
            CHECK(originai_v7_invite(w,camps[0],actor,&accepted)==0);
        }
        CHECK(originai_v7_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,28,3,0,&founder)==0);
        CHECK(originai_v7_establish(w,founder,east,4,&camps[1])==0);
        for(unsigned n=0;n<7;n++){
            CHECK(originai_v7_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,22+n,3,0,&actor)==0);
            CHECK(originai_v7_invite(w,camps[1],actor,&accepted)==0);
        }
        unsigned formed=0;
        for(unsigned side=0;side<2;side++){
            uint64_t first=side?founder:1;
            for(actor=first;actor<first+8;actor++){
                uint32_t status=originai_v7_form_council(w,actor,camps[side]);
                CHECK(status==ORIGINAI_V7_OK||status==ORIGINAI_V7_INVALID);
                if(status==ORIGINAI_V7_OK){formed++;break;}
            }
        }
        if(formed!=2){CHECK(originai_v7_close(w)==0);continue;}
        OriginAICouncilV7 council[2];
        OriginAIProgressV7 p;
        unsigned elected=0;
        for(unsigned n=0;n<18;n++){
            CHECK(originai_v7_advance(w,1,UINT32_MAX,&p)==0);
            for(unsigned s=0;s<2;s++){CHECK(originai_v7_council(w,camps[s],&council[s])==0);}
            if(council[0].leader&&council[1].leader&&council[0].members>=3&&council[1].members>=3){elected=1;break;}
        }
        if(!elected){CHECK(originai_v7_close(w)==0);continue;}
        uint64_t leader_a=council[0].leader,leader_b=council[1].leader,id;
        OriginAIEntityV7 a,b;
        CHECK(originai_v7_entity(w,leader_a,&a)==0&&originai_v7_entity(w,leader_b,&b)==0);
        if(a.x!=b.x||a.y!=b.y){
            CHECK(originai_v7_propose_welcome_treaty(w,leader_a,leader_b,&id)==ORIGINAI_V7_INVALID);
            uint32_t reply=0;
            if(originai_v7_offer_travel(w,leader_a,b.x,b.y,&reply)!=0||reply!=1){CHECK(originai_v7_close(w)==0);continue;}
            CHECK(originai_v7_advance(w,1,UINT32_MAX,&p)==0);
            CHECK(originai_v7_entity(w,leader_a,&a)==0&&originai_v7_entity(w,leader_b,&b)==0);
        }
        if(a.x!=b.x||a.y!=b.y){CHECK(originai_v7_close(w)==0);continue;}
        if(originai_v7_propose_welcome_treaty(w,leader_a,leader_b,&id)!=0){CHECK(originai_v7_close(w)==0);continue;}
        OriginAITreatyV7 t;
        CHECK(originai_v7_treaty(w,id,&t)==0);
        if(t.status!=ORIGINAI_V7_TREATY_PENDING){CHECK(originai_v7_close(w)==0);continue;}
        CHECK(!t.active&&t.contact_x==a.x&&t.contact_y==a.y);
        uint32_t ignored=0;(void)originai_v7_offer_travel(w,leader_a,0,0,&ignored);
        CHECK(originai_v7_advance(w,5,UINT32_MAX,&p)==0);
        CHECK(originai_v7_treaty(w,id,&t)==0);
        if(t.status!=ORIGINAI_V7_TREATY_RATIFIED){CHECK(originai_v7_close(w)==0);continue;}
        CHECK(t.active&&t.ratified_present&&t.ends_day==t.ratified_day+180);
        for(unsigned s=0;s<2;s++){
            CHECK(t.votes[s]>t.electorate[s]/2);
            OriginAIVoteV7 vote;
            CHECK(originai_v7_treaty_vote(w,id,s,0,&vote)==0&&vote.voter);
        }
        uint8_t hash[64];
        CHECK(originai_v7_hash(w,hash)==0);
        REPORT("V7_TREATY_OK abi=%s hash=%.*s\n",TEST_ABI,64,(const char*)hash);
        CHECK(originai_v7_close(w)==0);
        return 0;
    }
    REPORT("FAIL v7 no actual ratified treaty fixture\n");return 1;
}

int originai_v7_probe(void){
    CHECK(treaty_probe()==0);
    struct timespec begin,end;struct rusage usage;
    CHECK(clock_gettime(CLOCK_MONOTONIC,&begin)==0);
    CHECK(originai_v7_version()==7&&originai_v6_version()==6);
    OriginAIWorldV7*w=NULL,*copy=NULL;
    uint64_t camp=0;unsigned selected=0;
    OriginAICouncilV7 council;
    OriginAIProgressV7 progress;
    const uint8_t name[]="Camp";
    for(uint64_t seed=1;seed<=50&&!selected;seed++){
        CHECK(originai_v7_create(seed,ORIGINAI_V7_SYNTHETIC_REGION,1,&w)==0);
        CHECK(originai_v7_establish(w,1,name,4,&camp)==0);
        uint64_t id;uint32_t accepted;
        for(unsigned n=0;n<7;n++){
            CHECK(originai_v7_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,22+n,0,0,&id)==0);
            CHECK(originai_v7_invite(w,camp,id,&accepted)==0);
        }
        CHECK(originai_v7_council(w,camp,&council)==0&&!council.present);
        for(id=1;id<=8;id++){
            uint32_t status=originai_v7_form_council(w,id,camp);
            CHECK(status==ORIGINAI_V7_OK||status==ORIGINAI_V7_INVALID);
            if(status==ORIGINAI_V7_OK)break;
        }
        CHECK(originai_v7_council(w,camp,&council)==0);
        if(!council.present){CHECK(originai_v7_close(w)==0);continue;}
        CHECK(council.members==1&&!council.leader&&council.election_present);
        for(unsigned n=0;n<18;n++){
            CHECK(originai_v7_advance(w,1,UINT32_MAX,&progress)==0);
            CHECK(originai_v7_council(w,camp,&council)==0);
            if(!council.leader||council.members<3)continue;
            CHECK(council.last_winner==council.leader&&council.confidence>0&&council.last_votes>council.last_electorate/2);
            OriginAIVoteV7 vote;
            CHECK(originai_v7_election_vote(w,camp,1,0,&vote)==0&&vote.voter&&vote.candidate);
            uint32_t proposed=0;
            for(uint32_t k=0;k<council.members;k++){
                CHECK(originai_v7_council_member(w,camp,k,&id)==0);
                uint32_t yes=originai_v7_propose_policy(w,id,camp,ORIGINAI_V7_POLICY_FOOD_RESERVE);
                CHECK(yes==ORIGINAI_V7_OK||yes==ORIGINAI_V7_INVALID);
                if(yes==ORIGINAI_V7_OK){proposed=1;break;}
            }
            if(!proposed)continue;
            CHECK(originai_v7_council(w,camp,&council)==0&&council.policy==ORIGINAI_V7_POLICY_BALANCED&&council.policy_ballot_present);
            CHECK(originai_v7_advance(w,5,UINT32_MAX,&progress)==0);
            CHECK(originai_v7_council(w,camp,&council)==0);
            if(council.policy==ORIGINAI_V7_POLICY_FOOD_RESERVE){selected=1;break;}
        }
        if(!selected){CHECK(originai_v7_close(w)==0);w=NULL;}
    }
    CHECK(selected&&w&&council.last_policy_adopted&&council.adopted_policies>0);
    OriginAIVoteV7 vote;
    CHECK(originai_v7_policy_vote(w,camp,1,0,&vote)==0&&vote.voter);
    OriginAICouncilEventsV7 events;
    CHECK(originai_v7_council_events(w,&events)==0&&events.counts[ORIGINAI_V7_COUNCIL_FORMED]>0&&events.counts[ORIGINAI_V7_POLICY_ADOPTED]>0&&events.retained<=256);
    OriginAICouncilEventV7 event;
    CHECK(originai_v7_council_event(w,events.newest,&event)==0&&event.id==events.newest);
    OriginAICommunityCultureV7 community;OriginAIPersonCultureV7 person;
    CHECK(originai_v7_community_culture(w,camp,&community)==0);
    CHECK(originai_v7_person_culture(w,1,&person)==0&&person.practices[0].level<=5&&person.practices[1].level<=5);
    uint8_t before[64],after[64];uint32_t size;
    CHECK(originai_v7_hash(w,before)==0&&originai_v7_save(w,ORIGINAI_V7_COMPACT,NULL,0,&size)==0);
    uint8_t*buf=malloc(size);CHECK(buf);
    memset(buf,0xA5,size);CHECK(originai_v7_save(w,ORIGINAI_V7_COMPACT,buf,size-1,&size)==ORIGINAI_V7_CAPACITY&&buf[0]==0xA5);
    CHECK(originai_v7_save(w,ORIGINAI_V7_COMPACT,buf,size,&size)==0&&!memcmp(buf,"OAI7Z",5));
    CHECK(originai_v7_load(buf,size,&copy)==0&&originai_v7_hash(copy,after)==0&&!memcmp(before,after,64));
    OriginAIWorldV6*old=NULL;
    CHECK(originai_v6_load(buf,size,&old)==ORIGINAI_V6_BAD_SAVE&&old==NULL);
    free(buf);CHECK(originai_v7_close(copy)==0&&originai_v7_close(w)==0);
    CHECK(originai_v6_create(7,ORIGINAI_V6_CANONICAL,5,&old)==0);
    CHECK(originai_v6_save(old,ORIGINAI_V6_COMPACT,NULL,0,&size)==0);
    buf=malloc(size);CHECK(buf);
    CHECK(originai_v6_save(old,ORIGINAI_V6_COMPACT,buf,size,&size)==0);
    OriginAIUpgradeV7 receipt;w=NULL;
    CHECK(originai_v7_migrate(buf,size,&w,&receipt)==0&&receipt.source_version==6&&receipt.spatial_version==7);
    CHECK(originai_v6_hash(old,after)==0&&!memcmp(after,receipt.source_hash,64));
    free(buf);CHECK(originai_v6_close(old)==0&&originai_v7_close(w)==0);
    CHECK(clock_gettime(CLOCK_MONOTONIC,&end)==0&&getrusage(RUSAGE_SELF,&usage)==0);
    int64_t elapsed=(int64_t)(end.tv_sec-begin.tv_sec)*1000000000LL+end.tv_nsec-begin.tv_nsec;
    REPORT("V7_OK abi=%s elapsed_ns=%" PRId64 " peak_rss_kib=%ld hash=%.*s\n",TEST_ABI,elapsed,usage.ru_maxrss,64,(const char*)before);
    return 0;
}
#ifndef __ANDROID__
int main(void){return originai_v7_probe();}
#endif

