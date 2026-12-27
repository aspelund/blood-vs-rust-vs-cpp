# C++ C1

All timestamps 2026-12-27 UTC, workspace clock. Starting point B C++.

- 08:27:40 — Read C.md and build/matched.log. The primary B scan dominated elapsed time. The large Rust/C++ gaps for B lookup and removal suggested investigating branch prediction in page search. A and B comparisons also favored contiguous key storage in C++.
- 08:29:18–08:29:19 — First release build passed without diagnostics, Apple Clang with -std=c++20 -O3 -Wall -Wextra.
- 08:29:26–08:29:27 — First check passed, 104 cases and 220,205 trace events plus untraced summaries. Used PYTHONPATH=$PWD/scripts python3 build/check-cpp.py C1/cpp, the shared check with only its temporary fixture filename changed.
- 08:29:27 — 19 supplemental oracle checks passed. Haystack lengths 0 to 777 with a cycling full byte alphabet, single-byte patterns, duplicates and 2-, 7- and 31-byte patterns crossing the three section boundaries. Also included all-empty hash keys. No source corrections or performance measurements by the implementer.

## Changes and risks

The matcher reserves an upper bound based on total pattern bytes, stores pre-multiplied row offsets, and places the output-list index at the beginning of each row. This avoids multiplying by row width during scanning but uses 64-bit entries and an extra cell per row. Shared prefixes can lead to excess reserved capacity. A single thread advances four independent sections in lockstep to overlap dependent loads. Each section starts with at most (longest pattern length minus one) preceding bytes of context, processed on every pass inside the clock. Because each section owns matches ending in its range, concatenation preserves global order without a sort. Each pass materializes every triple into four reusable vectors before reduction in order. All three fields fit u32 by the protocol, while sums widen before multiplication. Tiny inputs incur setup costs.

Keys remain contiguous, now using a vector of byte offsets to allow adjacent hashes to start independently. The larger metadata footprint could offset that gain. The 31-byte protocol limit means a key above 16 bytes needs exactly one leading block in both ports. Hash arithmetic, seed definitions and attribution remain as in A and B.

The B+ tree reserves page capacity based on the number of insert operations, inside the insertion clock. This can over-reserve for duplicate-heavy input. Binary search now uses conditional base selection and a probe count determined by length. The extra probes can cost more on predictable, ordered queries. Sibling links, duplicate updates and underflow repairs retain B semantics. Removed B-only environment controls for C1.
