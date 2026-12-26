#define _POSIX_C_SOURCE 200809L
#include "originai_v8.h"
#include "originai_v9.h"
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
#define CHECK(x) do{if(!(x)){REPORT("FAIL v9 abi=%s line=%d\n",TEST_ABI,__LINE__);return 1;}}while(0)
_Static_assert(offsetof(OriginAIEcologyV9,effective_capacity)==24,"ecology capacity ABI");
_Static_assert(offsetof(OriginAIDiseaseV9,stage)==24,"disease stage ABI");
static int disease_probe(void){
    const uint8_t name[]="Camp";
    for(uint64_t seed=1;seed<=24;seed++){
        OriginAIWorldV9*w=NULL;CHECK(originai_v9_create(seed,ORIGINAI_V9_SYNTHETIC_REGION,1,&w)==0);
        int32_t tx=0,ty=0;unsigned found=0;
        for(int32_t x=-5;x<=5&&!found;x++)for(int32_t y=-5;y<=5&&!found;y++){
            OriginAIChunkV9 chunk;CHECK(originai_v9_chunk(w,x,y,&chunk)==0);
            if(chunk.terrain==7||chunk.terrain==9){tx=x*32;ty=y*32;found=1;}
        }
        if(!found){CHECK(originai_v9_close(w)==0);continue;}
        uint64_t founder,camp,actor;
        CHECK(originai_v9_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,25,tx,ty,&founder)==0);
        CHECK(originai_v9_establish(w,founder,name,4,&camp)==0);
        uint32_t accepted;
        for(unsigned n=0;n<18;n++){
            CHECK(originai_v9_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,20+n,tx,ty,&actor)==0);
            CHECK(originai_v9_invite(w,camp,actor,&accepted)==0);
        }
        CHECK(originai_v9_retire_synthetic(w,1)==0);
        OriginAIProgressV9 p;CHECK(originai_v9_advance(w,70,UINT32_MAX,&p)==0);
        OriginAIDiseaseEventsV9 d;CHECK(originai_v9_disease_events(w,&d)==0);
        if(!d.counts[ORIGINAI_V9_EVENT_ENV_EXPOSED]||!d.counts[ORIGINAI_V9_EVENT_CONTACT_EXPOSED]||!d.counts[ORIGINAI_V9_EVENT_RECOVERED]||
           !d.counts[ORIGINAI_V9_EVENT_IMMUNITY_ENDED]||!d.counts[ORIGINAI_V9_EVENT_TREATED]){CHECK(originai_v9_close(w)==0);continue;}
        OriginAIDiseasePopulationV9 disease;OriginAIPopulationV9 population;
        CHECK(originai_v9_disease_population(w,&disease)==0&&originai_v9_population(w,&population)==0);
        CHECK(disease.stages[0]+disease.stages[1]+disease.stages[2]+disease.stages[3]==population.living_humans);
        OriginAIDiseaseEventV9 event;CHECK(d.retained<=256&&d.newest&&originai_v9_disease_event(w,d.newest,&event)==0);
        for(uint64_t id=2;id<=20;id++){
            OriginAIEntityV9 entity;CHECK(originai_v9_entity(w,id,&entity)==0);
            if(entity.life==1){OriginAIDiseaseV9 case_state;CHECK(originai_v9_disease(w,id,&case_state)==0&&case_state.stage>=1&&case_state.stage<=4);}
        }
        uint8_t hash[64];CHECK(originai_v9_hash(w,hash)==0);
        REPORT("V9_DISEASE_OK abi=%s hash=%.*s\n",TEST_ABI,64,(const char*)hash);
        CHECK(originai_v9_close(w)==0);return 0;
    }
    REPORT("FAIL v9 no actual fictional SEIR fixture\n");return 1;
}
static uint64_t onsite(OriginAIWorldV9*w,uint64_t camp,uint32_t member_mask){
    OriginAISettlementV9 s;if(originai_v9_settlement(w,camp,&s)!=0)return 0;
    for(uint64_t id=1;id<=4;id++){
        if(!(member_mask&(1u<<(id-1))))continue;
        OriginAIEntityV9 e;
        if(originai_v9_entity(w,id,&e)==0&&e.life==1&&e.x==s.x&&e.y==s.y)return id;
    }
    return 0;
}
/* Insert above originai_v9_probe() in tests/session_v9.c;
 * call CHECK(checkpoint_probe()==0) from host main probe; on Android shell
 * supply ORIGINAI_CHECKPOINT_DIR=/data/local/tmp, APK harness must supply
 * app-private cache/files directory instead. No implicit Android write path.
 */
