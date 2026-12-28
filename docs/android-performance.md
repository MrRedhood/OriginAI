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

## Model 3 shared-world local release benchmark (not Android)
Use `cargo build --release --locked --example shared_world` then `python3 tools/shared_world_bench.py`. The script launches independent fresh processes, each containing one shared world; reports hash, resident high-water mark before/after JSON save/restore, active S0/S1 counts, loaded and modified chunks, pending-day work, elapsed time, throughput, and save size. Seed 12345, 30 days, maximum 1,000 actor/day-boundary units per call. Larger populations start in connected neighboring passable chunks, not independent five-person worlds. The explicit 100,000-person case is a stretch, not asserted as a verified target. S2–S4 are absent, so aggregated population is zero. Host timings include contention and do not estimate Android frame time. Actual measured data follows.

Do not mistake the Android v3 C probe (small workloads) for a 10,000-NPC Android benchmark. API 30 x86-64 emulator runtime and any ARM-translated execution are not physical ARM measurements. Neither establishes the 3 GB or Android 7 target. Direct API 24 runtime remains pending. Historical v0.2 observations above refer only to the previous baseline.

### Local x86-64 candidate, seed 12345, 30 days

| Starting humans | Living | S0 / S1 | Wall seconds | Peak process KiB incl. save/load | Cached / modified chunks | Save bytes |
|---:|---:|---:|---:|---:|---:|---:|
| 5 | 5 | 5 / 0 | 0.000052 | 1664 | 1 / 1 | 10715 |
| 100 | 100 | 100 / 0 | 0.001715 | 2056 | 4 / 4 | 205940 |
| 1000 | 1000 | 272 / 728 | 0.033591 | 5772 | 32 / 32 | 2068976 |
| 10000 | 9710 | 272 / 9438 | 0.476776 | 43704 | 128 / 317 | 20996276 |

All four repeated state hashes agree and each saved/restored hash matches; exact metrics, throughput, work counters and 64-character hashes: [local shared world JSON](benchmarks/v030-local-shared-world.json). The 10,000-human case uses 295,427 actor steps; 290 die over 30 days. Streaming state hash and bounded snapshot serialization reduce process peak without changing the state hash or serialized format. Max serialized size 96 MiB; allocation and over-cap writes fail. No claim of 100,000 save support.

[Local stress evidence](benchmarks/v030-local-stress.json) verifies 10,000 per run across two separately executed single worlds with different budgets and eight partial save/reloads; same hash and actor count. Four randomized 100-person 60-day scenarios change focus and route; 256 deliberate bit mutations and 28 truncations were rejected. Long tests completed through day 11,680 on seed 41; seeds 7 and 12345 reached day 11,679 with partial founder loss, so the canon safeguard refused the unresolved boundary. No artificial founder recovery.

## Initial local model 4 smoke (not the final population benchmark)
[Machine-readable initial cognition smoke](benchmarks/v040-unified-cognition-smoke.json): independent fresh Linux processes, each one authoritative v4 world, seed 12345, ten days, individual S0/S1 only. 5, 100 and 1,000 requested actors actually advanced and loaded saved snapshots; repeat state hashes matched. This is intentionally not directly comparable to the prior v3 30-day population benchmarks; cognition and fidelity differ and no physical phone was tested.

## v0.4 final local hierarchical measurement

Actual independent Linux x86-64 shared-world runs, seed 12345, one worker, work budget 4096. Cohort count below is surviving population with reduced cognition in S2/S3/S4; identities and daily survival remain individual. Times include simulation only unless noted. Raw/compact saves, CPU, exact state hashes, S0–S4, cache/task/settlement/region and work counters are in [machine-readable evidence](benchmarks/v040-local-hierarchical.json). No physical-phone performance is established.

| Initial | Days | Living | S2–4 | Simulation s | Peak sim KiB | Peak whole KiB | Compact bytes | Save/load ms |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 5 | 30 | 5 | 0 | 0.0002 | 1824 | 2304 | 3599 | 0.4/0.5 |
| 100 | 30 | 100 | 0 | 0.0033 | 2052 | 2776 | 38523 | 3.8/6.5 |
| 1000 | 30 | 1000 | 0 | 0.0452 | 3820 | 6148 | 345225 | 38.0/278.0 |
| 10000 | 30 | 9770 | 9470 | 0.8313 | 22068 | 43308 | 3379900 | 387.1/1030.7 |
| 100000 | 30 | 90420 | 89945 | 11.0601 | 207404 | 417196 | 34998325 | 5030.2/8437.2 |
| 5 | 365 | 5 | 0 | 0.0040 | 1852 | 2348 | 5130 | 1.0/1.0 |
| 100 | 365 | 37 | 0 | 0.0653 | 2136 | 2968 | 71443 | 6.1/13.6 |
| 1000 | 365 | 98 | 0 | 0.3836 | 4508 | 7632 | 668779 | 115.0/511.5 |
| 10000 | 365 | 448 | 430 | 4.7594 | 26824 | 53344 | 6207181 | 617.7/1612.2 |
| 100000 | 365 | 3356 | 3311 | 37.5297 | 244796 | 501768 | 60173122 | 5693.2/10009.5 |

