# Blood vs Rust vs C++ in AI-assisted software engineering

[Research prompt (public edition)](RESEARCH_PROMPT.md) · [Executive summary](SUMMARY.md) · [Technical report](REPORT.md) · [Independent review](docs/REVIEW.md)

Which language wins when AI agents implement the same eight workloads, match algorithms, then optimize independently? We measured Aho–Corasick construction and scanning, aHash, FxHash and four ordered map operations on one Apple M5.

**The winner changed with the implementation and the input.** Rust led on the initial suite. Blood led when the implementations shared a B+ tree, scanner and hash design, and again after two optimization rounds. Rust led on the large sparse input. C++ had the lowest optimized peak resident memory.

| Median sum of timed stages | Blood | Rust | C++ |
|---|---:|---:|---:|
| Initial, article-shaped | 80.51 ms | **73.17 ms** | 124.11 ms |
| Matched B+ tree, scanner and hashes | **82.33 ms** | 92.68 ms | 103.87 ms |
| After two optimization revisions | **23.33 ms** | 25.99 ms | 26.78 ms |
| Optimized, large sparse input | 53.83 ms | **43.60 ms** | 51.19 ms |

The [published comparison](https://metacortex.engineer/post/blood-vs-goose-rattle/) reported seven Blood wins against Rust. We saw three in our reconstruction. We could not locate the original port or input generator, so this run cannot establish what happened on the original Linux system. The Lean proofs apply to the models. The native programs were tested against executable specifications.

**Explore the data** · [Download the public study](https://codeload.github.com/aspelund/blood-vs-rust-vs-cpp/zip/refs/heads/main), extract it and open `index.html` in a browser. The interactive charts work offline. Keep the directory together to follow links to source files and evidence.

## Reproduce

From this directory, the first two commands use Python's standard library. The third rebuilds the HTML using Pandoc.

```sh
python3 scripts/analyze.py
PYTHONPATH=scripts python3 tests/test_analysis.py
python3 scripts/html.py
python3 scripts/query.py selection paper
python3 scripts/query.py matched paper B20 A/rust
```

For native execution use an Apple Silicon Mac with macOS 15+ and Xcode command line tools. The measured environment was macOS 26.5, Clang 21, Rust/Cargo 1.94.1, Python 3.14.7 and Lean 4.37.1 via elan. Install the pinned Rust and Lean toolchains first. Use the same release profile, unlocked system scheduler and no extra compiler flags. Leave FRESH, BOXED, DESCEND, FLAT, BLOOD and CXX unset. See [host](env/host.txt) and [setup](scripts/setup.sh). The replay fetches three public Blood SDKs and verifies SHA-256. Cargo uses checked-in lockfiles. Network access or an existing registry cache is required for external packages. No private sibling repository, external API key or browser session is required. Set aside several GiB for disposable trees, binary fixtures and builds.

```sh
bash scripts/replay.sh check
bash scripts/replay.sh full
```

Each command creates a new build-replay directory and prints its path. Run either command independently. Check builds all workload versions, regenerates Lean traces and tests traces, ranges and outlining. Full additionally runs all serial benchmark sessions, sanitizer, mutation, allocation and sensitivity probes and writes new CSVs in that directory. The locked run's HTML and narrative remain a dated report and are not retargeted to a new run. Replaying full does not recreate agent conversations, previous publications, ambient load, the one-off Instruments failure or manual source searches. Supplemental agent experiments are described in their logs. Use the replay driver for the independent common gates. Avoid launching a second benchmark concurrently. Raw timing files are exclusive-create to protect existing measurements. An optional UI test in tests/report.py needs Python Playwright, Firefox and a local build directory for its preview.

## How to read the archive

The public edition covers the eight comparison workloads. Two separate project studies and the related passages in the prompt, plan, journal and review have been omitted. The public Git history reconstructs the milestones from 27 December 2026 with updated commit references and normalized checkout paths in logs. The eight workloads, their implementation sources and measurements are unchanged.

- [PLAN.md](PLAN.md) is the public edition of the preregistration at 0e605a8. [JOURNAL.md](JOURNAL.md) records changes. [PROTOCOL.md](PROTOCOL.md), [MATCHED.md](MATCHED.md), [C.md](C.md) and [MAINTAIN.md](MAINTAIN.md) specify the roles. [References](refs/README.md) include source lookup results. Default seeds, distribution and byte encoding live in scripts/data.py and scripts/extra.py.
- src/A holds frozen first programs, src/B the matched versions, src/control the Rust crate controls, src/C1 and src/C2 both optimization steps. src/M and src/M2 are independent range extensions of A. Each contains build scripts and logs. Look for maintenance.md inside the M copies. Earlier copied notes describe A.
- spec holds executable Lean models and proofs. scripts/check.py, leancheck.py, fulltrace.py, rangecheck.py, mutate.py, ties.py and diagnose.py are correctness gates. Raw evidence includes reference outputs, compressed replay records, large trace digests and failing and corrected experiment logs.
- env contains release metadata, SDK versions, host information, binary and assembly digests. Source lockfiles and compile flags accompany each program. The [assembly archive](results/asm/) contains compressed otool output and selected exported-function text. Search B-rust for 100006990, B-cpp for 100003184 and B-blood for 1000041c0. After extraction, inspect outlinerust at 100002f08 and outlinecpp at 10000063c. Addresses are specific to the recorded builds.
- raw/*.jsonl are one JSON object per process or diagnostic. In timing files ns contains eight durations and out nine unsigned results per PROTOCOL.md. wall is elapsed ns through the time wrapper, rss and size bytes, load the 1/5/15 minute averages. Block numbers start at zero. Build latencies are ms and build RSS is bytes. padding.ndjson is the separate post-review probe. Agent timestamps are UTC. No model token counts are inferred.
- [Measurements](results/measurements.csv) include medians, lower and upper percentile endpoints, absolute median deviations and extrema. [Contrasts](results/contrasts.csv) include directed paired ratios and ratios of medians. Leave ratios undefined for zero denominators. [Conditions](results/conditions.json), [sinks](results/sinks.json), [build](results/build.csv) and [candidate choices](raw/locked.json) provide cross-checks. The independent reanalysis was performed before delivery.

| Session | Purpose |
|---|---|
| initial | A before tuning |
| matched | Original-style B20 vs A Rust, plus A, B and B25 |
| controls, isolated | Combined and single-stage toggles. BOXED changes key storage, FRESH recreates matches, DESCEND walks child pointers. FRESH0 and FLAT select reuse and flat crate controls |
| C1, C2 | Revision feedback, separate sessions |
| mechanism | B versus helper extraction |
| selection, confirm | Joint selection then independent process blocks on the same host |
| validation | Held, DNA, small and large, all candidates |
| order, permuted | Length profiles sequentially then randomized together. In permuted the suffix after @ selects the real input, with periodic as the common multiset label |
| startup, passes | Empty-program control and 1/3/10 scan sweep |
| maintenance, range, build | First change against A, range cost and release build replay |

Use the designated sessions in the report for the primary estimates. Comparisons among unrelated empty stages in machine-generated tables have no performance interpretation. Do not mix independent-run medians into a paired interval.
