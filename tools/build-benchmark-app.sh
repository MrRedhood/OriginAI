#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
bin="${ANDROID_NDK_HOME:?}/toolchains/llvm/prebuilt/linux-x86_64/bin"
bt=$(find "${ANDROID_HOME:?}/build-tools" -mindepth 1 -maxdepth 1 -type d | sort -V | tail -1)
jar=$(find "$ANDROID_HOME/platforms" -name android.jar | sort -V | tail -1)
[[ -x "$bt/aapt" && -x "$bt/d8" && -f "$jar" ]]
src="$PWD/tests/android_bench"
out="$PWD/build/benchmark-apks"
work="$PWD/build/benchmark-app-work"
rm -rf "$work"
mkdir -p "$out" "$work/classes" "$work/dex"
# Use the native Android libraries built by ci-android.sh and build-probes.sh.
for triple in x86_64-linux-android aarch64-linux-android armv7-linux-androideabi; do
  case "$triple" in
    x86_64-linux-android) abi=x86_64; cc=x86_64-linux-android ;;
    aarch64-linux-android) abi=arm64-v8a; cc=aarch64-linux-android ;;
    armv7-linux-androideabi) abi=armeabi-v7a; cc=armv7a-linux-androideabi ;;
  esac
  libs="$work/lib/$abi"
  mkdir -p "$libs"
  cp "target/$triple/release/liboriginai.so" "$libs/"
  "$bin/${cc}24-clang" -std=c11 -O2 -shared -fPIC -Wall -Wextra -Werror -Wl,-z,defs -Iinclude \
    -DTEST_ABI="\"$abi\"" "$src/benchmark.c" -L"$libs" -loriginai -o "$libs/liboriginai_benchmark.so"
done
javac -source 8 -target 8 -encoding UTF-8 -classpath "$jar" -d "$work/classes" "$src/src/org/originai/benchmark/MainActivity.java"
mapfile -t classes < <(find "$work/classes" -name '*.class' | LC_ALL=C sort)
"$bt/d8" --min-api 24 --lib "$jar" --output "$work/dex" "${classes[@]}"
cp "$work/dex/classes.dex" "$work/"
key="$PWD/build/probes/test.jks"
[[ -f "$key" ]]
for abi in x86_64 arm64-v8a armeabi-v7a universal; do
  raw="$work/raw-$abi.apk"
  "$bt/aapt" package -f -M "$src/AndroidManifest.xml" -I "$jar" -F "$raw"
  if [[ "$abi" = universal ]];then
    (cd "$work" && zip -q "$raw" classes.dex lib/*/*.so)
  else
    (cd "$work" && zip -q "$raw" classes.dex "lib/$abi/"*.so)
  fi
  apk="$out/OriginAI-Bench-$abi.apk"
  "$bt/zipalign" -f 4 "$raw" "$apk"
  "$bt/apksigner" sign --ks "$key" --ks-pass pass:localtest "$apk"
  "$bt/apksigner" verify "$apk"
  "$bt/zipalign" -c 4 "$apk"
  "$bt/aapt" dump badging "$apk" | grep -F "sdkVersion:'24'"
done
# Genuine host oracle for emulator determinism checks, using identical scenario and JNI core.
cargo build --lib --release --locked
cc -std=c11 -O2 -Wall -Wextra -Werror -Iinclude "$src/benchmark.c" -Ltarget/release -loriginai -o "$work/host-benchmark"
cc -std=c11 -O2 -Wall -Wextra -Werror -Iinclude "$src/host_test.c" -Ltarget/release -loriginai -o "$work/host-test"
LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" "$work/host-test"
LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" "$work/host-benchmark" 1000 2 4096 > "$out/host-fixture.json"
LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" "$work/host-benchmark" 1 1 4096 > "$out/host-fixture-coastal.json"
LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" "$work/host-benchmark" 64 1 4096 > "$out/host-fixture-medical.json"
LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" "$work/host-benchmark" 8 1 4096 > "$out/host-fixture-barter.json"
LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" "$work/host-benchmark" 4 1 4096 > "$out/host-fixture-ration.json"
LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" "$work/host-benchmark" 12 1 4096 > "$out/host-fixture-shelter.json"
LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" "$work/host-benchmark" 21 1 4096 > "$out/host-fixture-diffusion.json"
LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" "$work/host-benchmark" 2 1 4096 > "$out/host-fixture-demand.json"
LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" "$work/host-benchmark" 3 1 4096 > "$out/host-fixture-proficiency.json"
LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" "$work/host-benchmark" 6 1 4096 > "$out/host-fixture-soil.json"
python3 -m json.tool "$out/host-fixture-soil.json" >/dev/null
python3 -m json.tool "$out/host-fixture-proficiency.json" >/dev/null
python3 -m json.tool "$out/host-fixture-demand.json" >/dev/null
python3 -m json.tool "$out/host-fixture-diffusion.json" >/dev/null
python3 -m json.tool "$out/host-fixture-shelter.json" >/dev/null
python3 -m json.tool "$out/host-fixture-ration.json" >/dev/null
python3 -m json.tool "$out/host-fixture-barter.json" >/dev/null
python3 -m json.tool "$out/host-fixture-medical.json" >/dev/null
python3 -m json.tool "$out/host-fixture.json" >/dev/null
python3 -m json.tool "$out/host-fixture-coastal.json" >/dev/null
(cd "$out" && sha256sum OriginAI-Bench-*.apk host-fixture*.json > SHA256SUMS)
