#include "decision.h"

extern "C" uint32_t originai_decide_v1(uint32_t reserve, uint32_t days_in_need,
    uint32_t initiative, uint32_t roll, uint32_t request) noexcept {
    if (reserve > 10 || days_in_need > 6 || initiative > 100 || roll > 99 || request > 2)
        return 0;
    // Survival takes precedence over any request.
    if (days_in_need != 0 || reserve < 5) return 1;
    if (reserve == 10) return 2;
    if (request == 2 && roll >= initiative / 2) return 2;
    const auto threshold = initiative + (request == 1 ? 10u : 0u);
    return roll < threshold ? 1u : 2u;
}

namespace {
enum Goal { Food, Water, Rest, Avoid, Recover, Supply, Shelter, Help, Explore, Learn,
            Prepare, Train, Bond, Contribute, Project, Count };
}

extern "C" ChoiceV2 originai_plan_v2(ContextV2 x) noexcept {
    for (auto n : x.traits) if (n > 100) return {-1,0,0,0,0};
    for (auto n : x.mood) if (n > 100) return {-1,0,0,0,0};
    if (x.previous > Count || x.directive > 2 || x.partner > 1 || x.noise >= Count || x.purpose > Count)
        return {-1,0,0,0,0};
    const auto [curious, brave, outgoing, empathy, teamwork, independent, drive,
                patience, adapt, risk, sensitive, openness] = x.traits;
    const auto [happy, sad, fear, anger, stress, hope, trust, lonely, confidence, grief] = x.mood;
    const int low = x.food < x.water ? x.food : x.water;
    const int hazard = x.danger + fear - (brave + risk) / 2;
    const int goodwill = (teamwork + empathy + trust + openness + x.social) / 5 - anger - x.rejection/3;
    // Utility is evaluated once per candidate. Emergency scores outrank discretionary goals.
    int u[Count] = {};
    u[Food] = (x.food < 5 ? 600 : 80) - 7*x.food + x.orchard/3 - x.failed_food/2 + patience/5;
    u[Water] = (x.water < 5 ? 600 : 80) - 7*x.water + x.spring/3 - x.failed_water/2 + adapt/5;
    u[Rest] = x.fatigue + stress/3 + sad/3 + grief/2 - 10;
    u[Avoid] = x.danger ? hazard + sensitive/3 + 25 : -100;
    u[Recover] = x.fatigue >= 80 ? 320 + stress : -100;
    u[Supply] = 125 - 8*low + teamwork/4 + (x.directive==1 ? 65-independent/3 : 0);
    u[Shelter] = x.shelter < 100 ? 45 + patience/2 + x.danger/2 - x.shelter : -100;
    u[Help] = x.partner ? goodwill + 50 - 4*low : -100;
    u[Explore] = (curious + brave + risk + confidence)/3 - (hazard > 0 ? hazard/2 : 0) - (x.orchard+x.spring)/4;
    u[Learn] = x.skill < 100 ? (adapt + curious + patience)/3 + 15 - x.skill/2 : -100;
    u[Prepare] = 95 + hope/4 + stress/4 - 4*low;
    u[Train] = x.skill < 100 ? (drive + patience + confidence)/3 + 10 - x.skill/3 : -100;
    u[Bond] = x.partner ? (outgoing + happy + lonely + trust)/3 + lonely/2 - x.rejection/2 : -100;
    u[Contribute] = (teamwork + empathy + hope)/3 + 8 - x.shelter/4;
    u[Project] = (drive + independent + curious)/3 + 8 - grief/3 - x.skill/4;
    // Keep a long-term objective across immediate interruptions. Retire
    // completed training/construction projects and unavailable social plans.
    if (x.shelter == 100) u[Contribute] = -100;
    int purpose=x.purpose;
    if (purpose < Prepare || purpose >= Count || u[purpose] < 0) {
        purpose=Prepare;
        for (int i=Train; i<Count; ++i)
            if (u[i]>u[purpose]) purpose=i;
    } else {
        u[purpose] += 12;
    }
    if (x.directive == 2) u[Rest] += 85 - independent/2;
    if (x.previous < Count) {
        u[x.previous] += x.tenure < 3 ? 15 + patience/8 : -static_cast<int>(x.tenure)*5;
    }
    u[x.noise] += 19;
    int best=0, second=1;
    if (u[second]>u[best]) { best=1; second=0; }
    for (int i=2; i<Count; ++i) {
        if (u[i]>u[best]) {second=best; best=i;}
        else if (u[i]>u[second]) second=i;
    }
    return {best,u[best],second,u[best]-u[second],purpose};
}
