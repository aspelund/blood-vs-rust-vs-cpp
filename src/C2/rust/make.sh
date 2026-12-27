#!/bin/sh
set -eu
cargo build --release --locked --target-dir target
cp target/release/study-rust-c2 bench
