# Blood maintenance journal

All times are UTC on 2026-12-27. Commands ran from `src/M/blood` using `../../../build/lang/blood`. Each harness run used `python3 scripts/rangecheck.py M/blood` from the study root.

| UTC | Work and outcomes |
| --- | --- |
| 08:33:44 | Start. Read MAINTAIN.md and located the assigned working copy and compiler. |
| 08:33:48 | Read PROTOCOL.md, make.sh and the copied Blood LOG.md. Listed source files and SDK references. |
| 08:33:51 | Read suite.blood, suite_tests.blood and the bundled share/skill/SKILL.md. |
| 08:33:54–55 | Looked up BTreeMap and parse_i64 in std.sig. `blood show --docs std.num.parse_i64` confirmed signed decimal parsing. |
| 08:33:58–59 | `blood show --docs std.BTreeMap.for_each_range std.Bound` confirmed ordered borrowing, inclusive endpoints and zero visits on inverted ranges. Checked Option patterns in references/language.md. |
| 08:34:03 | Checked parse error handling in SDK examples and inspected fixture.blood. |
| 08:34:03–31 | Added CLI parsing, shared walk_step, borrowed range traversal with two Included bounds, isolated query clock and output. Updated the existing map test call and added a test for endpoint inclusion, order, wraparound and reversal. |
| 08:34:31–32 | Build 1, `./make.sh` exit 0. First compiling executable at 08:34:32. |
| 08:34:32–34 | Harness 1 exit 0. First passing harness at 08:34:34. All 104 regression cases (220205 events, trace and nontrace) and 56 range checks passed. |
| 08:34:37–38 | `blood test --release` exit 2, three passed and one refused. `blood check` and `blood lint` each exited 1. All three reported the missing equality trait for RangeSummary in the new test at suite_tests.blood:40:12 (trait_impl). Reviewed the test. |
| 08:34:45 | Changed the new test to assert each scalar field directly. Build 2, `./make.sh` exit 0. |
| 08:34:45–46 | Harness 2 exit 0. All 104 regression cases (220205 events, trace and nontrace) and 56 range checks passed. |
| 08:34:46–47 | `blood test --release` exit 0, first 4/4 unit pass. `blood check` exit 0. `blood lint` exit 0 with unmarked_copy advice for Bounds and RangeSummary. |
| 08:34:52–53 | Added @derive(Copy) to both scalar structs. Build 3, `./make.sh` exit 0. |
| 08:34:53–55 | Harness 3 exit 0. All 104 regression cases (220205 events, trace and nontrace) and 56 range checks passed. |
| 08:34:55–56 | `blood test --release` passed 4/4, `blood check` passed and `blood lint` returned zero findings. All exits 0. Reviewed final suite.blood. |

The first executable and harness passed before the separate unit test compilation exposed the test-only issue. Only the range query and its reduction run inside the new clock interval. Formatting and I/O occur afterward. The original trusted-fixture assumption remains. Malformed or out-of-range bounds return status 2. No dependencies, build script or verification settings changed. No timing experiments or performance analysis.
08:35:16 UTC. Journal completed.
