# Rust B and Rust control

2026-12-27 UTC, workspace clock. Started at 08:23:51 UTC. Read MATCHED.md, the A Rust source, A C++ hashes.hpp, and the fixture/checking interfaces. Copied A Rust sources into separate packages so A stays frozen. No tuning or timing comparisons.

The control has the A crates and standard map, with match collection via Vec::extend into an empty vector in both modes. FRESH=0 clears the buffer instead of replacing it each pass. FLAT=1 decodes the hash keys into adjacent byte slices indexed by u8 lengths. The B parser uses the same representation with BOXED=1 selecting the separate-vector layout instead. Zero-length vectors do not allocate. The parser assumes the protocol's valid fixtures. All executable flags are read before clocks start. Trace events are buffered only for bounded correctness checks.
* 08:24:30 UTC control build 1, ./make.sh
* 08:24:32 UTC control first build passed
* 08:26:07 UTC B build 1, ./make.sh
* 08:26:07 UTC B first build passed
* 08:26:13 UTC matched checks 1, build/check-rust.py is scripts/check.py with temporary fixture path build/test-rust.bin
['B/rust', 'control/rust'] 104 cases 220205 events each. trace + nontrace PASS
['B/rust'] 104 cases 220205 events each. trace + nontrace PASS
['control/rust'] 104 cases 220205 events each. trace + nontrace PASS
* 08:26:17 UTC default, B FRESH=1 BOXED=1 DESCEND=1, and control FRESH=0 FLAT=1 passed
* 08:26:35 UTC B/rust test build 1, cargo test --locked --offline
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
* 08:26:37 UTC control/rust test build 1, cargo test --locked --offline
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
* B extra check passed for 150000 ascending inserts and 114211 shuffled deletes (Python random seed 30131), all 256 byte classes, both traversal modes.
* B extra check passed for 150000 ascending inserts and 150000 shuffled deletes (Python random seed 30131), all 256 byte classes, both traversal modes.

## Implementation choices

No known semantic departures from MATCHED.md on valid inputs. The hash ports use exactly one full 16-byte body operation when length is 17..31 and an overlapping tail. Longer keys are outside the protocol. Crate dependencies in B are for CLI reference tests only. See THIRD_PARTY.txt for attribution. The DFA checks for u32 state exhaustion. The B+ arena starts with the sentinel and root, updates links at all levels, and uses slice partition_point for lower bound and checked get_disjoint_mut for simultaneous page borrows. Vec growth and copy primitives are Rust defaults. The scan clock includes final match buffer destruction in both variants. The control's default mode and A are distinct builds, so use within-control comparisons to isolate storage and reuse.
