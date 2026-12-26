#!/usr/bin/env bash
set -euo pipefail
mkdir -p reports
device() {
    timeout --kill-after=5s 45s adb "$@"
}
abis=$(device shell getprop ro.product.cpu.abilist | tr -d '\r')
echo "Advertised ABIs $abis" | tee reports/android.txt
echo "API $(device shell getprop ro.build.version.sdk | tr -d '\r') architecture $(device shell getprop ro.product.cpu.abi | tr -d '\r')" | tee -a reports/android.txt
count=0
v3hash=""
v4hash=""
v5hash=""
v6hash=""
v7hash=""
v7treatyhash=""
for abi in x86_64 arm64-v8a armeabi-v7a; do
    if [[ -n "${ORIGINAI_ONLY_ABI:-}" && "$abi" != "$ORIGINAI_ONLY_ABI" ]]; then continue; fi
    if [[ ",$abis," != *",$abi,"* ]]; then
        echo "Unavailable $abi" | tee -a reports/android.txt
        continue
    fi
    echo "Running $abi probe"
    device install --abi "$abi" "build/probes/$abi.apk"
    device logcat -c
    # A headless NativeActivity can finish before its first frame. Wait for
    # the probe's own completion record instead of the ActivityManager draw.
    device shell am start -n org.originai.probe/android.app.NativeActivity
    for i in {1..30}; do
        device logcat -d -s OriginAI:I > "reports/$abi.txt"
        if grep -qE 'PASS|FAIL' "reports/$abi.txt"; then break; fi
        sleep 1
    done
    cat "reports/$abi.txt" | tee -a reports/android.txt
    device logcat -b crash -d > "reports/crash-$abi.txt"
    if grep -qE '>>> org.originai.probe|Process: org.originai.probe' "reports/crash-$abi.txt" ||
        grep -q 'FAIL' "reports/$abi.txt" ||
        [[ $(grep -cF "V7_OK abi=$abi " "reports/$abi.txt") != 1 ]] ||
        [[ $(grep -cF "V7_TREATY_OK abi=$abi " "reports/$abi.txt") != 1 ]] ||
        [[ $(grep -cF "V6_OK abi=$abi " "reports/$abi.txt") != 1 ]] ||
        [[ $(grep -cF "V5_OK abi=$abi " "reports/$abi.txt") != 1 ]] ||
        [[ $(grep -cF "V4_OK abi=$abi " "reports/$abi.txt") != 1 ]] ||
        [[ $(grep -cF "V3_OK abi=$abi " "reports/$abi.txt") != 1 ]] ||
        [[ $(grep -cF "PASS abi=$abi " "reports/$abi.txt") != 1 ]] ||
        ! grep -q "V3_OK abi=$abi " "reports/$abi.txt" ||
        ! grep -q "PASS abi=$abi " "reports/$abi.txt"; then
        device logcat -d -t 250 | tee "reports/logcat-$abi.txt"
        cat "reports/crash-$abi.txt"
        exit 1
    fi
    current=$(sed -n 's/.*V3_OK abi=[^ ]* .*hash=\([a-f0-9]\{64\}\).*/\1/p' "reports/$abi.txt" | head -1)
    test -n "$current"
    if [[ -n "$v3hash" ]]; then test "$current" = "$v3hash"; else v3hash=$current; fi
    current4=$(sed -n 's/.*V4_OK abi=[^ ]* .*hash=\([a-f0-9]\{64\}\).*/\1/p' "reports/$abi.txt" | head -1)
    test -n "$current4"
    if [[ -n "$v4hash" ]]; then test "$current4" = "$v4hash"; else v4hash=$current4; fi
    current5=$(sed -n 's/.*V5_OK abi=[^ ]* .*hash=\([a-f0-9]\{64\}\).*/\1/p' "reports/$abi.txt" | head -1)
    test -n "$current5"
    if [[ -n "$v5hash" ]]; then test "$current5" = "$v5hash"; else v5hash=$current5; fi
    current6=$(sed -n 's/.*V6_OK abi=[^ ]* .*hash=\([a-f0-9]\{64\}\).*/\1/p' "reports/$abi.txt" | head -1)
    test -n "$current6"
    if [[ -n "$v6hash" ]]; then test "$current6" = "$v6hash"; else v6hash=$current6; fi
    current7=$(sed -n 's/.*V7_OK abi=[^ ]* .*hash=\([a-f0-9]\{64\}\).*/\1/p' "reports/$abi.txt" | head -1)
    test -n "$current7"
    if [[ -n "$v7hash" ]]; then test "$current7" = "$v7hash"; else v7hash=$current7; fi
    current7treaty=$(sed -n 's/.*V7_TREATY_OK abi=[^ ]* .*hash=\([a-f0-9]\{64\}\).*/\1/p' "reports/$abi.txt" | head -1)
    test -n "$current7treaty"
    if [[ -n "$v7treatyhash" ]]; then test "$current7treaty" = "$v7treatyhash"; else v7treatyhash=$current7treaty; fi
    device uninstall org.originai.probe
    count=$((count+1))
done
test "$count" -gt 0
if [[ -n "${ORIGINAI_REQUIRED_ABIS:-}" ]]; then test "$count" -eq "$ORIGINAI_REQUIRED_ABIS"; fi
