#!/bin/sh
set -e
cd "$(dirname "$0")"
cargo fmt --all --check
cargo clippy --all-targets -q -- -D warnings
cargo clippy -q -p dnsc-app --features mock --all-targets -- -D warnings
cargo test -q
