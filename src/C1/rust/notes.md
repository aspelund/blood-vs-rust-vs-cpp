# Rust C1

2026-12-27 UTC, workspace clock. Start 08:27:43. Read C.md and build/matched.log. Base B, with the control's flat hash traversal and A's reference hashers. No generator or holdout access for this revision, no local performance measurements.

## Candidate

B led A on construction, lookup, deletion and walking but lagged on primary scanning. The flat Rust control was competitive on both hashes. C1 shortens DFA dependencies by storing precomputed row offsets and output indexes together in each transition. It processes four contiguous quarters of the haystack in an interleaved scalar loop, priming each from at most the longest pattern length minus one preceding bytes on every pass. Every match is assigned to its ending byte's quarter. Four independently reused vectors store complete triples, reduced and traced in quarter order after scanning. No threads, saved states across passes, or unmeasured construction. Costs include the wider transitions, priming, and possible branch pressure on dense matches. Construction checks u32 offsets, limiting transition count to about 4 billion, well beyond generator workloads.

For B's page tree, try a fixed six-comparison lower bound over a sorted page padded with i64::MAX. An actual maximum key stays in the occupied prefix and is distinguished from padding by length. The 64th slot is reserved for overflow because full pages immediately split. The constant comparison count avoids a length-dependent search loop, at the cost of more stores on splits and merges and more comparisons on small root pages. Keep the existing arena and linked traversal. Use release defaults, no experimental compiler flags.
* 08:29:13 UTC release build 1 ./make.sh
* 08:29:15 UTC release build passed
* 08:29:15 UTC correctness attempt 1 scripts/check.py C1/rust (copy with isolated temporary test path)
['C1/rust'] 104 cases 220205 events each. trace + nontrace PASS
* 08:29:32 UTC test build 1 cargo test --locked --offline
* 08:29:34 UTC tests passed, including repeated 31-byte boundary matches and maximum-key page repairs
