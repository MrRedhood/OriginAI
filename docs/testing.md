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

## v0.8 candidate verification

Actual local fixtures exercise consenting spatial expeditions, physically returned observation archives, two comparative real material trials and independent validator, failed observation discrepancy and reserve cancellation/timeout, no invented science on v7 migration, versioned partial save/checksum, optional autonomous agenda with no manual survey command (real supply preparation), actual shortage task proposals, and optional actual walked footpaths with threshold/cost/decay, cap accounting, corruption rejection, reverse-edge identity and budgeted mid-day compact replay. The initial autonomous test caught a real off-by-one: preparation after daily survival capped supplies at the exact departure threshold, so next-day survival always depleted them. Corrected preparation to include a next-day unit; no forced consent. Dedicated C v8 fixture and required Android marker(s) exercise same functional behavior, old ABI fixtures retained. Full hosted CI and emulator evidence separate.
 
`cargo build --release --locked --example science_world` and `python3 tools/science_bench.py` provide measured repeat, persistence, actual survey and research records. At least 1k/10k synthetic shared worlds must have real returned observations; 100k stretch errors are explicitly captured. Extended tests included in nightly and candidate verification workflows; no public release implied.

Final local full check passed: 139 Rust tests (123 unit + 6 autonomy + 2 FFI + 8 simulation), 3 CTests, strict Clippy/format, independent older C fixtures and exact export whitelist. Required v8 C markers: manual `16c81b2a03df0fe550f0c237681f8aca330e2a588eb90354718ca33bd87c6b65`, autonomy `eb2154a8027f20f5d8a21a614b5660b04a2e33682b5928356de06487dede3dc5`, trail `403b7899e29ac1f9a74a259c386875d42087725aac3dfdd19ff2047220c97a79`. Trail native fixture uses actual consented travel offers: before walking there is no trail, after at least eight actual traversals terrain cost drops. The full local native sanitizer suite passed ASan/UBSan with leak detection disabled only for local sandbox compatibility; strict hosted ASan/UBSan/LSan stays mandatory. Actual Android results must come from exact hosted jobs.

## v0.9 actual local verification

158 Rust tests (142 unit + 6 autonomy + 2 FFI + 8 simulation), 3 CTests, strict Rust format/Clippy, exact exported C symbols, full local tools/check.sh success and old ABI fixtures retained. Real harvest decreases habitat/effective capacity without deleting stock, exact batched/lazy recovery and prior upgrade, actual human fictional environmental/local-contact illness progression, actual treatment/recovery and death index cleanup, raw-water gate and actual sanitation reservation/cancel/expiry/conservation. Version9 migration/strict checksums and partial replay. Two-slot tests actual rotation, corrupt fallback, entirely invalid files preserved, unsafe symlink, conflict and true concurrent lock Busy, pre/post rename interruption, mid-step recovery, invalid in-memory state and missing caller directory. Focused tests caught real intermittent lock Busy in full parallel tests; explicit guard Drop unlock followed by close resolves possible inherited file description delay. Two complete subsequent 157-test runs passed before one new footprint fixture; final full suite 158 passed including footprint exact byte count and preserved hash.

Independent native C actual hashes: v9 ecology/sanitation main `313e1829ba8cb5b11b50f99fdf7e69100db93acc5da1ba3e08a1d325e496a3bb`, fictional local disease `5774e88f5c49cc0ce7fa1d656d107893973c21fd80dc29afe9c335278d56f284`, checkpoint `b82ff7850379ab2fb9f30c07089c4fb1f7ed2094fa03e1157ba1c40e49c8e0bb`. Android NativeActivity probe uses app-private supplied internal data path for actual checkpoint testing, not privileged/external storage. Local ASan/UBSan passed 3 native CTests; strict hosted ASan/UBSan/LSan mandatory. Exact hosted CI still pending; no physical device claim.

Actual `resilience_world` benchmark 30-day 5/100/1k/10k shared-world repeated exact hashes and save/load, real ecological and health events, tier counters, work calls, p50/p95/p99, footprint, separate encode and load durations. Extended actual tests run via nightly/release gates. Private main workflow changes trigger explicit verification of extended/nightly and private candidate build gates; no publication or Git tag is created by these gates.

