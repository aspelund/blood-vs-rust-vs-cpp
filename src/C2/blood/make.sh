#!/bin/sh
set -eu
exec "${BLOOD:-../../../build/lang/blood}" build --release --opt 3 suite.main -o bench
