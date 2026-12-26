#!/usr/bin/env bash
set -euo pipefail
bin="${ANDROID_NDK_HOME:?set ANDROID_NDK_HOME}/toolchains/llvm/prebuilt/linux-x86_64/bin"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$bin/aarch64-linux-android24-clang"
export CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER="$bin/armv7a-linux-androideabi24-clang"
export CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER="$bin/x86_64-linux-android24-clang"
for target in aarch64-linux-android armv7-linux-androideabi x86_64-linux-android; do
    cargo build --locked --release --lib --target "$target"
    lib="target/$target/release/liboriginai.so"
    case "$target" in
        aarch64-linux-android) machine=AArch64 ;;
        armv7-linux-androideabi) machine=ARM ;;
        x86_64-linux-android) machine="Advanced Micro Devices X86-64" ;;
    esac
    "$bin/llvm-readelf" -h "$lib" | grep -E "Machine: +$machine$"
    "$bin/llvm-nm" -D --defined-only "$lib" | awk '{print $NF}' | LC_ALL=C sort | diff -u tests/exports.txt -
done
