#include "originai_v17.h"
#include "originai_v16.h"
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
#define CHECK(x) do{if(!(x)){REPORT("FAIL diffusion abi=%s line=%d\n",TEST_ABI,__LINE__);return 1;}}while(0)
static int attempt(const uint8_t*bytes,uint32_t size,uint64_t source,uint64_t carrier,int32_t x,uint8_t hash[64]){
    OriginAIWorldV17*w=NULL,*restored=NULL;uint64_t founder,dest,actor;
    if(originai_v17_load(bytes,size,&w)!=0)return -1;
    const uint8_t name[]="Receiving";
    OriginAIProgressV17 p;
    if(originai_v17_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,25,x,0,&founder)!=0||originai_v17_establish(w,founder,name,9,&dest)!=0)goto no;
    for(unsigned i=0;i<10;i++){
        uint32_t accepted;
        if(originai_v17_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,25,x,0,&actor)!=0||originai_v17_invite(w,dest,actor,&accepted)!=0)goto no;
    }
    for(unsigned k=0;k<2;k++){
        uint32_t r=k?ORIGINAI_V3_FIBER:ORIGINAI_V3_STONE;
        if(originai_v17_gather(w,founder,r,2)!=0||originai_v17_deposit(w,founder,dest,r,2)!=0)goto no;
    }
    unsigned accepted=0;
    for(unsigned d=0;d<4;d++){
        uint32_t reply;
        if(originai_v17_offer_migration(w,carrier,dest,&reply)!=0)goto no;
        if(reply==ORIGINAI_V4_MIGRATION_ACCEPTED){accepted=1;break;}
        if(originai_v17_advance(w,1,UINT32_MAX,&p)!=0)goto no;
    }
    if(!accepted)goto no;
    OriginAIDiffusionSummaryV17 summary;
    OriginAIDiffusionSiteV17 site;
    if(originai_v17_diffusion_summary(w,&summary)!=0||summary.enabled||summary.adopted)goto no;
    if(originai_v17_set_survey_diffusion(w,2)!=ORIGINAI_V17_INVALID||originai_v17_set_survey_diffusion(w,1)!=0)goto no;
    for(unsigned d=0;d<24;d++){
        if(originai_v17_advance(w,1,UINT32_MAX,&p)!=0||originai_v17_diffusion_site(w,dest,&site)!=0)goto no;
        if(site.adopted)break;
    }
    if(!site.adopted)goto no;
    OriginAISettlementV17 st;OriginAISurveyTechnologyV17 orig;
    uint32_t before,after;
    if(site.source!=source||site.carrier!=carrier||!site.research||site.learner==carrier||!site.learner||
       !(site.migration_started<site.arrived_day&&site.arrived_day<site.demonstrated_day&&site.demonstrated_day<site.learned_day&&site.effective_day==site.learned_day+1)||
       originai_v17_settlement(w,dest,&st)!=0||st.stock[ORIGINAI_V3_STONE]!=1||st.stock[ORIGINAI_V3_FIBER]!=1||
       originai_v17_survey_technology(w,dest,&orig)!=0||orig.present||
       originai_v17_effective_survey_days(w,dest,site.learned_day,&before)!=0||before!=2||
       originai_v17_effective_survey_days(w,dest,site.effective_day,&after)!=0||after!=1||
       originai_v17_diffusion_summary(w,&summary)!=0||!summary.adopted){originai_v17_close(w);return -1;}
    uint32_t len=0;
    if(originai_v17_save(w,ORIGINAI_V17_COMPACT,NULL,0,&len)!=0){originai_v17_close(w);return -1;}
    uint8_t*buf=malloc(len);if(!buf){originai_v17_close(w);return -1;}
    OriginAIWorldV16*old=NULL;uint8_t other[64];
    int equal=originai_v17_save(w,ORIGINAI_V17_COMPACT,buf,len,&len)==0&&!memcmp(buf,"OAI18D",6)&&
      originai_v16_load(buf,len,&old)!=0&&old==NULL&&originai_v17_load(buf,len,&restored)==0&&
      originai_v17_hash(w,hash)==0&&originai_v17_hash(restored,other)==0&&!memcmp(hash,other,64);
    free(buf);if(restored)originai_v17_close(restored);originai_v17_close(w);
    return equal?1:-1;
no:
    originai_v17_close(w);return 0;
}
int originai_v17_probe(void){
    CHECK(originai_v17_version()==17);
    const uint8_t name[]="Camp";
    for(uint64_t seed=1;seed<=48;seed++){
        OriginAIWorldV17*w=NULL;uint64_t source,actor,actors[10]={1};unsigned members=1;
        CHECK(originai_v17_create(seed,ORIGINAI_V17_SYNTHETIC_REGION,1,&w)==0);
        CHECK(originai_v17_establish(w,1,name,4,&source)==0);
        for(unsigned n=0;n<9;n++){
            uint32_t accepted;
            CHECK(originai_v17_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,22+n,0,0,&actor)==0);
            CHECK(originai_v17_invite(w,source,actor,&accepted)==0);
            if(accepted)actors[members++]=actor;
        }
        unsigned configured=0;
        for(unsigned n=0;n<members;n++){
            actor=actors[n];
            if(originai_v17_configure_science_agenda(w,actor,source,2,0,ORIGINAI_V3_STONE)==0){
                CHECK(originai_v17_gather(w,actor,ORIGINAI_V3_STONE,2)==0&&originai_v17_gather(w,actor,ORIGINAI_V3_FIBER,2)==0);
                CHECK(originai_v17_deposit(w,actor,source,ORIGINAI_V3_STONE,2)==0&&originai_v17_deposit(w,actor,source,ORIGINAI_V3_FIBER,2)==0);
                configured=1;break;
            }
        }
        if(!configured){CHECK(originai_v17_close(w)==0);continue;}
        OriginAIProgressV17 p;OriginAISurveyTechnologyV17 tech;
        unsigned done=0;
        for(unsigned n=0;n<70;n++){
            CHECK(originai_v17_advance(w,1,UINT32_MAX,&p)==0);
            CHECK(originai_v17_survey_technology(w,source,&tech)==0);
            if(tech.present){done=1;break;}
        }
        if(!done){CHECK(originai_v17_close(w)==0);continue;}
        OriginAIResearchV17 research;
        CHECK(originai_v17_research(w,tech.research,&research)==0&&research.status==ORIGINAI_V17_RESEARCH_VALIDATED);
        uint32_t size=0;CHECK(originai_v17_save(w,ORIGINAI_V17_COMPACT,NULL,0,&size)==0);
        uint8_t*buf=malloc(size);CHECK(buf);CHECK(originai_v17_save(w,ORIGINAI_V17_COMPACT,buf,size,&size)==0);
        CHECK(originai_v17_close(w)==0);
        uint64_t carriers[]={research.lead,research.validator,research.trial_workers[0],research.trial_workers[1]};
        int32_t targets[]={4,6,8,10,-4,-6};
        for(unsigned k=0;k<4;k++)for(unsigned j=0;j<6;j++){
            if(!carriers[k])continue;
            uint8_t hash[64];int result=attempt(buf,size,source,carriers[k],targets[j],hash);
            if(result<0){free(buf);CHECK(0);}
            if(result>0){
                free(buf);REPORT("DIFFUSION_V17_OK abi=%s hash=%.*s\n",TEST_ABI,64,(const char*)hash);return 0;
            }
        }
        free(buf);
    }
    REPORT("FAIL no real autonomous diffusion fixture abi=%s\n",TEST_ABI);return 1;
}
#ifndef __ANDROID__
int main(void){return originai_v17_probe();}
#endif

