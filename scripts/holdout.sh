#!/bin/bash
set -euo pipefail
test -s raw/locked.json
python3 scripts/data.py held >raw/held.txt
python3 scripts/extra.py "$1" | tee -a raw/held.txt
python3 scripts/bench.py validation held=11,dna=11,small=11,large=11 {A,B,C1,C2}/{rust,blood,cpp} | tee raw/validation.txt
python3 scripts/bench.py order periodic=11,jumbled=11,sorted=11 {A,B,C2}/{rust,blood,cpp} | tee raw/order.txt
