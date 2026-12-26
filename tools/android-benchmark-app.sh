#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
abi="${1:-x86_64}"
case "$abi" in x86_64|arm64-v8a|armeabi-v7a);; *) echo "Invalid ABI: $abi" >&2;exit 2;; esac
pkg=org.originai.benchmark
apk="build/benchmark-apks/OriginAI-Bench-$abi.apk"
api=$(adb shell getprop ro.build.version.sdk | tr -d '\r')
[[ "$api" =~ ^[0-9]+$ && "$api" -ge 24 ]]
mkdir -p reports
log="reports/benchmark-app-api$api-$abi.log"
json="reports/benchmark-app-api$api-$abi.json"
# Disposable CI emulator only: clean prior app and logcat before launch.
adb uninstall "$pkg" >/dev/null 2>&1 || true
adb install --abi "$abi" "$apk"
trap 'adb uninstall "$pkg" >/dev/null 2>&1 || true' EXIT
adb logcat -c
adb shell am start -W -n "$pkg/.MainActivity" --ez originai_benchmark_autorun true
for ((i=0;i<120;i++)); do
  adb logcat -d -s OriginAIBench:I AndroidRuntime:E > "$log"
  if grep -q 'ORIGINAI_BENCHMARK_\(OK\|FAIL\)' "$log";then break;fi
  sleep 1
done
cat "$log"
python3 - "$log" "$json" "$abi" "$api" <<'PY'
import json,re,sys
log,report,abi,api=sys.argv[1:]
lines=open(log).read().splitlines()
reports=[x.split('ORIGINAI_BENCHMARK_REPORT ',1)[1] for x in lines if 'ORIGINAI_BENCHMARK_REPORT ' in x]
assert len(reports)==1, f'Expected one actual JSON report, got {len(reports)}'
r=json.loads(reports[0])
with open(report,'w') as f: json.dump(r,f,indent=2);f.write('\n')
with open('build/benchmark-apks/host-fixture.json') as f: h=json.load(f)
assert sum('ORIGINAI_BENCHMARK_OK' in x for x in lines)==1,lines
assert not any('ORIGINAI_BENCHMARK_FAIL' in x for x in lines)
assert r['abi']==abi and r['device']['api']==int(api)
assert r['status']=='passed' and r['abi_version']==9 and r['save_load_hash_equal'] is True
assert r['population_initial']==1000 and r['requested_days']==2 and r['population']['completed_day']==2
assert r['execution']['workers']==1 and r['simulation_finished'] and r['population']['pending_days']==0
assert r['state_hash']==h['state_hash'], (r['state_hash'],h['state_hash'])
assert re.fullmatch('[a-f0-9]{64}',r['state_hash'])
assert sum(r['population']['tiers'])==r['population']['living_entities']
assert sum(r['fictional_disease_stages'])==r['population']['living_humans']
assert r['work_units']>0 and r['actor_steps']>0 and r['call_count']>0
assert r['save_bytes']>0 and r['peak_rss_kib']>0
assert 0 < r['p50_ns'] <= r['p95_ns'] <= r['p99_ns'] <= r['max_ns']
for k in ('simulation_ns','total_ns','total_cpu_ns','save_total_ns','load_ns'):
    assert isinstance(r[k],int) and r[k]>0,(k,r[k])
print('APK benchmark passed:',abi,'API',api,r['state_hash'])
PY
