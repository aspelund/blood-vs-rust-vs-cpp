#!/bin/sh
set -eu
export LEAN_PATH="$PWD/build"
lean -DwarningAsError=true -o build/Model.olean spec/Model.lean
lean -DwarningAsError=true --run spec/Trace.lean > raw/lean.trace