Standalone API24+ Java/JNI benchmark APK is separately packaged in private CI (no OriginFall integration). Native harness host boundary tests ran against current v9 shared library: 1000 people/two days, actual same hash across 4096 and 256 budgets (one vs 16 calls, 4084 work), 343887-byte compact, cancellation, invalid inputs, canonical founder fixture; host digest aec8f4f984ee70381e51658aa9ff73f1a058df256b853a55218b20823e8a6cc7. Java/Android APK compilation and emulator autorun remain pending actual hosted execution. The private verification gate checks API24 native x86_64 and API30 native x86_64 and translated ARM64/ARMv7 against current independently computed same host digest, not physical hardware. See [phone-only benchmark instructions](android-benchmark-apk.md).

## v0.10 actual local verification
171 normal Rust tests passed, one deliberately separate large 100k capacity fixture; 3 native CTests, strict formatting/Clippy, native C consumers and exports whitelist. Seven cargo tests cover independent decisions, multi-day travel, cancellation/lifecycle, capacity vs refusal, forged ledger, genuine local contact autonomy, repeated offer guard. Reserve persistence and canonical/old-schema rejection. Actual native C ABI10 hashes: cargo 24a15e678cc1d6d943169fed08f636d6681cf2b78bdde9a5fcde18b4dcb7de0b; autonomy 0d0d789f0cad091b2b5b8ead75d5ad6fe3219282d99a5ca047e89fb993734ea5; reserve 3929e5048e1fe8c151fbad5f534cf7024d8fa2006e83d6cbcf0c42b1aad8155a; checkpoint 006715b9132f468058ad2d0bf2312c07ab2665a3074da1a7c70da316d094ce5f. Prior native digests unchanged. APK parser 12 tests incl wrong ABI/reserve, stale process and conflict. Exact hosted v10 pending.

Separate optimized 100k live cap/reserve test passed: actual 100000 living -> extra spawn rejected -> retire one -> new ID100001 while prior identity retained, 100000 living. Total 172 actual Rust tests including separate fixture. [Cargo benchmark](benchmarks/v0100-local-cargo.json). Traceability: 5 narrowly verified, 112 partial, 83 not implemented.
Local sanitizer gate reported LeakSanitizer unavailable under sandbox ptrace; separately all 3 instrumented CTests passed with only leak detection disabled. Hosted strict ASan/UBSan/LSan gate retained unchanged. No claim of local LSan success.

## v0.11 targeted and host evidence
Seven new focused dictionary and checkpoint Rust tests passed, strict Clippy and format passed at candidate stage; actual old ABI10 100000/365 once again reached exact hash and dictionary save-load succeeds. Independent C consumer tests explicit wire count/preflight, short-buffer unchanged, old/new format rejection, corruption, recovery from invalid newer generation, plain-v10 isolation. Hash e3282753b164e6f7cfd18a815f1f33a2800097673062c44edb10b56fc7d2afd0. Actual host APK dual-format proof and 15 parser tests. Mandatory hosted v11 evidence pending; v10 exact all four hosted CI jobs verified.
Actual 178 normal Rust tests passed (162 unit, 6 autonomy, 2 FFI, 8 simulation), one additional separately executed optimized 100k lifetime-record reserve test passed: total 179 actual Rust tests. Three CTests, strict Clippy/format, exact exports and every legacy C probe retained. Independent second large actual atomic file roundtrip also exact; read measured JSON reports. 

## v0.12 focused local proof
Four true settlement tests: real autonomous founding with local observed resource and owned stock, independent co-located visitor/host decisions and refusal, actual 29-day vacancy/30-day abandonment/31-day reoccupation, inherited vacancy unknown founding date and forged state rejection. Two new migration/OAI12D tests and one independent dictionary12 checkpoint fallback. 185 regular Rust tests passed (169 unit+6 autonomy+2 FFI+8 simulation); separate large reserve fixture retained. Independent C ABI11 fixture hash a60540a4e71970858e5bdc26da02ff38d53a99ba53d713ab765349cf9c6efbb6. Real 100/1000/10000 shared worlds at 30/90 days repeated exact state and save/load. Standalone APK now explicitly ABI11/OAI12D, actual separate host benchmark; previous ABI10/OAI11D APK recorded historically. Hosted exact v0.12 pending.

