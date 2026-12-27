#pragma once

#include <bit>
#include <cstdint>
#include <fstream>
#include <stdexcept>
#include <string>
#include <utility>
#include <vector>

namespace study {

static_assert(std::endian::native == std::endian::little,
              "The fixture and hash ports require a little-endian host");

using Key = std::int64_t;
using Value = std::uint64_t;
using Entry = std::pair<Key, Value>;

struct HashKeys {
    std::vector<char> flat;
    std::vector<std::uint8_t> lengths;
    std::vector<std::vector<char>> boxed;
};

struct Fixture {
    std::vector<std::string> patterns;
    std::string haystack;
    std::uint32_t repetitions;
    HashKeys keys;
    std::vector<Entry> inserts;
    std::vector<Key> queries, removals;
};

class Reader {
    std::ifstream file;

    template<class Integer>
    Integer integer() {
        Integer x;
        file.read(reinterpret_cast<char*>(&x), sizeof x);
        return x;
    }

    std::string bytes(std::size_t n) {
        std::string s(n, '\0');
        file.read(s.data(), n);
        return s;
    }

    template<class Read>
    auto records(Read read) {
        const auto count = integer<std::uint32_t>();
        std::vector<decltype(read())> items;
        items.reserve(count);
        for (std::uint32_t i = 0; i < count; ++i)
            items.push_back(read());
        return items;
    }

public:
    explicit Reader(const char* path) : file(path, std::ios::binary) {
        file.exceptions(std::ios::badbit | std::ios::failbit);
    }

    Fixture read(bool boxed) {
        auto word = [&] { return bytes(integer<std::uint8_t>()); };
        auto key = [&] { return integer<Key>(); };
        Fixture f;
        f.patterns = records(word);
        f.haystack = bytes(integer<std::uint32_t>());
        f.repetitions = integer<std::uint32_t>();
        const auto count = integer<std::uint32_t>();
        if (boxed) f.keys.boxed.reserve(count);
        else f.keys.lengths.reserve(count);
        for (std::uint32_t i = 0; i < count; ++i) {
            const auto n = integer<std::uint8_t>();
            if (boxed) {
                auto& bytes = f.keys.boxed.emplace_back(n);
                if (n) file.read(bytes.data(), n);
            } else {
                auto& bytes = f.keys.flat;
                const auto offset = bytes.size();
                f.keys.lengths.push_back(n);
                bytes.resize(offset + n);
                if (n) file.read(bytes.data() + offset, n);
            }
        }
        f.inserts = records([&] { return Entry{key(), integer<Value>()}; });
        f.queries = records(key);
        f.removals = records(key);
        if (file.peek() != std::ifstream::traits_type::eof())
            throw std::runtime_error("trailing bytes in fixture");
        return f;
    }
};

} // namespace study
