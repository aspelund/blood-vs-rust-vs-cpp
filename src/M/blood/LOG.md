# A Blood agent journal

2026-12-27 UTC

08:19:46 Start, read PROTOCOL.md
08:19:52 Read PLAN.md, inventoried toolchain and crate paths
08:19:57 Read share/skill/SKILL.md
08:20:02 Read share/skill/std.sig, pkg.sig and language.md indexes, blood guide
08:20:09 Read std.sig bytes, wide; language visibility and conversions; ahash 0.8.12 fallback_hash, operations, random_state; rustc-hash 2.1.3 lib
08:20:15 Read std.sig Vec and wrapping, language closures, examples for loop syntax; crate licenses
08:20:24 Read language ownership, rustc-hash header, clock docs and build help
08:21:51 01 ../../../build/lang/blood test 
08:21:53 01 status 0
08:21:56 Switched to explicit release per supervisor before first executable build.
08:21:56 02 ./make.sh 
08:21:57 02 status 0
08:21:57 First compiling executable, saved as log/first-compiling.txt.
08:22:02 ./bench empty trace
08:22:02 empty status 0
08:22:02 ./bench tiny trace
08:22:02 tiny status 0
08:22:02 First smoke passing on tiny and empty with trace (status zero, expected signed ordering and overlaps, independent hash differential deferred to harness). Clock lines filtered throughout smoke tests.
08:22:07 03 ../../../build/lang/blood check 
08:22:07 03 status 0
08:22:07 04 ../../../build/lang/blood lint 
08:22:07 04 status 0
08:22:07 05 ../../../build/lang/blood test --release 
08:22:08 05 status 0
08:22:23 Read blood show docs std.sys.Clock.now
08:22:24 tiny/empty without trace, output shape, signed key ordering and totals recomputation status 0

## Scope and caveats

- The compiler, SDK and documentation came from the provided 0.0.21 distribution. Read the protocol, pre-analysis plan and the installed reference crates only for workload semantics. No access to the other submitted language drafts, no tuning, no inspection of elapsed benchmark values.
- No compile errors or source corrections. The first release source differs from the original draft solely by making the default release mode explicit in make.sh. The numbered log files preserve compiler outputs. The two concatenated source snapshots mark file boundaries with `===`.
- The matcher uses a custom breadth-first Aho–Corasick DFA. The packaged regex API takes string needles and its span interface does not provide the protocol's ordered overlapping pattern IDs. Each state stores a row of 256 u64 indices (2048 bytes before metadata), trading memory for straightforward transitions. A fresh Vec of hits is materialized and reduced on each pass. Pattern and key lists are nested Vecs.
- Hash functions transcribe the specified single-write 64-bit little-endian crate paths. The 17–31 byte cases contain exactly one prefix block in addition to the tail. Longer keys are outside the protocol. Source notices are attached. Independent crate differential tests belong to the shared harness.
- Ordered operations use std.BTreeMap with signed i64 keys. Each timer uses std.sys.Clock.now(). Trace mode constructs output strings in each phase but writes only after the final clock. Use normal mode for timing. No FFI, unsafe operations or disabled arithmetic checks. Explicit wrapping covers the indicated reductions and hash operations. Trusted valid fixture input only.