Actual independent ABI11 APK host test 1000/2d 4084 work, 194008 OAI12D bytes, raw2506139, hash8e1db27428e5ec6c6b28a1056a779303af7f1350c99b96bdfe651f9885fad670 exact across 4096/256 budgets. Enabled optional mode 100/30 6394 work, exact persisted mode and hash212c403001e867313416d3ccd8c785e00fd931e35375e5a199a197ce89c90853, no settlements formed in that particular fixture (actual zero). Actual 17 parser regressions passed. 186 actual Rust incl separate100k reserve; 3 CTests, strict format/Clippy and all old C probes, full local check passed. Local ASan/UBSan3/3; LSan unavailable under sandbox ptrace; hosted strict unchanged.

## v0.13 focused actual tests
Three new tests prove actual lifecycle reclaims unused capacity while knowledge and stored materials remain, explicit non-authoritative reclaim leaves canonical JSON bytes/hash/partial replay exactly equal, live capacity unchanged and malformed living index rejected. Paired actual 100k/30 and 365 same hashes, raw and compact output lengths, work and roundtrip. Optimizations change capacity/derived validation only, no new ABI or format. Retain current native/Android mandatory tests.
Full current local suite tools/check.sh passed with 188 normal Rust tests (172 unit+16 integration), another separately executed optimized 100k reserve test, total189. 3 native CTests, strict format/Clippy, every earlier ABI probe and ABI11 APK host retained and matching, 17 parser regressions. Actual nightly memory benchmark fixed exact 100k/365 hash in mandatory extended gate. The measured weather cache candidate deliberately not shipped.

### v0.14 local inundation
Focused tests exercise actual seeded weather/terrain, direct movement and health, owned food converted to waste, crop failure/reservation and structure wear, offscreen split-budget replay, explicit old-format migration, checkpoint fallback and synthetic reserve. Independent C probe checks a real owned site/food fixture and stable compact restore. Shared-world benchmark repeats run in normal CI; extended runner includes 100k/30. Actual event counts may be zero in a small fixture; economic changes are not invented to force a positive benchmark.

The cold upgrade gate also rejects a queued day before a journal cursor exists, without altering the original save. The full first host gate passed 195 normal Rust tests and separately executed the 100k reserve test; the new queued-day regression passed in release and final strict Clippy passed. Native host C ABI12 and the independent benchmark harness verified real coastal stock accounting; 20 report-parser cases passed. Local C++ ASan/UBSan 3/3 ran with LSan off because this restricted environment cannot inspect it. Hosted workflow retains leak checking; latest APK evidence is pending.

Final release Rust suite after queued-day fix: 196 normal tests passed, zero failures, one separately executed 100k reserve test; exact final strict Clippy passed.

### v0.15 CLI
Five real CLI processes cover each domain, corruption/version rejection without overwriting, exact budget resume, old command compatibility, explicit synthetic flags and save/restore.

Real CLI process benchmark is mandatory at 1,000 inhabitants/10 days and extended to 30 days in Nightly/private candidate workflows. Measured 30-day one-call versus 15-call compact replay produced byte-identical 267,689-byte snapshots and the same state hash. This is not a low-end Android latency test.
Final package v0.15 release suite: 201 normal Rust tests passed, no failures (including five real CLI process regressions), one separately tested 100k reserve regression. Strict Clippy passed. The exact version's hosted checks are still pending until committed.

