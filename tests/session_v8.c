#define _POSIX_C_SOURCE 200809L
#include "originai_v7.h"
#include "originai_v8.h"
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
#define CHECK(x) do{if(!(x)){REPORT("FAIL v8 abi=%s line=%d\n",TEST_ABI,__LINE__);return 1;}}while(0)
_Static_assert(offsetof(OriginAIObservationV8,x)==40,"survey observation ABI");
_Static_assert(offsetof(OriginAIResearchV8,observations)==24,"research observation IDs ABI");
/* Insert before originai_v8_probe, invoke CHECK(agenda_probe()==0).
 * No manual expedition/research offer or personal supply setup in this fixture. */
static int agenda_probe(void){
    const uint8_t name[]="Camp";
    for(uint64_t seed=1;seed<=40;seed++){
        OriginAIWorldV8*w=NULL;uint64_t camp,actor,actors[10]={1};
        unsigned members=1;
        uint32_t accepted;
        CHECK(originai_v8_create(seed,ORIGINAI_V8_SYNTHETIC_REGION,1,&w)==0);
        CHECK(originai_v8_establish(w,1,name,4,&camp)==0);
        for(unsigned n=0;n<9;n++){
            CHECK(originai_v8_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,22+n,0,0,&actor)==0);
            CHECK(originai_v8_invite(w,camp,actor,&accepted)==0);
            if(accepted)actors[members++]=actor;
        }
        OriginAIScienceAgendaV8 agenda;
        CHECK(originai_v8_science_agenda(w,camp,&agenda)==0&&!agenda.present);
        unsigned configured=0;
        for(unsigned n=0;n<members;n++){
            actor=actors[n];
            uint32_t status=originai_v8_configure_science_agenda(w,actor,camp,2,0,ORIGINAI_V3_STONE);
            CHECK(status==ORIGINAI_V8_OK||status==ORIGINAI_V8_INVALID);
            if(status==ORIGINAI_V8_OK){
                CHECK(originai_v8_gather(w,actor,ORIGINAI_V3_STONE,2)==0&&originai_v8_gather(w,actor,ORIGINAI_V3_FIBER,2)==0);
                CHECK(originai_v8_deposit(w,actor,camp,ORIGINAI_V3_STONE,2)==0&&originai_v8_deposit(w,actor,camp,ORIGINAI_V3_FIBER,2)==0);
                configured=1;break;
            }
        }
        if(!configured){CHECK(originai_v8_close(w)==0);continue;}
        uint32_t count=99;
        CHECK(originai_v8_science_agenda(w,camp,&agenda)==0&&agenda.present&&agenda.target_x==2&&agenda.resource==ORIGINAI_V3_STONE);
        CHECK(originai_v8_expedition_count(w,&count)==0&&count==0);
        CHECK(originai_v8_archive_count(w,camp,&count)==0&&count==0);
        OriginAIProgressV8 p;OriginAISurveyTechnologyV8 tech;unsigned done=0;
        for(unsigned n=0;n<70;n++){
            CHECK(originai_v8_advance(w,1,UINT32_MAX,&p)==0);
            CHECK(originai_v8_survey_technology(w,camp,&tech)==0);
            if(tech.present){done=1;break;}
        }
        if(!done){CHECK(originai_v8_close(w)==0);continue;}
        CHECK(tech.survey_days==1&&originai_v8_archive_count(w,camp,&count)==0&&count>=2);
        OriginAIResearchV8 research;
        CHECK(originai_v8_research(w,tech.research,&research)==0&&research.status==ORIGINAI_V8_RESEARCH_VALIDATED);
        OriginAIExpeditionV8 exp[2];
        for(unsigned k=0;k<2;k++){
            CHECK(originai_v8_expedition(w,research.observations[k],&exp[k])==0&&exp[k].status==ORIGINAI_V8_EXPEDITION_COMPLETED);
            CHECK(exp[k].initial_food>=exp[k].supply_required&&exp[k].initial_water>=exp[k].supply_required&&exp[k].food_used>0&&exp[k].water_used>0);
        }
        CHECK(exp[0].actor!=exp[1].actor);
        uint8_t hash[64];CHECK(originai_v8_hash(w,hash)==0);
        REPORT("V8_AGENDA_OK abi=%s hash=%.*s\n",TEST_ABI,64,(const char*)hash);
        CHECK(originai_v8_close(w)==0);
        return 0;
    }
    REPORT("FAIL v8 no autonomous agenda fixture\n");return 1;
}

