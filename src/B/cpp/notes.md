# C++ B log

All timestamps 2026-12-27 UTC, workspace clock. No tuning runs or changes to A.

- 08:23:47 — Started. Consulted MATCHED.md, PROTOCOL.md and scripts/check.py. Reused the A C++ hash functions (see THIRD_PARTY.txt), release build script, parser and stage scaffolding. Consulted scripts/data.py for the harness fixture interface. No other documentation lookups.
- 08:25:14–08:25:15 — First release compile, ./make.sh. Passed without diagnostics. No source corrections.
- 08:25:18–08:25:19 — Default release checks passed on first attempt.
- 08:25:19–08:25:20 — Combined FRESH=1 BOXED=1 DESCEND=1 release checks passed on first attempt.
- 08:25:27–08:25:28 — Second build for correctness instrumentation only. Compiled main.cpp to build/cpp-b-sanitized with c++ -std=c++20 -O1 -g -fsanitize=address,undefined -fno-sanitize-recover=all -fno-omit-frame-pointer. No diagnostics.
- 08:25:39 — Default sanitizer checks passed.
- 08:25:45 — Supplemental release trace compared to the same oracle in all eight flag configurations. Passed with 256 distinct one-byte patterns, additional prefixes of lengths 1 through 31, two ascending byte sequences, three repetitions, nine empty hash keys and alternating deletes from 2,001 sorted inserts.
- 08:25:50 — Combined sanitizer checks passed.

For each release and sanitizer check, scripts/check.py ran via build/check-cpp.py, changing only build/test.bin to build/check-cpp.bin for isolation and setting PYTHONPATH to scripts. Each pass covered 104 cases and 220,205 trace events with both trace and non-trace summaries. Stage timings discarded.

## Implementation choices

No intentional algorithmic deviations from MATCHED.md. The DFA checks for exhaustion of 32-bit state IDs. Its failure table persists until destruction and the BFS queue is local to construction. The FRESH control swaps the vector with a new empty vector after each reduction, releasing that pass's storage. Trace mode copies first-pass records before any release. Empty boxed keys use ordinary zero-length vectors. Lengths and bytes are unpadded in flat mode. Hash functions retain A's little-endian 64-bit target and compiler extension for widening multiplication. Tree pages are value-initialized, including unused slots. Sibling links are maintained at every level. Deletion chooses siblings within the same parent. The zero sentinel for absent old values depends on the nonzero-value input contract.
