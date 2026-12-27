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
v8hash=""
v8agendahash=""
v8trailhash=""
v12hash=""
v13hash=""
v14hash=""
v15raw=""
v15potable=""
v16hash=""
v17hash=""
v18hash=""
v19hash=""
v20hash=""
waste_hash=""
v11hash=""
dictionary11hash=""
v10hash0=""
v10hash1=""
v10hash2=""
v10hash3=""
v9hash=""
v9diseasehash=""
v9checkpointhash=""
for abi in x86_64 arm64-v8a armeabi-v7a; do
    if [[ -n "${ORIGINAI_ONLY_ABI:-}" && "$abi" != "$ORIGINAI_ONLY_ABI" ]]; then continue; fi
    if [[ ",$abis," != *",$abi,"* ]]; then
        echo "Unavailable $abi" | tee -a reports/android.txt
        continue
    fi
    echo "Running $abi probe"
    device install --abi "$abi" "build/probes/$abi.apk"
    device logcat -c
    device logcat -b crash -c
    # A headless NativeActivity can finish before its first frame. Wait for
    # the probe's own completion record instead of the ActivityManager draw.
    device shell am start -n org.originai.probe/android.app.NativeActivity
    for i in {1..30}; do
        device logcat -d -s OriginAI:I > "reports/$abi-raw.txt"
        bash tools/filter-native-probe-log.sh "$abi" "reports/$abi-raw.txt" > "reports/$abi.txt"
        if grep -Fq "PASS abi=$abi " "reports/$abi.txt" || grep -Fq 'FAIL' "reports/$abi.txt"; then break; fi
        sleep 1
    done
    cat "reports/$abi.txt" | tee -a reports/android.txt
    device logcat -b crash -d > "reports/crash-$abi.txt"
    if grep -qE '>>> org.originai.probe|Process: org.originai.probe' "reports/crash-$abi.txt" ||
        grep -q 'FAIL' "reports/$abi.txt" ||
        [[ $(grep -cF "V8_AGENDA_OK abi=$abi " "reports/$abi.txt") != 1 ]] ||
        [[ $(grep -cF "V8_TRAIL_OK abi=$abi " "reports/$abi.txt") != 1 ]] ||
        [[ $(grep -cF "CAMP_OK abi=$abi " "reports/$abi.txt") != 1 ]] ||
        [[ $(grep -cF "WASTE_OK abi=$abi " "reports/$abi.txt") != 1 ]] ||
        [[ $(grep -cF "SOIL_V20_OK abi=$abi " "reports/$abi.txt") != 1 ]] || \
        [[ $(grep -cF "PROFICIENCY_V19_OK abi=$abi " "reports/$abi.txt") != 1 ]] || \
        [[ $(grep -cF "DEMAND_CARGO_V18_OK abi=$abi " "reports/$abi.txt") != 1 ]] || \
        [[ $(grep -cF "DIFFUSION_V17_OK abi=$abi " "reports/$abi.txt") != 1 ]] || \
        [[ $(grep -cF "SHELTER_V16_OK abi=$abi " "reports/$abi.txt") != 1 ]] || \
        [[ $(grep -cF "RATIONS_V15_OK abi=$abi " "reports/$abi.txt") != 1 ]] || \
        [[ $(grep -cF "AUTO_BARTER_V14_OK abi=$abi " "reports/$abi.txt") != 1 ]] || \
        [[ $(grep -cF "MEDICAL_AID_V13_OK abi=$abi " "reports/$abi.txt") != 1 ]] || \
        [[ $(grep -cF "INUNDATION_V12_OK abi=$abi " "reports/$abi.txt") != 1 ]] || \
        [[ $(grep -cF "V11_OK abi=$abi " "reports/$abi.txt") != 1 ]] || \
        [[ $(grep -cF "DICTIONARY11_OK abi=$abi " "reports/$abi.txt") != 1 ]] || \
        [[ $(grep -cF "V10_CHECKPOINT_OK abi=$abi " "reports/$abi.txt") != 1 ]] || \
        [[ $(grep -cF "V10_AUTONOMY_OK abi=$abi " "reports/$abi.txt") != 1 ]] || \
        [[ $(grep -cF "V10_RECORD_RESERVE_OK abi=$abi " "reports/$abi.txt") != 1 ]] || \
        [[ $(grep -cF "V10_OK abi=$abi " "reports/$abi.txt") != 1 ]] || \
        [[ $(grep -cF "V9_OK abi=$abi " "reports/$abi.txt") != 1 ]] ||
        [[ $(grep -cF "V9_DISEASE_OK abi=$abi " "reports/$abi.txt") != 1 ]] ||
        [[ $(grep -cF "V9_CHECKPOINT_OK abi=$abi " "reports/$abi.txt") != 1 ]] ||
        [[ $(grep -cF "V8_OK abi=$abi " "reports/$abi.txt") != 1 ]] ||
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
    current8=$(sed -n 's/.*V8_OK abi=[^ ]* .*hash=\([a-f0-9]\{64\}\).*/\1/p' "reports/$abi.txt" | head -1)
    test -n "$current8"
    if [[ -n "$v8hash" ]]; then test "$current8" = "$v8hash"; else v8hash=$current8; fi
    current8agenda=$(sed -n 's/.*V8_AGENDA_OK abi=[^ ]* .*hash=\([a-f0-9]\{64\}\).*/\1/p' "reports/$abi.txt" | head -1)
    test -n "$current8agenda"
    if [[ -n "$v8agendahash" ]]; then test "$current8agenda" = "$v8agendahash"; else v8agendahash=$current8agenda; fi
    current8trail=$(sed -n 's/.*V8_TRAIL_OK abi=[^ ]* .*hash=\([a-f0-9]\{64\}\).*/\1/p' "reports/$abi.txt" | head -1)
    test -n "$current8trail"
    if [[ -n "$v8trailhash" ]]; then test "$current8trail" = "$v8trailhash"; else v8trailhash=$current8trail; fi
    current9=$(sed -n 's/.*V9_OK abi=[^ ]* .*hash=\([a-f0-9]\{64\}\).*/\1/p' "reports/$abi.txt" | head -1)
    test -n "$current9"
    if [[ -n "$v9hash" ]]; then test "$current9" = "$v9hash"; else v9hash=$current9; fi
    current9disease=$(sed -n 's/.*V9_DISEASE_OK abi=[^ ]* .*hash=\([a-f0-9]\{64\}\).*/\1/p' "reports/$abi.txt" | head -1)
    test -n "$current9disease"
    if [[ -n "$v9diseasehash" ]]; then test "$current9disease" = "$v9diseasehash"; else v9diseasehash=$current9disease; fi
    current9checkpoint=$(sed -n 's/.*V9_CHECKPOINT_OK abi=[^ ]* .*hash=\([a-f0-9]\{64\}\).*/\1/p' "reports/$abi.txt" | head -1)
    test -n "$current9checkpoint"
    if [[ -n "$v9checkpointhash" ]]; then test "$current9checkpoint" = "$v9checkpointhash"; else v9checkpointhash=$current9checkpoint; fi
    now10=$(sed -n 's/.*V10_CHECKPOINT_OK abi=[^ ]* .*hash=\([a-f0-9]\{64\}\).*/\1/p' "reports/$abi.txt" | head -1)
    test -n "$now10"
    if [[ -n "$v10hash0" ]]; then test "$now10" = "$v10hash0"; else v10hash0=$now10; fi
    now10=$(sed -n 's/.*V10_AUTONOMY_OK abi=[^ ]* .*hash=\([a-f0-9]\{64\}\).*/\1/p' "reports/$abi.txt" | head -1)
    test -n "$now10"
    if [[ -n "$v10hash1" ]]; then test "$now10" = "$v10hash1"; else v10hash1=$now10; fi
    now10=$(sed -n 's/.*V10_RECORD_RESERVE_OK abi=[^ ]* .*hash=\([a-f0-9]\{64\}\).*/\1/p' "reports/$abi.txt" | head -1)
    test -n "$now10"
    if [[ -n "$v10hash2" ]]; then test "$now10" = "$v10hash2"; else v10hash2=$now10; fi
    now10=$(sed -n 's/.*V10_OK abi=[^ ]* .*hash=\([a-f0-9]\{64\}\).*/\1/p' "reports/$abi.txt" | head -1)
    test -n "$now10"
    if [[ -n "$v10hash3" ]]; then test "$now10" = "$v10hash3"; else v10hash3=$now10; fi
    current11=$(sed -n 's/.*DICTIONARY11_OK abi=[^ ]* .*hash=\([a-f0-9]\{64\}\).*/\1/p' "reports/$abi.txt" | head -1)
    test -n "$current11"
    if [[ -n "$dictionary11hash" ]]; then test "$current11" = "$dictionary11hash"; else dictionary11hash=$current11; fi
    current11world=$(sed -n 's/.*V11_OK abi=[^ ]* .*hash=\([a-f0-9]\{64\}\).*/\1/p' "reports/$abi.txt" | head -1)
    test -n "$current11world"
    if [[ -n "$v11hash" ]]; then test "$current11world" = "$v11hash"; else v11hash=$current11world; fi
    current12=$(sed -n 's/.*INUNDATION_V12_OK abi=[^ ]* .*hash=\([a-f0-9]\{64\}\).*/\1/p' "reports/$abi.txt" | head -1)
    test -n "$current12"
    if [[ -n "$v12hash" ]]; then test "$current12" = "$v12hash"; else v12hash=$current12; fi
    current13=$(sed -n 's/.*MEDICAL_AID_V13_OK abi=[^ ]* .*hash=\([a-f0-9]\{64\}\).*/\1/p' "reports/$abi.txt" | head -1)
    test -n "$current13"
    if [[ -n "$v13hash" ]]; then test "$current13" = "$v13hash"; else v13hash=$current13; fi
    current14=$(sed -n 's/.*AUTO_BARTER_V14_OK abi=[^ ]* .*hash=\([a-f0-9]\{64\}\).*/\1/p' "reports/$abi.txt" | head -1)
    test -n "$current14"
    if [[ -n "$v14hash" ]]; then test "$current14" = "$v14hash"; else v14hash=$current14; fi
    current15raw=$(sed -n 's/.*RATIONS_V15_OK abi=[^ ]* .*raw=\([a-f0-9]\{64\}\).*/\1/p' "reports/$abi.txt" | head -1)
    current15potable=$(sed -n 's/.*RATIONS_V15_OK abi=[^ ]* .*potable=\([a-f0-9]\{64\}\).*/\1/p' "reports/$abi.txt" | head -1)
    test -n "$current15raw" && test -n "$current15potable"
    if [[ -n "$v15raw" ]]; then test "$current15raw" = "$v15raw"; else v15raw=$current15raw; fi
    if [[ -n "$v15potable" ]]; then test "$current15potable" = "$v15potable"; else v15potable=$current15potable; fi
    current16=$(sed -n 's/.*SHELTER_V16_OK abi=[^ ]* .*hash=\([a-f0-9]\{64\}\).*/\1/p' "reports/$abi.txt" | head -1)
    test -n "$current16"
    if [[ -n "$v16hash" ]]; then test "$current16" = "$v16hash"; else v16hash=$current16; fi
    current17=$(sed -n 's/.*DIFFUSION_V17_OK abi=[^ ]* .*hash=\([a-f0-9]\{64\}\).*/\1/p' "reports/$abi.txt" | head -1)
    test -n "$current17"
    if [[ -n "$v17hash" ]]; then test "$current17" = "$v17hash"; else v17hash=$current17; fi
    current18=$(sed -n 's/.*DEMAND_CARGO_V18_OK abi=[^ ]* .*hash=\([a-f0-9]\{64\}\).*/\1/p' "reports/$abi.txt" | head -1)
    test -n "$current18"
    if [[ -n "$v18hash" ]]; then test "$current18" = "$v18hash"; else v18hash=$current18; fi
    current19=$(sed -n 's/.*PROFICIENCY_V19_OK abi=[^ ]* .*hash=\([a-f0-9]\{64\}\).*/\1/p' "reports/$abi.txt" | head -1)
    test -n "$current19"
    if [[ -n "$v19hash" ]]; then test "$current19" = "$v19hash"; else v19hash=$current19; fi
    current20=$(sed -n 's/.*SOIL_V20_OK abi=[^ ]* .*hash=\([a-f0-9]\{64\}\).*/\1/p' "reports/$abi.txt" | head -1)
    current_waste=$(sed -n 's/.*WASTE_OK abi=[^ ]* hash=\([a-f0-9]\{64\}\) .*/\1/p' "reports/$abi.txt")
    test -n "$current_waste"
    if [[ -n "$waste_hash" ]]; then test "$current_waste" = "$waste_hash"; else waste_hash=$current_waste; fi
    test -n "$current20"
    if [[ -n "$v20hash" ]]; then test "$current20" = "$v20hash"; else v20hash=$current20; fi
    device uninstall org.originai.probe
    count=$((count+1))
done
test "$count" -gt 0
if [[ -n "${ORIGINAI_REQUIRED_ABIS:-}" ]]; then test "$count" -eq "$ORIGINAI_REQUIRED_ABIS"; fi
