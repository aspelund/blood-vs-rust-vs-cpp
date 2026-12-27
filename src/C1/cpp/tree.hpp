#pragma once

#include "fixture.hpp"
#include <algorithm>
#include <array>
#include <utility>
#include <vector>

namespace study {

// In a leaf the slot stores a value. In a branch the slot identifies a child
// and its key is exactly the maximum in that child's subtree.
class Tree {
    using Index = std::uint64_t;
    static constexpr Index capacity = 64;
    static constexpr Index half = capacity / 2;

    struct Page {
        std::array<Key, capacity> keys{};
        std::array<Value, capacity> slots{};
        Index length = 0, prev = 0, next = 0;

        Key maximum() const { return keys[length - 1]; }

        Index lower(Key key) const {
            // The interval length depends only on page occupancy. A conditional
            // select chooses the new base for either outcome of each probe.
            if (length == 0) return 0;
            Index base = 0;
            for (Index n = length; n > 1; n -= n / 2) {
                const Index mid = base + n / 2;
                base = keys[mid] < key ? mid : base;
            }
            return base + (keys[base] < key);
        }

        Index branch(Key key) const {
            return std::min(lower(key), length - 1);
        }

        void insert(Index pos, Key key, Value slot) {
            std::copy_backward(keys.begin() + pos, keys.begin() + length, keys.begin() + length + 1);
            std::copy_backward(slots.begin() + pos, slots.begin() + length, slots.begin() + length + 1);
            keys[pos] = key;
            slots[pos] = slot;
            ++length;
        }

        void erase(Index pos) {
            std::copy(keys.begin() + pos + 1, keys.begin() + length, keys.begin() + pos);
            std::copy(slots.begin() + pos + 1, slots.begin() + length, slots.begin() + pos);
            --length;
        }

        void append(const Page& src, Index start = 0) {
            const Index n = src.length - start;
            std::copy_n(src.keys.begin() + start, n, keys.begin() + length);
            std::copy_n(src.slots.begin() + start, n, slots.begin() + length);
            length += n;
        }
    };

    std::vector<Page> pages;
    Index root = 1, height = 0, count = 0;

    Index allocate() {
        pages.emplace_back();
        return pages.size() - 1;
    }

    Index split(Index id) {
        const Index sibling = allocate();
        Page& left = pages[id];
        Page& right = pages[sibling];
        right.append(left, half);
        left.length = half;
        right.prev = id;
        right.next = left.next;
        if (right.next) pages[right.next].prev = sibling;
        left.next = sibling;
        return sibling;
    }

    struct Insertion {
        Value old;
        Index sibling;
    };

    Insertion put(Index id, Index depth, Key key, Value value) {
        if (depth == 0) {
            Page& page = pages[id];
            const Index pos = page.lower(key);
            if (pos < page.length && page.keys[pos] == key)
                return {std::exchange(page.slots[pos], value), 0};
            page.insert(pos, key, value);
            ++count;
        } else {
            const Index pos = pages[id].branch(key);
            const Index child = pages[id].slots[pos];
            const auto result = put(child, depth - 1, key, value);
            // Recursion may have relocated the arena. Only indices survive.
            if (result.old) return result;
            Page& page = pages[id];
            page.keys[pos] = pages[child].maximum();
            if (result.sibling)
                page.insert(pos + 1, pages[result.sibling].maximum(), result.sibling);
        }
        return {0, pages[id].length == capacity ? split(id) : 0};
    }

    void repair(Page& parent, Index pos) {
        const Index i = pos ? pos - 1 : 0;
        Page& left = pages[parent.slots[i]];
        Page& right = pages[parent.slots[i + 1]];
        if (left.length + right.length < capacity) {
            left.append(right);
            left.next = right.next;
            if (right.next) pages[right.next].prev = parent.slots[i];
            parent.keys[i] = left.maximum();
            parent.erase(i + 1); // The unlinked right page remains in the arena.
            return;
        }
        if (pos == i) {
            left.insert(left.length, right.keys[0], right.slots[0]);
            right.erase(0);
        } else {
            right.insert(0, left.maximum(), left.slots[left.length - 1]);
            --left.length;
        }
        parent.keys[i] = left.maximum();
        parent.keys[i + 1] = right.maximum();
    }

    Value erase(Index id, Index depth, Key key) {
        Page& page = pages[id];
        if (depth == 0) {
            const Index pos = page.lower(key);
            if (pos == page.length || page.keys[pos] != key) return 0;
            const auto old = page.slots[pos];
            page.erase(pos);
            --count;
            return old;
        }
        const Index pos = page.branch(key);
        const Index child = page.slots[pos];
        const Value old = erase(child, depth - 1, key);
        if (!old) return 0;
        if (pages[child].length < half) repair(page, pos);
        else page.keys[pos] = pages[child].maximum();
        return old;
    }

    template<class Visit>
    static void visit_leaf(const Page& page, Visit& visit) {
        for (Index i = 0; i < page.length; ++i)
            visit(page.keys[i], page.slots[i]);
    }

public:
    Tree() {
        allocate(); // absent sibling
        allocate(); // empty root leaf
    }

    void reserve_for(Index inserts) {
        // At least half full except the root. Allow space for internal levels.
        pages.reserve(2 + inserts / (half - 1));
    }

    Index size() const { return count; }

    Value insert(const Entry& entry) {
        const auto result = put(root, height, entry.first, entry.second);
        if (result.sibling) {
            const Index parent = allocate();
            pages[parent].insert(0, pages[root].maximum(), root);
            pages[parent].insert(1, pages[result.sibling].maximum(), result.sibling);
            root = parent;
            ++height;
        }
        return result.old;
    }

    Value get(Key key) const {
        Index id = root;
        for (Index depth = height; depth; --depth) {
            const Page& page = pages[id];
            id = page.slots[page.branch(key)];
        }
        const Page& leaf = pages[id];
        const Index pos = leaf.lower(key);
        return pos < leaf.length && leaf.keys[pos] == key ? leaf.slots[pos] : 0;
    }

    Value remove(Key key) {
        const auto old = erase(root, height, key);
        if (height && pages[root].length == 1) {
            root = pages[root].slots[0];
            --height;
        }
        return old;
    }

    template<class Visit>
    void walk(Visit visit) const {
        Index id = root;
        for (Index depth = height; depth; --depth)
            id = pages[id].slots[0];
        while (id) {
            visit_leaf(pages[id], visit);
            id = pages[id].next;
        }
    }
};

} // namespace study
