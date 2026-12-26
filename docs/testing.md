# Testing

Run from the repository root on Linux x86-64. Use Rust stable with rustfmt and Clippy, CMake 3.22+, Make, GCC with sanitizer runtimes, binutils and Python 3.11+. Cargo.lock fixes Rust dependencies. Python uses the standard library.

| Command | Evidence |
| --- | --- |
| `bash tools/check.sh` | Formatting, Clippy with warnings denied, CMake/CTest, cargo test, optimized Linux library and CLI, exported-symbol comparison, linked C11 consumer, Python smoke scenarios |
| `bash tools/sanitize.sh` | C++ unit suite under ASan, LSan and UBSan, JUnit in reports/native.xml |
| `python3 tools/scenarios.py --extended` | Uses the release CLI built by check.sh. Writes reports/extended.json |
| `bash tools/android.sh` | API 24 NDK builds, machine types and export lists for both ARM ABIs |
| `bash tools/package.sh v0.2.0` | After all builds, enforces Cargo version, verifies an extracted payload and archive checksum |

A traced sandbox can prevent LSan from examining threads. Run with ASAN_OPTIONS=detect_leaks=0 only when necessary and report that leak detection was skipped. CI runs with leak detection enabled. The sanitizer target covers C++ and its native test driver. Rust and the cross-language path are covered by functional tests.

## Reference and stress checks

Model 1 seed 12345, five_founders, no directives, 365 days gives SHA-256 `11096ee2957d05f7434e73ce435a28c0f2d9d1dfba023a434b83ca735b83cb11`. Rust and C consumers assert this vector. Python independently recomputes the digest from the emitted JSON. Investigate drift before accepting new vectors.

The model 1 extended suite uses generator seed 4486 and 16 full 32-year runs with 256 distinct directives and 24 checkpoint reloads each. It compares identical reruns, continuous execution, resume, validation and replay. It checks accounting at every checkpoint, invalid input rejection and a drought extinction fixture. Median wall time in nanoseconds includes CLI launch and JSON output for each direct full-horizon run. Treat this as a host trend metric only.

## GitHub Actions

- CI runs on every main push and supports manual dispatch. The reusable Android job builds the ARM targets and runs the test app for supported ABIs.
- Nightly runs at 02:37 UTC and supports manual dispatch. It extends the current founder simulation through the available horizon. No civilization-scale population model is present.
- Verify release candidate runs on version tags matching the Cargo version. It repeats mandatory checks and packages a private Actions artifact. No publication step exists.

A local pass does not establish a hosted pass. Check workflow conclusions for the exact commit. CI and nightly upload reports even after failures when available.

## Model 2 verification

The autonomous Linux reference for seed 12345 at 365 days is `17a7011fb430185a823933692e378ecfce038bb534024b850404880955e7dfea`. The C harness compares a continuous run and a save at day 31 followed by 334 queued days. It checks truncated input, buffer bounds, scheduling and duplicate rejection. Android compiles the same consumer into the probe.

The Rust suite contains 15 baseline tests and 14 additions covering trait-only differences, emotion and goal changes, fatigue, experience, protected memories, directed ties, local knowledge transfer, grief, forged IDs, conservation, ascension and extinction. A 512-command stream must match across budgets of 1, 7, 50 and 365, including serialization while paused. An annual contact trace checks that all 15 goals, both site tips and positive and negative cooperation responses occur. CTest checks copied input and output layouts and native priorities.

After check.sh, run `python3 tools/behavior.py --extended` for eight seeded autonomous 32-year runs with 128 orders and 12 incremental checkpoints each. Python recomputes the hash, checks both ledgers and response counts, compares continuous and resumed results, validates the final replay and writes reports/behavior-stress.json. Normal checks run three one-year scenarios. Reports also include Linux cohort measurements.

For a local Android run, build the ARM targets with tools/android.sh, add the Rust x86_64-linux-android target, then run `bash tools/build-probes.sh` with ANDROID_HOME, ANDROID_NDK_HOME, JDK 17 and Android build tools available. On an isolated test emulator run `bash tools/runtime.sh`. It clears emulator logs, installs the temporary probes, checks their output and uninstalls each successful probe. This script is for disposable test devices only.

## Model 3 tests and shared world
`bash tools/check.sh` runs the original mandatory suite plus v3 unit tests, the v3 C consumer and independent single-world shared-population benchmark repeat/hash gate for 5, 100, 1,000 and 10,000 entities. The first is canonical; all other worlds are labeled synthetic. Each benchmark advances 30 days, records actual process and simulation metrics, validates save/load hashes, and repeats on a fresh process. Results are in reports/v3-shared-world.json. No synthetic births enter canonical behavior.

