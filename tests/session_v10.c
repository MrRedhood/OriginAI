#define _POSIX_C_SOURCE 200809L
#include "originai_v10.h"
#include "originai_v9.h"
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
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
#define CHECK(x) do{if(!(x)){REPORT("FAIL v10 abi=%s line=%d\n",TEST_ABI,__LINE__);return 1;}}while(0)
#include <unistd.h>
#include <sys/stat.h>
static int checkpoint_probe_v10(void){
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
    OriginAIWorldV10 *w=NULL,*copy=NULL;
    OriginAIWorldV9 *old=NULL;OriginAICheckpointReportV9 old_report;
    uint8_t old_version_hash[64];
    CHECK(originai_v9_create(7,ORIGINAI_V9_SYNTHETIC_REGION,5,&old)==0);
    CHECK(originai_v9_hash(old,old_version_hash)==0&&originai_v9_checkpoint_save(old,p,len,&old_report)==0&&originai_v9_close(old)==0);old=NULL;
    OriginAICheckpointReportV10 r;
    CHECK(originai_v10_checkpoint_load(p,len,&copy,&r)==13&&copy==NULL);
    uint8_t old_hash[64],new_hash[64],read_hash[64];
    CHECK(originai_v10_create(7,ORIGINAI_V10_SYNTHETIC_REGION,5,&w)==0);
    CHECK(originai_v10_hash(w,old_hash)==0);
    CHECK(originai_v10_checkpoint_save(w,p,len,&r)==0&&r.selected_present&&r.selected_slot==0&&r.selected.generation==1);
    CHECK(!memcmp(r.selected.state_hash,old_hash,64));
    OriginAIProgressV10 progress;
    CHECK(originai_v10_advance(w,3,UINT32_MAX,&progress)==0&&originai_v10_hash(w,new_hash)==0);
    CHECK(memcmp(old_hash,new_hash,64)!=0);
    CHECK(originai_v10_checkpoint_save(w,p,len,&r)==0&&r.selected_slot==1&&r.selected.generation==2&&r.prior_generation==1);
    CHECK(originai_v10_checkpoint_inspect(p,len,&r)==0&&r.slots[0].status==1&&r.slots[1].status==1);
    CHECK(originai_v10_checkpoint_load(p,len,&copy,&r)==0&&r.selected_slot==1&&!r.invalid_peer);
    CHECK(originai_v10_hash(copy,read_hash)==0&&!memcmp(read_hash,new_hash,64)&&originai_v10_close(copy)==0);copy=NULL;
    n=snprintf(path,sizeof(path),"%s/checkpoint-b.oai10c",dir);
    CHECK(n>0&&(size_t)n<sizeof(path));
    FILE *file=fopen(path,"r+b");CHECK(file&&fseek(file,32,SEEK_SET)==0);
    int ch=fgetc(file);CHECK(ch!=EOF&&fseek(file,32,SEEK_SET)==0&&fputc(ch^1,file)!=EOF&&fclose(file)==0);
    CHECK(originai_v10_checkpoint_load(p,len,&copy,&r)==0&&r.selected_slot==0&&r.invalid_peer&&r.slots[1].status==2&&r.slots[1].reason==3);
    CHECK(originai_v10_hash(copy,read_hash)==0&&!memcmp(read_hash,old_hash,64)&&originai_v10_close(copy)==0);copy=NULL;
    CHECK(originai_v10_checkpoint_save(w,p,len,&r)==0&&r.selected.generation==2&&r.selected_slot==1);
    CHECK(originai_v10_checkpoint_load(p,len,&copy,&r)==0&&originai_v10_hash(copy,read_hash)==0&&!memcmp(read_hash,new_hash,64));
    CHECK(originai_v10_close(copy)==0&&originai_v10_close(w)==0);
    CHECK(originai_v9_checkpoint_load(p,len,&old,&old_report)==0&&originai_v9_hash(old,read_hash)==0&&!memcmp(read_hash,old_version_hash,64)&&originai_v9_close(old)==0);
    const char *files[]={"checkpoint-a.oai10c","checkpoint-b.oai10c","checkpoint-a.oai9c","checkpoint.lock"};
    for(size_t i=0;i<sizeof(files)/sizeof(files[0]);i++){
        n=snprintf(path,sizeof(path),"%s/%s",dir,files[i]);
        CHECK(n>0&&(size_t)n<sizeof(path)&&unlink(path)==0);
    }
    CHECK(rmdir(dir)==0);
    REPORT("V10_CHECKPOINT_OK abi=%s hash=%.*s\n",TEST_ABI,64,(const char*)new_hash);
    return 0;
}

