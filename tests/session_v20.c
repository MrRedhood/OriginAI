#include "originai_v20.h"
#include "originai_v19.h"
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#ifdef __ANDROID__
#include <android/log.h>
#define REPORT(...) __android_log_print(ANDROID_LOG_INFO,"OriginAI",__VA_ARGS__)
#else
#define REPORT(...) printf(__VA_ARGS__)
#define TEST_ABI "host"
#endif
#define CHECK(x) do{if(!(x)){REPORT("FAIL soil abi=%s line=%d\n",TEST_ABI,__LINE__);return 1;}}while(0)
typedef struct {uint64_t ids[4];unsigned count;uint64_t site;} Camp;
typedef struct {uint32_t yield,fertility,health,planted,day;} CropResult;
static uint64_t farmer(OriginAIWorldV20*w,const Camp*c){
    for(unsigned i=0;i<c->count;i++){OriginAIEntityV20 e;if(originai_v20_entity(w,c->ids[i],&e)==0&&e.life==1&&e.x==0&&e.y==0)return c->ids[i];}
    return 0;
}
static int job(OriginAIWorldV20*w,const Camp*c,uint32_t recipe,uint64_t*out){
    uint64_t a=farmer(w,c);if(!a||originai_v20_offer_processing(w,a,c->site,recipe,100,out)!=0)return 0;
    OriginAIProcessingV20 j;OriginAIProgressV20 p;
    for(unsigned n=0;n<60;n++){
        if(originai_v20_processing(w,*out,&j)!=0)return 0;
        if(j.state==ORIGINAI_V20_PROCESS_COMPLETE)return 1;
        if(j.state!=ORIGINAI_V20_PROCESS_OPEN||originai_v20_advance(w,1,UINT32_MAX,&p)!=0)return 0;
    }
    return 0;
}
static int cycle(OriginAIWorldV20*w,const Camp*c,CropResult*out){
    uint64_t a=farmer(w,c),id;if(!a)return 0;
    if(originai_v20_gather(w,a,ORIGINAI_V3_FOOD,2)!=0||originai_v20_deposit(w,a,c->site,ORIGINAI_V3_FOOD,2)!=0)return 0;
    OriginAISettlementV20 s;if(originai_v20_settlement(w,c->site,&s)!=0)return 0;
    if(s.stock[ORIGINAI_V3_WATER]<40){
        uint32_t n=40-s.stock[ORIGINAI_V3_WATER];
        if(originai_v20_gather(w,a,ORIGINAI_V3_WATER,n)==0)(void)originai_v20_deposit(w,a,c->site,ORIGINAI_V3_WATER,n);
    }
    if(!job(w,c,ORIGINAI_V20_RECIPE_SELECT_SEED,&id)||!job(w,c,ORIGINAI_V20_RECIPE_PLANT_CROP,&id))return 0;
    OriginAICropV20 p;OriginAIProgressV20 progress;
    if(originai_v20_crop(w,c->site,&p)!=0||!p.present)return 0;
    out->fertility=p.fertility;out->planted=p.planted_day;
    for(unsigned n=0;n<85;n++){
        if(originai_v20_crop(w,c->site,&p)!=0||!p.present)return 0;
        if(p.ripe)break;
        if(originai_v20_advance(w,1,UINT32_MAX,&progress)!=0)return 0;
    }
    if(!p.ripe)return 0;
    out->health=p.health;
    if(!job(w,c,ORIGINAI_V20_RECIPE_HARVEST_CROP,&id))return 0;
    OriginAIProcessingV20 j;OriginAIPopulationV20 pop;
    if(originai_v20_processing(w,id,&j)!=0||originai_v20_population(w,&pop)!=0)return 0;
    out->yield=j.result_units;out->day=pop.completed_day;return 1;
}
static uint8_t* save(OriginAIWorldV20*w,uint32_t*len){
    *len=0;if(originai_v20_save(w,ORIGINAI_V20_COMPACT,NULL,0,len)!=0)return NULL;
    uint8_t*b=malloc(*len);if(!b)return NULL;
    if(originai_v20_save(w,ORIGINAI_V20_COMPACT,b,*len,len)!=0){free(b);return NULL;}return b;
}
static int waste_probe(void) {
    OriginAIWorldV20 *w = NULL, *split = NULL;
    const uint8_t name[] = "Camp";
    uint64_t site;
    OriginAIProgressV20 p;
    OriginAIWasteV20 exposure;
    OriginAIEcologyV20 ecology;
    OriginAIGoodsV20 stock;
    CHECK(originai_v20_create(1, ORIGINAI_V20_CANONICAL, 5, &w) == 0);
    CHECK(originai_v20_establish(w, 1, name, 4, &site) == 0);
    CHECK(originai_v20_waste_exposure(w, site, &exposure) == 0 && !exposure.enabled);
    CHECK(originai_v20_waste_exposure(w, 0, &exposure) == ORIGINAI_V20_INVALID);
    CHECK(originai_v20_waste_exposure(w, site, NULL) == ORIGINAI_V20_INVALID);
    CHECK(originai_v20_set_waste_pressure(w, 2) == ORIGINAI_V20_INVALID);
    CHECK(originai_v20_set_waste_pressure(w, 1) == 0);
    CHECK(originai_v20_gather(w, 1, ORIGINAI_V3_FOOD, 50) == 0);
    CHECK(originai_v20_deposit(w, 1, site, ORIGINAI_V3_FOOD, 50) == 0);
    CHECK(originai_v20_advance(w, 30, 137, &p) == 0 && p.core.pending_days);
    CHECK(originai_v20_set_waste_pressure(w, 0) == ORIGINAI_V20_BUSY);
    uint32_t n;
    uint8_t *buf = save(w, &n);
    CHECK(buf && originai_v20_load(buf, n, &split) == 0);
    free(buf);
    CHECK(originai_v20_advance(w, 0, UINT32_MAX, &p) == 0 && !p.core.pending_days);
    do {
        CHECK(originai_v20_advance(split, 0, 7, &p) == 0);
    } while (p.core.pending_days);
    uint8_t hash[64], other[64];
    CHECK(originai_v20_hash(w, hash) == 0 && originai_v20_hash(split, other) == 0);
    CHECK(!memcmp(hash, other, 64));
    CHECK(!memcmp(hash, "b9580313a837677a96501cb15f3339f31725378fe38209f0e140f662ef8d0e95", 64));
    CHECK(originai_v20_waste_exposure(w, site, &exposure) == 0);
    CHECK(exposure.enabled && exposure.exposed_days && exposure.damage[0] && exposure.damage[1]);
    CHECK(originai_v20_goods(w, site, &stock) == 0);
    CHECK(stock.amounts[ORIGINAI_V20_ORGANIC_WASTE] == exposure.onsite);
    CHECK(originai_v20_ecology(w, 0, 0, &ecology) == 0 && ecology.vegetation < 1000);
    CHECK(originai_v20_close(w) == 0 && originai_v20_close(split) == 0);
    REPORT("WASTE_OK abi=%s hash=%.*s days=%u vegetation=%u stock=%u\n",
           TEST_ABI, 64, (const char*)hash, exposure.exposed_days, ecology.vegetation, exposure.onsite);
    return 0;
}
static int camp_probe(void) {
    OriginAIWorldV20 *w = NULL;
    uint32_t enabled;
    OriginAIProgressV20 p;
    OriginAISettlementLifecycleV20 site;
    CHECK(originai_v20_create(12345, ORIGINAI_V20_SYNTHETIC_REGION, 1000, &w) == 0);
    CHECK(originai_v20_set_camp_reserves(w, 1) == ORIGINAI_V20_INVALID);
    CHECK(originai_v20_set_settlement_autonomy(w, 1) == 0);
    CHECK(originai_v20_set_camp_reserves(w, 1) == 0);
    CHECK(originai_v20_camp_reserves(w, &enabled) == 0 && enabled);
    CHECK(originai_v20_advance(w, 30, 1234, &p) == 0 && p.core.pending_days);
    CHECK(originai_v20_set_camp_reserves(w, 0) == ORIGINAI_V20_BUSY);
    while (p.core.pending_days) {
        CHECK(originai_v20_advance(w, 0, 843, &p) == 0 && p.core.work_used);
    }
    CHECK(originai_v20_settlement_lifecycle(w, 1, &site) == 0);
    CHECK(site.autonomous_founder && site.founded_present && site.founded_day == 3);
    uint8_t hash[64];
    CHECK(originai_v20_hash(w, hash) == 0);
    CHECK(!memcmp(hash, "59dcd9654111579e31c1628168fd04ef0083e4245638f5aa9dbf3342e5e8e55e", 64));
    CHECK(originai_v20_set_settlement_autonomy(w, 0) == 0);
    CHECK(originai_v20_camp_reserves(w, &enabled) == 0 && !enabled);
    CHECK(originai_v20_close(w) == 0);
    REPORT("CAMP_OK abi=%s hash=%.*s founded_day=%u\n", TEST_ABI, 64, (const char*)hash, site.founded_day);
    return 0;
}
static int landscape_probe(void){
    OriginAIWorldV20 *w=NULL;
    CHECK(originai_v20_create(9,1,5,&w)==0);
    OriginAIPlotInputV20 rows[]={{0,0,6,147},{1,0,7,1}};
    OriginAIPlotStateV20 p;
    CHECK(originai_v20_add_plots(w,rows,2)==1);
    CHECK(originai_v20_plot(w,0,0,&p)==1);
    rows[1].plant=155;
    CHECK(originai_v20_add_plots(w,rows,2)==0);
    CHECK(originai_v20_plot(w,0,0,&p)==0 && p.plant==147 && p.health==100);
    uint8_t name[81];
    uint32_t len=0;
    CHECK(originai_v20_display_name(w,1,name,1,&len)==4);
    CHECK(originai_v20_display_name(w,1,name,sizeof name,&len)==0);
    CHECK(strlen((char*)name)==len && len>0 && !strchr((char*)name,'-'));
    OriginAIViewRequestV20 q={0,0,0,2,1};
    OriginAICitizenViewRowV20 view[7];
    OriginAIViewPageV20 page;
    CHECK(originai_v20_citizen_view(w,&q,view,7,&page)==0 && page.count==7);
    CHECK(view[0].base.id==0 && view[0].presentation_body==0 && view[0].name_len==0);
    uint32_t residents=0;
    for(uint32_t i=1;i<page.count;i++){
        uint64_t id=view[i].base.id;
        CHECK(view[i].founder==0);
        if(!id){CHECK(!view[i].presentation_body && !view[i].name_len);continue;}
        residents++;
        CHECK(view[i].presentation_body==1+(view[i].appearance_seed&1));
        CHECK(originai_v20_display_name(w,id,name,sizeof name,&len)==0);
        CHECK(view[i].name_len==len && !memcmp(view[i].name,name,len));
    }
    CHECK(residents==5);
    OriginAIProgressV20 progress;
    CHECK(originai_v20_advance(w,1,1000,&progress)==0);
    CHECK(originai_v20_plot(w,1,0,&p)==0 && p.plant==155);
    CHECK(originai_v20_close(w)==0);
    return 0;
}
static int view_probe(void){
    OriginAIWorldV20 *w=NULL;
    CHECK(originai_v20_create(11,0,5,&w)==0);
    OriginAIPlotInputV20 plot={0,0,6,147};
    CHECK(originai_v20_add_plots(w,&plot,1)==0);
    CHECK(originai_v20_purpose_continuity(w,1,2)==1);
    CHECK(originai_v20_purpose_continuity(w,1,1)==0);
    OriginAIOverviewRequestV20 area={-1,-1,2,2,2,2};
    OriginAIOverviewCellV20 cells[4]={0};
    uint32_t day=99;
    cells[0].trees=99;
    CHECK(originai_v20_overview(w,&area,cells,3,&day)==4);
    CHECK(cells[0].trees==99 && day==99);
    CHECK(originai_v20_overview(w,&area,cells,4,&day)==0);
    CHECK(day==0 && cells[0].trees==0 && cells[3].residents==5);
    CHECK(cells[3].plots==1 && cells[3].trees==1 && cells[3].moisture_sum==50);
    OriginAIViewRequestV20 q={0,0,0,1,1};
    OriginAIViewRowV20 rows[2];
    OriginAIViewPageV20 page;
    OriginAICitizenViewRowV20 citizens[2];
    OriginAIViewPageV20 citizen_page;
    CHECK(originai_v20_citizen_view(w,&q,citizens,0,&citizen_page)==1);
    CHECK(originai_v20_citizen_view(w,NULL,citizens,2,&citizen_page)==1);
    uint8_t before_view[64],after_view[64];
    CHECK(originai_v20_hash(w,before_view)==0);
    const char *founders[]={"","Om","Mira","Ananya","Kavya","Ishita"};
    for(uint32_t i=0;i<3;i++){
        CHECK(originai_v20_citizen_view(w,&q,citizens,2,&citizen_page)==0);
        CHECK(citizen_page.count==2 && citizen_page.day==0);
        for(uint32_t j=0;j<2;j++){
            uint32_t id=2*i+j;
            CHECK(citizens[j].base.id==id);
            CHECK(citizens[j].founder==id);
            CHECK(strcmp((const char*)citizens[j].name,founders[id])==0);
            CHECK(citizens[j].name_len==strlen(founders[id]));
            CHECK(citizens[j].presentation_body==(id==0?0:id==1?1:2));
            CHECK(citizens[j].life_stage==(id?ORIGINAI_V20_ADULT:0));
            if(id){
                OriginAIHumanGenomeV20 genome;
                CHECK(originai_v20_genome(w,id,&genome)==0);
                CHECK(genome.appearance_seed==citizens[j].appearance_seed);
            }
        }
        q.cursor=citizen_page.next;
    }
    CHECK(originai_v20_hash(w,after_view)==0 && !memcmp(before_view,after_view,64));
    CHECK(q.cursor==0);
    CHECK(originai_v20_view(w,&q,rows,0,&page)==1);
    CHECK(originai_v20_view(w,NULL,rows,2,&page)==1);
    for(uint32_t i=0;i<3;i++){
        CHECK(originai_v20_view(w,&q,rows,2,&page)==0);
        CHECK(page.count==2 && page.day==0);
        CHECK(rows[0].id==2*i && rows[1].id==2*i+1);
        CHECK((page.next!=0)==(i<2));
        if(i==0){
            CHECK(rows[0].plant==147 && rows[0].profile==6);
            CHECK(rows[1].age==18 && rows[1].continuity==1);
        }
        q.cursor=page.next;
    }
    q.x=-1;
    CHECK(originai_v20_view(w,&q,rows,2,&page)==0 && !page.count && !page.next);
    OriginAIProgressV20 progress;
    CHECK(originai_v20_advance(w,1,1,&progress)==0);
    CHECK(originai_v20_view(w,&q,rows,2,&page)==3);
    CHECK(originai_v20_citizen_view(w,&q,citizens,2,&citizen_page)==3);
    CHECK(originai_v20_overview(w,&area,cells,4,&day)==3 && day==0);
    CHECK(originai_v20_advance(w,0,1000,&progress)==0);
    q.x=0;
    CHECK(originai_v20_view(w,&q,rows,2,&page)==0 && page.day==1);
    CHECK(originai_v20_overview(w,&area,cells,4,&day)==0 && day==1);
    CHECK(cells[3].moisture_sum==rows[0].moisture);
    CHECK(originai_v20_close(w)==0);
    return 0;
}
static int district_probe(void){
    OriginAIDistrictConfigV20 c={
        42,{UINT64_C(7766279631452241920),5},800,1,
        {400,200,100,400},{400,200,100,400},{8000,0,1000,1000},7,800};
    OriginAIDistrictV20 *a=NULL,*b=NULL,*copy=NULL;
    OriginAIDistrictStatusV20 sa,sb;
    OriginAIDistrictDayV20 report,replay;
    OriginAIDistrictPersonV20 rows[2];
    uint32_t written=0,len=0;
    CHECK(originai_v20_district_create(&c,&a)==0);
    c.region=8;
    c.stores[1]=1500;
    CHECK(originai_v20_district_create(&c,&b)==0);
    CHECK(originai_v20_district_status(a,&sa)==0);
    CHECK(sa.day[0]==UINT64_C(12340222202506903552) && sa.day[1]==1978 && sa.count==800);
    CHECK(originai_v20_district_read(a,798,rows,2,&written)==0 && written==2);
    CHECK(rows[1].slot==800 && rows[1].age==79 && rows[1].region==7);
    CHECK(rows[1].generation[0]==UINT64_C(1250000000000000000));
    CHECK(originai_v20_district_read(a,800,rows,2,&written)==0 && written==0);
    CHECK(originai_v20_district_read(a,801,rows,2,&written)==1);
    CHECK(originai_v20_district_tick(a,0,&report)==1);
    CHECK(originai_v20_district_tick(a,1,NULL)==1);
    uint64_t delivery[4]={10,0,1001,0};
    CHECK(originai_v20_district_deliver(b,a,delivery)==1);
    delivery[2]=5;
    CHECK(originai_v20_district_deliver(b,b,delivery)==1);
    CHECK(originai_v20_district_deliver(b,a,delivery)==0);
    CHECK(originai_v20_district_status(a,&sa)==0 && originai_v20_district_status(b,&sb)==0);
    CHECK(sa.stores[0]==8010 && sb.stores[0]==7990 && sa.stores[2]==1005 && sb.stores[2]==995);
    uint64_t offline[4]={400,201,100,400};
    CHECK(originai_v20_district_online(a,offline)==1);
    offline[1]=0;
    CHECK(originai_v20_district_online(a,offline)==0);
    for(unsigned i=0;i<6;i++){
        CHECK(originai_v20_district_tick(a,1,&report)==0 && !report.workers[1] && !report.drinks);
    }
    CHECK(originai_v20_district_deliver(b,a,delivery)==1);
    CHECK(originai_v20_district_save(a,NULL,0,&len)==0 && len>40);
    uint8_t *bytes=malloc(len);
    CHECK(bytes!=NULL);
    uint32_t needed=0;
    CHECK(originai_v20_district_save(a,bytes,len-1,&needed)==4 && needed==len);
    CHECK(originai_v20_district_save(a,bytes,len,&needed)==0);
    bytes[5]^=1;
    CHECK(originai_v20_district_load(bytes,len,&copy)==8 && copy==NULL);
    bytes[5]^=1;
    CHECK(originai_v20_district_load(bytes,len,&copy)==0);
    free(bytes);
    CHECK(originai_v20_district_status(copy,&sa)==0 && sa.online[1]==0 && sa.installed[1]==200);
    CHECK(originai_v20_district_read(copy,20,rows,2,&written)==0 && rows[0].thirst==6);
    CHECK(originai_v20_district_online(a,c.local)==0 && originai_v20_district_online(copy,c.local)==0);
    CHECK(originai_v20_district_tick(a,1,&report)==0 && report.drinks==800 && report.workers[1]==200);
    CHECK(originai_v20_district_tick(copy,2,&replay)==0 && memcmp(&report,&replay,sizeof report)==0);
    CHECK(originai_v20_district_read(copy,20,rows,2,&written)==0 && rows[0].thirst==0);
    CHECK(originai_v20_district_close(a)==0 && originai_v20_district_close(b)==0);
    CHECK(originai_v20_district_close(copy)==0);
    return 0;
}
int originai_v20_probe(void){
    CHECK(district_probe()==0);
    CHECK(view_probe()==0);
    CHECK(landscape_probe()==0);
    CHECK(camp_probe() == 0);
    CHECK(waste_probe() == 0);
    CHECK(originai_v20_version()==20);
    const uint8_t name[]="Farm";
    for(uint64_t seed=1;seed<=200;seed++){
        OriginAIWorldV20*w=NULL,*old=NULL,*split=NULL;Camp c={{1,0,0,0},1,0};
        CHECK(originai_v20_create(seed,ORIGINAI_V20_SYNTHETIC_REGION,4,&w)==0);
        CHECK(originai_v20_establish(w,1,name,4,&c.site)==0);
        OriginAISoilSiteV20 soil;
        CHECK(originai_v20_soil_site(w,c.site,&soil)==0&&!soil.present);
        if(!soil.supported){originai_v20_close(w);continue;}
        for(uint64_t id=2;id<=4;id++){uint32_t accepted;CHECK(originai_v20_invite(w,c.site,id,&accepted)==0);if(accepted)c.ids[c.count++]=id;}
        uint32_t len;uint8_t*b=save(w,&len);CHECK(b);CHECK(originai_v20_load(b,len,&old)==0);free(b);
        CHECK(originai_v20_set_soil_care(w,2)==ORIGINAI_V20_INVALID&&originai_v20_set_soil_care(w,1)==0);
        CropResult first,old_first,second,old_second;
        if(!cycle(w,&c,&first)||!cycle(old,&c,&old_first)||first.yield!=old_first.yield||first.day!=old_first.day||
           !cycle(w,&c,&second)||!cycle(old,&c,&old_second)||second.yield>=old_second.yield||second.fertility>=old_second.fertility||
           second.health!=old_second.health||second.planted!=old_second.planted||second.day!=old_second.day){originai_v20_close(old);originai_v20_close(w);continue;}
        CHECK(originai_v20_soil_site(w,c.site,&soil)==0&&soil.present&&soil.harvests==2&&soil.current<soil.base&&soil.depleted>0);
        OriginAISoilSiteV20 absent;CHECK(originai_v20_soil_site(old,c.site,&absent)==0&&!absent.present);
        CHECK(originai_v20_close(old)==0);
        CHECK(originai_v20_set_soil_care(w,0)==0);
        OriginAIGoodsV20 goods;OriginAIEconomyTotalsV20 before,after;
        CHECK(originai_v20_goods(w,c.site,&goods)==0&&originai_v20_economy_totals(w,&before)==0);
        uint64_t compost;
        if(goods.amounts[ORIGINAI_V20_ORGANIC_WASTE]<2||!job(w,&c,ORIGINAI_V20_RECIPE_COMPOST,&compost)){originai_v20_close(w);continue;}
        CHECK(originai_v20_goods(w,c.site,&goods)==0&&goods.amounts[ORIGINAI_V20_COMPOST]==2);
        CHECK(originai_v20_economy_totals(w,&after)==0&&after.used[ORIGINAI_V20_ORGANIC_WASTE]==before.used[ORIGINAI_V20_ORGANIC_WASTE]+2);
        CHECK(originai_v20_soil_site(w,c.site,&soil)==0);
        uint32_t prior_fertility=soil.current,prior_amendments=soil.amendments;
        CHECK(originai_v20_set_soil_care(w,1)==0);
        b=save(w,&len);CHECK(b&&!memcmp(b,"OAI21D",6));
        OriginAIWorldV19*previous=NULL;CHECK(originai_v19_load(b,len,&previous)!=0&&previous==NULL);
        CHECK(originai_v20_load(b,len,&split)==0);free(b);
        OriginAIProgressV20 p;uint32_t days=0;
        for(;days<20;days++){
            CHECK(originai_v20_advance(w,1,UINT32_MAX,&p)==0);
            CHECK(originai_v20_soil_site(w,c.site,&soil)==0);
            if(soil.amendments>prior_amendments){days++;break;}
        }
        if(soil.amendments==prior_amendments){originai_v20_close(split);originai_v20_close(w);continue;}
        CHECK(soil.current>prior_fertility&&soil.last_amender&&soil.last_amend_gain&&soil.last_amend_gain<=6);
        OriginAIEconomyTotalsV20 final;CHECK(originai_v20_economy_totals(w,&final)==0);
        CHECK(final.used[ORIGINAI_V20_COMPOST]==after.used[ORIGINAI_V20_COMPOST]+soil.amendments-prior_amendments);
        CHECK(originai_v20_advance(split,days,1,&p)==0);
        while(p.core.pending_days)CHECK(originai_v20_advance(split,0,7,&p)==0);
        uint8_t hash[64],other[64];CHECK(originai_v20_hash(w,hash)==0&&originai_v20_hash(split,other)==0&&!memcmp(hash,other,64));
        REPORT("SOIL_V20_OK abi=%s hash=%.*s depleted_yield=%u old_yield=%u amendments=%u\n",TEST_ABI,64,(const char*)hash,second.yield,old_second.yield,soil.amendments);
        CHECK(originai_v20_close(split)==0&&originai_v20_close(w)==0);return 0;
    }
    REPORT("FAIL no actual paired repeated crop and compost fixture abi=%s\n",TEST_ABI);return 1;
}
#ifndef __ANDROID__
int main(void){return originai_v20_probe();}
#endif
