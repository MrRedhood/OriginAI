# OriginAI v0.1.0

**Mission — SURVIVE.** OriginAI is a private, offline, headless simulation engine for later integration with OriginFall. This first slice models five people gathering, resting, consuming food and water, responding to requests and reaching extinction or the Year 32 boundary. It has no UI or network service.

## Build and run on Linux

Use stable Rust with Cargo, CMake 3.22+, Make, a C compiler and a C++20 compiler. Cargo invokes CMake for the native decision library. Initial dependency fetch needs a populated Cargo cache or registry access. Once cached, builds can use --offline.

```sh
cargo build --release --locked
cli=target/release/originai-cli
"$cli" simulate --scenario five_founders --seed 12345 --days 365 --output results.json
"$cli" validate --input results.json
"$cli" replay --input results.json
"$cli" resume --input results.json --days 30 --output day395.json
```

Results double as versioned snapshots. Omit --output for JSON on stdout. Invalid input exits nonzero. Simulate accepts five_founders and the drought extinction fixture. Day zero is arrival. A year has 365 simulation days in v1. The horizon is 11,680 days. Resume takes additional days.

## Strategic directives

```sh
printf '%s\n' '[{"day":1,"founder":1,"action":"rest"},{"day":1,"founder":2,"action":"gather"}]' > orders.json
target/release/originai-cli simulate --scenario five_founders --seed 7 --days 10 --commands orders.json
```

Om refuses the first request because the group has no reserves. Commands are optional, use absolute future days and can also be supplied to resume. A founder makes the final decision.

## Verification

Run `bash tools/check.sh` with rustfmt, Clippy, binutils and Python 3.11+ installed. See [testing](docs/testing.md) for extended runs, sanitizers and release checks.

Read [architecture](docs/architecture.md), [canon](docs/canon.md), [API contract](docs/api-contract.md), [Android performance](docs/android-performance.md), [roadmap](docs/roadmap.md) and [current status](continuity.md). Only main is used. There is no published release or OriginFall dependency.
