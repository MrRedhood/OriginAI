#!/usr/bin/env bash
set -euo pipefail
bin="${ANDROID_NDK_HOME:?}/toolchains/llvm/prebuilt/linux-x86_64/bin"
bt=$(find "$ANDROID_HOME/build-tools" -mindepth 1 -maxdepth 1 -type d | sort -V | tail -1)
jar=$(find "$ANDROID_HOME/platforms" -name android.jar | sort -V | tail -1)
out="$PWD/build/probes"
mkdir -p "$out"
if [[ ! -f "$out/test.jks" ]]; then
  keytool -genkeypair -keystore "$out/test.jks" -alias probe -keyalg RSA -keysize 2048 -validity 30 \
    -storepass localtest -keypass localtest -dname "CN=OriginAI CI Probe" -noprompt
fi
export CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER="$bin/x86_64-linux-android24-clang"
cargo build --lib --release --locked --target x86_64-linux-android
for triple in x86_64-linux-android aarch64-linux-android armv7-linux-androideabi; do
  case "$triple" in
    x86_64-linux-android) abi=x86_64; cc=x86_64-linux-android ;;
    aarch64-linux-android) abi=arm64-v8a; cc=aarch64-linux-android ;;
    armv7-linux-androideabi) abi=armeabi-v7a; cc=armv7a-linux-androideabi ;;
  esac
  libs="$out/lib/$abi"
  mkdir -p "$libs"
  cp "target/$triple/release/liboriginai.so" "$libs/"
  "$bin/llvm-nm" -D --defined-only "$libs/liboriginai.so" | awk '{print $NF}' | LC_ALL=C sort | diff -u tests/exports.txt -
  "$bin/${cc}24-clang" -std=c11 -shared -fPIC -Wall -Wextra -Werror -Wl,-z,defs -Iinclude \
    -DTEST_ABI="\"$abi\"" tests/session.c tests/session_v3.c tests/session_v4.c tests/session_v5.c tests/session_v6.c tests/session_v7.c tests/session_v8.c tests/session_v9.c tests/session_v10.c tests/dictionary_v11.c tests/session_v11.c tests/session_v12.c tests/session_v13.c tests/session_v14.c tests/session_v15.c tests/session_v16.c tests/session_v17.c tests/session_v18.c tests/session_v19.c tests/session_v20.c -L"$libs" -loriginai -landroid -llog -o "$libs/libprobe.so"
  mkdir -p "$out/bench/$abi"
  cp "$libs/liboriginai.so" "$out/bench/$abi/"
  "$bin/${cc}24-clang" -std=c11 -Wall -Wextra -Werror -Iinclude -DTEST_ABI="\"$abi\"" \
    tests/benchmark_v4.c -L"$libs" -loriginai -o "$out/bench/$abi/originai-bench"
  "$bt/aapt" package -f -M tests/android/AndroidManifest.xml -I "$jar" -F "$out/raw.apk"
  (cd "$out" && zip -q raw.apk "lib/$abi/"*.so)
  "$bt/zipalign" -f 4 "$out/raw.apk" "$out/$abi.apk"
  "$bt/apksigner" sign --ks "$out/test.jks" --ks-pass pass:localtest "$out/$abi.apk"
  "$bt/apksigner" verify "$out/$abi.apk"
done
