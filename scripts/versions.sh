#!/bin/bash
set -eu
for v in 20 25; do
  d="$PWD/build/release$v"
  mkdir -p "$d"
  cp -R src/B/blood/{package.blood,src} "$d/"
  compiler="$PWD/build/lang$v/blood"
  (cd "$d"; "$compiler" build --release suite.main -o "../B$v")
done
