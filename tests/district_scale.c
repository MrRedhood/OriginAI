/* Host stress test. From repository root after cargo build --locked --lib:
 * cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/district_scale.c -Ltarget/debug -loriginai -o target/district_scale
 * LD_LIBRARY_PATH=target/debug target/district_scale
 */
#ifdef NDEBUG
#error "District stress test requires enabled assertions"
#endif
#include "originai_v20.h"
#include <assert.h>
#include <stdlib.h>
#include <stdio.h>
#include <string.h>
int main(void){
 OriginAIDistrictConfigV20 cfg={42,{UINT64_C(7766279631452241920),5},UINT64_C(16000000000000000),UINT64_C(15999999999900001),{UINT64_C(16000000000000000),UINT64_C(16000000000000000),UINT64_C(16000000000000000),UINT64_C(9952000000000000000)},{40000,24000,20000,16000},{150000,250000,30000,25000},7,100000};
 OriginAIDistrictV20 *h=NULL,*copy=NULL;
 assert(originai_v20_district_create(&cfg,&h)==0);
 OriginAIDistrictDayV20 a,b;
 for(unsigned i=0;i<4;i++)assert(originai_v20_district_tick(h,4,&a)==0);
 uint32_t len=0;
 assert(originai_v20_district_save(h,NULL,0,&len)==0);
 unsigned char* data=malloc(len);assert(data);
 assert(originai_v20_district_save(h,data,len,&len)==0);
 assert(originai_v20_district_load(data,len,&copy)==0);
 free(data);
 assert(originai_v20_district_tick(h,1,&a)==0);
 assert(originai_v20_district_tick(copy,4,&b)==0);
 assert(memcmp(&a,&b,sizeof a)==0);
 OriginAIDistrictPersonV20 x[1024],y[1024];
 unsigned total=0,pages=0;
 while(total<cfg.count){
 uint32_t nx=0,ny=0;
 assert(originai_v20_district_read(h,total,x,1024,&nx)==0);
 assert(originai_v20_district_read(copy,total,y,1024,&ny)==0);
 assert(nx&&nx==ny&&memcmp(x,y,nx*sizeof x[0])==0);
 for(unsigned i=0;i<nx;i++)assert(x[i].slot==cfg.first+total+i);
 total+=nx;pages++;
 }
 assert(total==cfg.count);
 printf("Verified %u profiles across %u pages, save size %u bytes\n",total,pages,len);
 assert(originai_v20_district_close(copy)==0);
 assert(originai_v20_district_close(h)==0);
}
