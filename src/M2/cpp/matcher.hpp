#pragma once

#include <array>
#include <cstdint>
#include <queue>
#include <string>
#include <string_view>
#include <vector>

namespace study {

struct Match {
    std::size_t id, start, end;
};

class Matcher {
    using Index = std::size_t;
    struct Node {
        std::array<Index, 256> next{};
        Index failure = 0;
        Index suffix = 0; // nearest strictly shorter terminal suffix, or root
        std::vector<Index> ids;
    };
    std::vector<Node> trie{1};
    std::vector<Index> lengths;

    void add(std::string_view word) {
        Index state = 0;
        for (unsigned char byte : word) {
            if (trie[state].next[byte] == 0) {
                trie[state].next[byte] = trie.size();
                trie.emplace_back();
            }
            state = trie[state].next[byte];
        }
        trie[state].ids.push_back(lengths.size());
        lengths.push_back(word.size());
    }

    // Complete the Aho-Corasick transition table in order of increasing depth.
    void complete() {
        std::queue<Index> pending;
        for (Index child : trie.front().next)
            if (child) pending.push(child);

        while (!pending.empty()) {
            auto& node = trie[pending.front()];
            pending.pop();
            const auto& fallback = trie[node.failure];
            for (Index byte = 0; byte < node.next.size(); ++byte) {
                auto& edge = node.next[byte];
                if (edge == 0) {
                    edge = fallback.next[byte];
                } else {
                    auto& child = trie[edge];
                    child.failure = fallback.next[byte];
                    const auto& target = trie[child.failure];
                    child.suffix = target.ids.empty() ? target.suffix : child.failure;
                    pending.push(edge);
                }
            }
        }
    }

public:
    explicit Matcher(const std::vector<std::string>& patterns) {
        for (const auto& pattern : patterns) add(pattern);
        complete();
    }

    std::vector<Match> scan(std::string_view haystack) const {
        std::vector<Match> matches;
        Index state = 0, end = 0;
        for (unsigned char byte : haystack) {
            ++end;
            state = trie[state].next[byte];
            // Suffixes descend by length. Each terminal's IDs retain input order.
            for (Index s = state; s != 0; s = trie[s].suffix)
                for (auto id : trie[s].ids)
                    matches.push_back({id, end - lengths[id], end});
        }
        return matches;
    }
};

} // namespace study
