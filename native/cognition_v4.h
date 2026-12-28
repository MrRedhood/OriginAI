#ifndef ORIGINAI_COGNITION_V4_H
#define ORIGINAI_COGNITION_V4_H
#include <stdint.h>
namespace originai_v4 {
enum Goal : int32_t { Food, Water, Recover, Shelter, Explore, Supplies, Study, Social, Help, Contribute, Travel, Rest, Count };
struct Context {
    uint8_t traits[12], mood[10];
    uint8_t food,water,health,fatigue,injury,illness,danger,skill;
    uint8_t shelter,home,partner,generosity,trust,project,route,previous;
    uint8_t tenure,purpose,noise,camp_reserve_pressure,eligible[Count];
};
struct Choice { int32_t goal,runner_up,score,margin; };
static_assert(sizeof(Context)==54);
static_assert(sizeof(Choice)==16);
}
extern "C" originai_v4::Choice originai_spatial_utility_v4(originai_v4::Context x) noexcept;
#endif