/* Insert before originai_v10_probe in tests/session_v10.c; call only once
 * actual optional autonomy Rust fixture has passed. No manual cargo offer.
 */
static void autonomy_fill(OriginAIWorldV10*w,uint64_t actor){
    OriginAIEntityV10 e;
    if(originai_v10_entity(w,actor,&e)!=0||e.life!=ORIGINAI_V3_ALIVE)return;
    if(e.inventory[ORIGINAI_V3_FOOD]<10)(void)originai_v10_gather(w,actor,ORIGINAI_V3_FOOD,8);
    if(e.inventory[ORIGINAI_V3_WATER]<10)(void)originai_v10_gather(w,actor,ORIGINAI_V3_WATER,8);
}
static int autonomy_probe_v10(void){
    const uint8_t a_name[]="Home",b_name[]="Neighbor";
    for(uint64_t seed=1;seed<256;seed++){
        OriginAIWorldV10*w=NULL;uint64_t source,dest,peer;uint32_t reply;
        CHECK(originai_v10_create(seed,ORIGINAI_V10_SYNTHETIC_REGION,1,&w)==0);
        CHECK(originai_v10_establish(w,1,a_name,4,&source)==0);
        CHECK(originai_v10_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,30,1,0,&peer)==0&&originai_v10_establish(w,peer,b_name,8,&dest)==0);
        OriginAICargoAutonomyV10 mode;
        CHECK(originai_v10_cargo_autonomy(w,&mode)==0&&!mode.enabled&&!mode.remembered_contacts);
        CHECK(originai_v10_set_cargo_autonomy(w,1)==0);
        autonomy_fill(w,1);autonomy_fill(w,peer);
        if(originai_v10_gather(w,1,ORIGINAI_V3_WOOD,12)!=0){CHECK(originai_v10_close(w)==0);continue;}
        OriginAIProgressV10 progress;OriginAICargoContactV10 contact;
        for(unsigned n=0;n<5;n++){
            CHECK(originai_v10_cargo_contact(w,1,&contact)==0);
            if(contact.present&&contact.peer==peer&&contact.settlement==dest)break;
            (void)originai_v10_offer_travel(w,1,1,0,&reply);
            (void)originai_v10_offer_travel(w,peer,1,0,&reply);
            autonomy_fill(w,1);autonomy_fill(w,peer);
            CHECK(originai_v10_advance(w,1,UINT32_MAX,&progress)==0);
        }
        CHECK(originai_v10_cargo_contact(w,1,&contact)==0);
        if(!contact.present||contact.peer!=peer||contact.settlement!=dest){CHECK(originai_v10_close(w)==0);continue;}
        CHECK(contact.observed_day>0);
        for(unsigned n=0;n<29;n++){
            OriginAIEntityV10 actor,receiver;
            CHECK(originai_v10_entity(w,1,&actor)==0&&originai_v10_entity(w,peer,&receiver)==0);
            if(actor.life!=ORIGINAI_V3_ALIVE||receiver.life!=ORIGINAI_V3_ALIVE)break;
            // Existing strategic travel API independently accepts or refuses;
            // active cargo owns movement and returns Busy, not overwritten.
            (void)originai_v10_offer_travel(w,1,0,0,&reply);
            (void)originai_v10_offer_travel(w,peer,1,0,&reply);
            autonomy_fill(w,1);autonomy_fill(w,peer);
            if(actor.x==0&&actor.y==0&&actor.inventory[ORIGINAI_V3_WOOD]<8)(void)originai_v10_gather(w,1,ORIGINAI_V3_WOOD,8);
            CHECK(originai_v10_advance(w,1,UINT32_MAX,&progress)==0);
            uint32_t count;CHECK(originai_v10_cargo_count(w,&count)==0);
            for(uint64_t id=1;id<=count;id++){
                OriginAICargoV10 j;OriginAICargoProvenanceV10 prov;
                CHECK(originai_v10_cargo(w,id,&j)==0&&originai_v10_cargo_provenance(w,id,&prov)==0);
                if(j.actor!=1||j.source!=source||j.destination!=dest||j.status!=ORIGINAI_V10_CARGO_DELIVERED)continue;
                CHECK(prov.autonomous&&prov.contact_present&&prov.contact_day>0&&prov.contact_day<=j.posted_day);
                CHECK(j.receiver==peer&&j.receiver_present&&j.ended_day>j.posted_day&&j.resource==ORIGINAI_V3_WOOD&&j.amount==4);
                OriginAISettlementV10 s;CHECK(originai_v10_settlement(w,dest,&s)==0&&s.stock[ORIGINAI_V3_WOOD]>=4);
                uint8_t h[64],r[64];uint32_t len;CHECK(originai_v10_hash(w,h)==0&&originai_v10_save(w,ORIGINAI_V10_COMPACT,NULL,0,&len)==0);
                uint8_t*buf=malloc(len);CHECK(buf);OriginAIWorldV10*copy=NULL;
                CHECK(originai_v10_save(w,ORIGINAI_V10_COMPACT,buf,len,&len)==0&&originai_v10_load(buf,len,&copy)==0);
                CHECK(originai_v10_hash(copy,r)==0&&!memcmp(h,r,64)&&originai_v10_close(copy)==0);
                free(buf);CHECK(originai_v10_close(w)==0);
                REPORT("V10_AUTONOMY_OK abi=%s hash=%.*s\n",TEST_ABI,64,(const char*)h);return 0;
            }
        }
        CHECK(originai_v10_close(w)==0);
    }
    REPORT("FAIL v10 no actual autonomous cargo receipt\n");return 1;
}

