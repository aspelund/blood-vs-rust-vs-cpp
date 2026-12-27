#include "fixture.hpp"
#include "hashes.hpp"
#include "matcher.hpp"
#include "tree.hpp"

#include <array>
#include <chrono>
#include <iostream>
#include <cstdlib>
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

struct Options {
    static bool enabled(const char* name) {
        const auto value = std::getenv(name);
        return value && std::string_view(value) == "1";
    }

    bool fresh = enabled("FRESH");
    bool boxed = enabled("BOXED");
    bool descend = enabled("DESCEND");
};

std::string_view view(const std::vector<char>& bytes) {
    if (bytes.empty()) return {};
    return {bytes.data(), bytes.size()};
}

template<auto Hash>
Value sum_hashes(const HashKeys& keys, bool boxed, std::vector<Value>* trace) {
    if (boxed) {
        return sum(keys.boxed, [](const auto& key) { return Hash(view(key)); }, trace);
    }
    const auto bytes = view(keys.flat);
    std::size_t offset = 0;
    return sum(keys.lengths, [&](std::uint8_t length) {
        const auto key = bytes.substr(offset, length);
        offset += length;
        return Hash(key);
    }, trace);
}

void run(const Fixture& f, const Options& options, Trace* trace) {
    std::array<std::chrono::nanoseconds, 8> times;
    const auto matcher = timed(times[0], [&] { return Matcher(f.patterns); });
    Value count = 0;
    std::vector<Match> matches;
    const auto scan = timed(times[1], [&] {
        Value total = 0;
        for (std::uint32_t i = 0; i < f.repetitions; ++i) {
            matcher.scan(f.haystack, f.patterns, matches);
            count += matches.size();
            Value checksum = 0;
            for (auto [id, start, end] : matches)
                checksum += id + 257ULL * start + 65537ULL * end;
            total += checksum;
            if (trace && i == 0) trace->matches = matches;
            if (options.fresh) std::vector<Match>{}.swap(matches);
        }
        return total;
    });

    const auto ah = timed(times[2], [&] {
        return sum_hashes<hashes::ahash>(f.keys, options.boxed, trace ? &trace->ah : nullptr);
    });
    const auto fx = timed(times[3], [&] {
        return sum_hashes<hashes::fxhash>(f.keys, options.boxed, trace ? &trace->fx : nullptr);
    });

    Tree tree;
    const auto inserted = timed(times[4], [&] {
        return sum(f.inserts, [&](const Entry& entry) { return tree.insert(entry); },
                   trace ? &trace->inserted : nullptr);
    });
    const auto found = timed(times[5], [&] {
        return sum(f.queries, [&](Key key) { return tree.get(key); },
                   trace ? &trace->found : nullptr);
    });
    const auto removed = timed(times[6], [&] {
        return sum(f.removals, [&](Key key) { return tree.remove(key); },
                   trace ? &trace->removed : nullptr);
    });
    const auto walk = timed(times[7], [&] {
        Value hash = 0;
        tree.walk(options.descend, [&](Key key, Value value) {
            hash = (hash * 31 + static_cast<Value>(key)) * 31 + value;
            if (trace) trace->remaining.emplace_back(key, value);
        });
        return hash;
    });

    std::cout << "ns";
    for (auto elapsed : times) std::cout << ' ' << elapsed.count();
    std::cout << "\nout " << count << ' ' << scan << ' ' << ah << ' ' << fx
              << ' ' << inserted << ' ' << found << ' ' << removed << ' '
              << walk << ' ' << tree.size() << '\n';
    if (trace) trace->print();
}

} // namespace study

int main(int argc, char** argv) {
    if (argc < 2 || argc > 3 || (argc == 3 && std::string_view(argv[2]) != "trace")) {
        std::cerr << "usage: bench FILE [trace]\n";
        return 2;
    }
    try {
        const study::Options options;
        const auto fixture = study::Reader(argv[1]).read(options.boxed);
        study::Trace trace;
        study::run(fixture, options, argc == 3 ? &trace : nullptr);
    } catch (const std::exception& e) {
        std::cerr << "bench: " << e.what() << '\n';
        return 1;
    }
}
