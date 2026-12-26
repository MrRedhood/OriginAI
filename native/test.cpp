#include "decision.h"
#include <cstdio>

#define CHECK(expr) do { if (!(expr)) { std::fprintf(stderr, "line %d: %s\n", __LINE__, #expr); return 1; } } while (0)
int main() {
    static_assert(sizeof(ContextV2) == 40 && sizeof(ChoiceV2) == 20);
    ContextV2 input{};
    input.previous = 15;
    input.water = 10;
    input.directive = 2;
    CHECK(originai_plan_v2(input).winner == 0);
    input.food = 10;
    input.fatigue = 95;
    CHECK(originai_plan_v2(input).winner == 4);
    input.traits[2] = 101;
    CHECK(originai_plan_v2(input).winner == -1);
    static_assert(noexcept(originai_decide_v1(0, 0, 0, 0, 0)));
    CHECK(originai_decide_v1(11, 0, 50, 20, 1) == 0);
    CHECK(originai_decide_v1(5, 7, 50, 20, 1) == 0);
    CHECK(originai_decide_v1(5, 0, 101, 20, 1) == 0);
    CHECK(originai_decide_v1(5, 0, 50, 100, 1) == 0);
    CHECK(originai_decide_v1(5, 0, 50, 20, 3) == 0);
    CHECK(originai_decide_v1(5, 0, 50, 55, 1) == 1);
    CHECK(originai_decide_v1(5, 0, 50, 55, 0) == 2);
    CHECK(originai_decide_v1(5, 0, 50, 25, 2) == 2);
    CHECK(originai_decide_v1(5, 0, 50, 24, 2) == 1);
    for (uint32_t r = 0; r < 100; ++r) {
        CHECK(originai_decide_v1(4, 0, 0, r, 2) == 1);
        CHECK(originai_decide_v1(10, 1, 0, r, 2) == 1);
        CHECK(originai_decide_v1(10, 0, 100, r, 1) == 2);
    }
}
