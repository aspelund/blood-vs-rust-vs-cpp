# Blood, Rust and C++ on one Apple M5

**Decision.** For a new performance-sensitive service with a formal specification, start with safe Rust and executable Lean models. Keep C++ at mature native boundaries. Prototype in Blood when the workload justifies an experiment. Its current [ownership limitations](https://github.com/anomalyco/blood/security) matter to production assurance. No native implementation here is formally verified.

**The published seven wins did not reproduce locally.** [Mikhalev's article](https://metacortex.engineer/post/blood-vs-goose-rattle/) compared tuned Blood with crate-based Rust. The source port and input generator could not be located. Our count-matched reconstruction using the author's macOS compiler favored Blood on three of eight medians. That result cannot settle the original Linux experiment.

| Median sum of timed stages | Blood | Rust | C++ |
|---|---:|---:|---:|
| Initial, article-shaped | 80.51 ms | **73.17 ms** | 124.11 ms |
| Matched B+ tree, scanner and hashes | **82.33 ms** | 92.68 ms | 103.87 ms |
| After two optimization revisions | **23.33 ms** | 25.99 ms | 26.78 ms |
| Optimized, large sparse input | 53.83 ms | **43.60 ms** | 51.19 ms |

Blood led on the optimized primary mix in both sessions. It also led on the four-letter holdout. Its small lead on the path-like holdout was uncertain. C++ had the smallest small-input median and the lowest optimized peak RSS. All optimized candidates paid for ordering once, at traversal. A service doing frequent range reads would need a different test.

**The surprises were transferable.** Moving match emission to a helper removed state spills in inspected Rust and C++ loops and cut their matched scan times by roughly a third. Reusing the Rust crate match vector saved only about 1%. Shuffling the exact same keys made original Rust FxHash 3.09× slower than grouping by length. Reverse duplicate match order and every summary number stays correct, but Lean's ordered trace catches the defect.

**AI evidence is modest.** Rust reached the first smoke test fastest and had the shortest release edit-to-test median. C++ finished a range feature first twice. All three initial releases compiled first try. No comparable token data, training exposure or production-readiness time was available. These are small, concurrent agent observations on a busy laptop. Recheck the recommended strategy against production traces.

[Research prompt (public edition)](RESEARCH_PROMPT.md) · [Offline explorer](README.md) · [Technical report](REPORT.md) · [Review](docs/REVIEW.md) · [Replay](README.md)