### v0.16 medical aid
Actual native C fixture found a natural injury/illness care event on day 13 using public APIs and genuine gathered stock, hash e16cbc70300962f7f02ce810b3a36717a48564ff47bfccac9fe0321ca6477ef7. Ten local health tests passed including actual success and refusal, one donor cannot give twice, prospect recheck after real intervening transfer, absent old-domain care, minor/dead/remote or medically needy donor gates, and retained event window. Eight named focused tests also cover explicit migration/queue and checkpoint integrity. Actual shared-world tests run repeated scenarios; independently recorded 10,000/30 produced 1,003 aid events by 620 donors and 100,000/30 produced 15,104 events by 9,337 donors, retaining 256 events and exact save/load hashes. Synthetic Medicine prep used real gathering, not injected state. Host-only.
Final actual v0.16 full tools/check.sh passed, strict formatting/Clippy, 212 regular Rust tests plus separately executed 100k reserve, three native CTests, all previous C and scenario gates, 22 parser cases, ABI13 real native and host benchmark fixtures, all repeated shared-world 1k/10k/100k reports. 100k/30 exact replay: 15,104 actual events, 9,337 distinct donors, 90,514 living, 27,723,599 compact bytes; deterministic hash in the machine report. Physical Android remains unverified.

An exact v0.14 standalone API30 CI attempt read a stale preceding ARM64 PASS while starting the ARMv7 probe, then failed before ARMv7 output appeared. Exact v0.15 CI and v0.14 nightly/release Android paths passed, confirming the successful native results were not a substitute for rerunning the failed job. The runner now retains raw logs but waits only for the requested ABI's PASS or a real failure, clears the crash buffer between runs, and still requires every exact marker once and all hash comparisons. Added actual stale-ABI parser regression.

### v0.17 optional autonomous barter
Eight actual barter-focused local tests passed including old manual transactions, actual independent proposals and later exchange, consent/refusal, changing needs, capacity, cancellation, provenance, reservations and no old-domain modification. Additional checkpoint and queue boundary tests passed. Independent C native public API scenario actual seed1 hash 312048f1e455c539dac3a8ac36048dc5b01065f2da469fd5cfc9d5dbbad79705, transfers 1 wood/1 stone, exact stock totals, no player offer or forced acceptance. Actual 10k shared-world 30d complementary prepared stock: 9,897 proposals,9,895 accepted,2 closed without exchange; 100k/30 hit explicit 10,000 automatic history cap (9,961 accepted,39 closed); both exact save/load hashes. These are deliberate balanced synthetic stock conditions, not calibrated general acceptance rates. No unlimited market or indefinite throughput claim.
Actual repeated shared-world benchmark archived: 1k/30 produced 1000 accepted; 10k/30 and 90 produced 9895 accepted after initial complementary ownership; 100k/30 produced 9961 accepted under explicit finite history cap. All repeat hashes identical and compact restores exact. No assumption of continuous markets or universal consent. Final strict Clippy and release 220 normal tests passed, one separately executed 100k reserve test. Added actual host fixture four scenarios/24 parser regressions.
Final actual package v0.17 full tools/check.sh exit0: 220 normal Rust tests, one separately executed 100k reserve, 3 CTests, full exported C ABI probes, all prior scenario gates, root ABI14 host four fixtures and 24 parser tests, stale ABI filter regression, all local repeat cases. No failures. Exact hosted verification starts after commit.

### v0.18 communal rations
Initial 42 selected release tests (including older migrations and at least nine directly relevant ration tests) passed; actual own supplies, local membership/remote/minor/capacity restrictions, reserved stock, real fallback, off default/old behavior, fictional untreated exposure path, potable sanitation reserve, actual bounded history, partial replay and checkpoint. Independent native C actual raw and processed-water fixture hashes a4504e2ff17465cb373b605bf10e9753295d1fc92e51b1c0d9b8ccf68ba8aa48 and 6fe678e21ca6d3abab4b3e097f45c5240dca1a8a01b0915435a8ac0f3afac93f. Actual 10k/30 and 100k/30 one-world benchmark 128 camps,308 independent accepted members, 1,071 food/1,035 raw water issued and consumed each; actual initial gathered/deposited 1,024 each, further existing deposits can be used, not free generation. Processed-water positive is tested separately through existing crafting and sanitation. No clinical or real water safety claim.
Final release 231 regular Rust tests and separately executed 100k reserve passed. Actual repeat 1k30,10k30,10k90,100k30 report exact identical state/restore hashes: 10k90 1,120 food and 1,071 raw water actually issued and consumed. 128 camps preparation is held constant, so counts are deliberately not tied linearly to total population. Host parser 26 tests plus stale ABI regression. v0.16 exact CI all four jobs green, eight actual API24/API30 APK reports archived; translated ARM is not physical ARM device verification.
Final actual package v0.18 full tools/check.sh exit0: 231 normal Rust tests plus separately executed 100k reserve; 3 CTests, exact ABI native probes including raw and processed ration results, all prior shared-world gates, five actual host benchmark scenarios, 26 parser checks and stale-ABI regression. Actual repeated shared-world rations archived. v0.17 exact CI all four green with ten actual API24/30 APK fixture reports; source archived docs/benchmarks/v0170-hosted-android-apk.json. Physical device still unverified.

