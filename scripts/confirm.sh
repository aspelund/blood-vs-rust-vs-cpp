#!/bin/bash
set -euo pipefail
python3 scripts/bench.py confirm paper=21 A/{rust,blood,cpp} B/{rust,blood,cpp} C2/{rust,blood,cpp} B20 | tee raw/confirm.txt
python3 scripts/bench.py permuted periodic=15 {A,B,C2}/{rust,blood,cpp}@{periodic,sorted,jumbled} | tee raw/permuted.txt
python3 scripts/bench.py startup empty=11 {A,B,C2}/{rust,blood,cpp} | tee raw/startup.txt