100k/30-day exact repeated hash `aeba54adbf4f80785b7644179bdcd3b8b34f91d1bcbb9c720fcf7e03b3bc2e55`. 2,851,425 actor updates, 2,942,229 aggregate work units, 128 settlements, 75 regions, 128 cached/3141 modified chunks, 128 routes, 341,719,899 raw bytes to 34,998,325 compressed bytes. The 1m stretch was actually attempted and explicitly rejected at the 100,000-record limit; do not claim million-person scalability. No mandatory phone memory target claim. High 365-day synthetic mortality is an observed scarcity workload and needs calibration before production.

### Standalone native Android benchmark (no OriginFall integration)

The CI artifact `originai-standalone-native-benchmarks` contains ABI-matched `originai-bench` and `liboriginai.so` built against Android API24 for x86_64, arm64-v8a and armeabi-v7a. Download/extract it under `build/probes/bench` in the checkout. On an authorized ADB-connected device with developer debugging enabled run:

```sh
bash tools/android-benchmark.sh arm64-v8a 1000 30 4096 1
```

Select the actual device ABI, choose population 5–100000, days 1–365, budget 1–1000000, worker count 1. The script copies binaries to a unique test directory, captures device properties, runs native C API workload (without the additional settlement setup of the richer Rust scenario), writes JSON latency median/p95/p99/max and resource/time/hash/save/load measurements, then removes its test files. Only use an authorized shell/device. The tool measures process peak RSS, not detailed native heap or battery telemetry. The same C consumer passed on local Linux. API24/API30 hosted emulator execution results are pending, and actual physical 3 GB-device verification remains blocked until hardware is available.

### Exact v0.4 CI f9ca05f9, run 51974466501

API24 native x86_64 v4 probe 7.614660 ms, 43,172 KiB process peak; API30 x86_64 13.428876 ms / 112,652 KiB, translated ARM64 564.406 ms / 148,356 KiB, translated ARMv7 932.221060 ms / 122,716 KiB. All match v4 digest e461d6dec0fb031f2704b198db3328fb2d9420003108558a6e24737ea60d91b0 and preserve v2 and v3 digests. Standalone native 1,000-person 10-day budget4096 workload: API24 median/p95/p99 6.01486/8.25807/8.25807 ms, peak7180 KiB, save311458 bytes, save194.17909 ms/load177.45076 ms. API30 median/p95/p99 44.914469/68.301430/68.301430 ms, peak9428 KiB, save311458 bytes, save650.136306 ms/load436.064057 ms. Repeated cross-API hash d7b6fdcac23f87bc6271fdfdea00b49f3e8892fda1bbee991a742dbd03968e08. All are emulator measurements, not a physical-phone or game-FPS result.

### Model 5 local actual family workload
[Machine-readable final local repeated smoke](benchmarks/v050-local-family-smoke.json) measures 5/100/1,000/10,000 person shared worlds, 10 days, work budget4096, one worker. First-run 10,000 case 391.928 ms simulation, whole-process peak53,080 KiB, compact save4,029,113 bytes, exact repeat/reload digest 2157aa89d38f4290c98513b185d0cf7e1c0d879d0cbe97192851c4eedaf4cb71. All smoke sizes survived this short interval. Extended final 30/365-day runs are separately orchestrated. Controlled actual birth/gestation/mortality fixtures verified; severe synthetic scarcity and no predefined couples may yield few births. No demographic calibration or physical-device claim.

Actual completed final v5 extended local [JSON](benchmarks/v050-local-family-extended.json), exact code of v0.5 candidate: repeated 5/100/1000/10000 shared worlds at 30 and 365 days and actual 100,000 at 30 days all had matching repeat and save/load hashes. 10,000/365-day natural scarcity scenario actually produced one child, 53 pregnancy losses and 491 living, 6.372 s sim, 66,336 KiB whole peak, compact7,805,573 bytes. 100,000/30 days living90,259, 13.9188 s sim, whole peak524,104 KiB, compact45,556,609 bytes, exact repeated hash a58a575ddf50f33e000b201b506bb503eb379d65749c97f13583eb6f0405497d. The actual 100,000/365-day v5 stretch failed with explicit Capacity (the benchmark did not localize stage); not silently skipped or treated as success. Preserve limits and diagnose before claiming long-horizon scalability. These are Linux host results, not physical Android; poor synthetic survival is actual severe scarcity, not calibrated demographics.

