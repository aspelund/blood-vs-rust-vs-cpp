# C2 Blood journal

2026-12-27 UTC

08:30:32 Start, read C.md, raw/C1.txt, build/mechanism.log and scripts/outline.py, C1 Blood source.
08:31:15 Read std.sig search for map, Vec initialization, slice copy, leading zeros
08:32:45 01 ../../../build/lang/blood test 
08:32:46 01 status 0
08:32:51 02 ./make.sh 
08:32:52 02 status 0
08:32:52 03 cd ../../.. && python3 scripts/check.py C2/blood 
08:32:53 03 status 0
08:32:53 04 ../../../build/lang/blood check 
08:32:53 04 status 0
08:32:53 05 ../../../build/lang/blood lint 
08:32:53 05 status 0
08:32:53 06 ../../../build/lang/blood test --release 
08:32:54 06 status 0
08:33:00 07 ./make.sh Mark Key as Copy per lint, clarify discarded padding computations.
08:33:01 07 status 0
08:33:01 08 cd ../../.. && python3 scripts/check.py C2/blood 
08:33:02 08 status 0
08:33:02 09 ../../../build/lang/blood check 
08:33:02 09 status 0
08:33:02 10 ../../../build/lang/blood lint 
08:33:02 10 status 0
08:33:02 11 ../../../build/lang/blood test --release 
08:33:03 11 status 0
08:33:03 12 python3 ../../C1/blood/log/boundaries.py 
08:33:03 12 status 0

## Candidate rationale

- The C1 interleaved scanner was faster than B on both measured inputs, with a large paper versus sparse gap. The B outlining diagnostic helped Rust and C++ but left Blood essentially unchanged. To test a different scheduling strategy, retain C1's four streams and put acceptance bits for up to 32 consecutive positions of each stream into a mask. Store corresponding states in four small fixed arrays, then enumerate set bits from the earliest position to emit complete triples. This separates transition work from match allocation at a cost of extra scratch writes, bit operations and a second pass over accepted positions. The checked limit of 2^31 transition entries and per-pass prefix replay are unchanged.
- The C1 hash results left room for improvement over offsets. Parse the protocol's 0–31 byte keys as 32-byte records containing 31 payload bytes including zero padding and the original length. Use fixed-offset loads for candidate blocks and conditional selection for the 16-byte boundary. Only discarded intermediate values can depend on padding. The layout costs more memory for short keys and executes some unnecessary arithmetic. No hash computation during parse.
- In C1 the largest primary stage was insertion. For C2, change the data structure to an online linear-probing hash table with a maximum load of 1/2, growth, replacement, and circular backward-shift deletion. Reserve against the incoming count inside the insertion clock. This is safe for the trusted nonzero-value input domain, but may overallocate when keys repeat, and deterministic probing can degrade to linear time under adversarial collisions.
- Produce signed order on demand by stable byte-wise radix sorting a copy of the remaining entries. The sign bit is flipped for digit extraction only. Collection, scratch allocation, eight sorting passes and reduction all take place under the walk clock. The table is still usable after each walk and no requests are sorted. This exchanges the ordered tree's cheap walks for cheaper potential updates and point searches. Compare insertion + lookup + removal + walk as one extra endpoint to include all deferred ordering cost. Repeated walks incur repeated sorting and linear scratch memory. This candidate implements the ordered map workload, not a B-tree algorithm.
- This is one C2 candidate based on C1 Blood, release --opt 3, compiler 0.0.21. No extra measurements, generator or held-out data access during C2. Earlier generator exposure in B was disclosed. First build passed. Applied a lint suggestion to declare the immutable key payload copyable before the final build. Both builds passed the shared differential harness (104 cases, 220205 events, trace and normal). Final checks passed nine release tests, check, lint and the 130-case independent C1 boundary script.
