# OriginAI v0.2.0 continuity

Private MrRedhood/OriginAI, main only. OriginFall is untouched. No release tag or publication.

## Verified baseline

Commit 99d83f59ce15ba18e8ddd53e6e81a3923cc38823 and [CI 51948726417](https://github.com/MrRedhood/OriginAI/actions/runs/51948726417) were confirmed before development. A local rerun passed all 15 Rust tests, CTest, the C consumer, CLI, both ARM builds and 16 full-horizon scenarios. V1 JSON, batch ABI, command syntax and SHA-256 remain available.

## Implemented and tested locally

- Model 2 runs through World::autonomous or the CLI flag --model 2. It shares the existing Rust transaction, clock, ledger, extinction rule and intact-founder ascension. Only Rust commits state.
- Seeded personality, ten emotions, bounded memory and sparse directed edges affect a C++20 utility planner. Decisions include purposes, reasons, competing scores and directive responses. Contact, warnings, tips, assistance, skill and shelter have simulation effects.
- Budgeted session advancement, C storage lifecycle, snapshot validation, pending work and deterministic replay passed tests. The 365-day reference with seed 12345 has five survivors, 2,411 messages and 1,825 units consumed per resource.
- All 29 Rust tests, C++ tests, both C consumers, Clippy, formatting and CLI checks passed. Local native ASan and UBSan passed. Local leak detection requires an untraced environment.
- Eight 32-year autonomous runs passed with 1,024 randomized directives, 96 checkpoints and memory checks. The largest workload held 2,000 independent worlds. See docs/android-performance.md for measurements.
- API 24 builds for ARM64, ARMv7 and x86-64, signed test-only APKs and private candidate packaging passed local checks.

## Verified on GitHub Actions

[CI 51956186779](https://github.com/MrRedhood/OriginAI/actions/runs/51956186779) passed on f12cf72c44b758ab898a4144a3f940764bd3f11a. All 29 Rust tests, native tests and sanitizer checks including leak detection passed. The API 30 x86-64 emulator ran the x86-64, ARM64 and ARMv7 probes. The two ARM probes used binary translation. All three matched the Linux reference after checkpoint restoration. See docs/android-performance.md for timings and process memory.

## Resolved validation issues

The [first v2 run](https://github.com/MrRedhood/OriginAI/actions/runs/51951001003) passed Linux CI and Android builds. Its emulator could not allocate the default data partition. A [second run](https://github.com/MrRedhood/OriginAI/actions/runs/51952695163) passed 29 Rust tests and native sanitizers but the emulator still required 7.2 GiB despite a smaller requested size. The emulator now uses a separate disposable runner with no build-time NDKs. The [fresh-host run](https://github.com/MrRedhood/OriginAI/actions/runs/51953693419) booted API 30 and advertised x86-64, ARM64 and ARMv7. It timed out waiting for a first frame on the headless activity. Tests now wait for the native result and bound ADB calls.

## Implemented but not yet verified

Scheduled nightly and version-tag release execution remain unverified. The API 24 minimum is a build target. API 24 execution, hardware ARM performance and filesystem recovery after process death still need device testing.

## Partially implemented

World size stays fixed at five. Each work unit processes a full five-person day. Only the latest decision and communication round are retained in detail. Goals, discrete locations, skills and shelter use a simplified model. Full replay validation grows with elapsed days. Positive emotions and skills may saturate. No physical Android performance measurements are available.

## Not implemented

Connected large populations, procedural chunks, richer settlement systems, romance, reproduction, later generations and OriginFall integration.

## Blocked

No canonical resolution exists for partial founder losses before Ascension or the genetic bottleneck. Preserve the UnresolvedCanon guard. With no descendants, simultaneous Ascension leaves no biological humans and ends the simulation after the first Renewal regeneration step.

## Future work

Follow docs/roadmap.md. Prioritize low-memory ARM hardware validation, variable-size neighborhoods and persistence fault tests before integration.
