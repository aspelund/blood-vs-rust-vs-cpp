#pragma once

#include <array>
#include <cstdint>
#include <limits>
#include <stdexcept>
#include <string>
#include <string_view>
#include <vector>

namespace study {

struct Match {
    std::uint64_t id, start, end;
};

class Matcher {
    using Index = std::uint32_t;
    using Patterns = std::vector<std::string>;

    std::array<Index, 256> classes{};
    Index width = 1; // 0 is shared by all bytes absent from the patterns.
    std::vector<Index> transitions;
    std::vector<std::vector<Index>> outputs;
    std::vector<Index> failure;

    std::size_t edge(Index state, Index column) const {
        return static_cast<std::size_t>(state) * width + column;
    }

    Index add_state() {
        if (outputs.size() > std::numeric_limits<Index>::max())
            throw std::length_error("too many DFA states");
        const auto id = static_cast<Index>(outputs.size());
        transitions.resize(transitions.size() + width);
        outputs.emplace_back();
        failure.push_back(0);
        return id;
    }

    void complete() {
        std::vector<Index> pending;
        for (Index column = 0; column < width; ++column)
            if (const Index child = transitions[column]) pending.push_back(child);

        for (std::size_t head = 0; head < pending.size(); ++head) {
            const Index state = pending[head];
            const Index fallback = failure[state];
            const auto& inherited = outputs[fallback];
            auto& out = outputs[state];
            out.insert(out.end(), inherited.begin(), inherited.end());
            for (Index column = 0; column < width; ++column) {
                auto& child = transitions[edge(state, column)];
                const Index target = transitions[edge(fallback, column)];
                if (child) {
                    failure[child] = target;
                    pending.push_back(child);
                } else {
                    child = target;
                }
            }
        }
    }

public:
    explicit Matcher(const Patterns& patterns) {
        for (const auto& pattern : patterns)
            for (unsigned char byte : pattern)
                if (classes[byte] == 0) classes[byte] = width++;

        add_state();
        for (Index id = 0; id < patterns.size(); ++id) {
            Index state = 0;
            for (unsigned char byte : patterns[id]) {
                const auto pos = edge(state, classes[byte]);
                if (!transitions[pos]) transitions[pos] = add_state();
                state = transitions[pos];
            }
            outputs[state].push_back(id);
        }
        complete();
    }

    void scan(std::string_view haystack, const Patterns& patterns,
              std::vector<Match>& matches) const {
        matches.clear();
        Index state = 0;
        std::uint64_t end = 0;
        for (unsigned char byte : haystack) {
            ++end;
            state = transitions[edge(state, classes[byte])];
            for (Index id : outputs[state])
                matches.push_back({id, end - patterns[id].size(), end});
        }
    }
};

} // namespace study
