#define _POSIX_C_SOURCE 200809L
#include "originai_v3.h"
#include "originai.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stddef.h>
#include <sys/resource.h>
#include <time.h>
#ifdef __ANDROID__
#include <android/log.h>
#define REPORT(...) __android_log_print(ANDROID_LOG_INFO,"OriginAI",__VA_ARGS__)
#else
#define REPORT(...) printf(__VA_ARGS__)
#define TEST_ABI "host"
#endif
#define CHECK(x) do { if (!(x)) { REPORT("FAIL v3 abi=%s line=%d\n",TEST_ABI,__LINE__); return 1; } } while(0)

_Static_assert(offsetof(OriginAIEntityV3,id)==0,"v3 entity ID layout");
_Static_assert(offsetof(OriginAIChunkV3,capacity)==16,"v3 chunk layout");
_Static_assert(sizeof(OriginAIProgressV3)==28,"v3 progress layout");

/* Add above originai_v3_probe in tests/session_v3.c; call CHECK(travel_probe()==0)
 * immediately after clock_gettime in existing probe. Separate world avoids
 * disturbing existing C probe checksum or benchmark. */
_Static_assert(sizeof(OriginAITravelDecisionV3)==20,"v3 travel decision layout");
static int travel_probe(void) {
    OriginAIWorldV3 *w=NULL,*copy=NULL;
    OriginAITravelDecisionV3 d,again;
    OriginAIEntityV3 e;
    OriginAIProgressV3 p;
    uint8_t h[64],h2[64];
    uint32_t len=0;
    CHECK(originai_v3_create(7,ORIGINAI_V3_CANONICAL,5,&w)==0);
    CHECK(originai_v3_travel_decision(w,1,&d)==0 && !d.present && !d.reply && !d.day && !d.x && !d.y);
    CHECK(originai_v3_hash(w,h)==0);
    CHECK(originai_v3_offer_destination(w,1,1,0,NULL)==ORIGINAI_V3_INVALID);
    CHECK(originai_v3_hash(w,h2)==0 && !memcmp(h,h2,64));
    CHECK(originai_v3_offer_destination(w,1,1,0,&d)==0 && d.present && d.reply==ORIGINAI_V3_TRAVEL_ACCEPTED);
    CHECK(d.day==0 && d.x==1 && d.y==0);
    CHECK(originai_v3_entity(w,1,&e)==0 && e.has_destination && e.destination_x==1 && e.destination_y==0);
    /* A far in-bounds target beyond the routing budget must be refused
       (weather, preference, or no route), leaving the previously approved route. */
    CHECK(originai_v3_offer_destination(w,1,3000,0,&d)==0 && d.present && d.reply>=2 && d.reply<=6);
    CHECK(originai_v3_offer_destination(w,1,3000,0,&again)==0 && again.reply==d.reply);
    CHECK(originai_v3_entity(w,1,&e)==0 && e.has_destination && e.destination_x==1 && e.destination_y==0);
    CHECK(originai_v3_save(w,NULL,0,&len)==0 && len);
    uint8_t *bytes=malloc(len); CHECK(bytes);
    CHECK(originai_v3_save(w,bytes,len,&len)==0 && originai_v3_load(bytes,len,&copy)==0);
    free(bytes);
    CHECK(originai_v3_travel_decision(copy,1,&again)==0 && again.present==d.present && again.day==d.day && again.x==d.x && again.y==d.y && again.reply==d.reply);
    CHECK(originai_v3_hash(w,h)==0 && originai_v3_hash(copy,h2)==0 && !memcmp(h,h2,64));
    CHECK(originai_v3_advance(w,1,1,&p)==0 && p.in_progress_day==1);
    CHECK(originai_v3_hash(w,h)==0);
    again.reply=999;
    CHECK(originai_v3_offer_destination(w,2,1,0,&again)==ORIGINAI_V3_BUSY && again.reply==999);
    CHECK(originai_v3_hash(w,h2)==0 && !memcmp(h,h2,64));
    CHECK(originai_v3_close(copy)==0 && originai_v3_close(w)==0);
    return 0;
}


