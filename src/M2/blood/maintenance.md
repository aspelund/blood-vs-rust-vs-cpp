# Blood M2 maintenance

All times are UTC on 2026-12-27. The clock comes from `date -u` on the implementation host.

- 08:37:45 start. Read MAINTAIN.md and PROTOCOL.md, inspected the copied project, make.sh, the bundled share/skill/SKILL.md and scripts/rangecheck.py.
- 08:37:52–08:38:02 reviewed suite.blood, suite_tests.blood and fixture.blood. Looked up BTreeMap, Bound and parse_i64 in share/skill/std.sig, variant syntax in references/language.md, and fixture path handling in scripts/check.py. Ran `blood show --docs std.num.parse_i64 std.BTreeMap.for_each_range` successfully. The parser accepts optional signs. The borrowed ascending traversal accepts included endpoints and visits zero entries for inverted ranges.
- 08:38:02–08:38:27 added optional signed bounds, argument error handling, a shared wrapping walk step, and the timed inclusive traversal after the full walk. Added unit coverage for singleton extrema, reversed and empty ranges.
- 08:38:27–08:38:28 first `./make.sh` succeeded without diagnostics. First compile at 08:38:28.
- 08:38:28–08:38:29 first `python3 scripts/rangecheck.py M2/blood` from blood-study passed. First pass at 08:38:29. The harness reported 104 trace and nontrace cases, 220205 events, and 56 inclusive range checks.
- 08:38:32–08:38:34 `blood test` passed all four tests, `blood check` passed, and `blood lint` exited successfully with one unmarked_copy advisory on Bounds.
- 08:38:38 marked Bounds with `@derive(Copy)` as advised. Second `./make.sh` succeeded at 08:38:39 without diagnostics.
- 08:38:39–08:38:40 reran `python3 scripts/rangecheck.py M2/blood` from blood-study. All 104 regression cases, 220205 events and 56 inclusive checks passed again.
- 08:38:40–08:38:41 `blood test` passed all four tests (two cached), `blood check` passed, and `blood lint` reported zero findings.
- 08:38:49 supplemental Python subprocess checks on the harness fixture passed. The ranges +000 through +91 and 0 through 91 agreed on count and checksum. Both returned exactly three lines with the original out line. Missing, malformed and out-of-i64 bounds returned status 2 and empty stdout with the corresponding usage, decimal or bounds diagnostic on stderr.

The query uses the existing monotonic clock around the traversal, count and checksum only. Argument parsing, formatting and output remain outside this interval. The fixture reader retains the trusted-input assumption. No dependencies, safety settings or build script changes. No performance experiments.
08:39:08 UTC completed maintenance record.
