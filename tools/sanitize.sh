#!/usr/bin/env bash
set -euo pipefail
mkdir -p reports
cmake -S . -B build/sanitized -DCMAKE_BUILD_TYPE=Debug -DBUILD_TESTING=ON \
  -DCMAKE_CXX_FLAGS="-fsanitize=address,undefined -fno-omit-frame-pointer -fno-sanitize-recover=all" \
  -DCMAKE_EXE_LINKER_FLAGS="-no-pie"
cmake --build build/sanitized
ASAN_OPTIONS="${ASAN_OPTIONS:-detect_leaks=1}" ctest --test-dir build/sanitized --output-on-failure --output-junit "$PWD/reports/native.xml"
