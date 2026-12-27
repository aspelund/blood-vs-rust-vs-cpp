# What survived a fairer comparison?

27 December 2026 · Single-host experiment · Apple M5, macOS 26.5 · [Plan](PLAN.md) · [Journal](JOURNAL.md) · [Sources](refs/README.md)

**Choose safe Rust for a new performance-sensitive, formally specified service today.** It won the initial suite, has mature libraries, generated strong native code and gave the shortest measured release edit-to-test cycle here. Specify observable behavior in Lean first. Use a separate proof or refinement effort where a violated invariant is unacceptable. Keep C++ at established native interfaces when integration costs justify it. Keep testing Blood on representative kernels. Its best result here is real enough to influence implementation design, with insufficient evidence to trust a new production stack to its pre-alpha ownership checker.

## 1. Did the published result travel?

**Three of eight local medians favored Blood.** The published seven did not transfer to this reconstruction. This does not refute the [author’s measurements](https://metacortex.engineer/post/blood-vs-goose-rattle/). The original was a particular tuned Blood port against idiomatic Rust on Ubuntu 24.04, kernel 6.8, i9-12900K, pinned CPU 10, performance governor, 31 then 11 shuffled rounds. The author distinguished timing from proof and corrected the Goose coverage on December 26. A different seed exposed a tree failure in Goose. No cause was established there.

The article, canonical tables, earlier discussion, GitHub links, author and related repository inventories yielded no usable copy of the specific port, harness, generator, default seeds, Rust lockfile or exact Rust command. [Search record](refs/README.md). The names WORD_SEED_MUL, AC_HAY_SEED, BT_SEED and RM_ITERS are insufficient. Goose was absent locally and the port was unavailable. The unrelated comparison repository owned by Blood is not the source of these results.

We ran the same macOS Blood build the author said passed on ARM64, 0.0.20 #9858feae, on our specialized B reconstruction, against crate-based A Rust. The author's Linux build was #46d1449e. Original source checkout ec95781 and compiler release commit differ. These are elapsed milliseconds in one 21-block comparison (matched). Published ratios use session 1. Both ratio columns below divide Blood's median by Rust's. The interval is instead for the median paired ratio.

| Work | Published ratio | Local Rust | Local Blood 20 | Local ratio | Paired 95% interval |
|---|---:|---:|---:|---:|---:|
| Build automaton | 1.09 | 0.328 | 0.269 | 0.82 | 0.80–0.87 |
| Scan ×10 | 0.82 | 26.39 | 36.21 | 1.37 | 1.36–1.38 |
| aHash | 0.74 | 3.36 | 3.87 | 1.15 | 1.05–1.17 |
| FxHash | 0.86 | 2.57 | 2.68 | 1.04 | 1.04–1.06 |
| Insert | 0.79 | 14.91 | 18.14 | 1.22 | 1.20–1.22 |
| Get | 0.89 | 12.77 | 12.15 | 0.95 | 0.94–0.96 |
| Remove | 0.98 | 6.75 | 6.96 | 1.03 | 1.01–1.03 |
| Walk | 0.21 | 0.402 | 0.177 | 0.44 | 0.43–0.48 |

The matched session also shows why the clock boundary matters. A Rust led the sum of timed stages 67.51 to 80.63 ms, but B20 led the whole process 97.60 to 104.12 ms including startup, parsing and destruction. The separate confirm session gave the same three median wins, with a paired lookup ratio of 0.927 [0.891, 0.946]. aHash and removal intervals then crossed parity. With identical B sources, the 25/20 paired scan ratio was 1.004. Version drift alone is a poor explanation for the scan reversal on this machine.

**What was reconstructed.** We generated 500 lowercase patterns of lengths 4–15 without mutual substring containment, placed 84,135 isolated occurrences into a 1 MiB buffer and padded with spaces. Ten passes give the published 841,350 hit count. We used one million random 8–31 byte keys, 200,000 distinct signed inserts, 200,000 lookups and 100,000 removals. We interpreted the published map sinks as 44,189 hits and 20,760 successful removals and scheduled that many. Matching counts by design is no independent validation. We cannot infer the original unique-key count, prefix sharing, lengths in sequence, value distribution, timing boundaries or actual match positions. Our hash and walk sums differ. We reduce all triples, return replacement and removal values and use an order-sensitive multiply-add walk, unlike a bare count or commutative sum. These choices constrain possible speedups.

**Padding sensitivity.** Independent review identified 156,251 trailing spaces (14.9% of the buffer), a predictable no-hit suffix. We redistributed all spaces evenly between the same words, preserving byte counts, order of words and total matches. In a separate [15-block scan-only probe](raw/padding.txt), Blood 20 versus A Rust changed from 1.36 to 1.39 by paired median. C2 Blood versus C2 Rust changed from 0.769 to 0.764. Absolute scan times changed, yet neither ranking reversed. This separate diagnostic ran under heavier one-minute load (27.03–27.55) and compares only two synthetic layouts.

## 2. Which implementation won?

The table uses the **joint selection session**, fresh processes in 21 complete shuffled blocks. The A baseline was also timed before B or C work in [initial](raw/initial.jsonl). Within each cell smaller is faster. Stages are milliseconds. Map and total are medians of sums within each process, so adding displayed medians need not agree.

| Phase | Language | Build | Scan | aHash | FxHash | Insert | Get | Remove | Walk | Map | Total |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| A | Blood | 1.381 | 43.45 | 4.68 | 3.09 | 14.73 | 7.40 | 4.32 | 0.260 | 26.92 | 80.51 |
| A | Rust | 0.329 | 27.39 | 4.38 | 2.59 | 15.35 | 13.31 | 6.90 | 0.414 | 36.89 | **73.17** |
| A | C++ | 2.903 | 56.61 | 5.85 | 3.96 | 26.19 | 16.20 | 8.28 | 2.101 | 55.74 | 124.11 |
| B | Blood | 0.278 | 36.45 | 4.10 | 2.76 | 18.54 | 12.30 | 7.04 | 0.187 | 38.51 | **82.33** |
| B | Rust | 0.180 | 56.35 | 4.13 | 2.66 | 16.26 | 8.14 | 4.41 | 0.182 | 28.96 | 92.68 |
| B | C++ | 0.225 | 57.94 | 4.29 | 3.00 | 17.95 | 11.91 | 6.56 | 0.181 | 36.63 | 103.87 |
| C1 | Blood | 0.328 | 16.65 | 4.05 | 2.76 | 16.77 | 7.98 | 4.61 | 0.172 | 29.50 | 56.51 |
| C1 | Rust | 0.291 | 19.18 | 3.60 | 2.60 | 16.31 | 6.79 | 4.00 | 0.176 | 26.97 | **53.50** |
| C1 | C++ | 0.214 | 25.82 | 4.96 | 3.47 | 15.78 | 7.58 | 4.30 | 0.181 | 28.14 | 62.64 |
| C2 | Blood | 0.368 | 10.61 | 2.71 | 1.34 | 1.93 | 1.99 | 1.10 | 2.611 | 7.64 | **23.33** |
| C2 | Rust | 0.274 | 14.00 | 3.18 | 2.57 | 1.05 | 1.55 | 0.92 | 2.560 | 6.05 | 25.99 |
| C2 | C++ | 0.209 | 14.65 | 2.86 | 1.41 | 1.66 | 1.84 | 1.08 | 2.364 | 6.89 | 26.78 |

**A.** Three independent contexts received [the interface](PROTOCOL.md). Rust was steered toward the author's crates, BTreeMap and fresh vectors, a source of asymmetry. Both other agents chose dense 256-way 64-bit DFA rows with terminal suffix links. C++ used std::string and std::map. Blood used nested byte vectors and std.BTreeMap. Rust's crate automaton made the first scan substantially faster. Its advantage disappeared on the four-letter input. The first map result deserves attention. Blood lookup took 57% of Rust's time by paired median. [Blood's standard B-tree](https://github.com/anomalyco/blood/blob/v0.0.21/std/btree/btree.blood#L309-L354) already uses compact arena indexes, up to 31 keys per node and a search specialized for small keys with conditional selection. Adopting our custom tree **regressed** Blood lookup and improved Rust lookup.

**B.** The [matched design](MATCHED.md) uses 32-bit class transitions and IDs, inherited outputs, 64-bit match fields, byte lengths plus contiguous key storage, equivalent specialized hashes and an arena of 64-slot pages. Internal slots store each child's maximum key and index. Pages split at 64 and borrow or merge below 32. Leaves have sibling links. Blood won total stage time, primarily on scan. Rust won map time and construction. Blood/Rust paired ratios were 0.65 [0.64, 0.66] on scan, 1.53 [1.46, 1.58] on get and 0.895 [0.873, 0.898] overall. aHash was indistinguishable and traversal was close. No one compiler dominates.

The controls match algorithm families and logical storage, with residual differences. Rust partition_point, C++ lower_bound and Blood's explicit halving loop have different control flow and probe counts. Vector growth, padding, page shifts, alias rules, bounds checks, output metadata, pattern strings, failure-table lifetime and the point of final match-buffer release differ. Rust drops its scan buffer inside the measurement, C++ and Blood can release it later. The table counts kernel work, while the process column in the explorer includes parsing, teardown and allocator effects. Binary-level equivalence was never assumed.

**C.** Each returning agent got two candidate revisions, not an equal token or time allowance. The supervisor suggested precomputed offsets and branch-avoiding search to all. C1 agents overlapped four independent state chains on one thread. Each segment replays at most the longest pattern length minus one preceding bytes per pass. It owns matches by final byte, so concatenation restores order. All materialize triples. C++ used 32-bit fields, Blood tagged accepting transitions, Rust paired row and output addresses. All tried B+ search changes. Lookup improved, while Rust construction and C++ hashing regressed relative to B. Blood's C1 scan still beat C2 on the large sparse input. No tuning decision was based on that observation.

All C2 agents chose online hash tables after a shared clarification allowing deferred ordering. Rust used HashMap with FxHasher and sort_unstable_by_key. Blood and C++ used specialized linear probing, backward-shift removal and signed radix ordering for large sets. All charged reservation to insert and sorting to walk. Rust won total map time. Blood's mask-based scanner deferred emission for blocks of 32 positions and used 32-byte padded key records. C++ marked accepting transitions by row offset parity. Rust grouped accepting rows. Both outlined hit handling. This is a strategy for many updates and one ordered snapshot. Frequent ranges or walks can reverse it. Values must be nonzero, memory grows with reserved capacity and deterministic tables are a poor default for hostile key distributions.

**Best observed by stage.** Rust B built fastest, Blood C2 led scan and both hashes, Rust C2 led point operations and Blood C1 had the lowest walk median by a small margin. Adding the cheap tree walk to hash-table insertion would count incompatible strategies. The locked whole-program choice was C2 in each language, selected by sum of stage medians. Source and per-workload selections are preserved in [the lock](raw/locked.json) at commit da7ec4c. These are the best among the attempted candidates. They do not bound what the languages can achieve.

## 3. What transfers?

Controlled probes change one factor within each implementation. Figures below use the median of within-block ratios with 95% intervals. Reference cases and complete contrasts are in [the CSV](results/contrasts.csv).

- **Reuse** saved about 1.4% on the crate scan (0.986 [0.978, 0.993]) and gave 0.995 [0.982, 1.005] in B Rust. The crate control uses extend in both arms. Reuse cannot explain an 18% advantage here.
- **Contiguous storage** helped Rust aHash. Flat/boxed was 0.879 [0.791, 0.933] using the crates and 0.816 [0.620, 0.894] using B. FxHash barely moved in B. C++ small-string storage is a further distinction in A. Avoid treating specialized hashing as a single known speedup. Crate calls can inline, and actual ports changed layout, code shape and branch behavior together.
- **Linked leaves** gave 0.949 [0.783, 1.079] against recursive descent in the same Rust B+ tree. Small gains are plausible. The larger A to B improvement bundles node size, representation and traversal. No isolated evidence here supports a 20% gain from links alone.
- **Inlining** gave the most revealing result. On the matched scanner the no-hit path in Rust stored the new state at stack offset 0x40 and loaded it on the next iteration. C++ used a paired store and load at 0x10. Blood carried state in register x24 despite additional arithmetic and bounds guards. A source transformation tested a nonempty output list and moved hit materialization into a helper. Rust and C++ forced it out of line. Blood used an ordinary helper. Generated Rust now carries state in x28 and C++ in x25. This removes a serial memory dependency. Other changes in scheduling, layout and branching prevent unique causal attribution.

| Matched scan probe | Original ms | Helper ms | Paired ratio [95%] | Sparse ms, before → after |
|---|---:|---:|---:|---:|
| Rust | 56.26 | 35.73 | 0.631 [0.621, 0.636] | 46.31 → 22.91 |
| C++ | 57.87 | 37.81 | 0.647 [0.641, 0.667] | 47.22 → 26.32 |
| Blood | 37.15 | 37.19 | 1.001 [0.980, 1.024] | 24.24 → 24.33 |

See [source transformation](scripts/outline.py) and [ARM64 listings](results/asm/). The diagnostic was run for all three outside the candidate contest and results were shared before C2. Inlining pressure, DFA offsets and locality-aware trees are [established techniques](refs/README.md). The local finding is how much a single shared intervention changed this particular language ranking.

**Same keys, three orders.** In 15 new blocks we shuffled the order of whole process launches across all three permutations and nine binaries. Each received the exact same multiset of one million keys. Lengths cycled through 8–31, were grouped by length or randomly permuted. Only order changed. The summed outputs stayed identical. In Rust A, FxHash went from 0.831 ms grouped to 2.618 ms shuffled, a paired 3.09× [3.06, 3.22]. aHash went from 1.61 to 3.43 ms, 2.10× [2.03, 2.27]. Blood C2 FxHash moved from 1.19 to 1.22 ms. Even with the contiguous B layout, Blood FxHash changed from 0.94 to 2.79 ms. This is consistent with predictability of length-dependent branches, layout and prefetch effects. Branch misses were unavailable. The input sequence alone can move a result more than changing languages. We cannot attribute the original article to this effect without its generator.

## 4. Generalization and resource costs

All C2 rows below use the locked program. We generated both holdouts after selection. The generator for the path-like test was visible to the supervisor and at least the Blood and C++ implementers. The second seed, 1774693190, was drawn only after the lock. Neither holdout is evidence of behavior on customer data. Small and large are scale tests. The primary confirmation session used the same binary and data as selection.

| Input | Blood ms | Rust ms | C++ ms | Paired Blood/Rust [95%] |
|---|---:|---:|---:|---:|
| Article-shaped | 23.33 | 25.99 | 26.78 | 0.858 [0.829, 0.891] |
| Confirmation | 23.53 | 26.37 | 26.97 | 0.861 [0.825, 0.912] |
| Paths, hot subset, repeated keys | 18.12 | 19.37 | 21.15 | 0.968 [0.919, 1.006] |
| Four letters, clustered integers | 27.59 | 31.07 | 33.31 | 0.818 [0.801, 0.951] |
| Small, sparse | 0.109 | 0.099 | 0.095 | 1.109 [1.073, 1.133] |
| Large, sparse | 53.83 | 43.60 | 51.19 | 1.212 [1.159, 1.287] |

C++ had the smallest small-set median, only about 4% below Rust by paired estimate. The path result does not resolve a Blood/Rust winner. On the four-letter input A Rust scanned in 119.70 ms versus 54.96 ms for A Blood, the reverse of the primary ordering. The large input had 11,600 hits across ten scans, against 2,295,880 on the four-letter input. The table changes size, density and distribution together. The key-order experiment above isolates one of those factors.

The [fixture generator](scripts/data.py) uses a deterministic Python PRNG. Small uses 32 patterns, 8 KiB, 4,096 hash keys and 1,024 inserts. Large uses 1,500 patterns, 4 MiB, two million keys and 500,000 inserts. Both use a uniform lowercase alphabet and successful queries. The sparse control uses the primary dimensions with independently drawn lowercase strings. Paths have common directory prefixes, space-separated dictionary words, decimal IDs and a repeated 256-key subset. The second holdout uses randomly sampled four-letter text, 8–31 byte cyclic lengths, repeated integers and misses. These working sets straddle the machine's 64/128 KiB L1 data and 6/16 MiB L2 sizes. We made no direct cache residency measurements.

**What an operator pays.** Per-process medians on the primary input. Binary size is on disk, unstripped as emitted. CPU counters include the complete CLI, file parsing and cleanup. IPC is the median of per-process ratios. Allocator requests are a separate single diagnostic run.

| Program | Wall ms | Peak RSS MiB | KiB binary | M cycles | M instructions | IPC | Requests | Requested MB |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| A Blood | 121.79 | 117.7 | 230 | 501 | 1104 | 2.22 | 9,825 | 169 |
| A Rust | 110.94 | 92.0 | 660 | 450 | 1337 | 2.97 | 1,027,680 | 182 |
| A C++ | 171.61 | 77.5 | 58 | 716 | 1301 | 1.81 | 576,366 | 149 |
| B Blood | 98.82 | 61.0 | 213 | 408 | 715 | 1.75 | 292 | 127 |
| B Rust | 114.50 | 61.3 | 458 | 469 | 746 | 1.59 | 1,371 | 121 |
| B C++ | 141.90 | 56.3 | 59 | 584 | 1178 | 2.02 | 811 | 84 |
| C2 Blood | 43.12 | 82.7 | 214 | 165 | 535 | 3.26 | 303 | 87 |
| C2 Rust | 46.30 | 63.5 | 460 | 184 | 496 | 2.69 | 1,921 | 108 |
| C2 C++ | 64.14 | 51.4 | 59 | 249 | 911 | 3.65 | 793 | 76 |

The C2 Blood implementation bought speed at a memory cost. Fixed records use 32 MB for one million keys before container overhead. A million logical byte vectors did not require a million intercepted allocator calls in Blood. [The counter](tests/alloc.c) interposes malloc, calloc and realloc on our binaries only. It counts requested bytes including repeated reallocations, misses internal arena operations and other APIs, and includes startup. Do not equate requests to language-level allocations or live bytes. Wall time includes the time wrapper, clock gaps, setup, file read and process exit. Empty fixture medians ranged from 2.73 to 2.88 ms, larger than every small-input stage sum. Hardware cache and branch counters were unavailable from our attempted Instruments run. No IPC comparison isolates the kernel alone.

## 5. What can we claim about correctness?

1. **Proven about models.** [Lean model](spec/Model.lean) proves lookup after insertion, absence after erase, preservation of other keys on erase, emptiness of a reversed range, bounds for a declared match and the result bound of reduction modulo 2⁶⁴. Overlap order has a concrete computed example. The model uses exhaustive positional matching, an association list and sorting, and natural-number arithmetic with explicit reductions for single-write hashes. It assumes valid byte inputs.
2. **Checked against executable specifications.** [Lean replay](spec/Records.lean) produced 14,978 records on 117 small fixtures. Eighteen executables agreed on the requested traces, including six tested in range mode. This includes every key length from 0 to 31, arbitrary byte examples, duplicated, overlapping and absent patterns, negative and extreme keys, replacement, repeated deletes, wraparound and empty or reversed ranges. Python checks reductions independently. Empty pattern lists are valid, zero-length individual patterns are outside the contract.
3. **Test evidence.** The 104-case differential gate checks trace and nontrace results with 220,205 intermediate records per implementation. It exhausts all binary haystacks of lengths 0–5 against the short binary dictionary. Larger randomized and sorted operations stress page splits, merge and collapse. A separate 150,000-key check tested partial and complete shuffled deletion, all 256 byte classes and long overlaps. A Rust's crate hashes provide the large oracle. C++ A through C2 passed AddressSanitizer and UndefinedBehaviorSanitizer on the shared gate. Blood B passed its ASan build. No sanitizer evidence for Rust is claimed.
4. **Stronger than a sink.** For primary and both held-out inputs, [full trace comparison](scripts/fulltrace.py) compared bytes directly between 14 builds. Per build the three cases had 2,763,375, 2,645,153 and 2,828,446 events respectively. Traces include the first scan's triples and every hash, map response and ordered entry. Remaining repetitions are checked through reductions. [Trace digests](raw/full-traces.txt) preserve the comparisons compactly. Nine separately compiled source mutations changed a start position, a rotate distance or deletion into lookup in each language. All nine diverged from Lean's tiny trace and the stronger sinks. All three positional defects preserved hit counts. A supplementary [duplicate-order mutation](scripts/ties.py) reversed precedence in each language. Every one of the nine summary fields was unchanged in all three binaries. Lean caught the first differing pattern ID at position 1. Mutation success is specific to those faults.
5. **Trusted and open.** No proof connects the implementations, allocators, compiled instructions or timed path to Lean. The rules for each fixture, loaders, compiler optimizations, standard libraries, reference crates, ABI callers, distinct trace path and timing functions remain assumptions. No proof covers B+ invariants, the four-way scanner, hash tables, cleanup after failure, adversarial performance or arbitrary files. All primary lanes use trusted, well-formed fixtures, 64-bit little-endian hardware, nonzero values and representable counts. Very large automata have additional limits, including a 2³¹-entry cap for Blood's tagged C scanner and 32-bit offsets in Rust C. Practical acceptance is limited to tested shapes, with no cross-language guarantee on malformed input or resource exhaustion.

The Rust workloads contain no application unsafe blocks. Dependencies can use unsafe internals. Blood workloads have no FFI or std.Unsafe operations. They retain checked arithmetic except explicit protocol wrapping. C++ uses ordinary native code with unchecked indexing and a compiler extension for wide multiplication. A successful sanitizer run does not establish memory safety. No lane disabled runtime contracts to win. No explicit user requires/ensures clauses were added to the hot loops. Their cost cannot explain results here.

## 6. AI engineering and the maintenance ticket

All agents used the same inherited model setting. The service did not expose per-agent token counts, model training mix, exact model build, sampling control, actual thinking time or a calibrated measure of familiarity. Times are agent-recorded elapsed seconds on the shared machine, with approximate clock origins around task reading (C++ repeat explicitly started after ticket reading). Independent A agents had different explicit ecosystem guidance, concurrent development and local warm caches. Original drafts are [frozen at f436fd1](JOURNAL.md). The first successful versions passed the subsequent common gate. The time of first actual correctness is unknowable. The gate was not available at each first compile.

| Observation | Blood | Rust | C++ |
|---|---:|---:|---:|
| First release compile, s | 131 | 84 | 102 |
| First smoke pass, s | 136 | 90 | 105 |
| Release attempts to first build | 1 | 1 | 1 |
| A source lines | 354 | 277 | 390 |
| B source lines | 698 | 718 | 660 |
| C1 source lines | 761 | 724 | 671 |
| C2 source lines | 712 | 491 | 598 |
| Time to C1 build within revision, s | 105 | 92 | 99 |
| Time to C2 build within revision, s | 140 | 68 | 102 |
| Maintenance first shared pass, s | 50 | 36 | 25 |
| Fresh repeat first shared pass, s | 44 | 50 | 25 |
| First change files, added / deleted lines | 2, 61 / 8 | 2, 68 / 9 | 1, 54 / 5 |

Physical line counts cover the CLI and source directory, include inline tests, comments and blanks, exclude separate Rust integration tests, manifests, notes and dependencies. Blood includes a test file under src. C++ uses standard headers. A Rust has three pinned direct crates, C2 two and B only test dependencies. C++ and Blood use no third-party package at build time for the suites. They absorb maintenance of the specialized hash source. The agents consulted installed crate source in all A lanes. Blood also used the bundled language guide, signature indexes, examples and CLI help. The [logs](src/A/blood/LOG.md) give more evidence of documentation dependence than error counts. Lookup counts were not instrumented comparably.

A had zero failed builds. The B Blood agent encountered file-local method visibility and rejected multi-site inline callbacks, then split the loops. B Rust and C++ reported first-build passes. B Rust also wrote the separate crate-control project, so B elapsed times are not comparable. C1 and C2 all built on first release attempts. Blood C2 rebuilt for a Copy lint suggestion. The first maintenance Blood agent passed the shared executable gate but its additional unit test initially failed to compile because a summary struct lacked equality. Field-wise assertions corrected that and a later Copy advisory was addressed. The second Blood agent also acted on a Copy advisory. No controlled comparison of diagnostic quality or model training effects follows.

**Maintenance.** Two fresh contexts per language independently extended A under the same [ticket](MAINTAIN.md). Each added inclusive range traversal on the final map, including reversed and extreme bounds, and retained prior modes. All six passed 104 original cases and 56 new range checks on first executable submission. Old checks protect existing behavior but do not require a range command. The new specification is necessary. For the first changes, median elapsed query times on 45,149 returned entries were 0.196 ms Blood, 0.107 Rust and 0.525 C++. Queries ran after a full traversal and benefited from warmed data. Ratios of changed to original stage time were 1.024 [0.950, 1.048], 1.032 [0.913, 1.178] and 1.065 [0.990, 1.173]. The experiment did not establish a regression requiring restoration. The intervals allow meaningful regressions. C++ was fastest to the shared gate twice. The Rust and Blood order reversed. No evidence ranks their long-term maintenance burden. These agents extended simple library maps. Extending C2 would require reconsidering its deferred sort.

**Build economics.** Five shuffled serial release trials per step, new local projects, installed SDKs, cached Cargo registry and OS caches. No source download in the timed interval. Each edit changes a real checksum multiplier. Change-to-tested runs the tiny trace and checks its changed reduction, excluding source writing, model generation and full differential testing. Range replay applies the first maintenance patch after restoring A and checks the tiny trace and one new range. Peak RSS is the OS maximum for a build invocation, not the simultaneous tree sum.

| Median | Blood | Rust | C++ |
|---|---:|---:|---:|
| Clean build ms | 393 | 2,380 | 727 |
| Peak build MiB | 215 | 389 | 172 |
| Arithmetic edit build ms | 490 | 351 | 693 |
| Edit through check ms | 495 | 356 | 696 |
| Restore earlier source build ms | 188 | 313 | 699 |
| Range change through checks ms | 504 | 404 | 737 |

Blood's new edit took longer than a clean project build, while restoring identical content was cheaper. This is compatible with cache reuse and differing work, with no causal breakdown. C++ recompiles the translation unit and Rust pays for dependencies on clean builds. The prior native experiments timed small development builds and different tests. Do not extrapolate their C++ advantage to this release build. Agent elapsed time dwarfed ordinary rebuild latency. Time to production quality and token economics remain unmeasured. No autonomous release decision should follow from smoke-test velocity.

## 7. Measurement, tools and limitations

**Toolchains.** [Host record](env/host.txt) and [artifact hashes](env/artifacts.tsv) accompany the study. Apple M5, 32 GiB, four performance and six efficiency cores, macOS 26.5 build 25F71, Darwin 25.5 arm64. Python 3.14.7, Lean 4.37.1 commit 6be762c4573d467cf3159beda61a8e74cc269a36. Rust 1.94.1 e408947bf with LLVM 21.1.8 and Cargo 1.94.1, edition 2024, locked release defaults. Apple Clang 21.0.0 clang-2100.1.1.101, C++20 -O3 -Wall -Wextra. Commands are executable in each make.sh. No PGO, hand assembly or target-specific SIMD intrinsics were introduced.

Blood here means [anomalyco/blood](https://github.com/anomalyco/blood). Release archive commits were 0.0.20 aca318dd3399d2e5fd63f1c4ac201eb34419c615, 0.0.21 37743b769c9addf5c6ed0357caede6d6e8979992 and 0.0.25 427981f4d5a53da52eaa1f70b75170bd23c2de46, the latest observed release. We used 21 as the main compiler and 20/25 as explicit version controls. A and B use --release, C1 and C2 also specify --opt 3. See [SDK versions](env/blood.txt) and [release notes](env/latest.json). Blood's self-hosted compiler has ownership, control flow and intermediate-representation checks, native development backends, LLVM release code generation and WebAssembly support. The installed CLI offers optimization levels, LTO, PGO, sanitizer and IR options. Availability of a switch says little about its benefit here. We have no exact independent LLVM build ID for Blood.

Value semantics and lexically checked ownership govern moves and borrowed views. Typed service requirements make access to clocks and other effects explicit. The language avoids a tracing GC and implicit shared-object reference counting. Containers, arenas, drop work, trap handling and FFI wrappers still cost time. Compiler, runtime, native bindings and libraries are trusted. The [project policy](https://github.com/anomalyco/blood/security) documents remaining ownership gaps and runtime contracts. A service declaration can aid testing, and finite-model and property tools can find counterexamples. None establishes a general program theorem. Pin the toolchain. A future release can change both acceptance and generated code.

**Sampling.** [Harness](scripts/bench.py) opens runtime fixtures in distinct processes, serializes benchmark sessions, shuffles complete blocks using recorded deterministic seeds and checks every nine-field output against peers. [Analysis](scripts/analyze.py) verifies the same outputs across sessions for each dataset. A monotonic elapsed timer wraps each stage. The first construction and scan are included. Ten scans reuse the same data within a process. A separate 1/3/10-pass sweep checked scaling. B Rust took 6.44/17.37/60.02 ms and C2 Blood 1.45/3.62/12.02 ms. This, varying files and inspecting assembly help rule out wholesale elimination. Final sums alone would not ensure materialization. There is no forced hardware-cache flush or cold boot. CPU affinity and DVFS were uncontrolled. The OS can migrate jobs across unlike cores. We left unrelated work running. Across the 2,853 suite CLI observations one-minute load ranged from 4.45 to 18.03, including 15.34–15.89 at selection. Thermal status reported no recorded warning. Neither temperature nor actual frequency was sampled. Results on this busy laptop should be repeated on a dedicated host before procurement or a close ranking.

Median clock-loop costs including bookkeeping were roughly 9 ns Blood, 23 ns Rust and 14 ns C++. No subtraction. Short and empty stages can quantize to zero. CPU counts, process RSS and binary size are per executable invocation, using macOS time -l and stat. Baselines are distinct from instrumented runs. Performance sessions never ran simultaneously. Early C2 timing overlapped final agent validation and a lint-related rebuild at its start. Treat those readings as exploratory. Selection used a later frozen-binary run.

**Inference.** The unit is a fresh process in a randomized block, not a byte, operation or inner loop. Intervals are percentile bootstrap estimates for the median or median of paired ratios. For odd n we compute the exact resampling quantiles by binomial order statistics instead of simulating draws. This removes Monte Carlo noise only. The method assumes exchangeability of blocks within a session. No adjustment for multiple comparisons, correlated system load, model choice, hardware, sample selection or input sampling. Treat differences under 5%, intervals spanning one, and high dispersion as weak. Raw data and ranges include all observations. Selection and confirmation use 21 blocks, validation 11 per dataset, ordered-key permutation 15 and exploratory probes 7–11. The five-build intervals are descriptive. No narrow interval implies general portability. A ratio of medians and a median of paired ratios need not match.

**Hypotheses and budget audit.** H1 failed locally with three wins. H2 split. Contiguous storage cleared the 5% prediction on Rust aHash. Reuse and linked traversal fell short on the point estimates, with the traversal interval including both a 20% gain and parity. H3 failed on build, scan, lookup and removal. H5 failed because all three first builds tied at zero corrections. H6 held, including the stronger duplicate-order witness. Each language had the same two C candidate slots. B diagnostics were separate from eligibility. Effort per revision varied. The chronology, requested clarifications and caveats are in [the journal](JOURNAL.md), [plan](PLAN.md) and implementation notes.

## 8. What would change the decision?

For a production team, measure the real request mix, resident memory ceiling, change frequency and latency objective. Do not select based on the sum of these eight artificial tasks alone. Start with crate Rust, full position traces and a scalar reference. Move to a custom scanner when its gains survive held-out texts. Compare maintaining a tree with paying for a sorted snapshot at the actual walk frequency. Retain the simpler library path whenever speed differences are small. Test representative service boundaries, not only isolated functions.

Blood would merit another production review after documented closure of ownership gaps, stable compatibility, stronger tooling and independent cross-host replication on the intended tasks. A demonstrable reduction in time to correct changes across many fresh agents, or a credible proof path from specifications to the code shipped, would carry more weight than another microbenchmark win. C++ would move up where a mature native codebase and qualified libraries remove translation, ABI or assurance cost. For any language, the most useful AI workflow here was to ask for a falsifiable mechanism, inspect generated code and recheck a transferred change against full traces. The study did not compare autonomous development to humans or establish that a particular model will choose well unaided.

[Reading and prior work](refs/README.md) · [Data dictionary and replay](README.md) · [Independent review](docs/REVIEW.md)
