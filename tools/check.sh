#!/usr/bin/env bash
set -euo pipefail
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cmake -S . -B build/native -DCMAKE_BUILD_TYPE=Release -DBUILD_TESTING=ON
cmake --build build/native
ctest --test-dir build/native --output-on-failure
cargo test --locked
cargo build --release --locked
nm -D --defined-only target/release/liboriginai.so | awk '{print $NF}' | LC_ALL=C sort | diff -u tests/exports.txt -
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/consumer.c -Ltarget/release -loriginai -o build/consumer
LD_LIBRARY_PATH="$PWD/target/release" build/consumer
python3 tools/scenarios.py
