#include <algorithm>
#include <cstddef>
#include <cstdint>
#include <iostream>
#include <vector>

struct Interval {
    std::int64_t start;
    std::int64_t end;
    std::size_t index;
};

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::size_t n = 0;
    if (!(std::cin >> n)) {
        return 0;
    }
    std::vector<Interval> intervals(n);
    for (std::size_t i = 0; i < n; ++i) {
        std::cin >> intervals[i].start >> intervals[i].end;
        intervals[i].index = i;
    }
    std::sort(intervals.begin(), intervals.end(), [](const Interval& a, const Interval& b) {
        if (a.end != b.end) {
            return a.end < b.end;
        }
        if (a.start != b.start) {
            return a.start < b.start;
        }
        return a.index < b.index;
    });
    std::vector<Interval> chosen;
    bool has_last = false;
    std::int64_t last_end = 0;
    for (const Interval& iv : intervals) {
        if (!has_last || iv.start >= last_end) {
            chosen.push_back(iv);
            last_end = iv.end;
            has_last = true;
        }
    }
    std::cout << chosen.size() << '\n';
    for (const Interval& iv : chosen) {
        std::cout << iv.start << ' ' << iv.end << '\n';
    }
    return 0;
}
