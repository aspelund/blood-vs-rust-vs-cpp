#!/bin/bash
set -euo pipefail
python3 scripts/check.py A/rust A/blood A/cpp B/rust B/blood B/cpp B20 B25 control/rust | tee raw/checkB.txt
python3 scripts/bench.py matched paper=21 A/rust A/blood A/cpp B/rust B/blood B/cpp B20 B25
python3 scripts/bench.py controls paper=11,sparse=7 B/rust B/blood B/cpp B/rust+FRESH+BOXED+DESCEND B/blood+FRESH+BOXED+DESCEND B/cpp+FRESH+BOXED+DESCEND control/rust control/rust+FRESH0 control/rust+FLAT