/* Insert before originai_v10_probe; small real ABI fixture only. Large
 * 100k/365 evidence uses dedicated optimized benchmark, not mobile claim. */
static int record_budget_probe_v10(void){
    OriginAIWorldV10 *w=NULL,*copy=NULL;
    CHECK(originai_v10_create_reserved(7,5,110001,&w)==ORIGINAI_V10_INVALID&&w==NULL);
    CHECK(originai_v10_create_reserved(7,100001,110000,&w)==ORIGINAI_V10_INVALID&&w==NULL);
    CHECK(originai_v10_create_reserved(7,5,110000,&w)==0);
    OriginAIRecordCapacityV10 c;
    CHECK(originai_v10_record_capacity(w,&c)==0&&c.total_records==5&&c.living==5&&c.ready_births==0);
    CHECK(c.initial_limit==100000&&c.living_limit==100000&&c.lifetime_limit==110000&&c.opted_in);
    CHECK(originai_v10_configure_record_limit(w,109000)==ORIGINAI_V10_INVALID);
    uint8_t h[64],r[64];uint32_t n;
    CHECK(originai_v10_hash(w,h)==0&&originai_v10_save(w,ORIGINAI_V10_COMPACT,NULL,0,&n)==0);
    uint8_t*buf=malloc(n);CHECK(buf);
    CHECK(originai_v10_save(w,ORIGINAI_V10_COMPACT,buf,n,&n)==0&&originai_v10_load(buf,n,&copy)==0);
    CHECK(originai_v10_record_capacity(copy,&c)==0&&c.lifetime_limit==110000&&c.opted_in);
    CHECK(originai_v10_hash(copy,r)==0&&!memcmp(h,r,64));
    free(buf);CHECK(originai_v10_close(copy)==0&&originai_v10_close(w)==0);w=NULL;
    CHECK(originai_v10_create(7,ORIGINAI_V10_CANONICAL,5,&w)==0);
    CHECK(originai_v10_configure_record_limit(w,110000)==ORIGINAI_V10_INVALID);
    CHECK(originai_v10_record_capacity(w,&c)==0&&c.lifetime_limit==100000&&!c.opted_in&&originai_v10_close(w)==0);
    REPORT("V10_RECORD_RESERVE_OK abi=%s hash=%.*s\n",TEST_ABI,64,(const char*)h);return 0;
}

