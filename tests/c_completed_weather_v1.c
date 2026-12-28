/* Actual native completed-day weather caller, no presentation heuristics. */
#include "originai_v20.h"
#include <assert.h>
#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
_Static_assert(sizeof(OriginAICompletedWeatherV20V1)==44,"fixed weather receipt");
static uint8_t *read_receipt(const char *path,uint32_t *n){
    FILE *f=fopen(path,"rb");assert(f&&!fseek(f,0,SEEK_END));
    long size=ftell(f);assert(size>0&&size<=262144);rewind(f);
    uint8_t *p=malloc((size_t)size);assert(p&&fread(p,1,(size_t)size,f)==(size_t)size);assert(!fclose(f));*n=(uint32_t)size;return p;
}
static OriginAICompletedWeatherV20V1 get(OriginAIWorldV20 *w,int32_t x,int32_t y,uint32_t day){
    OriginAICompletedWeatherV20V1 out={0};
    assert(originai_v20_completed_weather_v1(w,x,y,&out)==0);
    assert(out.schema==1&&out.day==day&&out.x==x&&out.y==y);
    assert(out.temperature_deci_c>=-750&&out.temperature_deci_c<=650);
    assert(out.rainfall_mm<=80&&out.wind_kmh>=3&&out.wind_kmh<=95);
    assert(out.drought<=1&&out.storm<=1&&out.heat_exposure<=100&&out.cold_exposure<=100);
    assert(!out.drought||(!out.rainfall_mm&&!out.storm));
    return out;
}
int main(int argc,char **argv){
    assert(argc==3);
    unsigned rainy=0,drought=0,clear=0,storms=0;
    for(uint64_t seed=1;seed<=32;seed++){
        OriginAIWorldV20 *w=NULL;assert(originai_v20_create(seed,ORIGINAI_V20_CANONICAL,5,&w)==0&&w);
        uint8_t before[64],after[64];assert(originai_v20_hash(w,before)==0);
        OriginAIExecutionV20 e0,e1;assert(originai_v20_execution(w,&e0)==0);
        OriginAICompletedWeatherV20V1 a=get(w,0,0,0),b=get(w,0,0,0);
        assert(!memcmp(&a,&b,sizeof a));
        rainy+=a.rainfall_mm>0;drought+=a.drought;clear+=!a.rainfall_mm&&!a.drought;storms+=a.storm;
        assert(originai_v20_execution(w,&e1)==0&&e0.loaded_chunks==e1.loaded_chunks&&e0.route_cache_entries==e1.route_cache_entries);
        assert(originai_v20_hash(w,after)==0&&!memcmp(before,after,64));
        if(seed==1||seed==4||seed==9||seed==12)
            printf("COMPLETED_WEATHER seed=%llu day=%u temperature=%d rain=%u wind=%u drought=%u storm=%u\n",(unsigned long long)seed,a.day,a.temperature_deci_c,a.rainfall_mm,a.wind_kmh,a.drought,a.storm);
        assert(originai_v20_close(w)==0);
    }
    assert(rainy&&drought&&clear&&storms);
    OriginAIWorldV20 *w=NULL,*standard=NULL;uint32_t n;
    uint8_t *bytes=read_receipt(argv[1],&n);
    assert(originai_v20_create_local_terrain_v1(20261227,bytes,n,&w)==0);free(bytes);
    assert(originai_v20_create(20261227,ORIGINAI_V20_CANONICAL,5,&standard)==0);
    OriginAICompletedWeatherV20V1 local=get(w,0,0,0),plain=get(standard,0,0,0);
    assert(local.temperature_deci_c!=plain.temperature_deci_c);
    assert(originai_v20_close(standard)==0);
    OriginAICompletedWeatherV20V1 untouched={.schema=99};
    assert(originai_v20_completed_weather_v1(w,2,0,&untouched)==ORIGINAI_V20_INVALID&&untouched.schema==99);
    assert(originai_v20_completed_weather_v1(w,INT32_MAX,0,&untouched)==ORIGINAI_V20_INVALID&&untouched.schema==99);
    uint8_t digest[64];assert(originai_v20_local_terrain_hash_v1(w,digest)==0);
    bytes=read_receipt(argv[2],&n);
    assert(originai_v20_extend_local_terrain_v2(w,digest,bytes,n)==0);free(bytes);
    uint8_t before[64],after[64];assert(originai_v20_hash(w,before)==0);
    OriginAICompletedWeatherV20V1 outer=get(w,2,0,0);
    assert(outer.x==2&&originai_v20_hash(w,after)==0&&!memcmp(before,after,64));
    assert(originai_v20_completed_weather_v1(w,3,0,&untouched)==ORIGINAI_V20_INVALID&&untouched.schema==99);
    OriginAIProgressV20 p;assert(originai_v20_advance(w,1,1,&p)==0&&p.core.pending_days>0);
    assert(originai_v20_completed_weather_v1(w,0,0,&untouched)==ORIGINAI_V20_BUSY&&untouched.schema==99);
    while(p.core.pending_days)assert(originai_v20_advance(w,0,32,&p)==0);
    local=get(w,0,0,1);assert(local.day==1);
    assert(originai_v20_close(w)==0);
    printf("COMPLETED_WEATHER_C PASS seeds=32 rainy=%u drought=%u clear=%u storms=%u\n",rainy,drought,clear,storms);
    return 0;
}
