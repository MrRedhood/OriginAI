#include "compact_v4.h"
#include <stdint.h>
#include <string.h>
static int roundtrip(uint32_t mode){
    uint8_t raw[4096],compressed[4096],decoded[4096];
    for(uint32_t i=0;i<sizeof(raw);++i)raw[i]=static_cast<uint8_t>(i%17);
    auto* enc=originai_compact_v4_create(mode);
    if(!enc)return 2;
    uint32_t input=0,output=0;
    while(input<sizeof(raw)){
        auto r=originai_compact_v4_step(enc,raw+input,sizeof(raw)-input,compressed+output,17,0);
        if(r.status||(!r.consumed&&!r.produced)){originai_compact_v4_destroy(enc);return 3;}
        input+=r.consumed;output+=r.produced;
        if(output>sizeof(compressed)-17){originai_compact_v4_destroy(enc);return 4;}
    }
    for(;;){
        auto r=originai_compact_v4_step(enc,nullptr,0,compressed+output,17,1);
        output+=r.produced;
        if(r.status==1)break;
        if(r.status||!r.produced||output>sizeof(compressed)-17){originai_compact_v4_destroy(enc);return 5;}
    }
    originai_compact_v4_destroy(enc);
    auto* dec=originai_compact_v4_create(1);
    if(!dec)return 6;
    uint32_t read=0,written=0;
    for(;;){
        uint8_t scratch[19];
        auto r=originai_compact_v4_step(dec,compressed+read,output-read,scratch,sizeof(scratch),0);
        read+=r.consumed;
        if(written+r.produced>sizeof(decoded)){originai_compact_v4_destroy(dec);return 7;}
        memcpy(decoded+written,scratch,r.produced);written+=r.produced;
        if(r.status==1)break;
        if(r.status||(!r.consumed&&!r.produced)){originai_compact_v4_destroy(dec);return 8;}
    }
    originai_compact_v4_destroy(dec);
    return !(read==output&&written==sizeof(raw)&&memcmp(decoded,raw,sizeof(raw))==0);
}


int main(){
    if(originai_compact_v4_create(3)!=nullptr)return 1;
    int fast=roundtrip(0); if(fast)return fast;
    return roundtrip(2);
}