### v0.19 shelter
Seven focused local release tests passed including actual real daily health protection/capacity exhaustion, damage and departure historical claim semantics, old policy preservation, migration/checkpoint/route regression. Controlled building-condition fixtures do not create a fictional benchmark building. Native public fixture and shared-world actual construction benchmark are separate gates. No physical-device or housing/real building safety claim.

Actual final release suite 236 regular Rust tests passed, no failures; strict Clippy passed. Native ABI16 fixture hash d9b9379b846be6380c52b250101a1d94fc05139e9d0c266cd6a8a797a7b2a81c, 4 latest daily claims and 12 protected person-days. Actual shared-world repeat benchmark with 30 prep and 10 active days: 128 real camp construction proposals, 68 actually built before policy, capacity272, 1,513 actual protected person-days and 135 latest-day claims for each 1k/10k/100k shared scenario with fixed site prep, all exact repeat/restore. Latest-day health recovery/exposure counters in this benign case zero; separate controlled actual health difference regression passed. No claim that health improved in every benchmark or full housing.
Final actual v0.19 full tools/check.sh exit0: 236 normal Rust tests plus separately executed 100k reserve, strict Clippy/format, native CTests3 and exact public ABI16 probe, all previous native and shared-world checks, six actual host fixture reports/28 parser tests and stale ABI log regression. Actual shelter repeat benchmark 1k/10k/100k exact. No failures. Hosted exact checks begin on commit.

### v0.20 actual validated survey diffusion
Three focused release tests passed for actual adoption and future survey effect, insufficient/lost access/no spend and exact old migration/hash, pending previous-generation recovery. Native strict C public fixture actual hash700b6c6e079b8afa7518902a3058a92536f8e831ec51c3ff7f709c63d6a92a20. Real two-settlement shared-world benchmark: actual independent source observers 6,3, validated research day21, carrier2 arrived day22, demonstrated day24, learner14 actual adoption day25, effective next day26; consumed exactly one real communal Fiber and Stone. Distinct future expedition returned actual one-day observation, completed. Repeat adoption hash98bb95925ede1000a3e2e2858c736d8c144a7b84b92e0618ac2d82b601ffeaad, compact10,063 bytes, save/load exact and split 7-work replay exact. This is an actual small functional science scenario, not evidence of mass population or universal technology adoption.
Structural traceability validation freezes exact canonical ID/name/requirement/distant-approximation fields for all 200 approved modules (SHA-256 e5990427c23299572831a11c168d998e35603af5adb9f14d6b6c2494f2775f92, unchanged since v0.5), checks status vocabulary/evidence fields and outputs exact status counts. It does not treat nonempty evidence strings as functional proof. The extra 100 unspecified proposed modules remain outside this ledger.
Final actual package v0.20 full tools/check.sh exit0, strict formatting/Clippy, 240 regular Rust tests plus separate 100k reserve, CTests3, full old/new C ABI probes and shared-world repeats, seven actual host benchmark scenarios, 30 parser tests, actual validated survey diffusion repeat and 200-module ledger validation. Exact v0.18 CI52005944323 all four green (12 actual APK fixture reports archived). No physical device or mass technology adoption claim.

