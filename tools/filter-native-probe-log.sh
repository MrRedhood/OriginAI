#!/usr/bin/env bash
# Only select the requested ABI's tagged probe markers. Preserve unqualified
# native failure records; a missing or malformed expected marker still fails.
set -euo pipefail
abi="$1"
case "$abi" in x86_64|arm64-v8a|armeabi-v7a) ;; *) exit 2;; esac
awk -v abi="$abi" 'index($0,"abi=" abi " ") || ($0 ~ /OriginAI: FAIL/ && $0 !~ /abi=/)' "$2"
