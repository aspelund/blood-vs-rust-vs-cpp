# Maintenance ticket
Start UTC clock now. Work only in src/M/LANG copied from src/A/LANG by supervisor. Do not look at the other implementations, launch timing experiments or consult study results. Read PROTOCOL.md. Keep the existing trace and standard mode interface unchanged. Add one CLI mode
`bench file range low high`
where low/high are valid decimal signed i64 including min and max. In this mode preserve ns and out lines unchanged, no trace, and print an extra line
`range COUNT CHECKSUM NS`
for one inclusive range traversal on the final map after removals. Iterate in signed ascending key order. Use the same wrapping recurrence as the full walk, starting at zero. Empty or reversed ranges yield count and checksum zero. Time only the new query including checksum using the same clock, without I/O. Prefer efficient range APIs if practical. Do not change unrelated functionality or alter verification/safety. No new dependencies. Preserve ./make.sh.
Record UTC start, every build and diagnostic, fixes, lookups, first compiling and first passing times and caveats in maintenance.md. Run from blood-study `python3 scripts/rangecheck.py M/LANG` on your first successful build and after any edits. This also runs old regression suite. Record all outcomes, no performance analysis. No git commits.
