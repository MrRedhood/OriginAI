# OriginAI v0.1.0 continuity

Private MrRedhood/OriginAI, main only. OriginFall remains separate. No version tag or public release has been created.

## Implemented and tested locally

- Rust authoritative state, stable founder IDs, one-day transactions, SplitMix64, bounded ordered requests, C++20 gather and rest decisions, response events, hunger and thirst, conservation, extinction and the intact-founder Year 32 transition.
- Versioned JSON save/load, replay validation, deterministic SHA-256, CLI and independent Python validation. Linux reference seed 12345 ends day 365 with five living humans and 1,825 units consumed per resource.
- Rust unit and integration tests (15), C++ CTest, linked C11 ABI fixture, Clippy and formatting. ASan and UBSan passed for native tests. Local LSan could not run under tracing.
- Extended validation covered 16 full horizons, 4,096 randomized orders and 384 checkpoint reloads plus a one-year reference and a drought fixture.
- NDK r28c cross-compilation at API 24 for ARM64 and ARMv7, ELF and symbol checks, and local Linux/Android candidate packaging with checksum verification.

## Verified on GitHub Actions

[CI run 51948528713](https://github.com/MrRedhood/OriginAI/actions/runs/51948528713) passed on engine commit 97bebae1e3f84868a372ba1c43c3fb623b871e01. Logs confirmed 15 Rust tests, CTest, the linked C consumer, CLI scenarios, the native address, leak and undefined behavior checks, and report upload. The Android push check was added after that run.

## Implemented but not verified

For later pushes, check the CI conclusion for that exact commit. The scheduled nightly trigger and tag-triggered release workflow have not been exercised. Android runtime, cross-device replay and resource use are unverified.

## Partially implemented

Basic needs and agency cover gather and rest only. The C ABI is batch-only. Saves use atomic replacement and full replay verification. There is no backup rotation or migration. Renewal starts bounded regeneration but the founder-only world immediately reaches zero biological humans. There are no later regeneration ticks in this scenario.

## Not implemented

Births, relationships, emotional simulation, genetics, additional generations, civilization-scale systems, map chunks, detail levels, Android integration and a persistent native session API.

## Blocked

Canon does not specify what happens if only some founders survive to Year 32 or how the genetic bottleneck is overcome. Do not silently choose either outcome. Physical Android verification needs appropriate device access.

## Future work

Follow docs/roadmap.md. Keep Rust as sole authority, C++ as bounded proposal logic, and Python as development tooling. Preserve the v1 ABI and hash fixtures. Test changes on main before considering integration.
