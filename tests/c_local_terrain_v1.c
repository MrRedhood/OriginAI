/* Independent C consumer of the additive v20 terrain schema 1. */
#include "originai_v20.h"
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static uint8_t *read_receipt(const char *path,uint32_t *n){
    FILE *f=fopen(path,"rb");assert(f);
    assert(fseek(f,0,SEEK_END)==0);
    long size=ftell(f);assert(size>0&&size<=262144);
    rewind(f);uint8_t *p=malloc((size_t)size);assert(p);
    assert(fread(p,1,(size_t)size,f)==(size_t)size);assert(fclose(f)==0);
    *n=(uint32_t)size;return p;
}
int main(int argc,char **argv){
    assert(argc==4);
    uint32_t n;uint8_t *bytes=read_receipt(argv[1],&n);
    OriginAIWorldV20 *w=NULL,*d=NULL;
    assert(originai_v20_create_local_terrain_v1(20261228,bytes,n,&w)==ORIGINAI_V20_INVALID && !w);
    assert(originai_v20_create_local_terrain_v1(20261227,bytes,n,&w)==0&&w);free(bytes);
    assert(originai_v20_create(20261227,ORIGINAI_V20_CANONICAL,5,&d)==0);
    OriginAIChunkV20 local,standard;
    assert(originai_v20_chunk(w,0,0,&local)==0&&local.terrain==2&&local.travel_cost==2&&local.capacity[2]==10000);
    assert(originai_v20_chunk(d,0,0,&standard)==0&&standard.terrain==1&&standard.travel_cost==1&&standard.capacity[2]==250);
    uint8_t digest[64],state[64],state2[64],digest2[64];
    assert(originai_v20_local_terrain_hash_v1(d,digest)==ORIGINAI_V20_INVALID);
    assert(originai_v20_local_terrain_hash_v1(w,digest)==0);
    assert(originai_v20_hash(w,state)==0);
    assert(originai_v20_chunk(w,2,0,&local)==ORIGINAI_V20_INVALID);
    uint32_t reply=0;assert(originai_v20_offer_travel(w,1,64,0,&reply)==ORIGINAI_V20_NO_ROUTE);
    assert(originai_v20_hash(w,state2)==0&&memcmp(state,state2,64)==0);
    assert(originai_v20_gather(w,1,2,7)==0);
    assert(originai_v20_chunk(w,0,0,&local)==0&&local.available[2]==9993);
    uint32_t len=0;
    assert(originai_v20_save(w,ORIGINAI_V20_COMPACT,NULL,0,&len)==0&&len>0);
    uint8_t *snapshot=malloc(len);assert(snapshot);
    assert(originai_v20_save(w,ORIGINAI_V20_COMPACT,snapshot,len,&len)==0);
    OriginAIWorldV20 *restored=NULL;
    assert(originai_v20_load(snapshot,len,&restored)==0&&restored);free(snapshot);
    assert(originai_v20_local_terrain_hash_v1(restored,digest2)==0&&!memcmp(digest,digest2,64));
    assert(originai_v20_hash(w,state)==0&&originai_v20_hash(restored,state2)==0&&!memcmp(state,state2,64));
    assert(originai_v20_close(w)==0&&originai_v20_close(d)==0&&originai_v20_close(restored)==0);
    bytes=read_receipt(argv[2],&n);w=NULL;
    assert(originai_v20_create_local_terrain_v1(20261227,bytes,n,&w)==ORIGINAI_V20_INVALID&&!w);free(bytes);
    bytes=read_receipt(argv[3],&n);
    assert(originai_v20_create_local_terrain_v1(20261227,bytes,n,&w)==0);free(bytes);
    assert(originai_v20_chunk(w,-2,0,&local)==0&&local.terrain==6&&local.travel_cost==0);
    assert(originai_v20_chunk(w,-1,0,&local)==ORIGINAI_V20_INVALID);
    assert(originai_v20_offer_travel(w,1,-1,0,&reply)==ORIGINAI_V20_NO_ROUTE);
    assert(originai_v20_close(w)==0);
    printf("NATIVE_LOCAL_C_ABI passed source=%.*s\n",64,digest);
    return 0;
}