#include <unistd.h>
#include <sys/stat.h>
static int checkpoint_probe(void){
    const char *base=getenv("ORIGINAI_CHECKPOINT_DIR");
#ifndef __ANDROID__
    if(!base)base=getenv("TMPDIR");
    if(!base)base="/tmp";
#endif
    CHECK(base&&*base);
    char dir[4096],path[4096];
    int n=snprintf(dir,sizeof(dir),"%s/originai-checkpoint-XXXXXX",base);
    CHECK(n>0&&(size_t)n<sizeof(dir)&&mkdtemp(dir)!=NULL);
    const uint32_t len=(uint32_t)strlen(dir);
    const uint8_t *p=(const uint8_t*)dir;
    OriginAIWorldV9 *w=NULL,*copy=NULL;
    OriginAICheckpointReportV9 r;
    uint8_t old_hash[64],new_hash[64],read_hash[64];
    CHECK(originai_v9_create(7,ORIGINAI_V9_SYNTHETIC_REGION,5,&w)==0);
    CHECK(originai_v9_hash(w,old_hash)==0);
    CHECK(originai_v9_checkpoint_save(w,p,len,&r)==0&&r.selected_present&&r.selected_slot==0&&r.selected.generation==1);
    CHECK(!memcmp(r.selected.state_hash,old_hash,64));
    OriginAIProgressV9 progress;
    CHECK(originai_v9_advance(w,3,UINT32_MAX,&progress)==0&&originai_v9_hash(w,new_hash)==0);
    CHECK(memcmp(old_hash,new_hash,64)!=0);
    CHECK(originai_v9_checkpoint_save(w,p,len,&r)==0&&r.selected_slot==1&&r.selected.generation==2&&r.prior_generation==1);
    CHECK(originai_v9_checkpoint_inspect(p,len,&r)==0&&r.slots[0].status==1&&r.slots[1].status==1);
    CHECK(originai_v9_checkpoint_load(p,len,&copy,&r)==0&&r.selected_slot==1&&!r.invalid_peer);
    CHECK(originai_v9_hash(copy,read_hash)==0&&!memcmp(read_hash,new_hash,64)&&originai_v9_close(copy)==0);copy=NULL;
    n=snprintf(path,sizeof(path),"%s/checkpoint-b.oai9c",dir);
    CHECK(n>0&&(size_t)n<sizeof(path));
    FILE *file=fopen(path,"r+b");CHECK(file&&fseek(file,32,SEEK_SET)==0);
    int ch=fgetc(file);CHECK(ch!=EOF&&fseek(file,32,SEEK_SET)==0&&fputc(ch^1,file)!=EOF&&fclose(file)==0);
    CHECK(originai_v9_checkpoint_load(p,len,&copy,&r)==0&&r.selected_slot==0&&r.invalid_peer&&r.slots[1].status==2&&r.slots[1].reason==3);
    CHECK(originai_v9_hash(copy,read_hash)==0&&!memcmp(read_hash,old_hash,64)&&originai_v9_close(copy)==0);copy=NULL;
    CHECK(originai_v9_checkpoint_save(w,p,len,&r)==0&&r.selected.generation==2&&r.selected_slot==1);
    CHECK(originai_v9_checkpoint_load(p,len,&copy,&r)==0&&originai_v9_hash(copy,read_hash)==0&&!memcmp(read_hash,new_hash,64));
    CHECK(originai_v9_close(copy)==0&&originai_v9_close(w)==0);
    const char *files[]={"checkpoint-a.oai9c","checkpoint-b.oai9c","checkpoint.lock"};
    for(size_t i=0;i<sizeof(files)/sizeof(files[0]);i++){
        n=snprintf(path,sizeof(path),"%s/%s",dir,files[i]);
        CHECK(n>0&&(size_t)n<sizeof(path)&&unlink(path)==0);
    }
    CHECK(rmdir(dir)==0);
    REPORT("V9_CHECKPOINT_OK abi=%s hash=%.*s\n",TEST_ABI,64,(const char*)new_hash);
    return 0;
}

