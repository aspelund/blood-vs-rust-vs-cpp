#include "fixture.hpp"
#include "hashes.hpp"
#include "matcher.hpp"

#include <array>
#include <charconv>
#include <chrono>
#include <iostream>
#include <map>
#include <optional>
#include <string_view>
#include <utility>

namespace study {

struct Trace {
    std::vector<Match> matches;
    std::vector<Value> ah, fx, inserted, found, removed;
    std::vector<Entry> remaining;

    void print() const {
        for (auto [id, start, end] : matches)
            std::cout << "m " << id << ' ' << start << ' ' << end << '\n';
        auto values = [](char tag, const auto& records) {
            for (auto value : records)
                std::cout << tag << ' ' << value << '\n';
        };
        values('a', ah);
        values('f', fx);
        values('i', inserted);
        values('g', found);
        values('r', removed);
        for (auto [key, value] : remaining)
            std::cout << "w " << key << ' ' << value << '\n';
    }
};

template<class Work>
auto timed(std::chrono::nanoseconds& duration, Work work) {
    using Clock = std::chrono::steady_clock;
    const auto start = Clock::now();
    auto result = work();
    duration = std::chrono::duration_cast<std::chrono::nanoseconds>(Clock::now() - start);
    return result;
}

template<class Range, class Operation>
Value sum(const Range& inputs, Operation op, std::vector<Value>* trace) {
    Value total = 0;
    for (const auto& input : inputs) {
        const Value value = op(input);
        total += value;
        if (trace) trace->push_back(value);
    }
    return total;
}

struct Bounds {
    Key low, high;
};

bool parseKey(std::string_view text, Key& key) {
    if (text.starts_with('+')) {
        text.remove_prefix(1);
        if (text.starts_with('-')) return false;
    }
    const auto end = text.data() + text.size();
    const auto [ptr, error] = std::from_chars(text.data(), end, key);
    return error == std::errc{} && ptr == end;
}

Value walkStep(Value hash, Key key, Value value) {
    return (hash * 31 + static_cast<Value>(key)) * 31 + value;
}

struct RangeResult {
    Value count = 0, checksum = 0;
};

RangeResult walkRange(const std::map<Key, Value>& tree, Bounds bounds) {
    RangeResult result;
    if (bounds.low > bounds.high) return result;
    const auto stop = tree.upper_bound(bounds.high);
    for (auto it = tree.lower_bound(bounds.low); it != stop; ++it) {
        ++result.count;
        result.checksum = walkStep(result.checksum, it->first, it->second);
    }
    return result;
}

void run(const Fixture& f, Trace* trace, std::optional<Bounds> bounds) {
    std::array<std::chrono::nanoseconds, 8> times;
    const auto matcher = timed(times[0], [&] { return Matcher(f.patterns); });
    Value count = 0;
    const auto scan = timed(times[1], [&] {
        Value total = 0;
        for (std::uint32_t i = 0; i < f.repetitions; ++i) {
            auto matches = matcher.scan(f.haystack);
            count += matches.size();
            Value checksum = 0;
            for (auto [id, start, end] : matches)
                checksum += id + 257ULL * start + 65537ULL * end;
            total += checksum;
            if (trace && i == 0) trace->matches = std::move(matches);
        }
        return total;
    });

    const auto ah = timed(times[2], [&] {
        return sum(f.keys, hashes::ahash, trace ? &trace->ah : nullptr);
    });
    const auto fx = timed(times[3], [&] {
        return sum(f.keys, hashes::fxhash, trace ? &trace->fx : nullptr);
    });

    std::map<Key, Value> tree;
    const auto inserted = timed(times[4], [&] {
        return sum(f.inserts, [&](const Entry& entry) {
            auto [it, fresh] = tree.try_emplace(entry.first, entry.second);
            return fresh ? Value{} : std::exchange(it->second, entry.second);
        }, trace ? &trace->inserted : nullptr);
    });
    const auto found = timed(times[5], [&] {
        return sum(f.queries, [&](Key key) {
            const auto it = tree.find(key);
            return it == tree.end() ? Value{} : it->second;
        }, trace ? &trace->found : nullptr);
    });
    const auto removed = timed(times[6], [&] {
        return sum(f.removals, [&](Key key) {
            const auto it = tree.find(key);
            if (it == tree.end()) return Value{};
            const auto old = it->second;
            tree.erase(it);
            return old;
        }, trace ? &trace->removed : nullptr);
    });
    const auto walk = timed(times[7], [&] {
        Value hash = 0;
        for (const auto& [key, value] : tree) {
            hash = walkStep(hash, key, value);
            if (trace) trace->remaining.emplace_back(key, value);
        }
        return hash;
    });

    std::chrono::nanoseconds rangeTime;
    RangeResult range;
    if (bounds)
        range = timed(rangeTime, [&] { return walkRange(tree, *bounds); });

    std::cout << "ns";
    for (auto elapsed : times) std::cout << ' ' << elapsed.count();
    std::cout << "\nout " << count << ' ' << scan << ' ' << ah << ' ' << fx
              << ' ' << inserted << ' ' << found << ' ' << removed << ' '
              << walk << ' ' << tree.size() << '\n';
    if (trace) trace->print();
    if (bounds)
        std::cout << "range " << range.count << ' ' << range.checksum
                  << ' ' << rangeTime.count() << '\n';
}

} // namespace study

int main(int argc, char** argv) {
    const bool tracing = argc == 3 && std::string_view(argv[2]) == "trace";
    std::optional<study::Bounds> bounds;
    if (argc == 5 && std::string_view(argv[2]) == "range") {
        study::Bounds parsed;
        if (!study::parseKey(argv[3], parsed.low) || !study::parseKey(argv[4], parsed.high)) {
            std::cerr << "bench: expected signed 64-bit decimal bounds\n";
            return 2;
        }
        bounds = parsed;
    } else if (argc != 2 && !tracing) {
        std::cerr << "usage: bench FILE [trace | range LOW HIGH]\n";
        return 2;
    }
    try {
        const auto fixture = study::Reader(argv[1]).read();
        study::Trace trace;
        study::run(fixture, tracing ? &trace : nullptr, bounds);
    } catch (const std::exception& e) {
        std::cerr << "bench: " << e.what() << '\n';
        return 1;
    }
}
