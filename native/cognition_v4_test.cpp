#include "cognition_v4.h"
#include <cstdlib>
using namespace originai_v4;
#define CHECK(x) do { if (!(x)) std::abort(); } while (0)
static Context base() {
    Context c{};
    for (auto &v: c.traits) v=50;
    for (auto &v: c.mood) v=50;
    c.food=c.water=6;
    c.health=100; c.skill=20; c.previous=Count; c.purpose=Count;
    c.noise=Rest;
    for (auto &v: c.eligible) v=1;
    return c;
}
int main() {
    auto c=base();
    c.food=0; c.water=0;
    CHECK(originai_spatial_utility_v4(c).goal==Water);
    c.water=5;
    CHECK(originai_spatial_utility_v4(c).goal==Food);
    c=base(); c.health=25; c.injury=72;
    CHECK(originai_spatial_utility_v4(c).goal==Recover);
    c=base(); c.home=c.shelter=1; c.danger=85;
    CHECK(originai_spatial_utility_v4(c).goal==Shelter);
    // A viable reserve deficit competes with ordinary activities, while
    // emergency needs remain dominant.
    c=base(); c.food=10; c.water=1; c.camp_reserve_pressure=90; c.eligible[Travel]=0;
    CHECK(originai_spatial_utility_v4(c).goal==Supplies);
    c.water=0;
    CHECK(originai_spatial_utility_v4(c).goal==Water);
    c=base(); c.health=25; c.camp_reserve_pressure=100;
    CHECK(originai_spatial_utility_v4(c).goal==Recover);
    c=base(); c.camp_reserve_pressure=101;
    CHECK(originai_spatial_utility_v4(c).goal==-1);
    c=base(); c.traits[0]=101;
    CHECK(originai_spatial_utility_v4(c).goal==-1);
    c=base(); c.eligible[Explore]=2;
    CHECK(originai_spatial_utility_v4(c).goal==-1);
    c=base(); for (auto &v: c.eligible) v=0;
    CHECK(originai_spatial_utility_v4(c).goal==-1);
    // Bounded integer evaluator; same copied inputs produce exact output, no RNG.
    for (int i=0;i<101;++i) {
        c=base(); c.traits[0]=static_cast<uint8_t>(i);
        c.traits[1]=static_cast<uint8_t>(100-i);
        const auto a=originai_spatial_utility_v4(c);
        for(int repeat=0;repeat<4;++repeat) {
            const auto b=originai_spatial_utility_v4(c);
            CHECK(a.goal==b.goal && a.runner_up==b.runner_up && a.score==b.score && a.margin==b.margin);
            CHECK(a.goal>=0 && a.goal<Count && a.runner_up>=0 && a.runner_up<Count && a.margin>=0);
        }
    }
    return 0;
}
