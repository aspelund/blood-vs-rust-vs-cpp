# C++ C2

All timestamps 2026-12-27 UTC, workspace clock. No tuning runs or holdout access.

- 08:30:35 — Started from C1. Read C.md, raw/C1.txt, build/mechanism.log and scripts/outline.py. C1 reduced both scan and map time relative to B, but both hash stages regressed. The diagnostic suggested keeping match emission out of line. The study lead confirmed eligibility of an unordered online map if sorting is charged to walk.
- 08:32:16–08:32:17 — First build passed with no diagnostics. Apple Clang, -std=c++20 -O3 -Wall -Wextra.
- 08:32:27–08:32:28 — First check passed. 104 cases, 220,205 trace events and untraced summaries via PYTHONPATH=$PWD/scripts python3 build/check-cpp.py C2/cpp. Shared check with only the temporary fixture path isolated.
- 08:32:29 — All 19 C1 supplemental boundary cases passed. Four further oracle comparisons with random signed 64-bit keys, extremes, overwrites, repeated removal and all key lengths passed, including a 50,000-key input.
- 08:32:39–08:32:40 — Separate map-only test built and passed with -O1 -fsanitize=address,undefined -fno-sanitize-recover=all. 100,000 interleaved operations against std::map with seed 5128, including growth from an empty table and ordered comparisons every 1,000 operations. No candidate source corrections.

## Changes and limits

- Retain C1's four independent scan sections with bounded context. Give each row even stride and shift accepting rows one cell to the right, so the low bit of each next-row address signals a hit and the address is directly usable in the next transition. The emit helper is explicitly out of line. Costs include a construction pass, row padding and function calls on hits.
- Return to B's contiguous byte lengths. The 8–31 byte Fx path and 9–31 byte ahash path use a conditional selection between one- and two-block results. Every load is within the current key, including shorter keys with clamped word positions. This trades extra arithmetic for potentially fewer mispredictions.
- Replace C1's B+ tree with a power-of-two linear probing map at up to half load. Use nonzero values as occupied markers, multiplicative hashing and backward-shift removal. Capacity reservation and initialization are in the insertion clock. This can waste memory with duplicates and suffer long clusters on unfavorable input. The ordered walk pays for collecting all live entries and sorting them from scratch, including scratch allocation, sorting, reduction and temporary cleanup. Small sets use std::sort. Larger sets use stable 11-bit radix passes with sign-bit transformation. This strategy does not maintain sorted state between walks and may fare poorly with frequent walks. Evaluate the four map stages jointly.
