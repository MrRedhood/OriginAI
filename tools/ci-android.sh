#!/usr/bin/env bash
set -euo pipefail
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
export ANDROID_NDK_HOME="${ANDROID_HOME:?set ANDROID_HOME}/ndk/28.2.13676358"
if [[ ! -d "$ANDROID_NDK_HOME" ]]; then
    "$ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager" "ndk;28.2.13676358"
fi
bash tools/android.sh
