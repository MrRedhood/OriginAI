#define _POSIX_C_SOURCE 200809L
#include "originai_v4.h"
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
#define CHECK(x) do{if(!(x)){REPORT("FAIL v4 abi=%s line=%d\n",TEST_ABI,__LINE__);return 1;}}while(0)
_Static_assert(sizeof(OriginAIProgressV4)==40,"v4 progress");
_Static_assert(offsetof(OriginAIPlanV4,present)==8,"v4 plan");
_Static_assert(offsetof(OriginAISummaryV4,health_sum)==288,"v4 summary");
_Static_assert(offsetof(OriginAITaskV4,worker_ids)==56,"v4 task workers");
static int migration_probe(void){
    OriginAIWorldV4 *w=NULL;
    uint64_t source,dest,id;
    CHECK(originai_v4_create(7,ORIGINAI_V4_SYNTHETIC_REGION,1,&w)==0);
    CHECK(originai_v4_establish(w,1,(const uint8_t*)"Source",6,&source)==0);
    CHECK(originai_v4_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,25,25,0,&id)==0&&id==2);
    CHECK(originai_v4_establish(w,id,(const uint8_t*)"Destination",11,&dest)==0);
    CHECK(originai_v4_gather(w,1,ORIGINAI_V3_WOOD,5)==0);
    uint32_t reply=0;
    CHECK(originai_v4_offer_migration(w,1,dest,&reply)==0&&reply==ORIGINAI_V4_MIGRATION_ACCEPTED);
    OriginAIMigrationV4 m;
    CHECK(originai_v4_migration(w,1,&m)==0&&m.present&&m.status==1&&m.from==source&&m.destination==dest);
    OriginAISettlementV4 s;OriginAIEntityV4 e;
    CHECK(originai_v4_settlement(w,source,&s)==0&&s.member_count==0);
    CHECK(originai_v4_entity(w,1,&e)==0&&e.x==0&&e.inventory[ORIGINAI_V3_WOOD]==5);
    OriginAIProgressV4 p;
    for(unsigned n=0;n<30&&m.status==1;++n){
        CHECK(originai_v4_advance(w,1,UINT32_MAX,&p)==0);
        CHECK(originai_v4_migration(w,1,&m)==0);
    }
    CHECK(m.status==2&&m.traversed>0&&!m.remaining);
    CHECK(originai_v4_settlement(w,dest,&s)==0&&s.member_count==2);
    CHECK(originai_v4_entity(w,1,&e)==0&&e.x==25&&e.inventory[ORIGINAI_V3_WOOD]==5);
    CHECK(originai_v4_close(w)==0);
    return 0;
}
int originai_v4_probe(void){
    struct timespec start,end;struct rusage usage;
    CHECK(clock_gettime(CLOCK_MONOTONIC,&start)==0);
    CHECK(originai_v4_version()==4&&originai_v3_version()==3);
    OriginAIWorldV4 *world=NULL,*copy=NULL,*plain_copy=NULL;
    CHECK(originai_v4_create(7,ORIGINAI_V4_CANONICAL,6,&world)==ORIGINAI_V4_INVALID&&world==NULL);
    CHECK(originai_v4_create(7,ORIGINAI_V4_CANONICAL,5,&world)==0);
    OriginAIPopulationV4 pop;CHECK(originai_v4_population(world,&pop)==0&&pop.living_humans==5);
    uint32_t cap; CHECK(originai_v4_recommend_budget(5000,ORIGINAI_V4_THERMAL_LIMIT|ORIGINAI_V4_LOW_MEMORY,&cap)==0&&cap==256);
    OriginAIExecutionV4 execution;CHECK(originai_v4_execution(world,&execution)==0&&execution.workers==1&&!execution.parallel_supported);
    CHECK(originai_v4_set_workers(world,1)==0&&originai_v4_set_workers(world,2)==ORIGINAI_V4_INVALID&&originai_v4_set_workers(world,4)==ORIGINAI_V4_INVALID);
    OriginAIEntityV4 e;OriginAIMindV4 mind;OriginAIPlanV4 plan;
    CHECK(originai_v4_entity(world,1,&e)==0&&e.age_years==18&&!memcmp(e.name_utf8,"Om",2));
    CHECK(originai_v4_mind(world,1,&mind)==0&&mind.traits[0]>=90&&mind.moods[0]<=100);
    CHECK(originai_v4_plan(world,1,ORIGINAI_V4_CURRENT_PLAN,&plan)==0&&!plan.present);
    uint64_t camp,task;
    CHECK(originai_v4_establish(world,1,(const uint8_t*)"Camp",4,&camp)==0);
    CHECK(originai_v4_gather(world,1,ORIGINAI_V3_WOOD,10)==0);
    CHECK(originai_v4_gather(world,1,ORIGINAI_V3_STONE,4)==0);
    CHECK(originai_v4_gather(world,1,ORIGINAI_V3_FIBER,2)==0);
    CHECK(originai_v4_deposit(world,1,camp,ORIGINAI_V3_WOOD,10)==0);
    CHECK(originai_v4_deposit(world,1,camp,ORIGINAI_V3_STONE,4)==0);
    CHECK(originai_v4_deposit(world,1,camp,ORIGINAI_V3_FIBER,2)==0);
    CHECK(originai_v4_build(world,1,camp,ORIGINAI_V3_SHELTER)==0);
    OriginAITaskV4 t;CHECK(originai_v4_task(world,1,&t)==0&&t.kind==ORIGINAI_V4_BUILD&&t.required==12);
    CHECK(originai_v4_post_supply(world,1,camp,ORIGINAI_V3_WOOD,2,99,&task)==0&&task==2);
    CHECK(originai_v4_cancel_supply(world,1,task)==0&&originai_v4_task(world,task,&t)==0&&t.state==ORIGINAI_V4_TASK_CANCELLED);
    uint32_t reply;CHECK(originai_v4_offer_travel(world,2,1,0,&reply)==0&&reply==ORIGINAI_V3_TRAVEL_ACCEPTED);
    CHECK(originai_v4_interest(world,1,1000,0,2,10,2000,3000)==0);
    OriginAIProgressV4 p;
    CHECK(originai_v4_advance(world,20,1,&p)==0&&p.work_used==1&&p.in_progress_day==1);
    uint8_t before[64],after[64];
    CHECK(originai_v4_hash(world,before)==0);
    uint32_t size=0,plain_size=0;
    CHECK(originai_v4_save(world,ORIGINAI_V4_COMPACT,NULL,0,&size)==0&&size>0);
    CHECK(originai_v4_save(world,ORIGINAI_V4_JSON,NULL,0,&plain_size)==0&&plain_size>size);
    uint8_t *buf=malloc(size),*plain=malloc(plain_size);CHECK(buf&&plain);
    memset(buf,0xA5,size);
    CHECK(originai_v4_save(world,ORIGINAI_V4_COMPACT,buf,size-1,&size)==ORIGINAI_V4_CAPACITY&&buf[0]==0xA5);
    CHECK(originai_v4_save(world,ORIGINAI_V4_COMPACT,buf,size,&size)==0);
    CHECK(originai_v4_load(buf,size-1,&copy)==ORIGINAI_V4_BAD_SAVE&&copy==NULL);
    CHECK(originai_v4_load(buf,size,&copy)==0);
    CHECK(originai_v4_save(world,ORIGINAI_V4_JSON,plain,plain_size,&plain_size)==0);
    CHECK(originai_v4_load(plain,plain_size,&plain_copy)==0);
    OriginAIWorldV3 *old=NULL;
    CHECK(originai_v3_load(plain,plain_size,&old)==ORIGINAI_V3_BAD_SAVE&&old==NULL);
    free(plain);free(buf);
    CHECK(originai_v4_hash(copy,after)==0&&!memcmp(before,after,64));
    CHECK(originai_v4_hash(plain_copy,after)==0&&!memcmp(before,after,64));
    while(p.pending_days){CHECK(originai_v4_advance_constrained(copy,0,3,ORIGINAI_V4_LOW_MEMORY|ORIGINAI_V4_THERMAL_LIMIT,&p)==0&&p.work_used<=3);}
    CHECK(originai_v4_advance(world,0,UINT32_MAX,&p)==0&&!p.pending_days&&p.completed_day==20&&p.aggregate_total>0);
    uint64_t counts[4]; CHECK(originai_v4_event_counts(world,ORIGINAI_V4_PLANET,0,0,counts)==0 && counts[0]+counts[1]+counts[2]+counts[3]>0);
    CHECK(originai_v4_hash(world,before)==0&&originai_v4_hash(copy,after)==0&&!memcmp(before,after,64));
    OriginAISummaryV4 summary;
    CHECK(originai_v4_summary(world,ORIGINAI_V4_PLANET,0,0,0,&summary)==0&&summary.complete&&summary.day==20&&summary.living==5&&summary.modified_chunks>0);
    CHECK(originai_v4_summary(world,ORIGINAI_V4_SETTLEMENT,0,0,camp,&summary)==0&&summary.complete&&summary.day==20);
    CHECK(originai_v4_mind(world,1,&mind)==0&&mind.purpose_goal>0&&mind.cognition_steps>0);
    CHECK(originai_v4_plan(world,1,ORIGINAI_V4_CURRENT_PLAN,&plan)==0&&plan.present&&plan.required>=1);
    uint32_t kc;OriginAIKnowledgeV4 knowledge;
    CHECK(originai_v4_knowledge_count(world,1,&kc)==0&&kc>0);
    CHECK(originai_v4_knowledge(world,1,0,&knowledge)==0&&knowledge.confidence<=100);
    OriginAIHealthV4 health;CHECK(originai_v4_health(world,1,&health)==0&&health.day==20);
    uint32_t found=0;
    for(uint64_t id=1;id<=5;++id){CHECK(originai_v4_mind(world,id,&mind)==0);if(mind.relationships){OriginAIRelationshipV4 r;CHECK(originai_v4_relationship(world,id,0,&r)==0&&r.peer!=id&&r.trust<=100);found=1;}}
    CHECK(found);
    CHECK(originai_v4_clear_caches(world)==0&&originai_v4_execution(world,&execution)==0&&!execution.route_cache_entries&&!execution.loaded_chunks);
    CHECK(originai_v4_hash(world,after)==0&&!memcmp(before,after,64));
    CHECK(originai_v4_close(copy)==0&&originai_v4_close(plain_copy)==0&&originai_v4_close(world)==0);
    /* Explicit progressed old spatial migration; original v3 handle remains valid. */
    OriginAIWorldV4 *migrated=NULL;OriginAIMigrationReceiptV4 receipt;
    OriginAIProgressV3 op;
    CHECK(originai_v3_create(7,ORIGINAI_V3_CANONICAL,5,&old)==0);
    CHECK(originai_v3_advance(old,2,UINT32_MAX,&op)==0);
    CHECK(originai_v3_save(old,NULL,0,&size)==0);
    buf=malloc(size);CHECK(buf&&originai_v3_save(old,buf,size,&size)==0);
    CHECK(originai_v4_load(buf,size,&migrated)==ORIGINAI_V4_BAD_SAVE&&migrated==NULL);
    CHECK(originai_v4_migrate(buf,size,&migrated,&receipt)==0&&receipt.source_version==3&&receipt.spatial_version==4&&receipt.completed_day==2&&!receipt.initialized_positions);
    CHECK(originai_v4_population(migrated,&pop)==0&&pop.living_humans==5&&pop.completed_day==2);
    CHECK(originai_v3_hash(old,after)==0&&!memcmp(after,receipt.source_hash,64));
    free(buf);CHECK(originai_v3_close(old)==0&&originai_v4_close(migrated)==0);
    CHECK(migration_probe()==0);
    CHECK(clock_gettime(CLOCK_MONOTONIC,&end)==0&&getrusage(RUSAGE_SELF,&usage)==0);
    int64_t ns=(int64_t)(end.tv_sec-start.tv_sec)*1000000000LL+end.tv_nsec-start.tv_nsec;
    REPORT("V4_OK abi=%s elapsed_ns=%" PRId64 " peak_rss_kib=%ld hash=%.*s\n",TEST_ABI,ns,usage.ru_maxrss,64,(const char*)before);
    return 0;
}
#ifndef __ANDROID__
int main(void){return originai_v4_probe();}
#endif