The v3 unit suite covers monotonic identity and population, negative coordinates and cache bounds, travel duration/impassability, transactional ledgers, both detail transitions, weather and drought, injury/medicine, consent and reserved shelter/storage construction, interrupted file persistence, old-format compatibility, pristine migration, replay across budgets, canonical ascension and malformed snapshots. The same v3 C probe is linked into all three Android APKs; it verifies API length negotiation, rejection, health/knowledge, population, movement, construction, save resume and v3 hash. The runtime script requires both v3 and historical success logs for each advertised ABI, fails on crashes and checks common v3 hashes; API 24 linking is distinct from runtime API 30.

Hosted CI runs strict C++ address/leak/undefined behavior sanitizers unchanged. Local cloud sandbox may block LeakSanitizer's ptrace-based inspection. If it does, do not report leak checks as passed or disable that hosted gate. Exact local and hosted evidence are documented separately.

Nightly and release verification also execute the compiled release example v3_stress. It compares a 10,000-person shared-world trajectory over different seeded budgets and actual save/resume; tests four randomized spatial/focus scenarios and corrupt/truncated snapshots; exercises three full-horizon founder requests, including explicit unresolved-canon outcomes; and reports measured process RSS with bounds. Raw local output is checked in under docs/benchmarks; hosted workflows produce fresh reports.

Model 3 strategic travel tests verify valid consent, deterministic refusals without route overwrite, persistence and busy/null rejection. The C probe verifies the same assessment on a separate world, preserving the original model 3 fixture digest. Hosted API 30 CI expressly requires all three advertised ABI probes and rejects duplicate success records or explicit FAIL output. Other devices can use the runtime script without the exact-count environment parameter.

## Model 4 initial verification
Initial unified cognition tests cover copied C++ utility scores and invalid context, legacy snapshot byte/hash retention on the v3 path, explicit v4 upgrade, individual memories and directed co-located relationships, resource aid conservation, shared-world deterministic replay across work budgets and saves. Further tests exercise real route stages and owned-resource completion, bounded emotional changes, construction reservation/work, supply delivery, priority, retirement lease release, malformed duplicate-worker rejection and preservation of existing v3 construction when enabling model 4. The native CMake suite now exercises v4 integer utility directly alongside the legacy decision test, including invalid context and repeated exact inputs. These tests are not evidence for S2–S4 or 100k scalability until those implementations and measurements exist.

During the initial model 4 phase, the shared-world example accepts optional `v4` and the CI smoke harness runs 5, 100 and 1,000 actors for ten days twice, requiring save/reload and replay hash equality. The original v3 5/100/1000/10000 benchmark remains in the same gate and has unchanged trajectory hashes. These smaller model 4 scenarios are only an initial behavioral and scalability regression, not the complete mandatory mixed-tier 100k benchmark.

## v0.4 hierarchical candidate verification

Post-integrity local regression: 84 Rust tests (68 unit, 6 autonomy, 2 FFI, 8 simulation), strict Clippy, actual rehashed corrupted task/aggregate snapshot rejection, local observation of grief, event counts/reconciliation, S0–S4 and budget-1 resume, voluntary migration, exact inventory conservation and compact interruption/malformed-length tests. Native CMake adds the actual zlib stream test. Independent C v4 probe covers versioned copied layouts, worker/pressure validation, actual task/route/save/migrate behavior, exact split continuation and cross-ABI hash; the legacy probes remain required unchanged. Hosted CI tests API30 three ABI probes and newly attempts native API24 x86_64; actual hosted results must be verified. No physical-device result inferred from translation.

`python3 tools/hierarchical_bench.py --extended` runs 5/100/1000/10000/100000 individual fresh shared worlds for 30 days twice requiring exact hashes; extended 365-day cases and the exploratory 1m case report actual results and explicit failure. Existing v1/v2/v3 regression and long stress fixtures remain. `tools/check.sh` includes these v4 smoke scenarios without removing previous tests. Nightly/release execute extended benchmark orchestration. No unsupported sanitizer, worker-count or fuzzing result is claimed.

The [requirements matrix](requirements-traceability.csv) records every original SIM-0001–SIM-0200 requirement and its current status, source, dependencies, LOD, persistence, C API, tests, local evidence and limitations. Overlapping conceptual requirements share systems. The additional proposed 100 modules are not specified or approved; no invented entries.

