#pragma once

#include <algorithm>
#include <array>
#include <cstdint>
#include <string>
#include <string_view>
#include <vector>

namespace study {

// The input encodes both lengths and pattern count as u32.
struct Match {
    std::uint32_t id, start, end;
};

class Matcher {
    using Index = std::size_t;
    using Patterns = std::vector<std::string>;

    // Each row's first slot stores an output-list ID (0 means no matches).
    // Input columns start at 1. Each edge stores the next row's base offset.
    std::array<Index, 256> classes;
    Index columns = 2;
    Index width = 0;
    Index context = 0;
    std::vector<Index> table;
    std::vector<std::vector<std::uint32_t>> outputs;
    std::vector<Index> failure;

    Index add_state() {
        const Index row = table.size();
        table.resize(row + width);
        outputs.emplace_back();
        failure.push_back(0);
        return row;
    }

    void complete() {
        std::vector<Index> pending;
        pending.reserve(outputs.size());
        for (Index column = 1; column < columns; ++column)
            if (const Index child = table[column]) pending.push_back(child);

        for (Index head = 0; head < pending.size(); ++head) {
            const Index row = pending[head];
            const Index id = row / width;
            const Index fallback = failure[id];
            if (const auto suffix = table[fallback]) {
                const auto& inherited = outputs[suffix];
                auto& out = outputs[id];
                out.insert(out.end(), inherited.begin(), inherited.end());
            }
            if (!outputs[id].empty()) table[row] = id;

            for (Index column = 1; column < columns; ++column) {
                auto& child = table[row + column];
                const Index target = table[fallback + column];
                if (child) {
                    failure[child / width] = target;
                    pending.push_back(child);
                } else {
                    child = target;
                }
            }
        }
    }

    void tag_outputs() {
        // Rows have even stride. Shift the transitions of a terminal one cell
        // right so its odd address *is* the correct next lookup base. The low
        // bit then tests for hits without another load or masking on misses.
        for (Index row = 0; row < table.size(); row += width) {
            for (Index column = 1; column < columns; ++column) {
                auto& target = table[row + column];
                if (table[target]) ++target;
            }
            if (table[row]) {
                const auto begin = table.begin() + row;
                std::move_backward(begin + 1, begin + columns, begin + columns + 1);
            }
        }
    }

    Index step(Index row, unsigned char byte) const {
        return table[row + classes[byte]];
    }

    [[gnu::noinline]] void emit(Index row, Index end, const Patterns& patterns,
                                std::vector<Match>& out) const {
        for (auto id : outputs[table[row - 1]]) {
            out.push_back({id, static_cast<std::uint32_t>(end - patterns[id].size()),
                           static_cast<std::uint32_t>(end)});
        }
    }

public:
    static constexpr Index lanes = 4;
    using Matches = std::array<std::vector<Match>, lanes>;

    explicit Matcher(const Patterns& patterns) {
        classes.fill(1);
        Index bound = 1;
        for (const auto& pattern : patterns) {
            bound += pattern.size();
            context = std::max(context, pattern.size() - 1);
            for (unsigned char byte : pattern)
                if (classes[byte] == 1) classes[byte] = columns++;
        }
        width = (columns + 2) & ~Index{1};
        table.reserve(bound * width);
        outputs.reserve(bound);
        failure.reserve(bound);
        add_state();
        for (std::uint32_t id = 0; id < patterns.size(); ++id) {
            Index row = 0;
            for (unsigned char byte : patterns[id]) {
                const Index pos = row + classes[byte];
                if (!table[pos]) table[pos] = add_state();
                row = table[pos];
            }
            outputs[row / width].push_back(id);
        }
        complete();
        tag_outputs();
    }

    void scan(std::string_view bytes, const Patterns& patterns, Matches& groups) const {
        // Independent chains share a single thread. Warm each from just enough
        // preceding input to detect every match ending in that chain's range.
        const Index stride = bytes.size() / lanes;
        std::array<Index, lanes> row{};
        for (Index lane = 0; lane < lanes; ++lane) {
            groups[lane].clear();
            const auto begin = lane * stride;
            for (Index p = begin - std::min(context, begin); p < begin; ++p)
                row[lane] = step(row[lane], bytes[p]);
        }
        for (Index p = 0; p < stride; ++p) {
            for (Index lane = 0; lane < lanes; ++lane)
                row[lane] = step(row[lane], bytes[lane * stride + p]);
            for (Index lane = 0; lane < lanes; ++lane)
                if (row[lane] & 1)
                    emit(row[lane], lane * stride + p + 1, patterns, groups[lane]);
        }
        for (Index p = lanes * stride; p < bytes.size(); ++p) {
            row.back() = step(row.back(), bytes[p]);
            if (row.back() & 1) emit(row.back(), p + 1, patterns, groups.back());
        }
    }
};

} // namespace study
