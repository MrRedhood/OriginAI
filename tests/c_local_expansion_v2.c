/* Independent native caller; actual sampled terrain fixture, no stock imports. */
#include "originai_v20.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static uint8_t *read_file(const char *path,uint32_t *n){
    FILE *f=fopen(path,"rb");assert(f);
    assert(fseek(f,0,SEEK_END)==0);long size=ftell(f);assert(size>0&&size<=262144);
    rewind(f);uint8_t *p=malloc((size_t)size);assert(p);
    assert(fread(p,1,(size_t)size,f)==(size_t)size);assert(fclose(f)==0);
    *n=(uint32_t)size;return p;
}
static uint8_t *save(OriginAIWorldV20 *w,uint32_t *n){
    assert(originai_v20_save(w,ORIGINAI_V20_COMPACT,NULL,0,n)==0&&*n);
    uint8_t *p=malloc(*n);assert(p);
    assert(originai_v20_save(w,ORIGINAI_V20_COMPACT,p,*n,n)==0);
    return p;
}
int main(int argc,char **argv){
    assert(argc>=3);
    uint32_t n=0;uint8_t *receipt=read_file(argv[1],&n);
    OriginAIWorldV20 *w=NULL,*restored=NULL;
    assert(originai_v20_create_local_terrain_v1(20261227,receipt,n,&w)==0&&w);
    free(receipt);
    uint8_t digest[64],state[64],check[64];
    assert(originai_v20_local_terrain_hash_v1(w,digest)==0);
    assert(!memcmp(digest,"512d384e9eacafe5633a82dbec17270d31c2ee7f8e1dfc5462c217b121b27342",64));
    assert(originai_v20_gather(w,1,2,7)==0);
    OriginAIChunkV20 origin;
    assert(originai_v20_chunk(w,0,0,&origin)==0&&origin.available[2]==9993);
    assert(originai_v20_hash(w,state)==0);
    uint32_t baseline_len=0;uint8_t *baseline=save(w,&baseline_len);
    if(argc==4){
        FILE *f=fopen(argv[3],"wb");assert(f);
        assert(fwrite(baseline,1,baseline_len,f)==baseline_len);assert(fclose(f)==0);
    }
    printf("NATIVE_V1_BASELINE source=%.*s state=%.*s compact_bytes=%u\n",64,digest,64,state,baseline_len);
#ifdef ORIGINAI_V20_HAS_LOCAL_TERRAIN_EXPANSION_V2
    receipt=read_file(argv[2],&n);
    OriginAIChunkV20 outer;
    assert(originai_v20_chunk(w,2,0,&outer)==ORIGINAI_V20_INVALID);
    uint32_t reply=0;assert(originai_v20_offer_travel(w,1,64,0,&reply)==ORIGINAI_V20_NO_ROUTE);
    uint8_t bad[64];memset(bad,'a',sizeof bad);
    assert(originai_v20_extend_local_terrain_v2(w,bad,receipt,n)==ORIGINAI_V20_INVALID);
    assert(originai_v20_extend_local_terrain_v2(w,digest,receipt,n-1)==ORIGINAI_V20_INVALID);
    assert(originai_v20_hash(w,check)==0&&!memcmp(state,check,64));
    assert(originai_v20_extend_local_terrain_v2(w,digest,receipt,n)==0);
    assert(originai_v20_local_terrain_hash_v1(w,check)==0);
    assert(!memcmp(check,"f2d388323c922940ab6fcbba16f82e3c8ad9dacfc1490461faa14b1bd0155d94",64));
    assert(originai_v20_chunk(w,2,0,&outer)==0&&outer.terrain==2&&outer.capacity[2]==10000);
    assert(originai_v20_chunk(w,0,0,&origin)==0&&origin.available[2]==9993);
    assert(originai_v20_chunk(w,3,0,&outer)==ORIGINAI_V20_INVALID);
    assert(originai_v20_extend_local_terrain_v2(w,digest,receipt,n)==ORIGINAI_V20_INVALID);free(receipt);
    uint32_t extended_len=0;uint8_t *extended=save(w,&extended_len);
    assert(originai_v20_load(extended,extended_len,&restored)==0&&restored);free(extended);
    assert(originai_v20_hash(w,state)==0&&originai_v20_hash(restored,check)==0&&!memcmp(state,check,64));
    assert(originai_v20_close(restored)==0);restored=NULL;
    assert(originai_v20_load(baseline,baseline_len,&restored)==0&&restored);
    assert(originai_v20_local_terrain_hash_v1(restored,check)==0&&!memcmp(digest,check,64));
    assert(originai_v20_chunk(restored,2,0,&outer)==ORIGINAI_V20_INVALID);
    assert(originai_v20_close(restored)==0);
    printf("NATIVE_LOCAL_EXPANSION_C state=%.*s expanded_bytes=%u\n",64,state,extended_len);
#else
    (void)restored;(void)check;
#endif
    free(baseline);assert(originai_v20_close(w)==0);
    return 0;
}
