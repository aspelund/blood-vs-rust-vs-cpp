# Research experiment: Blood vs Rust vs C++ in the age of AI software engineering

## Background

> Public edition. Passages about two separate projects have been omitted from the background, preparation and section 8.

Alex Mikhalev published this experiment:

https://alexmikhalev.medium.com/blood-against-goose-and-rattle-a-rust-speed-port-with-runtime-contracts-and-no-proofs-64040ad18dbe

His Blood implementation outperforms his Rust reference in seven
of eight workloads, sometimes substantially.

The author explicitly acknowledges differences in algorithms,
memory layouts, allocation strategies and library usage.

I want to understand what is actually going on.

## Fundamental research question

Which programming language, compiler, implementation strategy
and AI-assisted development workflow produces the best combination
of correctness, runtime performance, resource efficiency,
development velocity and maintainability?

Assume that frontier AI models will increasingly be responsible
for implementing, modifying, optimizing and verifying software.

Challenge conventional assumptions about software engineering
where appropriate.

We are interested in evidence.

## 1. Research and preparation

Read the original article and locate its source code, benchmark
harness, dependencies and any subsequent corrections or discussion.

Investigate the current state of Blood, including its compiler,
backend, optimization capabilities, runtime, memory model,
contracts and documented limitations.

Research relevant compiler and algorithm literature where useful.

Record exact versions, commits, compiler flags, hardware,
operating system and experimental conditions.

Before optimizing anything, write down:

- Research questions.
- Hypotheses.
- Experimental design.
- Potential confounding variables.
- Acceptance criteria.
- Measurement methodology.
- Optimization budgets.
- Conditions that would falsify each hypothesis.

Preserve this initial research plan so that subsequent changes
are visible.

## 2. Reproduce the published experiment

Reproduce the original workloads as faithfully as possible:

- Aho-Corasick construction.
- Aho-Corasick scanning.
- aHash.
- FxHash.
- Ordered map insertion.
- Ordered map lookup.
- Ordered map removal.
- Ordered traversal.

Use the original datasets, seeds and implementations where
available.

Establish whether the published results reproduce on our hardware.

Clearly distinguish exact reproductions from reconstructed
experiments.

Include Goose if readily available and practical, but keep the
primary investigation focused on Blood, Rust and C++.

## 3. Conduct three separate implementation experiments

### Experiment A — Idiomatic implementation

Implement each workload independently in Blood, Rust and C++.

Use the natural, recommended approach for each language,
including mature standard or third-party libraries where appropriate.

Optimize for readable, maintainable, production-quality code.

This represents what a competent AI software engineer would
naturally produce when given a requirement.

Preserve the initial implementations and benchmark them before
performance tuning.

Where possible, use independent agents with equivalent instructions
and fresh contexts to reduce implementation contamination.

### Experiment B — Algorithmic equivalence

Implement each workload using equivalent:

- Algorithms.
- Data structures.
- Memory layouts.
- Integer widths and arithmetic semantics.
- Allocation strategies.
- Buffer reuse.
- Work performed.
- Input and output representations.
- Validation and error handling.

In particular, investigate the effect of porting Blood's published
optimizations into Rust and C++.

Include the custom B+ tree, contiguous key storage, reused match
buffers and specialized hashing implementations where applicable.

Perform controlled ablation experiments to determine how much
each individual optimization contributes.

Document any equivalence that cannot be achieved and explain why.

This experiment should help isolate compiler and language effects.

### Experiment C — Best achievable implementation

Give each language an equal, predefined optimization budget.

Allow independent implementation strategies, including different
algorithms, data structures, allocation strategies, vectorization,
compiler settings and specialization.

Allow each language to exploit its genuine strengths.

Maintain equivalent externally observable behavior and correctness
requirements.

Record the optimization trajectory, including unsuccessful
attempts, regressions and time spent.

Measure performance after each significant improvement.

Keep separate results for safe, idiomatic implementations and
implementations requiring unsafe operations, foreign code or
relaxed guarantees.

Do not silently remove safety checks or contracts.

## 4. Formal specification and correctness

Create shared executable Lean 4 specifications for the workloads
where practical.

Define observable behavior independently of implementation.

Cover relevant corner cases, including empty inputs, duplicates,
overlapping matches, ordering, replacement semantics, removals,
integer overflow and boundary conditions.

Use a combination of:

- Lean proofs.
- Lean-generated reference outputs.
- Differential testing.
- Property-based testing.
- Exhaustive testing over suitably bounded domains.
- Randomized testing with reproducible seeds.
- Mutation testing.
- Relevant compiler sanitizers and runtime diagnostics.

Check intermediate results where final checksums could conceal
incorrect behavior.

Investigate whether intentionally introduced defects are detected.

Clearly distinguish:

1. Mathematically proven properties.
2. Properties checked against an executable specification.
3. Properties covered by testing.
4. Assumptions about compilers, runtimes and external libraries.
5. Remaining unverified behavior.

