# Android target and verification boundary

Target Android 7.0 (API 24) and newer on arm64-v8a and armeabi-v7a. Build from Linux x86-64 with Rust stable, CMake and Android NDK r28c.

```sh
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/28.2.13676358"
rustup target add aarch64-linux-android armv7-linux-androideabi
bash tools/android.sh
```

Cargo links through the NDK API 24 Clang wrappers. CMake uses the matching NDK toolchain and ABI. The decision module needs no C++ standard library. The shared libraries expose both batch and session interfaces. Python is absent from Android runtime code.

## Physical device checks still required

1. Load each library on matching Android hardware or emulator, including API 24. Exercise the C ABI through a dedicated harness. Compare the 365-day digest against the Linux fixture and verify error handling.
2. On a device with about 3 GB RAM, record start-up cost, peak RSS, allocation churn, typical and tail tick time, heat and battery impact. Test backgrounding, process death and save recovery before integration. Linux timings do not establish these results.
3. Profile the per-day state clone and replay-on-load cost. Set budgets with the game before increasing entity counts.

The current simulation stores five people, fixed ledgers and a bounded log. There is no planetary grid. A planet of at least 10 trillion km² requires procedurally addressed chunks, persisted changes, capped active regions and aggregate simulation of distant populations. Design promotion and demotion tests for identity and conservation before adding terrain. Those systems are future work.

## Android runtime harness

The CI emulator uses API 30 Google APIs on x86-64. Separate NativeActivity APKs package one ABI each, including an NDK C probe linked to liboriginai.so. The workflow exercises every advertised supported ABI, requires at least one run and fails on missing success output, digest mismatch, native crashes or nonzero exits. Unsupported ABIs are recorded separately. An ARM run on this emulator uses translation. It cannot establish physical ARM performance. API 24 is a build target until a matching device is tested.

Each ADB command is time-limited. The test starts without waiting for a UI frame and polls the native completion record. The Android result log includes the compile-time ABI, steady-clock duration of the complete C probe, process peak RSS and state hash. The save/load exercise is in memory. The harness does not test filesystem durability under OS process death. See continuity.md for execution evidence.

## Verified emulator run

[GitHub Actions job 160639755467](https://github.com/MrRedhood/OriginAI/actions/runs/51956186779/job/160639755467) used API 30 on an x86-64 emulator. Each single-ABI APK loaded the engine, tested the C interface, paused a 365-day simulation after 31 days, checked malformed input, restored the queued 334 days, and repeated the simulation continuously. Every probe returned the same SHA-256 as Linux, `17a7011fb430185a823933692e378ecfce038bb534024b850404880955e7dfea`. No probe crash was detected.

| ABI | Execution mode | Whole probe ms | Peak process RSS KiB |
| --- | --- | ---: | ---: |
| x86_64 | Emulator guest ISA | 10.237 | 113,276 |
| arm64-v8a | ARM translation | 258.744 | 133,188 |
| armeabi-v7a | ARM translation | 387.279 | 123,140 |

These are single observations from the named run. Elapsed time includes the C test workload and snapshot validation. RSS includes the Android app process and runtime. Neither metric isolates the engine or predicts physical device performance.

## Linux measurements for v0.2.0

Local release build on Linux x86-64. Three fresh processes per size, 120 warm-up days, median elapsed time for the following 365 days. Peak RSS is the maximum Linux VmHWM across the three complete processes. Times exclude initialization, warm-up, save and load. The benchmark shared the host with builds. Times vary with load.

| Active NPCs | Independent five-person worlds | Median ms for 365 days | Peak RSS KiB |
| ---: | ---: | ---: | ---: |
| 5 | 1 | 1.795 | 1,276 |
| 100 | 20 | 46.395 | 1,468 |
| 1,000 | 200 | 890.034 | 2,808 |
| 10,000 | 2,000 | 10,500.424 | 15,524 |

This measures a batch of isolated simulations. IDs, food, knowledge and relationships are local to each world. No connected 10,000-person graph or million-person scaling result is implied. Extended checks time 365 days after warm-up. They enforce retained memory and edge limits and flag process RSS growth of 4,096 KiB plus one KiB per actor or more. This regression guard complements native sanitizers.
