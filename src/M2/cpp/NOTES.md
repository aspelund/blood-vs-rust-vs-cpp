# A, C++ first attempt

All timestamps on 2026-12-27 UTC, from the workspace clock. No other study implementations consulted.

- 08:19:55 — Started. Read PROTOCOL.md and inspected fixture directory.
- 08:19:58 — Read PLAN.md, checked compiler (Apple Clang 21.0.0, arm64) and local Cargo registry.
- 08:20:03 — Looked up ahash 0.8.12 (src/fallback_hash.rs, src/random_state.rs, src/operations.rs) and rustc-hash 2.1.3 (src/lib.rs) in the installed Cargo registry. Read both MIT licenses, reproduced in THIRD_PARTY.txt. No online lookups.
- 08:21:36–08:21:37 — Build 1, ./make.sh. Successful first compile with zero diagnostics. The working sources are unchanged from this build and identified by first-compile.sha256.
- 08:21:40 — First smoke pass. Ran ./bench on ../../../build/tiny with and without trace, and ../../../build/empty with trace. Checked the trace ordering of overlapping and duplicate patterns, the two sets of 32 hash records, overwrite and removal values, signed traversal at both i64 extremes, matching trace and non-trace summaries, and all-zero empty summary. Stage times discarded. Independent differential checks belong to the common study harness.

## Scope

The matcher uses a dense 256-entry transition table per state, breadth-first construction, and terminal links for suffixes. Memory is proportional to state count times alphabet size. Each scan creates, reduces and releases a vector of size_t triples. Hash inputs and patterns are individual std::strings, with the library's usual short-string representation. Tree stages use std::map with signed keys. Input, printing, and destruction of persistent state are outside stage clocks. Trace mode collects records in memory within each stage, so use normal mode for measurements.

This port targets 64-bit little-endian hosts with C++20 and the Clang/GCC 128-bit unsigned integer extension. The hash ports implement the specified single-write variants only. Inputs are trusted fixtures. Read failures and trailing bytes are diagnosed, but lengths, counts, nonempty patterns and nonzero values are assumed to satisfy the protocol.
