// New native/cognition_v4.cpp. Add to existing static decision library.
// Pure copied integer context; no mutable state, allocations, RNG, or exceptions.
#include "cognition_v4.h"
using namespace originai_v4;
extern "C" Choice originai_spatial_utility_v4(Context x) noexcept {
    for (auto v:x.traits) if(v>100) return {-1,-1,0,0};
    for (auto v:x.mood) if(v>100) return {-1,-1,0,0};
    if(x.food>100 || x.water>100 || x.health>100 || x.fatigue>100 || x.injury>100 ||
       x.illness>100 || x.danger>100 || x.skill>100 || x.shelter>1 || x.home>1 ||
       x.partner>1 || x.generosity>1 || x.trust>100 || x.project>1 || x.route>1 ||
       x.previous>Count || x.tenure>30 || x.purpose>Count || x.noise>=Count || x.camp_reserve_pressure>100)
        return {-1,-1,0,0};
    const auto [curiosity,courage,sociality,empathy,cooperation,independence,ambition,patience,adaptability,risk,sensitivity,openness]=x.traits;
    const auto [joy,sadness,fear,anger,stress,hope,mood_trust,loneliness,confidence,grief]=x.mood;
    int u[Count]={};
    u[Food]=x.food==0?950: 38-12*x.food+patience/4;
    u[Water]=x.water==0?970:42-12*x.water+adaptability/4;
    u[Recover]=x.health<50||x.injury>=50||x.illness>=50?750:25+(100-x.health)/2+x.injury/2+x.illness/2+grief/4;
    u[Shelter]=x.home && (x.danger>=45 || x.health<60 || x.injury>=45 || x.illness>=45 || x.fatigue>=82)?820:25+x.danger+(fear+sensitivity+patience)/3;
    u[Explore]=15+(curiosity+courage+risk+confidence+independence)/5-(x.danger*2+fear)/3;
    u[Supplies]=30+(patience+adaptability+ambition+stress)/4-4*(x.food+x.water)+x.camp_reserve_pressure;
    u[Study]=15+(curiosity+patience+ambition+hope)/4-x.skill/3;
    u[Social]=15+(sociality+joy+loneliness+openness+mood_trust)/4-anger/3;
    u[Help]=15+(empathy+cooperation+x.trust+mood_trust)/4-anger/2;
    u[Contribute]=20+(cooperation+ambition+hope)/3+x.project*35;
    u[Travel]=140+(independence+confidence)/4-(x.danger+fear)/3;
    u[Rest]=10+x.fatigue+(sadness+stress+grief)/4;
    if(x.fatigue>=85) u[Rest]+=500;
    if(x.previous<Count && x.tenure<8) u[x.previous]+=patience/5;
    if(x.purpose<Count) u[x.purpose]+=18;
    u[x.noise]+=5;
    int best=-1,second=-1;
    for(int i=0;i<Count;++i) {
        if(x.eligible[i]>1) return {-1,-1,0,0};
        if(!x.eligible[i]) continue;
        if(best<0||u[i]>u[best]) {second=best;best=i;}
        else if(second<0||u[i]>u[second]) second=i;
    }
    if(best<0||second<0) return {-1,-1,0,0};
    return {best,second,u[best],u[best]-u[second]};
}