Never describe an implementation as formally verified merely
because it agrees with a Lean-generated test corpus.

## 5. Benchmark methodology

Design a statistically defensible benchmark harness.

Account for:

- CPU affinity where supported.
- Frequency scaling and thermal effects.
- Warm and cold execution.
- Process startup.
- Cache effects.
- Background load.
- Randomized execution order.
- Compiler optimizations.
- Dead-code elimination.
- Constant folding.
- Allocation and deallocation costs.
- Measurement overhead.

Use sufficient independent repetitions to establish stable
results and confidence intervals.

Test multiple dataset sizes, including sizes that exercise
different levels of the memory hierarchy.

Include different realistic input distributions.

Use held-out datasets to detect benchmark-specific overfitting.

Report absolute measurements alongside normalized ratios.

Preserve all raw measurements.

Where supported, collect:

- Execution time.
- CPU cycles.
- Instructions retired.
- Instructions per cycle.
- Branch mispredictions.
- Cache misses.
- Allocation counts and allocated bytes.
- Peak resident memory.
- Binary size.

Inspect generated assembly or compiler intermediate representations
for meaningful performance differences.

Explain surprising results at the machine-code or algorithmic
level wherever possible.

## 6. AI-assisted development economics

This is a first-class part of the experiment.

For each language, measure where observable:

- Time to first compiling implementation.
- Time to first correct implementation.
- Time to production-quality implementation.
- Time to optimized implementation.
- Agent input and output tokens.
- Number of compilation attempts.
- Compiler errors and diagnostic quality.
- Number of corrective iterations.
- Documentation lookups.
- Source code size.
- Dependency footprint.
- Clean compilation time.
- Incremental compilation time.
- Change-to-tested latency.
- Peak compilation memory.

Do not fabricate token usage or other unavailable telemetry.
Record unavailable metrics explicitly.

Investigate how much the model's existing familiarity with a
language influences results.

Where feasible, compare independent implementations and repeated
attempts to estimate variation in AI-generated code quality.

## 7. Maintenance experiment

After the initial implementations have been completed, introduce
equivalent, realistic requirement changes across all languages.

Examples include:

- Supporting streaming Aho-Corasick input across chunk boundaries.
- Adding deterministic range queries to the ordered map.
- Introducing bounded memory requirements.
- Changing error handling or validation requirements.
- Adding a new observable business rule.

Select the changes before implementing them.

Measure:

- Time and tokens required.
- Number of files and lines changed.
- Compilation and verification latency.
- Regressions introduced.
- Whether existing specifications detect those regressions.
- Performance impact.
- Difficulty of restoring previous performance.

Where possible, use a fresh agent context for maintenance so
that the code and documentation must stand on their own.

## 8. [Omitted]

## 9. Research beyond the original question

If the evidence reveals something genuinely interesting, pursue it.

For example:

- Can an AI systematically discover optimizations that transfer
  between languages?
- Can Lean specifications enable more aggressive optimization
  while retaining confidence in correctness?
- Can a simpler language produce better software through faster
  AI feedback cycles despite weaker individual compiler results?
- How much of a language's apparent performance advantage comes
  from its ecosystem?
- Does the optimal language change when development is performed
  almost entirely by AI?
- Can we identify language or compiler features that would
  materially improve autonomous software engineering?

Follow promising leads, including unexpected ones.

Distinguish novel findings from established knowledge by checking
relevant prior research.

## 10. Deliverables

Produce a self-contained, reproducible research directory containing:

- Original research plan.
- Source code for every implementation and experiment phase.
- Lean specifications and proofs.
- Test suites.
- Benchmark harness.
- Reproduction scripts.
- Environment and dependency manifests.
- Raw measurements.
- Statistical analysis.
- Performance visualizations.
- Optimization history.
- Research references.
- A detailed technical report.
- A concise executive summary.
- An accessible interactive HTML report with charts and tables.

The final report should answer:

1. Can we reproduce the published results?
2. Which optimizations explain those results?
3. Which language performs best under algorithmic equivalence?
4. Which language achieves the best absolute performance?
5. Which language produces correct software fastest with AI?
6. Which language is easiest for an AI to maintain?
7. What guarantees does each approach provide?
8. What would we choose for a new performance-sensitive,
   formally specified production system today?
9. What might change that recommendation in the future?
10. What did we discover that we did not expect?

Include negative results, uncertainty and unresolved questions.

## Working principles

Work autonomously through the entire investigation.

Use parallel agents where helpful, particularly for independent
implementations, adversarial review and replication.

Avoid concurrent performance measurements that interfere with
each other.

Do not stop after producing a plan or initial benchmark.

Do not optimize for confirming […] the published article.

If an experimental approach fails, investigate why and find
another scientifically defensible approach.

Maintain a running research journal so that the investigation
can be resumed across context boundaries.

Have an independent agent critically review the methodology,
results and conclusions before finalizing the report.

Prioritize scientific integrity over producing an impressive
headline.

Take the time necessary to do this properly.

Surprise me.