static int footpath_probe(void){
    for(uint64_t seed=1;seed<=24;seed++){
        OriginAIWorldV8*w=NULL;
        CHECK(originai_v8_create(seed,ORIGINAI_V8_SYNTHETIC_REGION,1,&w)==0);
        uint32_t base=0,status=originai_v8_footpath_cost(w,33,0,34,0,&base);
        if(status!=0||base<2){CHECK(originai_v8_close(w)==0);continue;}
        OriginAITrailSummaryV8 summary;OriginAITrailEdgeV8 edge;
        CHECK(originai_v8_footpath_summary(w,&summary)==0&&!summary.enabled);
        CHECK(originai_v8_enable_footpaths(w)==0);
        CHECK(originai_v8_footpath(w,33,0,34,0,&edge)==0&&!edge.present);
        unsigned consent=0;
        for(unsigned n=0;n<30;n++){
            uint64_t actor;uint32_t reply;
            CHECK(originai_v8_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,25,33,0,&actor)==0);
            CHECK(originai_v8_offer_travel(w,actor,34,0,&reply)==0);
            consent+=(reply==ORIGINAI_V3_TRAVEL_ACCEPTED);
        }
        CHECK(originai_v8_footpath(w,33,0,34,0,&edge)==0&&!edge.present);
        if(consent<8){CHECK(originai_v8_close(w)==0);continue;}
        OriginAIProgressV8 progress;
        CHECK(originai_v8_advance(w,1,UINT32_MAX,&progress)==0);
        CHECK(originai_v8_footpath(w,33,0,34,0,&edge)==0);
        if(!edge.present||edge.traversals<8){CHECK(originai_v8_close(w)==0);continue;}
        uint32_t reduced;
        CHECK(originai_v8_footpath_cost(w,33,0,34,0,&reduced)==0&&reduced==base-1);
        CHECK(originai_v8_footpath_summary(w,&summary)==0&&summary.enabled&&summary.established_edges&&summary.total_steps>=edge.traversals);
        uint8_t hash[64];CHECK(originai_v8_hash(w,hash)==0);
        REPORT("V8_TRAIL_OK abi=%s hash=%.*s\n",TEST_ABI,64,(const char*)hash);
        CHECK(originai_v8_close(w)==0);return 0;
    }
    REPORT("FAIL v8 no actual traversed footpath fixture\n");return 1;
}

