#define _POSIX_C_SOURCE 200809L
#include "originai_v11.h"
#include "originai_dictionary_v11.h"
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <sys/stat.h>
#include <unistd.h>
#include <sys/resource.h>
#include <time.h>
#include <inttypes.h>
#ifdef __ANDROID__
#include <android/log.h>
#define REPORT(...) __android_log_print(ANDROID_LOG_INFO,"OriginAI",__VA_ARGS__)
#else
#define REPORT(...) printf(__VA_ARGS__)
#define TEST_ABI "host"
#endif
#define CHECK(x) do{if(!(x)){REPORT("FAIL spatial11 abi=%s line=%d\n",TEST_ABI,__LINE__);return 1;}}while(0)
static void fill(OriginAIWorldV11*w,uint64_t id){
    OriginAIEntityV11 e;if(originai_v11_entity(w,id,&e)!=0||e.life!=ORIGINAI_V3_ALIVE)return;
    if(e.inventory[ORIGINAI_V3_FOOD]<5)(void)originai_v11_gather(w,id,ORIGINAI_V3_FOOD,8);
    if(e.inventory[ORIGINAI_V3_WATER]<5)(void)originai_v11_gather(w,id,ORIGINAI_V3_WATER,8);
}
static int founding_probe(void){
    for(uint64_t seed=1;seed<128;seed++){
        OriginAIWorldV11*w=NULL;CHECK(originai_v11_create(seed,ORIGINAI_V11_SYNTHETIC_REGION,6,&w)==0);
        uint32_t enabled;CHECK(originai_v11_settlement_autonomy(w,&enabled)==0&&!enabled);
        OriginAIEntityV11 founder;CHECK(originai_v11_entity(w,6,&founder)==0);
        if(originai_v11_gather(w,6,ORIGINAI_V3_FOOD,8)||originai_v11_gather(w,6,ORIGINAI_V3_WATER,8)){
            CHECK(originai_v11_close(w)==0);continue;
        }
        CHECK(originai_v11_set_settlement_autonomy(w,1)==0);
        OriginAIProgressV11 p;CHECK(originai_v11_advance(w,1,UINT32_MAX,&p)==0);
        OriginAISettlementLifecycleCountsV11 counts;CHECK(originai_v11_settlement_lifecycle_counts(w,&counts)==0);
        if(!counts.occupied){CHECK(originai_v11_close(w)==0);continue;}
        CHECK(counts.occupied==1&&!counts.vacant&&!counts.abandoned);
        OriginAISettlementLifecycleV11 l;OriginAISettlementV11 s;OriginAIPopulationV11 pop;
        CHECK(originai_v11_settlement_lifecycle(w,1,&l)==0&&l.autonomous_founder&&l.founded_present&&l.founded_day==1&&l.residents==1);
        CHECK(originai_v11_settlement(w,1,&s)==0&&s.x==founder.x&&s.y==founder.y);
        CHECK(originai_v11_population(w,&pop)==0&&pop.total_records==6);
        CHECK(originai_v11_close(w)==0);return 0;
    }
    REPORT("FAIL no genuine autonomous founding fixture\n");return 1;
}
static int local_join_probe(void){
    const uint8_t name[]="Host";
    for(uint64_t seed=1;seed<256;seed++){
        OriginAIWorldV11*w=NULL;uint64_t site,visitor;
        CHECK(originai_v11_create(seed,ORIGINAI_V11_SYNTHETIC_REGION,5,&w)==0);
        CHECK(originai_v11_establish(w,1,name,4,&site)==0&&originai_v11_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,30,0,0,&visitor)==0&&visitor==6);
        fill(w,1);fill(w,visitor);CHECK(originai_v11_set_settlement_autonomy(w,1)==0);
        OriginAIProgressV11 p;CHECK(originai_v11_advance(w,1,UINT32_MAX,&p)==0);
        OriginAISettlementV11 s;CHECK(originai_v11_settlement(w,site,&s)==0);
        if(s.member_count==2){CHECK(originai_v11_close(w)==0);return 0;}
        CHECK(originai_v11_close(w)==0);
    }
    REPORT("FAIL no genuine local consenting join fixture\n");return 1;
}
static int lifecycle_probe(uint8_t hash[64]){
    const uint8_t name[]="Original site";
    for(uint64_t seed=1;seed<128;seed++){
        OriginAIWorldV11*w=NULL,*copy=NULL;uint64_t site,visitor;
        CHECK(originai_v11_create(seed,ORIGINAI_V11_SYNTHETIC_REGION,10,&w)==0);
        CHECK(originai_v11_establish(w,1,name,13,&site)==0);
        if(originai_v11_gather(w,1,ORIGINAI_V3_WOOD,8)){CHECK(originai_v11_close(w)==0);continue;}
        CHECK(originai_v11_deposit(w,1,site,ORIGINAI_V3_WOOD,8)==0&&originai_v11_leave(w,1)==0);
        OriginAISettlementLifecycleV11 l;CHECK(originai_v11_settlement_lifecycle(w,site,&l)==0&&l.status==ORIGINAI_V11_SETTLEMENT_VACANT&&l.empty_present&&l.empty_since==0);
        OriginAIProgressV11 p;OriginAIPopulationV11 pop;
        for(unsigned day=0;day<29;day++){for(uint64_t actor=1;actor<=10;actor++)fill(w,actor);CHECK(originai_v11_advance(w,1,UINT32_MAX,&p)==0);}
        CHECK(originai_v11_population(w,&pop)==0);
        if(pop.completed_day!=29||!pop.living_humans){CHECK(originai_v11_close(w)==0);continue;}
        CHECK(originai_v11_settlement_lifecycle(w,site,&l)==0&&l.status==ORIGINAI_V11_SETTLEMENT_VACANT);
        CHECK(originai_v11_advance(w,1,UINT32_MAX,&p)==0&&originai_v11_population(w,&pop)==0);
        if(pop.completed_day!=30||!pop.living_humans){CHECK(originai_v11_close(w)==0);continue;}
        CHECK(originai_v11_settlement_lifecycle(w,site,&l)==0&&l.status==ORIGINAI_V11_SETTLEMENT_ABANDONED&&l.abandoned_since==30&&l.abandonments==1);
        OriginAISettlementV11 s;CHECK(originai_v11_settlement(w,site,&s)==0&&s.stock[ORIGINAI_V3_WOOD]==8);
        CHECK(originai_v11_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,30,0,0,&visitor)==0);
        if(visitor!=11){CHECK(originai_v11_close(w)==0);continue;}
        fill(w,visitor);CHECK(originai_v11_set_settlement_autonomy(w,1)==0);
        CHECK(originai_v11_advance(w,1,UINT32_MAX,&p)==0&&originai_v11_settlement_lifecycle(w,site,&l)==0);
        if(l.status!=ORIGINAI_V11_SETTLEMENT_OCCUPIED){CHECK(originai_v11_close(w)==0);continue;}
        CHECK(l.reoccupations==1&&l.abandonments==1&&l.last_abandoned_day==30&&l.last_reoccupied_day==31);
        CHECK(originai_v11_settlement(w,site,&s)==0&&s.stock[ORIGINAI_V3_WOOD]==8&&s.name_len==13&&!memcmp(s.name_utf8,name,13));
        uint32_t len;CHECK(originai_v11_hash(w,hash)==0&&originai_v11_save(w,ORIGINAI_V11_COMPACT,NULL,0,&len)==0);
        uint8_t*buf=malloc(len);CHECK(buf);
        CHECK(originai_v11_save(w,ORIGINAI_V11_COMPACT,buf,len,&len)==0&&!memcmp(buf,"OAI12D",6));
        CHECK(originai_v11_load(buf,len,&copy)==0);
        uint8_t other[64];CHECK(originai_v11_hash(copy,other)==0&&!memcmp(hash,other,64)&&originai_v11_close(copy)==0);
        OriginAIWorldV10*old=NULL;CHECK(originai_v10_dictionary_load_v11(buf,len,&old)==ORIGINAI_V10_BAD_SAVE&&old==NULL);
        free(buf);CHECK(originai_v11_close(w)==0);return 0;
    }
    REPORT("FAIL no genuine voluntarily reoccupied site fixture\n");return 1;
}
static int checkpoint_probe(void){
    const char*base=getenv("ORIGINAI_CHECKPOINT_DIR");
#ifndef __ANDROID__
    if(!base)base=getenv("TMPDIR");
    if(!base)base="/tmp";
#endif
    CHECK(base&&*base);char dir[4096],path[4096];int n=snprintf(dir,sizeof(dir),"%s/originai-spatial11-XXXXXX",base);
    CHECK(n>0&&(size_t)n<sizeof(dir)&&mkdtemp(dir)!=NULL);const uint8_t*p=(const uint8_t*)dir;uint32_t len=(uint32_t)strlen(dir);
    OriginAIWorldV11*w=NULL,*copy=NULL;uint64_t site;const uint8_t name[]="Site";
    CHECK(originai_v11_create(7,ORIGINAI_V11_SYNTHETIC_REGION,5,&w)==0&&originai_v11_establish(w,1,name,4,&site)==0);
    CHECK(originai_v11_gather(w,1,ORIGINAI_V3_WOOD,8)==0&&originai_v11_deposit(w,1,site,ORIGINAI_V3_WOOD,8)==0&&originai_v11_leave(w,1)==0);
    uint8_t h[64],r[64];CHECK(originai_v11_hash(w,h)==0);OriginAICheckpointReportV11 receipt;OriginAIProgressV11 progress;
    CHECK(originai_v11_checkpoint_save(w,p,len,&receipt)==0&&receipt.selected.generation==1);
    CHECK(originai_v11_advance(w,3,UINT32_MAX,&progress)==0&&originai_v11_checkpoint_save(w,p,len,&receipt)==0&&receipt.selected.generation==2);
    n=snprintf(path,sizeof(path),"%s/checkpoint-b.oai12d",dir);CHECK(n>0&&(size_t)n<sizeof(path));
    FILE*f=fopen(path,"r+b");CHECK(f&&fseek(f,32,SEEK_SET)==0);int ch=fgetc(f);CHECK(ch!=EOF&&fseek(f,32,SEEK_SET)==0&&fputc(ch^1,f)!=EOF&&fclose(f)==0);
    CHECK(originai_v11_checkpoint_load(p,len,&copy,&receipt)==0&&receipt.invalid_peer&&receipt.selected.generation==1);
    CHECK(originai_v11_hash(copy,r)==0&&!memcmp(h,r,64));OriginAISettlementLifecycleV11 l;
    CHECK(originai_v11_settlement_lifecycle(copy,site,&l)==0&&l.status==ORIGINAI_V11_SETTLEMENT_VACANT&&l.empty_present&&l.empty_since==0);
    CHECK(originai_v11_close(copy)==0&&originai_v11_close(w)==0);
    const char*files[]={"checkpoint-a.oai12d","checkpoint-b.oai12d","checkpoint.lock"};
    for(size_t i=0;i<sizeof(files)/sizeof(files[0]);i++){n=snprintf(path,sizeof(path),"%s/%s",dir,files[i]);CHECK(n>0&&(size_t)n<sizeof(path)&&unlink(path)==0);}
    CHECK(rmdir(dir)==0);return 0;
}
int originai_v11_probe(void){
    struct timespec begin,end;struct rusage usage;CHECK(clock_gettime(CLOCK_MONOTONIC,&begin)==0&&originai_v11_version()==11);
    uint8_t hash[64];CHECK(founding_probe()==0&&local_join_probe()==0&&lifecycle_probe(hash)==0&&checkpoint_probe()==0);
    CHECK(clock_gettime(CLOCK_MONOTONIC,&end)==0&&getrusage(RUSAGE_SELF,&usage)==0);
    int64_t elapsed=(int64_t)(end.tv_sec-begin.tv_sec)*1000000000LL+end.tv_nsec-begin.tv_nsec;
    REPORT("V11_OK abi=%s elapsed_ns=%" PRId64 " peak_rss_kib=%ld hash=%.*s\n",TEST_ABI,elapsed,usage.ru_maxrss,64,(const char*)hash);
    return 0;
}
#ifndef __ANDROID__
int main(void){return originai_v11_probe();}
#endif