### v0.21 observed-demand cargo
Actual three focused release tests passed (actual observed credit, real canceled/closed capacity/refusal and old domains), genuine native public fixture hash167a979af1951259af45aca5a0c62e8c14e0e01bb484bcec68192dc4c39604b9 credited4. Independent small shared two-settlement actual repeated benchmark: observed real need, Wood4 gathered/owned, day6 outbound, day7 delivered; task progress0→4, destination stock0→4, credit4, canceled cargo returns4 and credit0, canceled task gift independently delivered but credit0, independently refused fixture real and credit0. Exact restore and 1-work replay hash0ace403f56c42cfca31f337dc9536fa7e330036be3fd38db5e0962ea894e4c8d. No mass logistics scaling claim. Android report parser now handles fresh 1800-character base64 bounded chunks with SHA-256, rejects missing/reordered/conflicting/corrupt chunks, 33 actual parser tests; previous single-line format remains supported.

Final local v0.21 verification: complete `tools/check.sh` exited 0 on the staged source, including 244 regular Rust tests plus the separate 100,000-person reservation regression, strict formatting/Clippy, 3 native CTests, all eight actual host APK harness fixtures and 33 parser regressions. Hosted Android status must be checked against the exact committed tree.

Spatial19 focused repeat actual native C and local small shared-world benchmark: worked six real same-domain days before the paired job; experienced day8 vs generic day9, same materials/tool wear and real output. State hash cc70350b4ca2f6f75e5d904c699fe75c1201286abb742127a6de0cf5e4de0127. See docs/benchmarks/v0220-local-proficiency.json and raw local APK harness reports. The final full gate and hosted CI must pass before considering the corresponding evidence verified.

Spatial20 three actual focused release tests pass after fixing the real missing manufactured-material sink for Compost incorporated into soil. Actual native and paired repeat hash ff01cca82bd3216836914415a273412d64924f441657b378002d8bf98c5945cf. First crop 14 both; second 13 vs unchanged control14 with equal crop health97, fertility79 vs85. Actual ordinary Waste2→Compost2, amendment consumes1 and increases modeled fertility73→79, exact save/load and bounded step replay. See v0230-local-soil.json. Full gate and hosted proof tracked separately.

Exact v0.22 final local full gate and standalone 100k regression passed at 9ee27feedb06abc16c96c73f4d47602035f64170; hosted evidence separately tracked. Spatial20 full-gate initial strict lint exposed redundant unit expression; simplified match arm with identical behavior; repeat strict Clippy and 12 actual CLI tests passed.

Final v0.23 local full `tools/check.sh` exited 0: 252 ordinary Rust tests, separate actual 100,000-person reservation regression also exited 0, strict formatting/Clippy, independently includable public headers compile under strict C++20, three CTests, all prior/native ABI20 probes, ten actual host APK fixtures and 37 parser regressions. Actual v0.21/v0.22 hosted CI all four jobs passed; 18/20 distinct Android benchmark reports reassembled and checksum-verified in docs/benchmarks/v0210-hosted-android-apk.json and v0220-hosted-android-apk.json. Exact v0.23 hosted CI remains a separate gate.

## v0.24 regression evidence

The host gate writes the Rust test transcript and checks the eight distinct regression names cited by the five verified matrix rows. Empty, missing, failed or ambiguous test names fail the audit. A standalone run without `--rust-log` checks catalog structure only. Current source references and the 200 ordered canonical rows are checked independently of the simulation results. An incomplete 365-day hierarchical benchmark or a process failure now fails extended validation after saving diagnostics. The million-person attempt is a stretch test. Only the existing explicit population-limit rejection is tolerated as an unsuccessful outcome.

Local checks passed formatting, strict Clippy, 256 regular Rust tests, the separately invoked 100,000-person lifetime reserve test, all public headers, 2,037 symbol comparisons, C consumers through ABI20 and three C++ tests with ASan and UBSan. Local leak detection was disabled. The failed-crop counter regression previously panicked at the maximum unsigned value. A malformed export with a recomputed hash now returns BadSave.

