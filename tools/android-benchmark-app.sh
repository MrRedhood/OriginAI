#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
abi="${1:-x86_64}"
case "$abi" in x86_64|arm64-v8a|armeabi-v7a);; *) echo "Invalid ABI: $abi" >&2;exit 2;; esac
scenario="${2:-default}"
case "$scenario" in default) suffix="";host="host-fixture.json";; coastal) suffix="-coastal";host="host-fixture-coastal.json";; medical) suffix="-medical";host="host-fixture-medical.json";; barter) suffix="-barter";host="host-fixture-barter.json";; ration) suffix="-ration";host="host-fixture-ration.json";; shelter) suffix="-shelter";host="host-fixture-shelter.json";; diffusion) suffix="-diffusion";host="host-fixture-diffusion.json";; demand) suffix="-demand";host="host-fixture-demand.json";; proficiency) suffix="-proficiency";host="host-fixture-proficiency.json";; soil) suffix="-soil";host="host-fixture-soil.json";; *) echo "Invalid scenario" >&2;exit 2;; esac
pkg=org.originai.benchmark
apk="build/benchmark-apks/OriginAI-Bench-$abi.apk"
api=$(adb shell getprop ro.build.version.sdk | tr -d '\r')
[[ "$api" =~ ^[0-9]+$ && "$api" -ge 24 ]]
mkdir -p reports
log="reports/benchmark-app-api$api-$abi$suffix.log"
json="reports/benchmark-app-api$api-$abi$suffix.json"
# Disposable CI emulator only: clean prior app and logcat before launch.
adb uninstall "$pkg" >/dev/null 2>&1 || true
adb install --abi "$abi" "$apk"
trap 'adb uninstall "$pkg" >/dev/null 2>&1 || true' EXIT
# Clear logs and attach a fresh nonce before launch. Validate the actual
# process identity after start; API24 toybox ps is a fallback for pidof.
adb shell am force-stop "$pkg"
adb logcat -c
run_id=$(python3 -c 'import secrets; print(secrets.token_hex(16))')
adb shell am start -W -n "$pkg/.MainActivity" --ez originai_benchmark_autorun true --es originai_benchmark_run_id "$run_id" --es originai_benchmark_scenario "$scenario"
pid=$(adb shell pidof "$pkg" 2>/dev/null | tr -d '\r' || true)
if [[ ! "$pid" =~ ^[1-9][0-9]*$ ]]; then
  pid=$(adb shell ps | tr -d '\r' | awk -v app="$pkg" '$NF==app {print $2}')
fi
[[ "$pid" =~ ^[1-9][0-9]*$ ]] || { echo "Could not establish one benchmark PID" >&2; exit 1; }
for ((i=0;i<120;i++)); do
  adb logcat -d -v threadtime -s OriginAIBench:I AndroidRuntime:E > "$log"
  if grep -q "ORIGINAI_BENCHMARK_\(OK\|FAIL\) run_id=$run_id " "$log";then break;fi
  sleep 1
done
cat "$log"
python3 tools/verify-benchmark-app.py "$log" "$json" "build/benchmark-apks/$host" "$abi" "$api" "$pid" "$run_id"