int originai_v9_probe(void){
    CHECK(checkpoint_probe()==0);
    struct timespec begin,end;struct rusage usage;
    CHECK(clock_gettime(CLOCK_MONOTONIC,&begin)==0&&originai_v9_version()==9&&originai_v8_version()==8);
    OriginAIWorldV9*w=NULL,*copy=NULL;
    CHECK(originai_v9_create(7,ORIGINAI_V9_SYNTHETIC_REGION,1,&w)==0);
    OriginAIEcologyV9 before,after;
    CHECK(originai_v9_ecology(w,0,0,&before)==0&&!before.known&&before.vegetation==1000&&before.wildlife_support==1000);
    CHECK(originai_v9_gather(w,1,ORIGINAI_V3_WOOD,80)==0);
    uint8_t hash[64],check_hash[64];CHECK(originai_v9_hash(w,hash)==0);
    CHECK(originai_v9_ecology(w,0,0,&after)==0&&after.known&&after.vegetation<1000&&after.wildlife_support<1000);
    CHECK(after.available[ORIGINAI_V3_WOOD]==before.available[ORIGINAI_V3_WOOD]-80&&after.harvested_since[ORIGINAI_V3_WOOD]==80);
    CHECK(after.effective_capacity[ORIGINAI_V3_WOOD]<after.available[ORIGINAI_V3_WOOD]);
    CHECK(originai_v9_hash(w,check_hash)==0&&!memcmp(hash,check_hash,64));
    CHECK(originai_v9_close(w)==0&&disease_probe()==0);
    CHECK(originai_v9_create(7,ORIGINAI_V9_SYNTHETIC_REGION,4,&w)==0);
    const uint8_t name[]="Camp";uint64_t camp,job;uint32_t members=1,accepted;
    CHECK(originai_v9_establish(w,1,name,4,&camp)==0);
    for(uint64_t actor=2;actor<=4;actor++){CHECK(originai_v9_invite(w,camp,actor,&accepted)==0);if(accepted)members|=1u<<(actor-1);}
    uint32_t resources[]={ORIGINAI_V3_WOOD,ORIGINAI_V3_STONE,ORIGINAI_V3_FIBER,ORIGINAI_V3_WATER};
    uint32_t quantities[]={5,1,1,2};
    for(unsigned i=0;i<4;i++){CHECK(originai_v9_gather(w,1,resources[i],quantities[i])==0&&originai_v9_deposit(w,1,camp,resources[i],quantities[i])==0);}
    uint32_t recipes[]={ORIGINAI_V9_RECIPE_TOOL,ORIGINAI_V9_RECIPE_SPLIT_TIMBER,ORIGINAI_V9_RECIPE_SPLIT_TIMBER,ORIGINAI_V9_RECIPE_RECOVER_FUEL,ORIGINAI_V9_RECIPE_TREAT_WATER};
    OriginAIProgressV9 p;
    for(unsigned i=0;i<5;i++){
        uint64_t actor=onsite(w,camp,members);CHECK(actor);
        CHECK(originai_v9_offer_processing(w,actor,camp,recipes[i],100,&job)==0);
        OriginAIProcessingV9 process;unsigned done=0;
        for(unsigned day=0;day<180;day++){
            CHECK(originai_v9_processing(w,job,&process)==0);
            if(process.state==ORIGINAI_V9_PROCESS_COMPLETE){done=1;break;}
            CHECK(originai_v9_advance(w,1,UINT32_MAX,&p)==0);
        }
        CHECK(done);
    }
    OriginAIGoodsV9 goods;CHECK(originai_v9_goods(w,camp,&goods)==0&&goods.amounts[ORIGINAI_V9_POTABLE_WATER]==2);
    uint64_t organizer=0;
    for(unsigned day=0;day<8&&!organizer;day++){
        for(uint64_t a=1;a<=4;a++)if(members&(1u<<(a-1))){
            uint32_t status=originai_v9_offer_sanitation(w,a,camp,&job);
            CHECK(status==ORIGINAI_V9_OK||status==ORIGINAI_V9_INVALID);
            if(status==ORIGINAI_V9_OK){organizer=a;break;}
        }
        if(!organizer)CHECK(originai_v9_advance(w,1,UINT32_MAX,&p)==0);
    }
    CHECK(organizer);
    OriginAISanitationServiceV9 service;
    CHECK(originai_v9_sanitation_service(w,camp,&service)==0&&service.reserved==1);
    CHECK(originai_v9_cancel_sanitation(w,organizer,job)==0);
    CHECK(originai_v9_goods(w,camp,&goods)==0&&goods.amounts[ORIGINAI_V9_POTABLE_WATER]==2);
    CHECK(originai_v9_offer_sanitation(w,organizer,camp,&job)==0);
    OriginAISanitationV9 cleanup;
    for(unsigned n=0;n<8;n++){
        CHECK(originai_v9_advance(w,1,UINT32_MAX,&p)==0&&originai_v9_sanitation(w,job,&cleanup)==0);
        if(cleanup.status!=ORIGINAI_V9_SANITATION_OPEN)break;
    }
    CHECK(cleanup.status==ORIGINAI_V9_SANITATION_COMPLETED&&cleanup.worker);
    CHECK(originai_v9_goods(w,camp,&goods)==0&&goods.amounts[ORIGINAI_V9_POTABLE_WATER]==1);
    CHECK(originai_v9_sanitation_service(w,camp,&service)==0&&service.spent_total==1&&!service.reserved&&!service.active&&service.next_day_active);
    uint32_t size;CHECK(originai_v9_hash(w,hash)==0&&originai_v9_save(w,ORIGINAI_V9_COMPACT,NULL,0,&size)==0);
    uint8_t *buf=malloc(size);CHECK(buf);
    memset(buf,0xA5,size);CHECK(originai_v9_save(w,ORIGINAI_V9_COMPACT,buf,size-1,&size)==ORIGINAI_V9_CAPACITY&&buf[0]==0xA5);
    CHECK(originai_v9_save(w,ORIGINAI_V9_COMPACT,buf,size,&size)==0&&!memcmp(buf,"OAI9Z",5));
    CHECK(originai_v9_load(buf,size,&copy)==0&&originai_v9_hash(copy,check_hash)==0&&!memcmp(hash,check_hash,64));
    OriginAIWorldV8 *old=NULL;CHECK(originai_v8_load(buf,size,&old)==ORIGINAI_V8_BAD_SAVE&&old==NULL);
    free(buf);CHECK(originai_v9_close(copy)==0&&originai_v9_close(w)==0);
    CHECK(originai_v8_create(7,ORIGINAI_V8_CANONICAL,5,&old)==0);
    CHECK(originai_v8_save(old,ORIGINAI_V8_COMPACT,NULL,0,&size)==0);buf=malloc(size);CHECK(buf);
    CHECK(originai_v8_save(old,ORIGINAI_V8_COMPACT,buf,size,&size)==0);
    OriginAIUpgradeV9 receipt;w=NULL;
    CHECK(originai_v9_migrate(buf,size,&w,&receipt)==0&&receipt.source_version==8&&receipt.spatial_version==9);
    CHECK(originai_v8_hash(old,check_hash)==0&&!memcmp(check_hash,receipt.source_hash,64));
    free(buf);CHECK(originai_v8_close(old)==0&&originai_v9_close(w)==0);
    CHECK(clock_gettime(CLOCK_MONOTONIC,&end)==0&&getrusage(RUSAGE_SELF,&usage)==0);
    int64_t elapsed=(int64_t)(end.tv_sec-begin.tv_sec)*1000000000LL+end.tv_nsec-begin.tv_nsec;
    REPORT("V9_OK abi=%s elapsed_ns=%" PRId64 " peak_rss_kib=%ld hash=%.*s\n",TEST_ABI,elapsed,usage.ru_maxrss,64,(const char*)hash);
    return 0;
}
#ifndef __ANDROID__
int main(void){return originai_v9_probe();}
#endif