Seed 1 with five founders, one camp and 50 gathered food units advanced 30 days. The native test observed 16 organic units, 25 exposure days and vegetation 842/1000. Partial save at work unit 137, reload and seven-unit continuation reproduce hash `b9580313a837677a96501cb15f3339f31725378fe38209f0e140f662ef8d0e95`. The paired Rust control verifies unchanged inventories, local damage, lower carrying capacity, later wet-day recovery, no retroactive charge, reservation accounting and rejection of inconsistent histories. The existing optional soil test still produces `ff01cca82bd3216836914415a273412d64924f441657b378002d8bf98c5945cf`. Android runtime checks require a separate waste marker and compare hashes for each exercised ABI.

### v0.24 unassisted settlement and ABI stress

With seed 12345, 1,000 synthetic adults and empty starting inventories, a camp formed independently on day 29. The paired control had no camp by day 30. The simulation with reserves produced hash `9e4d5ea0b4aa8f6db3ea091f2674d59b21cd952e45f6d0b8328a44d0bd243d7a` after 30 days in Rust and the C consumer. The Rust test also resumed from a partial day. Prior-version rejection, disabled-mode identity and invalid CLI settings are covered. This is a reproducible instance of autonomous founding, with no general claim about survival balance.

The updated local suite passed 259 Rust tests plus the separate 100,000-person regression. The deterministic C stress harness runs through 32 seeds, 3,200 inventory operations and 128 interrupted advancement checkpoints. Locally 865 operations succeeded and all 2,335 rejections preserved the entire state hash. Of 2,560 truncations and bit changes, 2,559 were rejected. One altered compressed representation decoded to the identical state. The compact format validates the decoded payload and world invariants. It does not promise unique compressed bytes. The harness fails on any changed decoded state, internal error, accepted truncation, budget overrun or divergence from uninterrupted execution.

### Citizen presentation handoff
The independent native C v20 consumer exercises canonical and synthetic
paged citizen views, legacy symbols, stored appearance seed, display name,
founder binding, invalid capacities, BUSY and unchanged state hash.
The host-only `tools/integration/citizen_snapshot_fixture.c` emits a
machine-readable fixture from real native calls: five founders and 32
synthetic residents, paginated with seven records per call. CI checks its
schema/count. This is presentation evidence, not a population benchmark
or a native Godot integration test.

Latest local host: 311 ordinary Rust tests passed (two existing ignored),
22 C executables passed, three CTests passed, strict Clippy and exports
comparison passed. Address/undefined behavior sanitizer tests passed;
LeakSanitizer in this environment failed due to ptrace restriction, so
local leak verification is unavailable and hosted leak checks remain
required. Actual Android and physical-device results are not inferred
from host checks.


### ABI20 camp preference calibration (host verification)

An empty-supply canonical regression exposed that automatic daily subsistence
kept inventories at zero at day boundaries while Study/Social repeatedly
outscored Supplies. The optional camp reserves policy now accounts for the
scarcer reserve's deficit rather than relying solely on the original general
Supplies utility. Existing consent, site assessment, spacing, calendar,
resource transactions, founding thresholds and save layout are unchanged.

Matched exact C ABI host scenarios (seeds 12345 and 1–11, canonical five
founders, no initial supplies, no external gathering or founding calls):
after 365 days the prior policy formed no camps; the corrected optional
policy formed 24 camps across all 12 worlds, first camp day 3–19. Each world
retained five living humans. All compact saves reloaded with identical
hashes. Twelve disabled-policy trajectories retained exact old state hashes;
twelve enabled trajectories replayed identically after a partial-day save
(budget 3, then repeated budget 31). These matched finite scenarios do not
guarantee founding or survival for arbitrary seeds.

An explicit synthetic shared world of 1,000 adults, seed 12345, 30 days,
retained 1,000 living humans in both runs. Prior camp policy: 12 sites and
hash `8b823ef4de8236033208b7c6c37f1796a3d96bedf27898ba50b95ab6acee8595`.
Corrected camp policy: 74 sites, first independently founded on day 3, hash
`59dcd9654111579e31c1628168fd04ef0083e4245638f5aa9dbf3342e5e8e55e`.
The C consumer's exact enabled-policy fixture asserts the new recorded
day and hash, not merely a range or a successful status. The new Rust
canonical regression tests all 12 seeds plus partial-day compact replay.
These are host-only functional measurements, not Android performance or
general large-world settlement balance.
