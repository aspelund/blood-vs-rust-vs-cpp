# Rust A first attempt

2026-12-27 UTC, times from the workspace clock. Build and smoke records are in attempts.log.

* 08:19:51 Started. Read PROTOCOL.md and PLAN.md. No other workload implementations consulted.
* 08:20:00–08:20:04 Looked up locally installed crate sources under ~/.cargo/registry/src/index.crates.io-*. aho-corasick 1.1.5 src/ahocorasick.rs documents default standard matching and find_overlapping_iter. ahash 0.8.12 src/lib.rs, src/random_state.rs, src/fallback_hash.rs, build.rs and Cargo.toml confirm RandomState, the write and finish interface, and folded multiply fallback on the study's aarch64 stable build without nightly-arm-aes. rustc-hash 2.1.3 src/lib.rs describes the default state, single byte slice write, and finish. Dependencies are used directly, with exact versions in Cargo.toml. No web lookups.

Trusted fixture lengths are assumed, as specified. The fixture reader diagnoses truncation and trailing bytes. The target is 64-bit little-endian Apple Silicon. On other targets the hash crates can select different algorithms. The default automaton's native overlapping match order is used. The benchmark stores a new vector of crate Match records per scan and independent byte vectors per hash key. Trace mode collects events in memory for bounded checks and defers stdout until all clocks are stopped. Use the normal path for measurements.

* 08:21:08 Formatted with rustfmt and generated Cargo.lock offline from installed indices.
* 08:21:13–08:21:15 First release build passed without compiler errors or source revisions. Saved the compiling project under first-compile/.
* 08:21:21 First smoke passed. Tiny fixture sinks matched between normal and traced execution. Empty fixture produced nine zero sinks and no records. No performance results inspected.
* 08:21:56–08:21:57 All five CLI integration tests passed on their first run. They check output structure, overlap and duplicate ordering, repetitions, wrapping, tree updates, key handling, empty input and malformed lengths. Hash checks compare the interface to direct calls into the same crates, so they do not independently validate the hash algorithms. Diff against first-compile/src was empty.
