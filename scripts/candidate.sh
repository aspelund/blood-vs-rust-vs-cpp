#!/bin/bash
set -euo pipefail
phase=$1
python3 scripts/check.py "$phase"/{rust,blood,cpp} | tee "raw/check$phase.txt"
python3 scripts/bench.py "$phase" paper=11,sparse=7 "$phase"/{rust,blood,cpp} | tee "raw/$phase.txt"
