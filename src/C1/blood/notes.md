# C1 Blood journal

2026-12-27 UTC

08:27:48 Start, read C.md and matched.log. Copy B source.
08:29:26 01 ../../../build/lang/blood test 
08:29:27 01 status 0
08:29:32 02 ./make.sh 
08:29:33 02 status 0
08:29:33 03 cd ../../.. && python3 scripts/check.py C1/blood 
08:29:34 03 status 0
08:29:34 04 ../../../build/lang/blood check 
08:29:34 04 status 0
08:29:34 05 ../../../build/lang/blood lint 
08:29:34 05 status 0
08:29:34 06 ../../../build/lang/blood test --release 
08:29:34 06 status 0
08:29:46 07 additional cross-boundary trace test, hay lengths 0 to 129
08:29:46 07 status 0

## Candidate rationale

- The matched logs showed that the largest remaining primary cost was scan. B reduced scan time compared with A, yet stayed behind the A Rust crate implementation. C1 keeps B's byte classes and precomputes each transition's row offset within the build timer. A high bit identifies accepting states. This saves one dependent multiplication and avoids inspecting outputs when no match is possible. There is an extra construction pass and a checked limit of 2^31 total transition entries, comfortably above this study's fixture domain.
- Interleave four independent streams on one thread. Each scan pass starts three additional streams by replaying up to the longest pattern length minus one preceding bytes per stream. The boundary prefix has no output. Each stream materializes complete triples in a separate reusable vector. The final stream owns any remainder. Concatenation in stream order is the specified match order and the reduction reads all four vectors. This trades more branches and buffer management for instruction-level parallelism. Dense matches might reduce or reverse the gain. No scanning or transition work moves outside the stage clocks.
- Hash controls were mixed, with aHash favoring contiguous storage. Store u64 byte offsets in place of lengths at parse time to remove the loop-carried offset addition. Increased metadata traffic may offset this gain. The single-write functions are unchanged.
- The B tree's linked walk was competitive, but lookup, insertion and removal were all slower than A. Keep the linked tree and use comparison-independent halving with conditional selection in the lower-bound search. Update parent maxima only when a child changes its maximum or structure. No ordering, fanout, split or occupancy rule changes. Machine-level branch selection remains compiler dependent.
- Use Blood 0.0.21 release with explicit --opt 3. Removed B-only controls. One coherent candidate, no other trials or timing runs. This agent previously saw scripts/data.py during B as recorded in B notes. No generator or holdout data read in C1. Decisions use the provided matched.log and the protocol.
- All builds and checks passed on first attempt. Numbered logs include the differential harness (104 cases, 220205 events, both trace and normal) and eight focused unit tests. Additional independent boundary traces compare 130 haystack lengths against exhaustive suffix checks with raw bytes, duplicates and pattern lengths up to 31.
