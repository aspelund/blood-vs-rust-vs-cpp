#pragma once

#include "fixture.hpp"
#include <algorithm>
#include <array>
#include <bit>
#include <limits>
#include <utility>
#include <vector>

namespace study {

// Online linear probing. A zero value marks an empty slot by the input contract.
// Ordered walks pay the full cost of collecting and sorting the live records.
class Map {
    using Index = std::size_t;
    std::vector<Entry> slots;
    Index count = 0;
    int shift = 0;

    Index home(Key key) const {
        constexpr Value golden = 0x9e3779b97f4a7c15;
        return (static_cast<Value>(key) * golden) >> shift;
    }

    Index next(Index i) const {
        return (i + 1) & (slots.size() - 1);
    }

    Index locate(Key key) const {
        Index i = home(key);
        while (slots[i].second && slots[i].first != key) i = next(i);
        return i;
    }

    static void sort(std::vector<Entry>& records) {
        if (records.size() < 1024) {
            std::sort(records.begin(), records.end());
            return;
        }

        // Stable low-to-high digits. Flip the sign bit for signed ordering.
        constexpr int bits = 11;
        constexpr Index radix = 1 << bits;
        std::vector<Entry> scratch(records.size());
        for (int offset = 0; offset < 64; offset += bits) {
            auto digit = [offset](Key key) {
                const Value ordered = static_cast<Value>(key) ^ (Value{1} << 63);
                return (ordered >> offset) & (radix - 1);
            };
            std::array<Index, radix> positions{};
            for (const auto& entry : records) ++positions[digit(entry.first)];
            Index total = 0;
            for (auto& n : positions) {
                const auto size = n;
                n = total;
                total += size;
            }
            for (const auto& entry : records)
                scratch[positions[digit(entry.first)]++] = entry;
            records.swap(scratch);
        }
    }

public:
    Index size() const { return count; }

    void reserve_for(Index entries) {
        if (entries <= slots.size() / 2) return;
        const auto capacity = std::bit_ceil(entries * 2);
        std::vector<Entry> replacement(capacity);
        slots.swap(replacement);
        shift = std::numeric_limits<Value>::digits - std::countr_zero(capacity);
        for (const auto& entry : replacement)
            if (entry.second) slots[locate(entry.first)] = entry;
    }

    Value insert(const Entry& entry) {
        reserve_for(count + 1);
        auto& slot = slots[locate(entry.first)];
        const auto old = slot.second;
        if (!old) ++count;
        slot = entry;
        return old;
    }

    Value get(Key key) const {
        if (!count) return 0;
        return slots[locate(key)].second;
    }

    Value remove(Key key) {
        if (!count) return 0;
        Index hole = locate(key);
        const auto old = slots[hole].second;
        if (!old) return 0;
        --count;
        const auto mask = slots.size() - 1;
        for (Index i = next(hole); slots[i].second; i = next(i)) {
            // Move a record exactly when its cyclic probe path crosses the hole.
            const auto start = home(slots[i].first);
            if (((hole - start) & mask) < ((i - start) & mask)) {
                slots[hole] = slots[i];
                hole = i;
            }
        }
        slots[hole].second = 0;
        return old;
    }

    template<class Visit>
    void walk(Visit visit) const {
        if (!count) return;
        std::vector<Entry> records;
        records.reserve(count);
        for (const auto& slot : slots)
            if (slot.second) records.push_back(slot);
        sort(records);
        for (const auto& [key, value] : records) visit(key, value);
    }
};

} // namespace study
