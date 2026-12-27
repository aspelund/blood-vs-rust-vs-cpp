#!/bin/bash
set -euo pipefail
python3 scripts/rangecheck.py M/{cpp,rust,blood} | tee raw/rangecheck.txt
python3 scripts/bench.py maintenance paper=11 A/{rust,blood,cpp} M/{rust,blood,cpp}
python3 scripts/bench.py range paper=11 M/{rust,blood,cpp}
python3 scripts/economics.py