int originai_v10_probe(void){
    CHECK(checkpoint_probe_v10()==0 && autonomy_probe_v10()==0 && record_budget_probe_v10()==0);
    struct timespec begin,end;struct rusage usage;
    CHECK(clock_gettime(CLOCK_MONOTONIC,&begin)==0&&originai_v10_version()==10);
    const uint8_t source_name[]="Source",dest_name[]="Destination";
    uint8_t hash[64],other[64];unsigned success=0,refusal=0;
    for(uint64_t seed=1;seed<256&&!(success&&refusal);seed++){
        OriginAIWorldV10*w=NULL,*copy=NULL;
        CHECK(originai_v10_create(seed,ORIGINAI_V10_SYNTHETIC_REGION,1,&w)==0);
        uint64_t source,dest,peer,id;
        CHECK(originai_v10_establish(w,1,source_name,6,&source)==0);
        CHECK(originai_v10_spawn_synthetic(w,ORIGINAI_V3_HUMAN,0,30,1,0,&peer)==0);
        CHECK(originai_v10_establish(w,peer,dest_name,11,&dest)==0);
        if(originai_v10_gather(w,1,ORIGINAI_V3_WOOD,8)||
           originai_v10_gather(w,1,ORIGINAI_V3_FOOD,8)||
           originai_v10_gather(w,1,ORIGINAI_V3_WATER,8)||
           originai_v10_gather(w,peer,ORIGINAI_V3_FOOD,8)||
           originai_v10_gather(w,peer,ORIGINAI_V3_WATER,8)){
            CHECK(originai_v10_close(w)==0);continue;
        }
        uint32_t code=originai_v10_offer_cargo(w,1,peer,ORIGINAI_V3_WOOD,8,&id);
        if(code!=0){CHECK(originai_v10_close(w)==0);continue;}
        OriginAICargoV10 cargo;
        CHECK(originai_v10_cargo(w,id,&cargo)==0);
        if(cargo.status!=ORIGINAI_V10_CARGO_OUTBOUND){CHECK(originai_v10_close(w)==0);continue;}
        OriginAIEntityV10 actor;OriginAISettlementV10 target;
        CHECK(originai_v10_entity(w,1,&actor)==0&&actor.inventory[ORIGINAI_V3_WOOD]==0&&actor.x==0);
        CHECK(originai_v10_settlement(w,dest,&target)==0&&target.stock[ORIGINAI_V3_WOOD]==0);
        uint32_t bytes;CHECK(originai_v10_save(w,ORIGINAI_V10_COMPACT,NULL,0,&bytes)==0);
        uint8_t*buf=malloc(bytes);CHECK(buf);
        CHECK(originai_v10_save(w,ORIGINAI_V10_COMPACT,buf,bytes,&bytes)==0&&!memcmp(buf,"OAI10Z",6));
        CHECK(originai_v10_load(buf,bytes,&copy)==0);
        OriginAIWorldV9*old=NULL;CHECK(originai_v9_load(buf,bytes,&old)==ORIGINAI_V9_BAD_SAVE&&old==NULL);
        free(buf);
        OriginAIProgressV10 p;
        CHECK(originai_v10_advance(w,1,UINT32_MAX,&p)==0);
        CHECK(originai_v10_advance(copy,1,1,&p)==0&&originai_v10_advance(copy,0,UINT32_MAX,&p)==0);
        CHECK(originai_v10_hash(w,hash)==0&&originai_v10_hash(copy,other)==0&&!memcmp(hash,other,64));
        CHECK(originai_v10_close(copy)==0);
        CHECK(originai_v10_cargo(w,id,&cargo)==0);
        CHECK(originai_v10_settlement(w,dest,&target)==0&&originai_v10_entity(w,1,&actor)==0);
        OriginAICargoTotalsV10 totals;CHECK(originai_v10_cargo_totals(w,&totals)==0);
        if(cargo.status==ORIGINAI_V10_CARGO_DELIVERED){
            CHECK(cargo.receiver_present&&cargo.ended_day==1&&cargo.end_x==1&&actor.x==1&&target.stock[ORIGINAI_V3_WOOD]==8);
            CHECK(actor.inventory[ORIGINAI_V3_WOOD]==0&&totals.delivered[ORIGINAI_V3_WOOD]==8);success=1;
        }else if(cargo.status==ORIGINAI_V10_CARGO_RECEIVER_REFUSED){
            CHECK(cargo.receiver_present&&actor.inventory[ORIGINAI_V3_WOOD]==8&&target.stock[ORIGINAI_V3_WOOD]==0);
            CHECK(totals.delivered[ORIGINAI_V3_WOOD]==0);refusal=1;
        }
        CHECK(originai_v10_close(w)==0);
    }
    CHECK(success&&refusal);
    CHECK(clock_gettime(CLOCK_MONOTONIC,&end)==0&&getrusage(RUSAGE_SELF,&usage)==0);
    int64_t elapsed=(int64_t)(end.tv_sec-begin.tv_sec)*1000000000LL+end.tv_nsec-begin.tv_nsec;
    REPORT("V10_OK abi=%s elapsed_ns=%" PRId64 " peak_rss_kib=%ld hash=%.*s\n",TEST_ABI,elapsed,usage.ru_maxrss,64,(const char*)hash);
    return 0;
}
#ifndef __ANDROID__
int main(void){return originai_v10_probe();}
#endif
