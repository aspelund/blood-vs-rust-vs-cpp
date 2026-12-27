#!/bin/bash
set -euo pipefail
bash scripts/candidate.sh C2
python3 scripts/bench.py selection paper=21 {A,B,C1,C2}/{rust,blood,cpp} | tee raw/selection.txt
python3 scripts/lock.py >raw/locked.json
