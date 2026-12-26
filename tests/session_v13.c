#include "originai_v13.h"
#include "originai_v12.h"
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
#define CHECK(x) do{if(!(x)){REPORT("FAIL medical aid abi=%s line=%d\n",TEST_ABI,__LINE__);return 1;}}while(0)
static void supply(OriginAIWorldV13*w,uint64_t actor){
    OriginAIEntityV13 a;
    if(originai_v13_entity(w,actor,&a)||a.life!=ORIGINAI_V3_ALIVE)return;
    if(a.inventory[ORIGINAI_V3_FOOD]<4)(void)originai_v13_gather(w,actor,ORIGINAI_V3_FOOD,6);
    if(a.inventory[ORIGINAI_V3_WATER]<4)(void)originai_v13_gather(w,actor,ORIGINAI_V3_WATER,6);
    if(a.inventory[ORIGINAI_V3_MEDICINE]<2)(void)originai_v13_gather(w,actor,ORIGINAI_V3_MEDICINE,4);
}
int originai_v13_probe(void){
    CHECK(originai_v13_version()==13);
    OriginAIWorldV13*w=NULL,*copy=NULL;
    CHECK(originai_v13_create(7,ORIGINAI_V13_CANONICAL,5,&w)==0);
    OriginAIMedicalAidSummaryV13 summary;
    CHECK(originai_v13_medical_aid_summary(w,&summary)==0&&summary.total==0&&summary.retained==0);
    CHECK(originai_v13_medical_aid_summary(w,NULL)==ORIGINAI_V13_INVALID);
    OriginAIMedicalDonorV13 none;
    CHECK(originai_v13_medical_donor(w,1,&none)==0&&!none.present);
    OriginAIMedicalAidEventV13 event;
    CHECK(originai_v13_medical_aid_event(w,1,&event)==ORIGINAI_V13_INVALID);
    CHECK(originai_v13_close(w)==0);w=NULL;
    /* All injury/illness and choices come from actual simulated weather,
       survival and contact. No test-only setter or snapshot injection. */
    uint32_t completed=0;int found=0;
    for(uint64_t seed=1;seed<=32&&!found;seed++){
        CHECK(originai_v13_create(seed,ORIGINAI_V13_SYNTHETIC_REGION,64,&w)==0);
        int32_t x=0,y=0;int coast=0;
        for(int32_t cx=-6;cx<=6&&!coast;cx++)for(int32_t cy=-6;cy<=6&&!coast;cy++){
            OriginAIChunkV13 c;CHECK(originai_v13_chunk(w,cx,cy,&c)==0);
            if(c.terrain==9||c.terrain==7){x=cx*32;y=cy*32;coast=1;}
        }
        if(!coast){CHECK(originai_v13_close(w)==0);w=NULL;continue;}
        uint64_t site=0;const uint8_t name[]="Aid coast";
        for(unsigned j=0;j<12;j++){
            uint64_t actor=0;CHECK(originai_v13_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,26,x,y,&actor)==0&&actor==65+j);
            if(j==0)CHECK(originai_v13_establish(w,actor,name,(uint32_t)sizeof(name)-1,&site)==0);
            else{uint32_t accepted=0;(void)originai_v13_invite(w,site,actor,&accepted);}
        }
        for(unsigned day=1;day<=100;day++){
            // Optional pre-stocked caregivers; each unit is gathered through
            // the actual inventory and environmental resource ledger.
            for(uint64_t a=2;a<=76;a+=2)supply(w,a);
            OriginAIProgressV13 p;CHECK(originai_v13_advance(w,1,UINT32_MAX,&p)==0);
            completed=p.core.completed_day;
            CHECK(originai_v13_medical_aid_summary(w,&summary)==0);
            if(summary.total){found=1;break;}
            if(completed<day)break;
        }
        if(!found){CHECK(originai_v13_close(w)==0);w=NULL;}
    }
    CHECK(found&&w&&summary.total>=1&&summary.retained>=1);
    CHECK(originai_v13_medical_aid_event(w,summary.newest_event,&event)==0&&event.day==completed&&event.donor!=event.patient&&event.donor_before>=2&&(event.injury_before>=24||event.illness_before>=24));
    OriginAIMedicalDonorV13 donor;
    CHECK(originai_v13_medical_donor(w,event.donor,&donor)==0&&donor.present&&donor.donated>=1&&donor.last_day>=event.day);
    OriginAIMedicalVitalsV13 patient;
    CHECK(originai_v13_medical_vitals(w,event.patient,&patient)==0&&patient.day==event.day&&patient.medicine_used);
    uint8_t hash[64],restored[64];uint32_t len=0;
    CHECK(originai_v13_hash(w,hash)==0&&originai_v13_save(w,ORIGINAI_V13_COMPACT,NULL,0,&len)==0);
    uint8_t*b=malloc(len);CHECK(b);
    CHECK(originai_v13_save(w,ORIGINAI_V13_COMPACT,b,len,&len)==0&&!memcmp(b,"OAI14D",6));
    OriginAIWorldV12*old=NULL;CHECK(originai_v12_load(b,len,&old)!=0&&old==NULL);
    CHECK(originai_v13_load(b,len,&copy)==0&&originai_v13_hash(copy,restored)==0&&!memcmp(hash,restored,64));free(b);
    OriginAIMedicalAidSummaryV13 again;CHECK(originai_v13_medical_aid_summary(copy,&again)==0&&again.total==summary.total&&again.newest_event==summary.newest_event);
    CHECK(originai_v13_close(copy)==0&&originai_v13_close(w)==0);
    REPORT("MEDICAL_AID_V13_OK abi=%s day=%u hash=%.*s\n",TEST_ABI,completed,64,(const char*)hash);
    return 0;
}


#ifndef __ANDROID__
int main(void){return originai_v13_probe();}
#endif
