# Android target and verification boundary

Target Android 7.0 (API 24) and newer on arm64-v8a and armeabi-v7a. Build from Linux x86-64 with Rust stable, CMake and Android NDK r28c.

```sh
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/28.2.13676358"
rustup target add aarch64-linux-android armv7-linux-androideabi
bash tools/android.sh
```

Cargo links through the NDK API 24 Clang wrappers. CMake uses the matching NDK toolchain and ABI. The decision module needs no C++ standard library. The shared libraries expose the v1 batch interface. Python is absent from Android runtime code.

## Device checks still required

1. Load each library on matching Android hardware or emulator, including API 24. Exercise the C ABI through a dedicated harness. Compare the 365-day digest against the Linux fixture and verify error handling.
2. On a device with about 3 GB RAM, record start-up cost, peak RSS, allocation churn, typical and tail tick time, heat and battery impact. Test backgrounding, process death and save recovery before integration. Linux timings do not establish these results.
3. Profile the per-day state clone and replay-on-load cost. Set budgets with the game before increasing entity counts.

The current simulation stores five people, fixed ledgers and a bounded log. There is no planetary grid. A planet of at least 10 trillion km² requires procedurally addressed chunks, persisted changes, capped active regions and aggregate simulation of distant populations. Design promotion and demotion tests for identity and conservation before adding terrain. Those systems are future work.
