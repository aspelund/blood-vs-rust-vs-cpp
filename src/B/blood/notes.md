# B Blood journal

2026-12-27 UTC

08:23:43 Start, read MATCHED.md, check.py and A Blood
08:23:58 Read language inline and recursion, std.sig array copy, Env.var, scripts/data.py
08:25:43 01 ../../../build/lang/blood test 
08:25:45 01 status 2
08:25:51 02 ../../../build/lang/blood test Use private free functions for file-crossing tree entry points since private companion methods are file-local.
08:25:52 02 status 0
08:25:56 03 ./make.sh 
08:25:56 03 status 1
08:26:08 04 ./make.sh Separate boxed and flat loops for one inline callback site each.
08:26:09 04 status 0
08:26:11 05 cd ../../.. && python3 scripts/check.py B/blood 
08:26:12 05 status 0
08:26:16 06 cd ../../.. && FRESH=1 BOXED=1 DESCEND=1 python3 scripts/check.py B/blood 
08:26:17 06 status 0
08:26:17 07 ../../../build/lang/blood test --release 
08:26:18 07 status 0
08:26:18 08 ../../../build/lang/blood check 
08:26:18 08 status 0
08:26:18 09 ../../../build/lang/blood lint 
08:26:18 09 status 0
08:26:26 10 cd ../../.. && FRESH=1 python3 scripts/check.py B/blood 
08:26:27 10 status 0
08:26:27 11 cd ../../.. && BOXED=1 python3 scripts/check.py B/blood 
08:26:28 11 status 0
08:26:28 12 cd ../../.. && DESCEND=1 python3 scripts/check.py B/blood 
08:26:29 12 status 0
08:26:29 13 cd ../../.. && FRESH=1 BOXED=1 python3 scripts/check.py B/blood 
08:26:31 13 status 0
08:26:31 14 cd ../../.. && FRESH=1 DESCEND=1 python3 scripts/check.py B/blood 
08:26:32 14 status 0
08:26:32 15 cd ../../.. && BOXED=1 DESCEND=1 python3 scripts/check.py B/blood 
08:26:33 15 status 0

## Results and deviations

Blood 0.0.21, release defaults. The initial test run refused three cases because private companion methods are file-local. After exposing the private package functions, all six tests passed. The first release build rejected an inline callback with two call sites. Separate boxed and flat loops each now have one inline site, avoiding runtime dispatch. The second release build succeeded. Full command output is in the numbered files under `log/`.

All eight combinations of the three environment flags passed the shared differential harness. Each checked 104 cases and 220205 events, including trace and normal reductions. The harness uses the A Rust executable as a hash reference after the Lean case. No performance experiments were run. I saw the generator's held-out distribution while reading the fixture format in scripts/data.py. I did not generate or run any held-out fixtures or specialize this design to their distribution.

No intended algorithmic deviations from MATCHED.md. The DFA checks that each new state index fits u32. The fixture's u32 pattern count bounds the pattern IDs. Offsets and row arithmetic widen to u64. The failure vector and queue are construction scratch storage. In FRESH mode each completed pass discards the previous hit vector inside the loop. BOXED uses a separate Vec per key as in A, with empty vectors requiring no payload allocation. Both layouts call the A hash functions. The B+ tree uses a dummy page zero and an initial root leaf, maintains links at every level, and leaves merged-away and superseded pages in the arena. Page shifts use checked std.slice.copy_within. Both walk modes share the leaf visitor. Only trace mode formats records in the measured sections. All output writes occur afterward.
