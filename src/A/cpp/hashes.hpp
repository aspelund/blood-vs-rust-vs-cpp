#pragma once

#include <bit>
#include <cstdint>
#include <cstring>
#include <string_view>

namespace study::hashes {

using std::uint64_t;
using std::string_view;

static_assert(std::endian::native == std::endian::little);

template<class T>
inline T load(string_view bytes) {
    // All callers establish the width. memcpy also handles unaligned strings.
    T value;
    std::memcpy(&value, bytes.data(), sizeof value);
    return value;
}

inline uint64_t fold(uint64_t a, uint64_t b) {
    const auto product = static_cast<__uint128_t>(a) * b;
    return static_cast<uint64_t>(product) ^ static_cast<uint64_t>(product >> 64);
}

// Port of ahash 0.8.12 fallback_hash.rs and operations.rs. See THIRD_PARTY.txt.
// RandomState::with_seeds(0,0,0,0) leaves all four PI2 words unchanged.
inline uint64_t ahash(string_view bytes) {
    constexpr uint64_t pad = 0x452821e638d01377;
    constexpr uint64_t initial = 0xbe5466cf34e90c6c;
    constexpr uint64_t multiple = 6364136223846793005;
    const auto n = bytes.size();
    uint64_t buffer = (initial + n) * multiple;
    auto update = [&](uint64_t lo, uint64_t hi) {
        const auto combined = fold(lo ^ 0xc0ac29b7c97c50dd, hi ^ 0x3f84d5b5b5470917);
        buffer = std::rotl((buffer + pad) ^ combined, 23);
    };

    if (n > 16) {
        update(load<uint64_t>(bytes.substr(n - 16)), load<uint64_t>(bytes.substr(n - 8)));
        while (bytes.size() > 16) {
            update(load<uint64_t>(bytes), load<uint64_t>(bytes.substr(8)));
            bytes.remove_prefix(16);
        }
    } else if (n > 8) {
        update(load<uint64_t>(bytes), load<uint64_t>(bytes.substr(n - 8)));
    } else if (n >= 4) {
        update(load<std::uint32_t>(bytes), load<std::uint32_t>(bytes.substr(n - 4)));
    } else if (n >= 2) {
        update(load<std::uint16_t>(bytes), static_cast<unsigned char>(bytes.back()));
    } else {
        const auto byte = n == 0 ? 0 : static_cast<unsigned char>(bytes.front());
        update(byte, byte);
    }
    return std::rotl(fold(buffer, pad), static_cast<int>(buffer & 63));
}

// Port of rustc-hash 2.1.3, Orson Peters' hash_bytes and 64-bit FxHasher.
// One write into a fresh default hasher. See THIRD_PARTY.txt.
inline uint64_t fxhash(string_view bytes) {
    uint64_t a = 0x243f6a8885a308d3;
    uint64_t b = 0x13198a2e03707344;
    const auto n = bytes.size();
    if (n > 16) {
        const auto tail = bytes.substr(n - 16);
        while (bytes.size() > 16) {
            const auto next = fold(a ^ load<uint64_t>(bytes),
                                   0xa4093822299f31d0 ^ load<uint64_t>(bytes.substr(8)));
            a = b;
            b = next;
            bytes.remove_prefix(16);
        }
        a ^= load<uint64_t>(tail);
        b ^= load<uint64_t>(tail.substr(8));
    } else if (n >= 8) {
        a ^= load<uint64_t>(bytes);
        b ^= load<uint64_t>(bytes.substr(n - 8));
    } else if (n >= 4) {
        a ^= load<std::uint32_t>(bytes);
        b ^= load<std::uint32_t>(bytes.substr(n - 4));
    } else if (n) {
        a ^= static_cast<unsigned char>(bytes.front());
        b ^= (static_cast<uint64_t>(static_cast<unsigned char>(bytes.back())) << 8)
            | static_cast<unsigned char>(bytes[n / 2]);
    }
    constexpr uint64_t k = 0xf1357aea2e62a9c5;
    return std::rotl((fold(a, b) ^ n) * k, 26);
}

} // namespace study::hashes
