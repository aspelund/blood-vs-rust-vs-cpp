#!/bin/bash
set -euo pipefail
python3 scripts/check.py outlinecpp outlineblood outlinerust > raw/check-outline.txt
python3 scripts/bench.py mechanism paper=11,sparse=7 B/{rust,cpp,blood} outline{rust,cpp,blood}
python3 scripts/bench.py isolated paper=11 B/{rust,cpp,blood} B/{rust,cpp,blood}+{FRESH,BOXED,DESCEND}