Final local host check completed successfully on the post-integrity/cumulative-event candidate: 84 Rust regressions, all three C++ CTest tests, strict format/Clippy, independent C v1–v4 consumers, legacy v2/v3 hashes unchanged, new v4 C digest `e461d6dec0fb031f2704b198db3328fb2d9420003108558a6e24737ea60d91b0`, 5/100/1000/10000 mixed-tier smoke repeated. All three local native tests pass ASan/UBSan. Local LeakSanitizer reports its explicit ptrace restriction; hosted default `detect_leaks=1` gate remains mandatory and unchanged. The [standalone C benchmark host smoke](benchmarks/v040-native-c-consumer-local.json) provides actual local evidence.

## v0.5 local verification (candidate)

Actual post-genetics local host `tools/check.sh` completed: 100 Rust tests (84 unit +6 autonomy +2 FFI +8 simulation), 3 native C++ tests, strict format/Clippy, independent v1–v5 C consumers and exact legacy v2/v3/v4 fixture digests. The new v5 C digest is `dd817ad697bb5416955ad27f609c3dec35462c316d9750f59930ace631db70ae`. Tests exercise mutual independent adult choices/no preset founder pairs, one-sided/refusal/minor/kinship protections, voluntary guardianship and real conserved care, recent abuse safety gate, actual 252–294-day gestation and pregnancy loss, separate due-day child transaction and split save/replay, parentage/genome authority and forgery rejection, deceased caregiver replacement, age and senescence, atomic Year32 event with actual descendant surviving, compact v5 load/migration and exact v4 old compact preservation. Biological diversity mechanism and early-founder loss canon explicitly remain unresolved. Native C v5 probe contract, hash, copied records, guardianship, legacy rejection/migration and resumable save tested. New Android probes require V5_OK per ABI as well as all prior versions. Exact hosted CI is required before claiming Android v5 runtime. No physical-device results.

New `tools/family_bench.py` executes independent actual shared-world v5 population simulations, checks save/load and repeated hashes for 5, 100, 1000, 10000. Extended mode 30/365 days, optional real 100k attempt; stretch failure is reported. No artificial partner or birth quota; controlled unit fixtures establish actual birth transactions separately from ecological survival calibration.

## v0.6 local candidate verification
Actual final provisional host tools/check completed 118 Rust tests (102 unit +6 autonomy +2 FFI +8 simulation), 3 native C++ tests, strict format/Clippy, exact dynamic exported-symbol check and all independent v1–v6 C probes; prior v2–v5 digests unchanged; new v6 C digest 61f1f5b22350ef8bc880722681e6e3794b104a225289bdcf958ce0990b65ed73. Economy tests cover real primitive recipe mass, reservation/cancellation/capacity, voluntary multiday production and tool wear, actual byproducts/ownership/spoilage, building construction/repair/condition/demolition salvage and storage protection, generic crop seed/plant/grow/harvest/failure, actual water treatment/distribution/consumption/camp heat, atomic voluntary mixed raw/processed barter including refusal/capacity/expiry/death/cancel and deterministic split replay, checked v5→v6 migration and compact malformed snapshots. New C probe checks actual production/barter and older snapshot rejection/migration. Android probe now requires V6_OK across ABI; actual hosted results pending. No physical device claim. The actual repeated [v6 economy smoke](benchmarks/v060-local-economy-smoke.json) includes real settlement offers and completed work (not independent five-person duplication).

## v0.7 testing evidence (candidate)

128 Rust tests (112 unit + 6 autonomy + 2 FFI + 8 simulation) passed after the diplomacy integration, including actual independently elected councils, day-budget/reload equivalence, voluntary entry/exit and no instantaneous leader, ratified reserve policy changing real supply task needs, invalid child/nonmember interaction rejected, actual local teaching/shared practice and bounded practice history, distinct physically meeting leaders and two independent local ballots influencing existing voluntary migration, and compatible versioned migration. Strict Clippy passed. The independent compiled C v7 probe exercises real governance, separate treaty ratification, sized save buffers, wrong-version rejection and safe migration. Host hashes: governance `1601e26c089665d7fa5277ce478e649856b7abf1654705d4d9e641e73f81a1b8`, treaty `5a64edba06bd2a099bce030a6057d3209268a8c34e0d01b209b50254d2ed5178`. Native architecture and Android probes must agree and fail on missing/duplicate success markers. Prior ABI tests retained.

`cargo build --release --locked --example governance_world` then `python3 tools/governance_bench.py` executes real shared-world 30-day simulations with repeat/save/load hash assertions; medium and large runs require actual ballot activity. Extended scenario runs in nightly and release gates; 100k failures are reported as stretch failures, not discarded. Full hosted CI/nightly/release results require actual execution, not a configured workflow.
