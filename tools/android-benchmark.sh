#!/usr/bin/env bash
set -euo pipefail
abi="${1:?ABI required}"; population="${2:-1000}"; days="${3:-30}"; budget="${4:-4096}"; workers="${5:-1}"
case "$abi" in x86_64|arm64-v8a|armeabi-v7a) ;; *) exit 2;; esac
for n in "$population" "$days" "$budget" "$workers"; do [[ "$n" =~ ^[0-9]+$ ]]; done
root=/data/local/tmp/originai-benchmark-$$
mkdir -p reports
adb shell mkdir "$root"
trap 'adb shell rm -rf "$root"' EXIT
adb push "build/probes/bench/$abi/liboriginai.so" "$root/liboriginai.so"
adb push "build/probes/bench/$abi/originai-bench" "$root/originai-bench"
adb shell chmod 755 "$root/originai-bench"
adb shell getprop > reports/benchmark-device-properties.txt
adb shell "LD_LIBRARY_PATH=$root $root/originai-bench $population $days $budget $workers" | tee reports/android-benchmark.json
python3 -c 'import json; r=json.load(open("reports/android-benchmark.json")); assert r["save_load_hash_equal"] and r["population_initial"]>0 and r["api"]>=24'
