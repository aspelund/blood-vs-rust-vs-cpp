#!/bin/sh
set -eu
exec "${BLOOD:-../../../build/lang/blood}" build --release suite.main -o bench
