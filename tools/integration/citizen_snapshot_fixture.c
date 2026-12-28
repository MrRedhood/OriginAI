/* Host-only cross-repository presentation contract fixture; no simulation changes. */
#include "originai_v20.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static void json_string(const uint8_t *s, uint32_t n) {
    putchar('"');
    for (uint32_t i=0;i<n;i++) {
        unsigned c=s[i];
        if(c=='"' || c=='\\') {putchar('\\');putchar((int)c);}
        else if(c<32) printf("\\u%04x",c);
        else putchar((int)c);
    }
    putchar('"');
}
static int fixture(uint32_t mode,uint64_t seed,uint32_t count) {
    OriginAIWorldV20 *w=NULL;
    OriginAIViewRequestV20 q={0,0,0,4,2};
    OriginAIViewPageV20 p;
    OriginAICitizenViewRowV20 rows[7];
    uint32_t total=0;
    if(originai_v20_create(seed,mode,count,&w)) return 1;
    printf("{\"world_key\":\"fixture-%" PRIu64 "-%u\",\"scenario\":%u,\"day\":0,\"rows\":[",seed,mode,mode);
    do{
        if(originai_v20_citizen_view(w,&q,rows,7,&p) || p.day!=0){originai_v20_close(w);return 1;}
        for(uint32_t i=0;i<p.count;i++){
            OriginAICitizenViewRowV20 *r=&rows[i];
            if(!r->base.id) continue;
            if(total++) putchar(',');
            printf("{\"id\":\"%" PRIu64 "\",\"appearance_seed\":\"%" PRIu64 "\",\"species\":%u,\"detail\":%u,\"founder\":%u,\"life_stage\":%u,\"body\":%u,\"cell_x\":%d,\"cell_y\":%d,\"display_name\":",r->base.id,r->appearance_seed,r->base.species,r->base.detail,r->founder,r->life_stage,r->presentation_body,r->base.x,r->base.y);
            json_string(r->name,r->name_len);
            putchar('}');
        }
        q.cursor=p.next;
    }while(q.cursor);
    printf("]}");
    if(originai_v20_close(w)) return 1;
    return total!=count;
}
int main(void){
    printf("{\"schema\":1,\"scenes\":[");
    if(fixture(0,11,5)) return 1;
    putchar(',');
    if(fixture(1,9,32)) return 1;
    puts("]}");
    return 0;
}
