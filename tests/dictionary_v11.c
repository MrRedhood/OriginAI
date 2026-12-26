#define _POSIX_C_SOURCE 200809L
#include "originai_dictionary_v11.h"
#include <stdint.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <sys/stat.h>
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
_Static_assert(offsetof(OriginAIDictionaryPreflightV11,result)==24,"dictionary preflight ABI");
#define CHECK(x) do{if(!(x)){REPORT("FAIL dictionary11 abi=%s line=%d\n",TEST_ABI,__LINE__);return 1;}}while(0)
int originai_dictionary_v11_probe(void){
    CHECK(originai_v10_dictionary_format_v11()==11&&originai_v10_version()==10);
    struct timespec begin,end;struct rusage usage;CHECK(clock_gettime(CLOCK_MONOTONIC,&begin)==0);
    OriginAIWorldV10*w=NULL,*copy=NULL;
    CHECK(originai_v10_create_reserved(7,32,110000,&w)==0);
    OriginAIProgressV10 progress;CHECK(originai_v10_advance(w,8,17,&progress)==0);
    uint8_t original[64],restored[64];CHECK(originai_v10_hash(w,original)==0);
    uint64_t raw;uint32_t plain_len;OriginAIDictionaryPreflightV11 metrics;
    CHECK(originai_v10_dictionary_raw_bytes_v11(w,&raw)==0);
    CHECK(originai_v10_save(w,ORIGINAI_V10_JSON,NULL,0,&plain_len)==0&&raw<plain_len);
    CHECK(originai_v10_dictionary_preflight_v11(w,&metrics)==0&&metrics.result==0&&metrics.raw_bytes==raw);
    uint32_t len;CHECK(originai_v10_dictionary_save_v11(w,NULL,0,&len)==0&&metrics.container_bytes==len);
    uint8_t*bytes=malloc(len);CHECK(bytes);memset(bytes,0x5A,len);
    CHECK(originai_v10_dictionary_save_v11(w,bytes,len-1,&len)==ORIGINAI_V10_CAPACITY&&bytes[0]==0x5A);
    CHECK(originai_v10_dictionary_save_v11(w,bytes,len,&len)==0&&!memcmp(bytes,"OAI11D",6));
    CHECK(originai_v10_load(bytes,len,&copy)==ORIGINAI_V10_BAD_SAVE&&copy==NULL);
    CHECK(originai_v10_dictionary_load_v11(bytes,len,&copy)==0&&originai_v10_hash(copy,restored)==0&&!memcmp(original,restored,64));
    OriginAIRecordCapacityV10 capacity;CHECK(originai_v10_record_capacity(copy,&capacity)==0&&capacity.opted_in&&capacity.lifetime_limit==110000);
    bytes[len-1]^=1;OriginAIWorldV10*invalid=NULL;
    CHECK(originai_v10_dictionary_load_v11(bytes,len,&invalid)==ORIGINAI_V10_BAD_SAVE&&invalid==NULL);
    free(bytes);CHECK(originai_v10_close(copy)==0);copy=NULL;
    uint32_t ordinary_len;CHECK(originai_v10_save(w,ORIGINAI_V10_COMPACT,NULL,0,&ordinary_len)==0);
    bytes=malloc(ordinary_len);CHECK(bytes);
    CHECK(originai_v10_save(w,ORIGINAI_V10_COMPACT,bytes,ordinary_len,&ordinary_len)==0);
    CHECK(originai_v10_dictionary_load_v11(bytes,ordinary_len,&copy)==ORIGINAI_V10_BAD_SAVE&&copy==NULL);free(bytes);
    const char*base=getenv("ORIGINAI_CHECKPOINT_DIR");
#ifndef __ANDROID__
    if(!base)base=getenv("TMPDIR");
    if(!base)base="/tmp";
#endif
    CHECK(base&&*base);char dir[4096],path[4096];int n=snprintf(dir,sizeof(dir),"%s/originai-dict-checkpoint-XXXXXX",base);
    CHECK(n>0&&(size_t)n<sizeof(dir)&&mkdtemp(dir)!=NULL);
    const uint8_t*p=(const uint8_t*)dir;uint32_t dlen=(uint32_t)strlen(dir);
    OriginAICheckpointReportV10 receipt;
    CHECK(originai_v10_checkpoint_save(w,p,dlen,&receipt)==0);
    CHECK(originai_v10_dictionary_checkpoint_load_v11(p,dlen,&copy,&receipt)==13&&copy==NULL);
    CHECK(originai_v10_dictionary_checkpoint_save_v11(w,p,dlen,&receipt)==0&&receipt.selected.generation==1);
    CHECK(originai_v10_advance(w,0,UINT32_MAX,&progress)==0&&originai_v10_hash(w,restored)==0&&memcmp(original,restored,64)!=0);
    CHECK(originai_v10_dictionary_checkpoint_save_v11(w,p,dlen,&receipt)==0&&receipt.selected.generation==2);
    CHECK(originai_v10_dictionary_checkpoint_inspect_v11(p,dlen,&receipt)==0&&receipt.slots[0].status==1&&receipt.slots[1].status==1);
    n=snprintf(path,sizeof(path),"%s/checkpoint-b.oai11d",dir);CHECK(n>0&&(size_t)n<sizeof(path));
    FILE*f=fopen(path,"r+b");CHECK(f&&fseek(f,32,SEEK_SET)==0);
    int ch=fgetc(f);CHECK(ch!=EOF&&fseek(f,32,SEEK_SET)==0&&fputc(ch^1,f)!=EOF&&fclose(f)==0);
    CHECK(originai_v10_dictionary_checkpoint_load_v11(p,dlen,&copy,&receipt)==0&&receipt.invalid_peer&&receipt.selected.generation==1);
    uint8_t recovered[64];CHECK(originai_v10_hash(copy,recovered)==0&&!memcmp(recovered,original,64)&&originai_v10_close(copy)==0);copy=NULL;
    CHECK(originai_v10_checkpoint_load(p,dlen,&copy,&receipt)==0&&originai_v10_hash(copy,recovered)==0&&!memcmp(recovered,original,64)&&originai_v10_close(copy)==0);copy=NULL;
    CHECK(originai_v10_dictionary_checkpoint_save_v11(w,p,dlen,&receipt)==0&&receipt.selected.generation==2);
    CHECK(originai_v10_dictionary_checkpoint_load_v11(p,dlen,&copy,&receipt)==0&&originai_v10_hash(copy,recovered)==0&&!memcmp(recovered,restored,64));
    CHECK(originai_v10_close(copy)==0&&originai_v10_close(w)==0);
    const char*files[]={"checkpoint-a.oai11d","checkpoint-b.oai11d","checkpoint-a.oai10c","checkpoint.lock"};
    for(size_t i=0;i<sizeof(files)/sizeof(files[0]);i++){
        n=snprintf(path,sizeof(path),"%s/%s",dir,files[i]);CHECK(n>0&&(size_t)n<sizeof(path)&&unlink(path)==0);
    }
    CHECK(rmdir(dir)==0&&clock_gettime(CLOCK_MONOTONIC,&end)==0&&getrusage(RUSAGE_SELF,&usage)==0);
    int64_t elapsed=(int64_t)(end.tv_sec-begin.tv_sec)*1000000000LL+end.tv_nsec-begin.tv_nsec;
    REPORT("DICTIONARY11_OK abi=%s plain=%u raw=%" PRIu64 " compact=%u elapsed_ns=%" PRId64 " peak_rss_kib=%ld hash=%.*s\n",TEST_ABI,plain_len,raw,len,elapsed,usage.ru_maxrss,64,(const char*)restored);
    return 0;
}
#ifndef __ANDROID__
int main(void){return originai_dictionary_v11_probe();}
#endif