/* Linux and Android call exactly the same native probe. */
int originai_v3_probe(void) {
    struct timespec begin,end;
    struct rusage usage;
    CHECK(clock_gettime(CLOCK_MONOTONIC,&begin)==0);
    CHECK(travel_probe()==0);
    CHECK(originai_v3_version()==3);
    OriginAIWorldV3 *world=NULL,*loaded=NULL,*whole=NULL,*synthetic=NULL;
    OriginAIPopulationV3 pop;
    OriginAIEntityV3 entity;
    OriginAIChunkV3 chunk;
    OriginAIWeatherV3 weather;
    OriginAIProgressV3 progress;
    OriginAISettlementV3 settlement;
    uint64_t colony,id;
    CHECK(originai_v3_create(7,ORIGINAI_V3_CANONICAL,6,&world)==ORIGINAI_V3_INVALID && world==NULL);
    CHECK(originai_v3_create(7,ORIGINAI_V3_CANONICAL,5,&world)==0);
    CHECK(originai_v3_population(world,&pop)==0 && pop.living_humans==5 && pop.next_entity_id==6);
    CHECK(originai_v3_entity(world,1,&entity)==0 && entity.age_years==18 && entity.name_len==2 && !memcmp(entity.name_utf8,"Om",2));
    CHECK(originai_v3_chunk(world,-1,-1,&chunk)==0 && chunk.x==-1 && chunk.y==-1 && chunk.terrain>=1 && chunk.terrain<=9);
    CHECK(originai_v3_weather(world,-10,-10,0,&weather)==0 && weather.temperature_deci_c>=-750 && weather.temperature_deci_c<=650);
    CHECK(originai_v3_gather(world,1,ORIGINAI_V3_STONE,7)==0);
    CHECK(originai_v3_transfer(world,1,2,ORIGINAI_V3_STONE,3)==0);
    CHECK(originai_v3_entity(world,2,&entity)==0 && entity.inventory[ORIGINAI_V3_STONE]==3);
    CHECK(originai_v3_transfer(world,2,1,ORIGINAI_V3_STONE,999)==ORIGINAI_V3_INSUFFICIENT);
    CHECK(originai_v3_establish(world,1,(const uint8_t*)"Camp",4,&colony)==0);
    CHECK(originai_v3_gather(world,1,ORIGINAI_V3_WOOD,10)==0);
    CHECK(originai_v3_gather(world,1,ORIGINAI_V3_FIBER,2)==0);
    CHECK(originai_v3_deposit(world,1,colony,ORIGINAI_V3_WOOD,10)==0);
    CHECK(originai_v3_deposit(world,1,colony,ORIGINAI_V3_STONE,4)==0);
    CHECK(originai_v3_deposit(world,1,colony,ORIGINAI_V3_FIBER,2)==0);
    CHECK(originai_v3_propose_structure(world,1,colony,ORIGINAI_V3_SHELTER)==0);
    CHECK(originai_v3_withdraw(world,1,colony,ORIGINAI_V3_WOOD,1)==ORIGINAI_V3_INSUFFICIENT);
    CHECK(originai_v3_settlement(world,colony,&settlement)==0 && settlement.project_work==0 && !settlement.shelter);
    CHECK(originai_v3_destination(world,2,25,0)==0);
    CHECK(originai_v3_lod(world,1,100,100,0)==0);
    uint32_t len=0;
    CHECK(originai_v3_save(world,NULL,0,&len)==0 && len>0);
    uint8_t *buf=malloc(len);
    CHECK(buf!=NULL);
    CHECK(originai_v3_save(world,buf,len-1,&len)==ORIGINAI_V3_CAPACITY);
    CHECK(originai_v3_save(world,buf,len,&len)==0);
    CHECK(originai_v3_load(buf,len,&whole)==0);
    free(buf);
    CHECK(originai_v3_advance(world,20,1,&progress)==0 && progress.work_used==1 && progress.in_progress_day==1);
    CHECK(originai_v3_population(world,&pop)==0 && pop.local==1);
    CHECK(originai_v3_save(world,NULL,0,&len)==0);
    buf=malloc(len); CHECK(buf!=NULL);
    CHECK(originai_v3_save(world,buf,len,&len)==0);
    CHECK(originai_v3_load(buf,len-1,&loaded)==ORIGINAI_V3_BAD_SAVE && loaded==NULL);
    CHECK(originai_v3_load(buf,len,&loaded)==0);
    free(buf);
    while(progress.pending_days) {
        CHECK(originai_v3_advance(loaded,0,3,&progress)==0 && progress.work_used<=3);
    }
    CHECK(originai_v3_advance(whole,20,UINT32_MAX,&progress)==0 && !progress.pending_days && progress.completed_day==20);
    uint8_t hash[64],expected[64];
    CHECK(originai_v3_hash(loaded,hash)==0 && originai_v3_hash(whole,expected)==0 && !memcmp(hash,expected,64));
    CHECK(originai_v3_entity(loaded,2,&entity)==0 && entity.x==25 && entity.y==0);
    CHECK(originai_v3_population(loaded,&pop)==0 && pop.local==5 && pop.living_humans==5);
    OriginAIHealthV3 hs; uint32_t kc; OriginAIKnowledgeV3 k;
    CHECK(originai_v3_health(loaded,2,&hs)==0 && hs.day==20 && hs.health<=100);
    CHECK(originai_v3_knowledge_count(loaded,2,&kc)==0 && kc>0);
    CHECK(originai_v3_knowledge(loaded,2,0,&k)==0 && k.kind>=1 && k.kind<=2);
    CHECK(originai_v3_create(11,ORIGINAI_V3_SYNTHETIC,100,&synthetic)==0);
    CHECK(originai_v3_population(synthetic,&pop)==0 && pop.living_entities==100);
    CHECK(originai_v3_retire_synthetic(synthetic,1)==0);
    CHECK(originai_v3_spawn_synthetic(synthetic,ORIGINAI_V3_HUMAN,0,19,0,0,&id)==0 && id==101);
    CHECK(originai_v3_entity(synthetic,1,&entity)==0 && entity.life==ORIGINAI_V3_RETIRED);
    CHECK(originai_v3_population(synthetic,&pop)==0 && pop.living_humans==100 && pop.total_records==101);
    OriginAISessionV2 old;
    CHECK(originai_init_v2(&old,7).status==0);
    uint8_t *legacy=malloc(ORIGINAI_SAVE_CAPACITY);
    CHECK(legacy!=NULL);
    OriginAIResultV2 saved=originai_save_v2(&old,legacy,ORIGINAI_SAVE_CAPACITY);
    CHECK(saved.status==0);
    OriginAIWorldV3 *migrated=NULL;
    OriginAIMigrationV3 receipt;
    CHECK(originai_v3_migrate_arrival(legacy,saved.written,&migrated,&receipt)==0);
    CHECK(receipt.source_version==2 && receipt.spatial_version==3 && !receipt.carried_resource_units);
    CHECK(originai_v3_population(migrated,&pop)==0 && pop.living_humans==5);
    CHECK(originai_v3_close(migrated)==0);
    migrated=NULL;
    CHECK(originai_advance_v2(&old,1,1).status==0);
    saved=originai_save_v2(&old,legacy,ORIGINAI_SAVE_CAPACITY);
    CHECK(saved.status==0);
    CHECK(originai_v3_migrate_arrival(legacy,saved.written,&migrated,&receipt)==ORIGINAI_V3_MIGRATION_BLOCKED && migrated==NULL);
    CHECK(originai_close_v2(&old)==0);
    free(legacy);
    CHECK(originai_v3_close(synthetic)==0 && originai_v3_close(whole)==0 && originai_v3_close(loaded)==0 && originai_v3_close(world)==0);
    CHECK(clock_gettime(CLOCK_MONOTONIC,&end)==0 && getrusage(RUSAGE_SELF,&usage)==0);
    int64_t ns=(int64_t)(end.tv_sec-begin.tv_sec)*1000000000LL+end.tv_nsec-begin.tv_nsec;
    REPORT("V3_OK abi=%s elapsed_ns=%" PRId64 " peak_rss_kib=%ld hash=%.*s\n",TEST_ABI,ns,usage.ru_maxrss,64,(const char*)hash);
    return 0;
}
#ifndef __ANDROID__
int main(void) { return originai_v3_probe(); }
#endif