Exact v0.5 [hosted CI 51977663871](https://github.com/MrRedhood/OriginAI/actions/runs/51977663871) succeeded on all four jobs. V5 actual native API24 x86_64 probe 11.235647ms / 42,992 KiB; API30 x86_64 15.006971ms / 113,648 KiB; translated ARM64 594.926038ms / 149,644 KiB and translated ARMv7 1,184.835084ms / 123,488 KiB. Each matches dd817ad697bb5416955ad27f609c3dec35462c316d9750f59930ace631db70ae; prior ABI digests unchanged. These are test-probe measurements on stated emulators, not full-game performance, native physical ARM, or 3 GB certification.

### V6 actual local shared-world production workload
[Actual repeated economy smoke JSON](benchmarks/v060-local-economy-smoke.json), Linux host x86-64, seed12345, one worker, budget4096, ten days. 100 initial synthetic residents established 12 settlements, 36 proposals and all 36 finished actual jobs; 1000 residents 125 settlements/367 proposals/363 finished; 10,000 residents 128 settlements/350 proposals/344 finished, simulation447.793775ms and exact repeat/reload digest 6b6c6bb811a22f9768eee90d5b3ae6987d177ff61dd718238356881f4e48489c. Real local gathers/deposits preceded the proposals. Canonical five remain unscripted, no forced work. Extended 30/365 and 100k attempt separately measured; no physical phone or full-game FPS claim.

Actual completed v6 [extended JSON](benchmarks/v060-local-economy-extended.json), exact committed v6 code: repeated 5/100/1000/10000 shared worlds on 30/365 days plus actual 100k/30 all state hashes and save/reload matched. 10k/365 492 living and 350 completed jobs, simulation 8.6311 s, whole peak 67,480 KiB, compact7,895,085 bytes, digest e7c83c42ac71c9a8bd5e93052c1fa121cc55c3414aeb6978fb4e7b9631f14e47. 100k/30 living90,256,128 camps,336 completed jobs, simulation17.2535 s, peak525,840 KiB, compact46,310,215 bytes, hash 837d53c76c86a50b8d4dc90cd7eaa714d8262362b2af521d899eff819cb17de7. Actual 100k/365 failed explicitly at advance day322 Capacity (no silent deletion; likely bounded entity history at birth). A separate 90k/365 run reached save and returned explicit save Capacity. Neither long-horizon stretch passed; bounded persistence/record scaling needs further work. Do not raise cap or delete identity without measured design and safe migration.

Exact v6 CI [51980050671](https://github.com/MrRedhood/OriginAI/actions/runs/51980050671), commit 0277a5ae1b9e3a8497c9d0141c8dfc173b07f7f7, passed all four jobs. Actual v6 native API24 x86_64 10.70943ms / 43048 KiB, native API30 x86_64 4.006073ms /113812 KiB, translated API30 ARM64 248.551779ms/150052KiB, translated API30 ARMv7 538.792863ms/126440KiB. V6 digest 61f1f5b22350ef8bc880722681e6e3794b104a225289bdcf958ce0990b65ed73 matches all; prior digests unchanged. Not physical ARM or game FPS.

## v0.7 actual Linux shared-world governance smoke

[Raw benchmark](benchmarks/v070-local-governance-smoke.json), single worker, budget 4096, 30 days, same-world populations and real local councils. All four sizes repeated identically and restored exact state hash. 100 people: 12 councils, 10 elected leaders/10 adopted policies, 31 recent ballots, 647 recorded practice-days, 14.449 ms simulation, 3724 KiB whole-process peak, 60,813-byte compact. 1,000: 124 councils, 115 current elected leaders, 337 ballots, 115 adopted policies, 4391 practice-days, 168.795 ms, 9676 KiB, 502,353 bytes compact. 10,000: 128 councils, 113 current elected leaders, 338 ballots, 117 adopted policies, 3791 practice-days, 2258.904 ms, 59668 KiB process peak, 4,478,816 compact bytes. 9,770 living at day30 in that synthetic scenario; no population counter-only simulation and no invented births. Hash `70ce82d79cd63d45f93fe4f393b7121857220cee9ea6dd591534babcf7217b12`.

Host only; governance workload differs from v6 economy and cannot be compared directly as equivalent. Treaty correctness measured by an independent dedicated scenario (not every benchmark must produce a treaty). Extended results and API24/API30 runtime require actual runs, physical Android still not verified.

Exact v0.7 host and Android CI [51982409683](https://github.com/MrRedhood/OriginAI/actions/runs/51982409683) passed. Actual v7 governance + treaty probe logs (same hashes on all, old ABI hashes stable):
| Runtime | v7 fixture elapsed (ms) | Reported peak process RSS KiB |
|---|---:|---:|
| API24 x86_64 native emulator | 8.834349 | 43260 |
| API30 x86_64 native emulator | 9.909027 | 113092 |
| API30 arm64-v8a translated | 295.467128 | 153204 |
| API30 armeabi-v7a translated | 340.279021 | 125928 |

These are whole-fixture timings and process-level emulator RSS, not physical devices or frame-time claims. Governance digest 1601e26c089665d7fa5277ce478e649856b7abf1654705d4d9e641e73f81a1b8; treaty digest 5a64edba06bd2a099bce030a6057d3209268a8c34e0d01b209b50254d2ed5178. Actual extended [Linux x86_64 shared-world results](benchmarks/v070-local-governance-extended.json): 5–10k 30/365-day repeated hashes, 10k/365 9.003s, peak72,672 KiB, compact8,046,119; 100k/30 15.147s, peak571,560 KiB, compact47,278,468, exact repeat hash. 100k/365 ended at explicit day322 Capacity actual isolated exact-v7 diagnostic confirmed BIRTH_INSERT_FAILURE day=323 persistent_records=100000 ready_pregnancy=12 error=Capacity (new births cannot silently be dropped); one million and physical Android unverified.

## v0.8 shared-world science smoke (local)

[Raw JSON](benchmarks/v080-local-science-smoke.json) captures actual 30-day 5/100/1k/10k shared-world repeats and exact save/load hashes, single worker, budget4096. Benchmark synthetic strategic offers use real resources and consent, not forced routes or observations. 100: 20 accepted and physically returned expeditions, 20 archived observations, 9 validated research projects, 80 each extra Food/Water consumed; ~17.818ms, peak4056KiB. 1,000: 206 actual returns, 88 research proposals, 83 validations and 824 each Food/Water consumed; ~665.055ms, peak10104KiB. 10,000: 209 returned, 209 observed, 89 research projects, 82 validations, 836 each extra Food/Water consumed, 9,762 living; ~1592.372ms, peak60112KiB, compact4,556,748 bytes, hash 0060d387e90c4713afcb6f0189d1c0362ba368eb7b91217f1979b69103e17f48. Canonical-five does not automatically get a synthetic camp or directive. Targeted fixtures separately measure failed experimentation, actual autonomous preparation and conditional trail effects. Physical Android and full v8 long-horizon work remain unverified until actual runs.

## Exact verified v0.8 runtime and extended evidence

Exact v0.8 revision da6d6f9b97bc4dbe5eda20e362639e9d2b90d226 [CI 51985138549](https://github.com/MrRedhood/OriginAI/actions/runs/51985138549) all four jobs passed; 139 Rust, 3 CTests, strict Clippy/format, actual Android API24 and API30 all three supported runtime ABIs. Independent manual, autonomous agenda and actual walked trail digests match all executed ABIs; prior ABI fixture hashes unchanged.
| Runtime | v8 probe ms | Peak process RSS KiB |
|---|---:|---:|
| API24 native x86_64 emulator | 12.447670 | 43532 |
| API30 native x86_64 emulator | 15.044981 | 114112 |
| API30 translated ARM64 | 518.919028 | 158184 |
| API30 translated ARMv7 | 778.671618 | 127340 |
[Actual extended science](benchmarks/v080-local-science-extended.json): 5–10k shared worlds repeated on 30/365 days; 10k365 500 living, 209 physically returned and 82 validated, 8.088s, peak72,992KiB, compact8,077,581, hash a76fad0e2c92fd5afef71927bf62b459026ea7832862a3dd9ef5b69dcdc3fc81. 100k30 repeat 90,245 living,210 returns79 validated,22.791s, peak571,996KiB, compact47,358,337, hash699fa3a7a1bd3273472f265cabeebfee33a6b2eb1210560468235c277c6c6104. 100k365 remains explicit day322 Capacity. No physical Android proof.

## v0.9 actual resilience and persistence measurements (Linux x86-64)

[Raw local 30-day benchmark](benchmarks/v090-local-resilience-smoke.json): single shared world, one worker, 4096 work units, real habitat depletion/recovery and fictional human health contacts, same authoritative tiers. All required sizes repeated exact save/reload and state hashes. 100: 6 actual modified habitat cells, 100 living, 4 environmental/2 local contact exposures, 5 recovered; 16.832ms simulation, process peak4440KiB, compact60432B. 1k:32 habitat cells,18 environmental/27 contact exposures,41 recovered, 177.867ms; peak9900KiB, compact499538. 10k:317 habitat cells,9,774 living, stage totals 7,297 susceptible/89 exposed/255 infectious/2,133 recovered, 1,539 environmental and 1,028 contact exposure events,2,824 actual treatment events; final S0/S1/S2/S3/S4 73/247/252/9202/0. Sim 2.626s, whole peak61,396KiB, compact4,641,120B, raw43,058,246B, exact repeated digest 2e4ab79d33df41d49c6cf6b8be42f36530acc844be06bcfc7580a0a93f6e7653. Per-call p50 11.224ms, p95 35.754ms, p99 139.375ms on this Linux workload; 4096 work budget is not a guarantee of frame time, lower user-controlled budget should be measured on physical Android. Sanitation actual dedicated fixture, not every population benchmark has a sanitation service.

[Actual 90,000-person 365-day compressed preflight diagnostic](benchmarks/v090-90k-capacity-preflight.json): reached full day365, 90,000 persistent records, 1,995 living, zero ready births, 2,955 modified ecology chunks and actual health workload. 65.730s simulation, process peak299,956KiB. Full-stream JSON 518,207,880 bytes (<536,870,912 raw limit), entity map 433,060,912 bytes, historical entity values 421,915,339, living entity values 10,346,678, human profiles60,647,119, governance22,675,847. Actual discard-sink compact codec preflight hit explicit **compressed_limit** (67,108,864-byte bound); no successful persisted save or false save/load claim. State hash 55bef913884b622ce2ac0512c53e68a4ab7f5b65153fb40d5651f4e7c4667d77. Byte attributions are exact serialized values, not heap RAM. Separate 100k ready-birth limit from v7 persists; preserve historical identities and test measured compression or safe segmentation instead of deleting records or arbitrary cap increases. Physical device and million-person stretch remain unverified.

## v0.10 local measurements and v0.9 hosted APK finding
Exact v9 host CI/nightly extended, Android compile and API24 passed. Actual ABI9 APK API24 native x86 14.23 ms sim/54928 KiB peak RSS; API30 native x86 93.82 ms/134700 KiB; translated ARM64 1.572 s/167596 KiB all matched fixed 1000-person/two-day hash. API30 job failed on stale prior PID log entries during subsequent ABI launch; no ARMv7 APK result. [Eight actual hosted reports](benchmarks/v090-hosted-apk-evidence.json). Fresh launch nonce, actual PID, exact full-line dedup only and fail-closed conflicting records; 12 parser tests. ABI10 APK uses real ABI10 library; local 1000/2d 4084 work, save201774, exact hash across 4096/256 budgets. Hosted ABI10 runtime pending; no physical device/rendering FPS.

Measured isolated v9 diagnostic changed only zlib level1→6: same 90k/365 state hash 55bef913884b622ce2ac0512c53e68a4ab7f5b65153fb40d5651f4e7c4667d77, raw518207880, actual compact37047998, save17.526s/load20.149s/whole peak588876KiB. [Isolated report](benchmarks/v090-isolated-level6-90k.json); not released v9 behavior. v10 applies stronger mode only to new format. Exact v10 synthetic 100k/365 explicit 110k lifetime reserve reached day365 (100000 records, 2274 living, no ready births), sim71.779s, peak332880KiB, raw575964687 >512MiB explicit raw_limit; [report](benchmarks/v0100-local-100k365-capacity.json), no save/load claim. Need lossless representation rather than discard identity/increase caps.

[Cargowork](benchmarks/v0100-local-cargo.json) actual one-world 100/1000/10000,10d repeated hash/save-load. 1000: 64 offers,16 carrier refusals,34 delivered (272 wood),14 recipient refusals; 10k:22 carrier refusals,28 delivered (224),14 recipient refusals. Gift logistics only, no commerce claims.

Actual v10 100k/30 synthetic shared world with reserve: 90161 living, 100000 records, sim20.609s, whole-process peak567228KiB, compact27395637 bytes, load hash identical 1075879752639fd9ed6d5b470d3817144419f0c7346a4afbb7678075dccbe5d8. [Raw report](benchmarks/v0100-local-100k30.json). Host only.

## Verified v0.10 hosted Android and v0.11 save improvement
Exact commit 8ff48f9f65a0ecaa678e5014b69ca31c01ba2156 [CI 51991493649](https://github.com/MrRedhood/OriginAI/actions/runs/51991493649) all 4 jobs passed, including all four native/translated benchmark APK executions. Actual [raw reports](benchmarks/v0100-hosted-android-apk.json), 1000/2d fixed hash a78bff9ce13838c7f287d951fad8d34421d1f99f6b149393459c779b0d94e746: API24 native x86 sim20.465ms/RSS55160KiB; API30 native x86 50.562ms/135048KiB; translated ARM64 1346.094ms/167356KiB; translated ARMv7 1673.277ms/138096KiB. These are single-call 4096-budget engine metrics on emulators, not physical frame-rate. [APK artifact](https://github.com/MrRedhood/OriginAI/actions/runs/51991493649/artifacts/17929471705). 

Version11 format actual preserved 100k/365 hash with 33.34% raw-size reduction, compact39,312,653 bytes, exact save-load; predecessor raw cap failure resolved without cap increase. Linux peak652528KiB including both decoded states and save/load; no Android hardware claim. [Raw](benchmarks/v0110-local-dictionary-100k365.json). Host APK 1000/2d OAI11D raw2,506,084/container193968 vs legacy raw3,780,101/container201774; both exact hash/save-load, 15 fail-closed parser tests; actual v11 Android pending.

## v0.12 actual local settlement choices
[Shared-world benchmark](benchmarks/v0120-local-settlement-autonomy.json) seed12345; initial actual resource gathering for up to512 actors, no scripted establishment or membership commands. 100/30:4 autonomously founded and9 members; 1000/30:14 sites/31 members; 10000/30:143 sites/349 members, Linux1.86s sim. At90 days same143 founded sites,254 actual members, ~5.14s simulation. No abandoned sites in those benchmarks; actual targeted vacancy and reoccupation fixture separately verified. Repeated identical hashes, exact save/load. Local not phone/physical FPS. ABI11 native probe and actual ABI11/OAI12D APK host harness passed; exact hosted APK pending.
Actual 100,000-person single shared world spatial11 optional founding/30d: 151 real autonomously founded sites,361 members,90139 living, work5780154, 19.221s simulation, compact26552192 bytes, save/load hash equal ee1b4f6d3b94386080e81fbc98a48146124820fddb3c7e8409e4ebeef1fc0e2a. [Raw](benchmarks/v0120-local-settlement-100k30.json); host only, no peak RSS reported in this particular scenario.

Actual ABI11 host APK 1k/2d save194008, 4084 work, save155.606ms/load78.988ms RSS7524KiB; 17 parser tests. [Default](benchmarks/v0120-local-android-harness.json), [enabled optional mode run](benchmarks/v0120-local-android-harness-autonomy.json). Both actual host only; enabled fixture has no invented settlement count.
Exact v0.11 [CI 51993716317](https://github.com/MrRedhood/OriginAI/actions/runs/51993716317) all four jobs green. Dictionary native C same hash e3282753... across API24 native x86, API30 x86 and translated ARM64/ARMv7. Actual ABI10/OAI11D APK 1k/2d all four passed previous same hash, compact193968 bytes; simulation 30.181ms/121.801ms/1296.605ms/1183.591ms, process peak RSS 55624/137628/182464/144296KiB respectively. [Actual four hosted reports](benchmarks/v0110-hosted-android-apk.json). [Private APK artifact](https://github.com/MrRedhood/OriginAI/actions/runs/51993716317/artifacts/17930491500). Physical hardware remains unverified.

## v0.13 measured buffer-capacity tradeoff
[Paired instrumented raw report](benchmarks/v0130-local-historical-buffer-pair.json). Same exact shared-world seed12345, 100k initial/365d, synthetic reserve110k, autonomy off, 97726 tombstones/2274 live. State hash8bc6f509be784ac6ec26bcb33eefe3b895864d7f32c57c11ec6ad331d56d1783 both, raw383958514 and compact39314202 both, work20612970 both, exact save/load. Selected historical capacities121630376→80358313, used unchanged; spare41272063→0. Actual metered live requested Rust bytes304413524→263141461, whole two-world requested peak673072244→631800181, current process RSS332284→320524KiB, HWM652616→619700KiB. CPU sim72060→76410ms; save15390→18060ms/load14290→16120ms in these paired runs (concurrent host activity; no speedup claim). Actual 100k/30 pair exact hash4dee8c9d25f52d1dc0444dd28c8228c7090fa06cf5b6ce45713a27db06d66346, spare4005193→0, live requested265617611→261612418, peak565610799→561605610, high water566828→563544KiB, CPU sim21310→20660ms, save10930→11940/load12220→12760ms. Meter counts Rust requested bytes not native allocator or metadata; separate actual OS RSS reported. The retained-memory improvement is a tradeoff, not a blanket throughput guarantee. No physical Android validation.

Weather memoization experimental result (not shipped): bounded 256-slot derived pure cache, two dedicated correctness tests, exact state/work/raw/compact on both workloads. 100k/30 sim CPU20.660→18.620s (9.9% lower; 6,095,984 hits/96,136 misses); 100k/365 76.410→82.730s (8.3% higher; 21,331,146 hits/713,859 misses). Mixed measured result with concurrent host work is insufficient to justify adding another runtime cache; keep original deterministic weather evaluation. [Actual results](benchmarks/v0130-local-weather-cache-rejected.json).
Exact v0.12 commit93e8d878d838f9a92d52dd3f3c6e339c3b1f7bae: [nightly 51995920979](https://github.com/MrRedhood/OriginAI/actions/runs/51995920979) all four jobs passed, CI host/API30 green (CI API24 still pending at candidate preparation; identical nightly API24 passed). Actual ABI11/OAI12D APK four executed ABI/API reports from exact nightly API24 and exact CI API30, same hash8e1db27428e5ec6c6b28a1056a779303af7f1350c99b96bdfe651f9885fad670 and compact194008. Sim13.989ms/55.722ms/845.215ms/1125.381ms; RSS55472/131924/170120/135096KiB respectively, native x86 API24/30 then translated ARM64/ARMv7 API30. [Raw logs-derived evidence](benchmarks/v0120-hosted-android-apk.json); not physical-device or frame-rate measurement.

### v0.14 host evidence
Actual shared-world repeat cases in [v0140-local-inundation.json](benchmarks/v0140-local-inundation.json) finish 1k/30, 10k/30, 10k/90 and 100k/30. The 100k case recorded 12 affected sites, 22 site-days and unchanged save/load hash; 10k/90 produced 35 affected sites, 46 site-days and 3 real food units spoiled. The latter is not whole-catalog economy validation. No physical Android measurement is claimed.

v0.13 exact [CI](https://github.com/MrRedhood/OriginAI/actions/runs/51998717693) passed all four jobs; archived actual API24 and API30 APKs in [v0130 hosted reports](benchmarks/v0130-hosted-android-apk.json). The API30 ARM runs are translated, not physical ARM measurements. Newly updated ABI12 harness has a separately labeled natural coastal fixture and tested host conservation; v0.14 emulator results must be obtained from its own exact workflow.

### v0.16 host medical fixture
Actual standalone ABI13 harness executes three scenarios: default 1000×2, natural coastal fixture, and explicitly synthetic public-API medical fixture (76 starting adults, seed1, day13). Actual donor70/patient69 at same cell, one real medicine consumed, existing fictional illness health record reflects recovery, exact native probe hash e16cbc70300962f7f02ce810b3a36717a48564ff47bfccac9fe0321ca6477ef7, compact 25,478 bytes. Host report parser 22 regressions passed. On-device/emulated execution of this exact candidate awaits workflow evidence. No clinical advice or physical performance claim.

### v0.17 host local barter
New genuine ABI14 harness four fixture host reports passed, with actual separate natural autonomous barter scenario as described in benchmark APK docs. Actual 100k/30 local complementary-stock scenario measured 25.708 s simulation and 28,318,956-byte compact snapshot; history reached cap10k, not ongoing unlimited trade. API24/30 execution remains pending exact workflow, no physical performance claim.

### v0.18 host ration fixture
Actual ABI15/OAI16D host harness five fixture reports: separate synthetic four-person seed7 actual processed fictional water fixture, 9 setup days with 153 work then final measured day10 17 work. Two actual processed units, reserved sanitation unit preserved/spent, one actual communal consumed, total used2. Exact independent native potable hash 6fe678e21ca6d3abab4b3e097f45c5240dca1a8a01b0915435a8ac0f3afac93f, compact4147. Raw 100k/30 host simulation 34.569s, compact 26,539,921 bytes, exact hash8ec1cc16a4a07e888d120981a4bc1c81a5bc8605cfb2ca5dc785733b794c0eee. No physical Android FPS or real potable water claim.

### v0.19 finite shelter host results
Actual ABI16 harness six fixture reports: genuine public construction took 4 days, 8 independent admissions among actual 9 spawned adults, total13 living; 3 measured protection days, latest4 actual unique claims, total12 protected-days, compact6,136 bytes, hash d9b9379b846be6380c52b250101a1d94fc05139e9d0c266cd6a8a797a7b2a81c. Host parser 28 tests. In 100k shared-world 30-day prep+10 policy days, 68 real shelters and 1,513 protected-days, 27,956,357-byte compact and exact hash1a6e70dc2b11d41faba2365b47895beeace0e1de9bece9b14565fb43a5a6a0a0. Fixed site prep, not linear scale of homes or physical device FPS.

### v0.20 validated survey diffusion host
Actual native/standalone ABI17 seven fixture host scenarios pass, with separate 21-living shared-world public research/migration/adoption positive test (hash700b6c6e079b8afa7518902a3058a92536f8e831ec51c3ff7f709c63d6a92a20, compact10061). Real small two-settlement benchmark records setup search, actual material consumption, adoption timing, future one-day survey, exact 7-work split and restore. Not large-population or physical-device performance.

### v0.21 observed-demand host fixture
Actual new ABI18 eight native host scenarios passed; separate synthetic observed cargo 2 living, 6 setup days/84 work/12 actor steps, observed day3, outbound actual day6, delivered credited day7, measured final day14 work/2 actor steps; task and destination Wood0→4, compact3034, exact host/native hash167a979af1951259af45aca5a0c62e8c14e0e01bb484bcec68192dc4c39604b9. Report chunks prevent platform logcat truncation; physical phone performance remains unverified.

### v0.22 processing proficiency host fixture
Nine actual independent host APK harness paths, including same-world trained/generic pair. Proficiency advances one real job day sooner with same resources and tool wear, not a broad scalability benchmark. Hosted exact Android results pending; no physical phone measurements.

### v0.23 soil care host fixture
Actual paired two harvest scenarios, actual manufactured Compost and local accepted labor. No claimed physical Android performance. Earlier hosted exact v0.19 14 and v0.20 16 distinct actual APK reports saved under docs/benchmarks; native x86 API24/30 and translated ARM64/ARMv7 on API30. All four CI jobs passed for each revision.

### v0.24 host and Android verification scope

The prior [v0.23 CI](https://github.com/MrRedhood/OriginAI/actions/runs/52013640168) executed API 24 x86-64 and API 30 x86-64 plus translated ARM64 and ARMv7. The new ABI20 exposure probe runs in the same application. Its independent Linux result is in [testing](testing.md). Consult the matching commit's jobs for Android runtime evidence. No low-memory physical device was available.

Local Linux x86-64 shared-world regression measurements used Rust 1.101.0 release, an AMD EPYC 7763 virtual host, seed 12345, one worker and budget 4096. The table is the first run of each repeated ten-day spatial4 compatibility scenario. Builds ran concurrently, so these are diagnostic measurements. The waste-specific paired test uses spatial20 separately.

| Initial and surviving humans | Simulation ms | Process peak KiB | Save bytes | Save ms | Load ms |
|---:|---:|---:|---:|---:|---:|
| 5 | 0.16 | 3,580 | 3,127 | 0.87 | 0.69 |
| 100 | 2.10 | 4,276 | 34,149 | 4.44 | 8.07 |
| 1,000 | 30.07 | 7,580 | 331,397 | 52.61 | 120.67 |
| 10,000 | 1,485.68 | 44,292 | 3,111,752 | 486.11 | 1,113.85 |

### ABI20 scale and survival audit

[Host measurements](benchmarks/v0240-host.json) use the actual ABI20 consumer on commit ce05a81, with settlement autonomy enabled and empty initial inventories. All five 30-day shared worlds matched across 1,024 and 4,096 work units per call. Annual results use 4,096 units. Every save reloaded with the same state hash. The 100,000-person case reserves space for up to 110,000 lifetime records without raising the live limit. The larger scenarios are synthetic.

The annual 100,000-person case finished with 2,253 survivors and no settlements. It performed 9,723,568 actor steps, far fewer than a population of 100,000 sustained for a year. Simulation took 84.89 s and peak process memory reached 398,968 KiB. Saving took 36.21 s and loading took 20.00 s. These offline operations must stay off a game UI thread. This high attrition and the long save/load times are open issues. The annual runs preceded the optional camp reserves change. They do not establish whether it improves long-term survival.

### 2026-12-28 integration candidate, source 88001c2

Actual NDK r28c (28.2.13676358) API24 builds and exact export checks passed
for arm64-v8a, armeabi-v7a and x86_64 using Rust 1.101.0. Actual Android 7
API24 default x86_64 system image r08, emulator 37.3.10, software TCG CPU
(no KVM), swangle graphics, 2 virtual cores, 3,079,136 KiB guest memory.
Shell-native execution (not an APK): v20 probe, citizen fixture, 32-seed
transaction stress and 1,000-person/10-day benchmark completed. Citizen JSON
matched exact host output; transaction totals matched (865 accepted,
2,335 rejected unchanged, 2,560 mutations). Benchmark state hash
d7b6fdcac23f87bc6271fdfdea00b49f3e8892fda1bbee991a742dbd03968e08
matched the Linux host and save/load. Simulation 421.923 ms total,
median call 81.777 ms, p95/p99 104.317 ms (only five calls), peak process
8,088 KiB; save size 311,458 bytes, save 2,356.306 ms and load 2,015.942 ms.
These numbers are TCG guest diagnostics, not physical phone performance.
The API24 linker emitted a nonfatal DT_FLAGS_1 warning; each executable
actually completed. ARM builds are compile/exports only and API30 has not
been rerun for this commit. No 3GB physical device or FPS claim.
Machine-readable evidence: [citizen integration verification](benchmarks/citizen-integration-host-20261228.json).
