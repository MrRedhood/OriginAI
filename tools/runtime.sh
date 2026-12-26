#!/usr/bin/env bash
set -euo pipefail
mkdir -p reports
abis=$(adb shell getprop ro.product.cpu.abilist | tr -d '\r')
echo "Advertised ABIs $abis" | tee reports/android.txt
count=0
for abi in x86_64 arm64-v8a armeabi-v7a; do
    if [[ ",$abis," != *",$abi,"* ]]; then
        echo "Unavailable $abi" | tee -a reports/android.txt
        continue
    fi
    adb install --abi "$abi" "build/probes/$abi.apk"
    adb logcat -c
    adb shell am start -W -n org.originai.probe/android.app.NativeActivity
    for i in {1..30}; do
        adb logcat -d -s OriginAI:I > "reports/$abi.txt"
        if grep -qE 'PASS|FAIL' "reports/$abi.txt"; then break; fi
        sleep 1
    done
    cat "reports/$abi.txt" | tee -a reports/android.txt
    adb logcat -b crash -d > "reports/crash-$abi.txt"
    if grep -qE 'Fatal signal|FATAL EXCEPTION|>>> org.originai.probe' "reports/crash-$abi.txt"; then
        cat "reports/crash-$abi.txt"; exit 1
    fi
    grep -q "PASS abi=$abi " "reports/$abi.txt"
    adb uninstall org.originai.probe
    count=$((count+1))
done
test "$count" -gt 0
