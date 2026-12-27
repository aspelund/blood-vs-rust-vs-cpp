# Rust C2

2026-12-27 UTC, workspace clock. Start 08:30:40. Read C.md, raw/C1.txt, build/mechanism.log and scripts/outline.py. No local performance measurements, holdout or generator access for this revision.

The C1 scan improved substantially over A/B but was still behind Blood C1, especially on sparse data. B's separate emission experiment suggested that moving variable-output work out of line could reduce register pressure. C2 keeps C1's four-way scalar interleaving, orders DFA rows so accepting states have offsets above a threshold, and stores u32 row offsets instead of paired offset/output entries. A separate non-inlined helper handles hits. Complete match triples use u32 fields, sufficient for u32-sized protocol buffers and pattern counts. C1's ordered traces, boundary priming inside every pass and match-vector reuse remain. This trades more construction work and output lookup arithmetic for smaller transition tables and match vectors. The transition table still requires row offsets fitting in u32.

C1's map operations dominated the total. Following the common C2 clarification, try an online standard HashMap with FxHasher, reserving for all inserts inside the insertion clock. Snapshot pairs and sort by signed key inside the walk clock. Sorting and temporary storage are charged to the walk. Compare total map time, since this shifts ordering costs to traversal and gives up online range queries. Reservation can over-allocate with many duplicate keys. Fast deterministic hashing suits these trusted benchmark fixtures and would need reconsideration for adversarial input. Keep C1's crate hashes and release defaults.
* 08:31:46 UTC release build 1 ./make.sh
* 08:31:48 UTC release build passed
* 08:31:55 UTC correctness attempt 1 scripts/check.py C2/rust (copy with isolated temporary test path)
['C2/rust'] 104 cases 220205 events each. trace + nontrace PASS
* 08:31:56 UTC test build 1 cargo test --locked --offline
* 08:31:58 UTC CLI tests passed, including repeated 31-byte boundary matches, signed extrema, overwrites and deletion
