#include <cstdio>
using u64 = unsigned long long;

static u64 fit(u64 matched, u64 listed, u64 gap) {
    if (!listed) return 0;
    const u64 base = 100 * matched / listed;
    const u64 penalty = gap * 8 < 50 ? gap * 8 : 50;
    return base > penalty ? base - penalty : 0;
}

int main() {
    u64 sum = 0;
    for (u64 i = 0; i < 20000000; ++i) {
        const u64 listed = 1 + i % 17;
        sum += fit((i * 29 + 7) % (listed + 1), listed, i % 9);
    }
    std::printf("%llu\n", sum);
}
