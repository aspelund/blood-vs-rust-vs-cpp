#!/bin/bash
# Keep published measurements untouched. Copy tracked sources to a new lab.
set -euo pipefail
cd "$(dirname "$0")"/..
mode=${1:-check}
case "$mode" in check|full) ;; *) echo "Use check or full"; exit 2;; esac
lab=$(mktemp -d "$PWD/build-replay.XXXXXX")
echo "Replay directory $lab"
tar --exclude=.blood --exclude=bench --exclude=target --exclude=__pycache__ --exclude='*.dSYM' -cf - src scripts tests spec lean-toolchain env/holdout-seed.txt | (cd "$lab" && tar xf -)
cd "$lab"
mkdir -p raw results build env
bash scripts/setup.sh
sh scripts/prove.sh
python3 scripts/data.py tiny empty small paper large sparse >raw/datasets.txt
export PATH="$PWD/build/lang:$PATH"
for phase in A B C1 C2 M M2 control; do
  for dir in src/"$phase"/*; do (cd "$dir"; ./make.sh); done
done
bash scripts/versions.sh
python3 scripts/outline.py
python3 scripts/leancheck.py
python3 scripts/check.py {A,B,C1,C2}/{cpp,blood,rust} B20 B25 control/rust
python3 scripts/rangecheck.py {M,M2}/{cpp,blood,rust}
PYTHONPATH=scripts python3 tests/test_analysis.py
python3 scripts/check.py outlineblood outlinecpp outlinerust
if test "$mode" = check; then exit 0; fi
python3 scripts/bench.py initial paper=21,small=11 A/rust A/blood A/cpp
bash scripts/matched.sh
python3 scripts/mutate.py >raw/mutations.txt
python3 scripts/ties.py >raw/ties.txt
bash scripts/candidate.sh C1
bash scripts/mechanism.sh
bash scripts/select.sh
(cd build; mkdir -p asan-blood; cp -R ../src/B/blood/{package.blood,src} asan-blood/; cd asan-blood; ../lang/blood build --release --asan suite.main -o ../asanBlood)
python3 scripts/check.py asanBlood
python3 scripts/diagnose.py allocation stress sanitize
bash scripts/holdout.sh "$(cat env/holdout-seed.txt)"
python3 scripts/fulltrace.py >raw/full-traces.txt
python3 scripts/overhead.py
python3 scripts/bench.py passes pass1=7,pass3=7,pass10=7 {A,B,C2}/{rust,blood,cpp} >raw/passes.txt
bash scripts/maintenance.sh
bash scripts/confirm.sh
python3 scripts/padding.py >raw/padding.txt
python3 scripts/analyze.py
python3 scripts/assembly.py