int originai_v8_probe(void){
    CHECK(agenda_probe()==0);CHECK(footpath_probe()==0);
    struct timespec begin,end;struct rusage usage;
    CHECK(clock_gettime(CLOCK_MONOTONIC,&begin)==0);
    CHECK(originai_v8_version()==8&&originai_v7_version()==7);
    OriginAIWorldV8*w=NULL,*copy=NULL;
    uint64_t camp=0,ids[2]={0},research=0;
    unsigned selected=0;
    const uint8_t name[]="Camp";
    for(uint64_t seed=1;seed<=48&&!selected;seed++){
        CHECK(originai_v8_create(seed,ORIGINAI_V8_SYNTHETIC_REGION,1,&w)==0);
        CHECK(originai_v8_establish(w,1,name,4,&camp)==0);
        uint64_t actors[10]={1},a;unsigned members=1;
        uint32_t accepted;
        for(unsigned n=0;n<9;n++){
            CHECK(originai_v8_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,22+n,0,0,&a)==0);
            CHECK(originai_v8_invite(w,camp,a,&accepted)==0);
            if(accepted)actors[members++]=a;
        }
        unsigned launched=0;
        OriginAIExpeditionV8 expedition;
        for(unsigned n=0;n<members&&launched<2;n++){
            a=actors[n];
            CHECK(originai_v8_gather(w,a,ORIGINAI_V3_FOOD,8)==0&&originai_v8_gather(w,a,ORIGINAI_V3_WATER,8)==0);
            uint64_t id;
            uint32_t status=originai_v8_offer_expedition(w,a,2,0,ORIGINAI_V3_STONE,&id);
            CHECK(status==ORIGINAI_V8_OK||status==ORIGINAI_V8_INVALID||status==ORIGINAI_V8_NO_ROUTE||status==ORIGINAI_V8_INSUFFICIENT);
            if(status!=ORIGINAI_V8_OK)continue;
            CHECK(originai_v8_expedition(w,id,&expedition)==0);
            if(expedition.status==ORIGINAI_V8_EXPEDITION_OUTBOUND){CHECK(!expedition.observation.present&&expedition.supply_required>0);ids[launched++]=id;}
        }
        if(launched!=2){CHECK(originai_v8_close(w)==0);continue;}
        uint32_t count=99;
        CHECK(originai_v8_archive_count(w,camp,&count)==0&&count==0);
        OriginAIProgressV8 p;
        unsigned returned=0;
        for(unsigned d=0;d<16;d++){
            CHECK(originai_v8_advance(w,1,UINT32_MAX,&p)==0);
            CHECK(originai_v8_archive_count(w,camp,&count)==0);
            if(count>=2){returned=1;break;}
        }
        if(!returned){CHECK(originai_v8_close(w)==0);continue;}
        OriginAIObservationV8 o[2];
        for(unsigned k=0;k<2;k++){
            CHECK(originai_v8_expedition(w,ids[k],&expedition)==0);
            if(expedition.status!=ORIGINAI_V8_EXPEDITION_COMPLETED){returned=0;break;}
            CHECK(expedition.required_survey_days==2&&expedition.survey_progress==2&&expedition.food_used>=3&&expedition.water_used>=3);
            CHECK(expedition.observation.present&&expedition.observation.available>0&&expedition.observation.available<=expedition.observation.capacity);
            CHECK(expedition.ended_day>expedition.observation.day&&expedition.observation.day>=expedition.arrived_day+2);
            CHECK(originai_v8_archive_observation(w,camp,k,&o[k])==0&&o[k].present);
        }
        if(!returned){CHECK(originai_v8_close(w)==0);continue;}
        CHECK(o[0].observer!=o[1].observer);
        unsigned materials=0,proposed=0;
        for(unsigned n=0;n<members&&!proposed;n++){
            a=actors[n];OriginAIEntityV8 e;
            CHECK(originai_v8_entity(w,a,&e)==0);
            if(e.life!=1||e.x||e.y||e.health<60||e.fatigue>70)continue;
            if(!materials){
                CHECK(originai_v8_gather(w,a,ORIGINAI_V3_STONE,2)==0&&originai_v8_gather(w,a,ORIGINAI_V3_FIBER,2)==0);
                if(originai_v8_deposit(w,a,camp,ORIGINAI_V3_STONE,2)!=0){continue;}
                CHECK(originai_v8_deposit(w,a,camp,ORIGINAI_V3_FIBER,2)==0);materials=1;
            }
            uint32_t status=originai_v8_propose_survey_research(w,a,camp,ids[0],ids[1],&research);
            CHECK(status==ORIGINAI_V8_OK||status==ORIGINAI_V8_INVALID);
            if(status==ORIGINAI_V8_OK)proposed=1;
        }
        if(!proposed){CHECK(originai_v8_close(w)==0);continue;}
        OriginAIResearchV8 r;
        CHECK(originai_v8_research(w,research,&r)==0&&r.status==ORIGINAI_V8_RESEARCH_OPEN&&r.reserved[ORIGINAI_V3_STONE]==2&&r.reserved[ORIGINAI_V3_FIBER]==2);
        for(unsigned n=0;n<31;n++){
            CHECK(originai_v8_advance(w,1,UINT32_MAX,&p)==0);
            CHECK(originai_v8_research(w,research,&r)==0);
            if(r.status!=ORIGINAI_V8_RESEARCH_OPEN)break;
        }
        if(r.status!=ORIGINAI_V8_RESEARCH_VALIDATED){CHECK(originai_v8_close(w)==0);continue;}
        CHECK(r.progress==4&&r.ended_day>=r.posted_day+4&&r.trial_present==3);
        CHECK(r.validator&&r.validator!=r.lead&&r.validator!=r.trial_workers[0]&&r.validator!=r.trial_workers[1]);
        OriginAISurveyTechnologyV8 technology;
        CHECK(originai_v8_survey_technology(w,camp,&technology)==0&&technology.present&&technology.survey_days==1&&technology.research==research);
        selected=1;
    }
    CHECK(selected&&w);
    uint8_t before[64],after[64];uint32_t size;
    CHECK(originai_v8_hash(w,before)==0&&originai_v8_save(w,ORIGINAI_V8_COMPACT,NULL,0,&size)==0);
    uint8_t *buf=malloc(size);CHECK(buf);
    memset(buf,0xA5,size);CHECK(originai_v8_save(w,ORIGINAI_V8_COMPACT,buf,size-1,&size)==ORIGINAI_V8_CAPACITY&&buf[0]==0xA5);
    CHECK(originai_v8_save(w,ORIGINAI_V8_COMPACT,buf,size,&size)==0&&!memcmp(buf,"OAI8Z",5));
    CHECK(originai_v8_load(buf,size,&copy)==0&&originai_v8_hash(copy,after)==0&&!memcmp(before,after,64));
    OriginAIWorldV7 *old=NULL;CHECK(originai_v7_load(buf,size,&old)==ORIGINAI_V7_BAD_SAVE&&old==NULL);
    free(buf);CHECK(originai_v8_close(copy)==0&&originai_v8_close(w)==0);
    CHECK(originai_v7_create(7,ORIGINAI_V7_CANONICAL,5,&old)==0);
    CHECK(originai_v7_save(old,ORIGINAI_V7_COMPACT,NULL,0,&size)==0);
    buf=malloc(size);CHECK(buf);
    CHECK(originai_v7_save(old,ORIGINAI_V7_COMPACT,buf,size,&size)==0);
    OriginAIUpgradeV8 receipt;w=NULL;
    CHECK(originai_v8_migrate(buf,size,&w,&receipt)==0&&receipt.source_version==7&&receipt.spatial_version==8);
    CHECK(originai_v7_hash(old,after)==0&&!memcmp(after,receipt.source_hash,64));
    free(buf);CHECK(originai_v7_close(old)==0&&originai_v8_close(w)==0);
    CHECK(clock_gettime(CLOCK_MONOTONIC,&end)==0&&getrusage(RUSAGE_SELF,&usage)==0);
    int64_t elapsed=(int64_t)(end.tv_sec-begin.tv_sec)*1000000000LL+end.tv_nsec-begin.tv_nsec;
    REPORT("V8_OK abi=%s elapsed_ns=%" PRId64 " peak_rss_kib=%ld hash=%.*s\n",TEST_ABI,elapsed,usage.ru_maxrss,64,(const char*)before);
    return 0;
}
#ifndef __ANDROID__
int main(void){return originai_v8_probe();}
#endif
