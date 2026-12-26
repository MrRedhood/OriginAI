#define _POSIX_C_SOURCE 200809L
#include "originai_v5.h"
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
#define CHECK(x) do{if(!(x)){REPORT("FAIL v5 abi=%s line=%d\n",TEST_ABI,__LINE__);return 1;}}while(0)
_Static_assert(offsetof(OriginAIHumanV5,age)==40,"human layout");
_Static_assert(sizeof(OriginAIPregnancyV5)==80,"pregnancy layout");
_Static_assert(offsetof(OriginAIProgressV5,births)==40,"v5 progress layout");
static int child_probe(void){
    OriginAIWorldV5 *w=NULL;uint64_t child=0;uint32_t accepted=0;
    for(uint64_t seed=1;seed<40&&!accepted;++seed){
        CHECK(originai_v5_create(seed,ORIGINAI_V5_SYNTHETIC_REGION,1,&w)==0);
        CHECK(originai_v5_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,1,0,0,&child)==0&&child==2);
        uint32_t reply;
        CHECK(originai_v5_offer_guardianship(w,1,child,&reply)==0);
        if(reply==1){accepted=1;break;}
        CHECK(originai_v5_close(w)==0);w=NULL;
    }
    CHECK(accepted&&w);
    OriginAIHumanV5 h;CHECK(originai_v5_human(w,child,&h)==0&&h.stage==ORIGINAI_V5_YOUNG_CHILD&&h.guardian_count==1&&h.guardians[0]==1&&!h.relationship_count);
    uint32_t gate;CHECK(originai_v5_parenthood_gate(w,1,child,&gate)==0&&gate==ORIGINAI_V5_GATE_NOT_ADULT);
    CHECK(originai_v5_gather(w,child,ORIGINAI_V3_FOOD,1)==ORIGINAI_V5_INVALID);
    CHECK(originai_v5_offer_travel(w,child,1,0,&gate)==ORIGINAI_V5_INVALID);
    CHECK(originai_v5_refuse_coercion(w,1,child)==ORIGINAI_V5_INVALID);
    CHECK(originai_v5_gather(w,1,ORIGINAI_V3_FOOD,4)==0);
    CHECK(originai_v5_gather(w,1,ORIGINAI_V3_WATER,4)==0);
    OriginAIProgressV5 p;CHECK(originai_v5_advance(w,1,UINT32_MAX,&p)==0&&p.core.completed_day==1);
    OriginAIEntityV5 e;CHECK(originai_v5_entity(w,child,&e)==0&&e.health>0);
    OriginAIFamilyEventsV5 events;CHECK(originai_v5_family_events(w,&events)==0&&events.counts[ORIGINAI_V5_EVENT_CARE-1]>0);
    CHECK(originai_v5_close(w)==0);return 0;
}
int originai_v5_probe(void){
    struct timespec begin,end;struct rusage usage;
    CHECK(clock_gettime(CLOCK_MONOTONIC,&begin)==0);
    CHECK(originai_v5_version()==5&&originai_v4_version()==4);
    OriginAIWorldV5 *w=NULL,*copy=NULL,*plain_copy=NULL;
    CHECK(originai_v5_create(7,ORIGINAI_V5_CANONICAL,6,&w)==ORIGINAI_V5_INVALID&&w==NULL);
    CHECK(originai_v5_create(7,ORIGINAI_V5_CANONICAL,5,&w)==0);
    OriginAIPopulationV5 pop;CHECK(originai_v5_population(w,&pop)==0&&pop.living_humans==5&&pop.total_records==5);
    OriginAIHumanV5 h;
    CHECK(originai_v5_human(w,1,&h)==0&&h.age==18&&h.role==ORIGINAI_V5_DONOR&&!h.relationship_count&&!h.birth_present);
    OriginAIHumanGenomeV5 genome; uint32_t unresolved;
    CHECK(originai_v5_genome(w,1,&genome)==0&&genome.founder_lineage_mask==1);
    CHECK(originai_v5_bottleneck_unresolved(w,&unresolved)==0&&unresolved==1);
    CHECK(originai_v5_human(w,2,&h)==0&&h.age==28&&h.role==ORIGINAI_V5_GESTATIONAL&&!h.relationship_count);
    uint32_t gate;CHECK(originai_v5_parenthood_gate(w,1,2,&gate)==0&&gate==ORIGINAI_V5_GATE_NOT_MUTUAL_LOVE);
    OriginAIPregnancyV5 preg;CHECK(originai_v5_active_pregnancy(w,2,&preg)==0&&!preg.present);
    OriginAIConceptionsV5 con;CHECK(originai_v5_conceptions(w,&con)==0&&!con.attempts&&!con.pregnancies);
    CHECK(originai_v5_refuse_coercion(w,1,2)==0&&originai_v5_refuse_coercion(w,1,2)==0);
    OriginAIFamilyEventsV5 events;CHECK(originai_v5_family_events(w,&events)==0&&events.counts[ORIGINAI_V5_EVENT_COERCION_REFUSED-1]==2);
    OriginAIFamilyEventV5 event;CHECK(originai_v5_family_event(w,events.oldest_id,&event)==0&&event.kind==ORIGINAI_V5_EVENT_COERCION_REFUSED);
    CHECK(originai_v5_human(w,1,&h)==0&&!h.relationship_count);
    CHECK(originai_v5_active_pregnancy(w,2,&preg)==0&&!preg.present);
    CHECK(originai_v5_set_workers(w,1)==0&&originai_v5_set_workers(w,2)==ORIGINAI_V5_INVALID);
    OriginAIProgressV5 p;CHECK(originai_v5_advance(w,30,1,&p)==0&&p.core.in_progress_day==1&&p.core.work_used==1);
    uint8_t before[64],after[64];CHECK(originai_v5_hash(w,before)==0);
    uint32_t size,plain_size;
    CHECK(originai_v5_save(w,ORIGINAI_V5_COMPACT,NULL,0,&size)==0&&size>0);
    CHECK(originai_v5_save(w,ORIGINAI_V5_JSON,NULL,0,&plain_size)==0&&plain_size>size);
    uint8_t *buf=malloc(size),*plain=malloc(plain_size);CHECK(buf&&plain);
    memset(buf,0xA5,size);
    CHECK(originai_v5_save(w,ORIGINAI_V5_COMPACT,buf,size-1,&size)==ORIGINAI_V5_CAPACITY&&buf[0]==0xA5);
    CHECK(originai_v5_save(w,ORIGINAI_V5_COMPACT,buf,size,&size)==0&&originai_v5_load(buf,size,&copy)==0);
    CHECK(originai_v5_save(w,ORIGINAI_V5_JSON,plain,plain_size,&plain_size)==0&&originai_v5_load(plain,plain_size,&plain_copy)==0);
    OriginAIWorldV4 *old=NULL;CHECK(originai_v4_load(plain,plain_size,&old)==ORIGINAI_V4_BAD_SAVE&&old==NULL);
    free(plain);free(buf);
    CHECK(originai_v5_hash(copy,after)==0&&!memcmp(before,after,64));
    CHECK(originai_v5_hash(plain_copy,after)==0&&!memcmp(before,after,64));
    while(p.core.pending_days){CHECK(originai_v5_advance(copy,0,7,&p)==0&&p.core.work_used<=7);}
    CHECK(originai_v5_advance(w,0,UINT32_MAX,&p)==0&&!p.core.pending_days&&p.core.completed_day==30);
    CHECK(originai_v5_hash(w,before)==0&&originai_v5_hash(copy,after)==0&&!memcmp(before,after,64));
    CHECK(originai_v5_conceptions(w,&con)==0&&con.attempts==con.failed+con.pregnancies);
    CHECK(originai_v5_family_events(w,&events)==0&&events.retained<=256);
    if(con.pregnancies){CHECK(originai_v5_pregnancy(w,1,&preg)==0&&preg.present&&preg.due_day>preg.conceived_day);}
    CHECK(originai_v5_close(w)==0&&originai_v5_close(copy)==0&&originai_v5_close(plain_copy)==0);
    /* Explicit compact v4 boundary migration; old opaque handle/source unchanged. */
    CHECK(originai_v4_create(7,ORIGINAI_V4_CANONICAL,5,&old)==0);
    OriginAIProgressV4 q;CHECK(originai_v4_advance(old,3,UINT32_MAX,&q)==0);
    CHECK(originai_v4_save(old,ORIGINAI_V4_COMPACT,NULL,0,&size)==0);buf=malloc(size);CHECK(buf);
    CHECK(originai_v4_save(old,ORIGINAI_V4_COMPACT,buf,size,&size)==0);
    OriginAIWorldV5 *migrated=NULL;OriginAIUpgradeV5 r;
    CHECK(originai_v5_migrate(buf,size,&migrated,&r)==0&&r.source_version==4&&r.spatial_version==5&&r.completed_day==3&&!r.initialized_positions);
    CHECK(originai_v4_hash(old,after)==0&&!memcmp(after,r.source_hash,64));
    CHECK(originai_v5_population(migrated,&pop)==0&&pop.living_humans==5&&pop.completed_day==3);
    free(buf);CHECK(originai_v4_close(old)==0&&originai_v5_close(migrated)==0);
    CHECK(child_probe()==0);
    CHECK(clock_gettime(CLOCK_MONOTONIC,&end)==0&&getrusage(RUSAGE_SELF,&usage)==0);
    int64_t ns=(int64_t)(end.tv_sec-begin.tv_sec)*1000000000LL+end.tv_nsec-begin.tv_nsec;
    REPORT("V5_OK abi=%s elapsed_ns=%" PRId64 " peak_rss_kib=%ld hash=%.*s\n",TEST_ABI,ns,usage.ru_maxrss,64,(const char*)before);
    return 0;
}
#ifndef __ANDROID__
int main(void){return originai_v5_probe();}
#endif

