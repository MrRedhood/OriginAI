# OriginAI continuity

## v0.24.0 development checkpoint

Current development stays on private main. The historical sections below record earlier snapshots. Use the Cargo manifest for the package version. No release or game integration was performed.

- **Implemented and verified locally.** Checked all four catalog columns against the supplied master plan for all 200 rows. The handover, autonomy and canonical pregnancy plans were also available. Verified rows cite eight distinct Rust tests. The host gate now checks the current test log and source paths. An overflowing corrupt failed-crop counter reproduced a panic before the fix and now returns BadSave.
- **Partially implemented.** SIM-0101 and SIM-0167 now link communal organic stock to vegetation and wildlife support in tracked cells. Real processing removes the onsite burden. The rule is optional and off by default. No new dependencies or second authority. New evidence in [testing](docs/testing.md).
- **Implemented but unverified at this checkpoint.** The new Android runtime probe requires the same day-30 hash as Linux. Consult the exact push run before recording device or hosted results.
- **Not implemented.** 79 untouched catalog rows, including household inheritance, broad political institutions and financial markets. The matrix records 116 partial and 5 verified requirements. Do not promote the wider systems based on narrow tests.
- **Blocked or deferred.** No attached physical low-memory Android device. Early founder death at the Ascension, long-term founder diversity and unspecified species parameters need canon. The proposed additional 100 modules lack an approved deduplicated catalog. Legacy progressed worlds keep their own readers where ownership cannot be reconstructed.
- **Next work.** Extend conservation audits to personally held and transported waste, then address bounded cohort survival and memory ceilings. Keep exact individual identity, daily survival and resource accounting until equivalence is proven. One worker and a 100,000 live limit remain. The current model cannot run a million-person aggregate world.

### Canonical camp reserve calibration

- The optional camp-reserves policy now contributes a bounded local reserve
  deficit to the original utility scorer, preserving the existing voluntary
  founding decision and resource ledger. No new public ABI or save field.
- In 12 matched canonical five-founder, zero-supply host scenarios, the older
  enabled policy produced no camps in 365 days. The calibrated enabled policy
  produced 24 camps, first founded on day 3–19, with all five humans still
  living in every scenario. Disabled-policy hashes remained identical; enabled
  compact mid-step replay was exact across all 12 seeds.
- The 1,000-person synthetic seed-12345 fixture now first establishes a camp
  on day 3 rather than day 6. The native C consumer retains exact day/hash
  assertions with the new measured hash. These are local host observations,
  not a physical Android or general long-run survival guarantee.
- See [testing](docs/testing.md) for measured hashes and caveats.

### Follow-up to ce05a81

- Verified locally on the updated tree with 259 regular Rust tests plus the 100,000-person regression. The new optional camp reserves policy enables independent gathering for a viable camp. The seed 12345 settlement formed on day 29 with no supplied inventory or direct gathering commands. Control had zero. The previous ABI20 release fixture remains default-off.
- Actual 32-seed ABI stress and malformed compact input checks now run in tools/check.sh. Details in [testing](docs/testing.md). The first push [host verification](https://github.com/MrRedhood/OriginAI/actions/runs/52037084520/job/160896953862) passed. Check the latest commit separately for Android and host evidence.
- [ABI20 scale audit](docs/benchmarks/v0240-host.json) showed high mortality in crowded synthetic worlds, no spontaneous founding in those control runs and slow persistence at 100,000 records. Check day-by-day causes and reserves-on outcomes before changing survival constants. Outstanding SIM-0129 scope remains partial. No dependency or canon changes.

### Confirmed starting point

Commit [64d01fd](https://github.com/MrRedhood/OriginAI/commit/64d01fdf1e05319fb9879c0db6d2c3ce2d49402c) was v0.23.0. [CI](https://github.com/MrRedhood/OriginAI/actions/runs/52013640168), [nightly](https://github.com/MrRedhood/OriginAI/actions/runs/52013640066) and [private candidate](https://github.com/MrRedhood/OriginAI/actions/runs/52013640110) passed all four jobs each. Baseline CI recorded 252 Rust tests plus API 24 x86-64 and API 30 x86-64 with translated ARM64 and ARMv7. These are emulator results.

## v0.2.0 history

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

## v0.3.0 candidate working status
Baseline 33332c3c215efed0222f1d8139cfbc36bfa2ba86 was verified against hosted CI run 51956773449 and compiled/tested offline before developing the new engine. Main-only policy, private repository, no OriginFall changes. The independent v3 code is spatial, bounded and persistent; existing v1/v2 APIs, deterministic trajectories and CLI remain supported.

Implemented and locally tested model 3: dynamic population with stable tombstones and synthetic-only spawn; bounded deterministic procedural chunks; timed pathing and ownership transactions; location/day weather and hazards; health, injuries and recovery; individual learning and eligible teaching; basic settlement/consent/reserved construction; S0/S1 cognition cadence and focus; resumable actor/day budget; atomic file persistence, validation and pristine arrival migration; opaque v3 C ABI and host consumer; shared-world benchmarks. CI scripts extend the existing native and three-ABI emulator gates. Hosted CI/runtime for the new exact candidate has not yet been observed at the time of writing.

Open limitations: no S2–S4 aggregate simulation, no full v2 C++ utility planner port into v3, no non-lossy migration of progressed v1/v2 worlds to spatial ownership/terrain (legacy models still supported), no full climate or regional political/economic systems, no physical Android 7 or 3 GB measurement, and no reproduction. Full milestone must not be claimed while these or mandatory CI requirements remain outstanding.

Local candidate evidence: 56 Rust tests, rustfmt, strict Clippy, C++20 native ctest, original CLI scenario and cognition checks, exact public symbol table, v1/v2 and v3 compiled C consumers, repeated shared-world benchmarks and extended v3 stress all passed. Full hosted strict leak sanitizer and Android execution are still pending; local ptrace sandbox prevents LeakSanitizer inspection (reported as a failure locally); manually running the instrumented binary with only leak detection disabled passed ASan/UBSan. Hosted CI strict sanitizer is unchanged. See docs/benchmarks/v030-local-shared-world.json and v030-local-stress.json for exact measured data. Canonical seed 41 completes year 32, 7 and 12345 are intentionally refused at partial founder-loss boundary at day 11,679.

Follow-up: hosted CI first candidate failed strict Rust 1.100 Clippy for the weather predicate; equivalent is_multiple_of correction preserved all hashes. Added strategic travel assessment with explicit independent refusal/acceptance and shelter return, persistent response and additive native API; locally tested before publishing. Strengthened CI to require all three expected API 30 probe runs, exact success records, no explicit FAIL. No broad feature completion claim.

# v0.4.0 development phase — unified cognition and tasks
Baseline ed0fdf0dc29fbb01655a4e7c2550a2eb7a16520c, all 56 Rust regressions and native Android API30 three-ABI CI run 51967267942 verified. Implemented opt-in model 4 spatial intelligence with additive state on the authoritative spatial world, copied native C++ integer utility, bounded personal goals/multi-step route/resource plans, affect and sparse directed proximity relationships, and indexed voluntary task board with actual construction and supply operations. Local 67 Rust tests, two C++ native tests, strict Clippy, original v1/v2/v3 ABI native probes and old v3 trajectory hashes, as well as repeated real 5/100/1000-person v4 ten-day smoke/save-replay, passed; hosted exact CI remains pending for this development candidate. No v4 API release or final version claim. Next: spatial migration and bounded hierarchical route cache, then meaningful S0–S4 aggregation and deterministic reconciliation, scalability/persistence/legacy migration and ABI/Android harness. No reproduction or other excluded systems. No OriginFall changes.

## v0.4 second candidate: actual verified local work

Private main only, OriginFall unchanged by this repository. Baseline v0.3 SHA ed0fdf0dc29fbb01655a4e7c2550a2eb7a16520c, hosted CI 51967267942 (56 Rust tests). Initial cognition/task phase SHA 07e77c5e2ed7e5c46173a5b60247a6559d58dde1 passed CI 51970842544. Current second candidate locally passed 84 Rust tests and strict Clippy; final hosted CI is pending. No public release.

- Unified C++20 copied-context intelligence, persistent Rust traits/moods/memories, sparse directed local relationships, learning, utility goals, real multi-step plans and consenting construction/supply tasks.
- Real physical hierarchical routes, voluntary migration, sparse region indexes, deterministic bounded caches; daily ledger-protected S0–S4 aggregate phases, exact save/resume and up/down fidelity reconciliation. Cumulative coalesced events and locally observed grief protect integrity/privacy of simulated social awareness.
- Compact zlib streaming checksummed snapshots/atomic file save, safe rejection of malformed inputs, explicit progressed v3 day-boundary migration, unchanged valid v1–v3 formats and readers; reject unsafely lossy progressed nonspatial or partial-day v3 conversions.
- Added versioned v4 C ABI, independent C consumer, single-worker pressure-aware deterministic budget adapter, physical-device standalone native CLI and API24 hosted test attempt. No physical-device claim.
- [Actual local hierarchical JSON](docs/benchmarks/v040-local-hierarchical.json) includes all 30-day repeat runs 5–100,000 and extended 365-day runs. Million-person stretch explicitly failed capacity. [Performance summary](docs/android-performance.md).
- User master directive signed off 26 Dec 2026: use four specified source files plus relevant Library species references; all four read, both species references obtained. Created [200-row canonical traceability matrix](docs/requirements-traceability.csv): 5 verified local narrow requirements, 67 partial, 127 not implemented, 1 canonical bottleneck blocked. No extra unapproved module definitions. [Master roadmap](docs/roadmap.md). Current scope is standalone engine only; next dependency-ready milestone v0.5 adult-autonomous family/lifecycle foundation after v4 candidate verification. Do not misrepresent 200 conceptual modules or call this v1.0.

Hosted 51974001924 verify compiled, passed all 84 Rust tests, 3 C++ tests and all C ABI probes including exact v4 hash. It failed writing the successful standalone benchmark report because a fresh checkout lacked the ignored reports directory. Added explicit creation before the mandatory tests; no test weakened or removed. Hosted Android native compilation succeeded; runtime jobs are separate and must be checked on exact final revision.

## Exact v0.4 hosted milestone

Commit f9ca05f9e417d968a9beba933748006e38fb2493 passed all four jobs in [CI 51974466501](https://github.com/MrRedhood/OriginAI/actions/runs/51974466501): native verification (84 Rust, 3 C++ tests, strict Clippy, four C ABI probes, ASan/UBSan/LSan), Android probes, native API24 x86_64 runtime, and API30 runtime on x86_64 plus translated ARM64 and ARMv7. Model 4 digest e461d6dec0fb031f2704b198db3328fb2d9420003108558a6e24737ea60d91b0 matched all runtime ABIs; v2/v3 digest compatibility unchanged. See exact benchmark artifact source and local 100,000 shared-world 30/365-day evidence. Physical devices and 1m stretch not verified; full canonical 200-model roadmap still incomplete.

## v0.5 autonomous family and lifecycle candidate

On the exact verified v0.4 base above: implemented optional schema 5 adult-only sparse romantic/parenthood choices, optional mutual commitment, actual same-cell consent-based probabilistic conception, gestation with real resource nutrition and sensitive loss events, newborn stable ID/actual parents/guardians, age stages, elder mortality and voluntary caregiver replacement. Canonical start unchanged; intact Year32 founders become Guardians together and descendants continue. No coercive or underage reproductive interactions, no direct reproductive setter, no mandatory pregnancy, no fabricated founder diversity or early-death rule. Neutral deterministic inherited appearance and weak temperament and validated genealogy; founder lineage is not a genetic-health measure. Versioned OAI5Z compact/JSON and explicit safe v4→v5 completed-boundary migration; old schema/API compatibility retained.

Actual local post-genetics 100 Rust, 3 native C++ tests, full local host check, strict Clippy, native v1–v5 probes, old digests unchanged and v5 C digest dd817ad697bb5416955ad27f609c3dec35462c316d9750f59930ace631db70ae. Actual 5/100/1000/10000 shared-world repeat smoke and save/load evidence in docs/benchmarks/v050-local-family-smoke.json. Extended final test in progress separately. Added independent C header and Android probe, candidate artifact packaging includes all four public headers and native Android x86_64 in addition to both ARM ABIs (CI must verify native build and runtime; no public publication). 200-row traceability refreshed (5 narrowly verified, 83 partial, 112 not implemented; genetic diversity canon explicitly blocked within partial SIM-0031). Full social/family/health systems remain incomplete. Work proceeds to v0.6 dependency-ready production and ownership after local candidate and exact hosted CI; no OriginFall integration.
Final v5 local extended report completed after candidate publication: 5/100/1000/10000 30/365-day repeated shared worlds, plus 100000/30-day repeated exact save/load success; 100000/365 returned explicit Capacity, not passed. [Evidence](docs/benchmarks/v050-local-family-extended.json). Actual 10000/365 synthetic scenario produced one child, 53 losses, 491 living; no forced pairing or birth. V5 candidate bfa5a021953681b576991afd48f84f1488d9d87d, hosted CI 51977663871 pending at writing.
Exact v0.5 candidate bfa5a021953681b576991afd48f84f1488d9d87d [CI 51977663871](https://github.com/MrRedhood/OriginAI/actions/runs/51977663871) all four hosted jobs green: 100 Rust, 3 native CTests, strict Clippy/format, C v1–v5 probes, ASan/UBSan/LSan, actual native API24 and API30 plus translated ARM64/ARMv7. V5 digest dd817ad697bb5416955ad27f609c3dec35462c316d9750f59930ace631db70ae across all tested architectures; v2–v4 unchanged. Candidate verified within implemented scope, not every social/family or biological module; physical-device and 100k365 capacity unresolved.

## v0.6 conserved economy candidate
Versus exact hosted verified v5: optional version6 conserved primitive processed-goods economy, checked reservations, voluntary local multiday work/tool wear, actual byproduct/recycling, owned transfer, temperature/storage spoilage, persistent structure condition/repair/demolition salvage, generic seed/crop growth/harvest provenance, water treatment and local heat, bounded voluntary reciprocal barter. Explicit versioned compact/migration and additive C ABI. Not a full agriculture/species/market/banking/labor-policy/infrastructure simulation. Actual 118 Rust tests (102+6+2+8), strict Clippy/format and full host CTest/independent v1–v6 C probes; v6 digest 61f1f5b22350ef8bc880722681e6e3794b104a225289bdcf958ce0990b65ed73, old digests unchanged. Actual 10,000-person work smoke repeated hash and save/load match: 128 camps, 350 valid proposals, 344 completed jobs. See docs/benchmarks/v060-local-economy-smoke.json. Exact hosted CI pending on candidate. Continue dependency-ready governance/society without overclaiming full v6 catalog; traceability matrix updated.
Exact v6 candidate 0277a5ae1b9e3a8497c9d0141c8dfc173b07f7f7 passed all four [hosted CI jobs 51980050671](https://github.com/MrRedhood/OriginAI/actions/runs/51980050671): 118 Rust, native 3 CTests, strict Clippy/format and C v1–v6 probes, strict hosted sanitizers, native API24 and API30 runtime with translated ARM64/ARMv7, exact v6 and prior fixtures. Actual local extended v6 file docs/benchmarks/v060-local-economy-extended.json: 5/100/1000/10000 30/365 plus 100000/30 exact repeats. 100000/365 explicitly fails advance day322 Capacity; separate 90000/365 reached save then Capacity. No claim long horizon million-person or 3 GB physical-device certification. V6 complete tested candidate slice, not all master economy systems.

## v0.7 society and governance candidate

On exact verified v0.6 main, optional v7 authoritative state adds actual co-located willing adult council organizers, independent local nominations/ballots and term/succession, autonomous scarcity-driven organization, two real voted resource reserve policies that change subsequent voluntary supply tasks. Two actual learned practices (aid and teaching) record local event evidence, bounded retention/decay, cultural exposure across communities and modest decision influence. A narrow reciprocal welcome agreement requires actual two elected leaders to physically meet, independent willingness, two separate majority ratifications, bounded records/expiry/dissolution, and changes real voluntary migration preference without forced travel. No broad governance, ideology, laws, political factions, culture/language/religion or general diplomacy claims.

Current local 128 Rust tests, strict Clippy, exact independent C ABI v7 governance/treaty hashes and 30-day repeated 5/100/1,000/10,000 shared-world benchmark with real elections/ballots/policies and save/load. 10k/30 128 councils, 117 adopted policies and 338 ballots, 9,770 living, 2.259 s simulation, 59,668 KiB whole-process peak, compact4,478,816 bytes, hash 70ce82d79cd63d45f93fe4f393b7121857220cee9ea6dd591534babcf7217b12. Requirements matrix updated without full module claims. Version 7 explicit OAI7Z/JSON, independent compatible ABI and completed-day v6 conversion. Old schemas and probes preserved, exact hosted workflow pending. Extended long-horizon runs separately underway. Continue exploration/research as dependency-ready next milestone; no OriginFall integration or public release.

Exact v0.7 revision d5768986948a7ca57b0302e893974abe0725be7c passed all four [CI 51982409683](https://github.com/MrRedhood/OriginAI/actions/runs/51982409683) jobs: 128 Rust, 3 CTests, strict format/Clippy, ASan/UBSan/LSan native, Android compilation and actual API24 native x86-64, API30 native x86-64 and translated ARM64/ARMv7. Exact governance and treaty hashes match all executed ABIs and old digests remain unchanged. [Extended shared-world benchmark](docs/benchmarks/v070-local-governance-extended.json) has repeat/save-load identity for 5/100/1k/10k across 30 and 365 days, 100k across 30 days (90,256 living, 127 councils, 117 adopted policies, 15.147s simulation, peak571560 KiB, compact47278468 bytes, hash 34dfc0494b380d6dd30e34fbc84f2e345803d6c5fc804fa6dc208595d929cebb). 10k/365 481 living, 128 councils, 117 adopted policies, 9.003 s, peak72672 KiB, compact8046119, hash a4b217e3f86de72e3aacbd70609b38f88054b07f8f0b531db4fcb1fb499b5f83. 100k/365 explicitly fails advance at day322 with Capacity. A temporary isolated diagnostic on the exact v7 source (only logging around birth insert) reproduced BIRTH_INSERT_FAILURE day=323 persistent_records=100000 ready_pregnancy=12 error=Capacity. The first ready birth cannot add a 100001st identity; no capacity guard is bypassed. A safe historical entity archive/aggregation redesign and separate memory profiling remain required; no artificial cap increase or false scalability claim. Physical Android still unverified.

## v0.8 exploration/science and optional footpath candidate

On verified v0.7 main: actual adult voluntary expeditions with owned supplies, timed movement, on-site procedural resource observations, physical return and bounded validated archive; two distinct recorded field observers, two actual Stone/Fiber trial consumptions with reservation/expiry/cancel, independent validator, observed discrepancy failure without unlock, successful settlement survey technique reduces station work from 2 to 1. Optional local strategic priority allows residents to voluntarily prepare actual travel supplies and research; initial failed autonomous test exposed daily-consumption off-by-one, corrected with one extra preparation unit and targeted then full regression. Optional real emergent footpaths track actual edge traversals and lazy recovery, reduce actual terrain movement cost after threshold, clear derived route cache on threshold/day changes, cap 32,768 with observed omission counter. No roads/rail/vehicles, freight or warfare; no general technology tree or open-ended science claimed. Versioned v8 JSON/OAI8Z, explicit v7 completed boundary upgrade, additive independent C API preserving v1–v7.

30-day measured shared-world science smoke: 5/100/1000/10000 repeat/save/load exact. 10k 209 actual returned, 89 research records, 82 validated, 836 each extra Food/Water, 9762 alive, 1592.372ms, peak60112KiB, compact4556748, hash 0060d387e90c4713afcb6f0189d1c0362ba368eb7b91217f1979b69103e17f48. Separate v7 diagnostic confirmed actual 100k ready birth blocked by persistent record cap (not dropped). No physical Android proof, no integration or public release. Continue v9 dependency scope only after exact v8 CI. Full catalog remains partial.

Post-footpath local full verification: 139 Rust tests (123 unit + 6 autonomy + 2 FFI + 8 simulation), 3 CTests, strict format/Clippy, exact exported symbols, all prior native C fixtures unchanged, actual independent v8 manual/agenda/trail C probes. Hashes: manual 16c81b2a03df0fe550f0c237681f8aca330e2a588eb90354718ca33bd87c6b65, autonomous agenda eb2154a8027f20f5d8a21a614b5660b04a2e33682b5928356de06487dede3dc5, actual consented walked trail 403b7899e29ac1f9a74a259c386875d42087725aac3dfdd19ff2047220c97a79. Complete tools/check.sh exit0, local ASan/UBSan 3/3 (local LeakSanitizer ptrace restricted; hosted strict gate unchanged). Final hosted exact CI pending. Traceability: 5 narrowly verified, 105 partial, 90 not implemented, no claims of all 200. Extended science benchmark running separately.

## Exact v0.8 hosted and extended follow-up

Main da6d6f9b97bc4dbe5eda20e362639e9d2b90d226 passed all four [CI jobs 51985138549](https://github.com/MrRedhood/OriginAI/actions/runs/51985138549), actual API24 native x86_64 and API30 native x86_64 + translated ARM64/ARMv7, all three v8 independent fixture hashes identical, prior hashes unchanged. Full v8 extended [raw report](docs/benchmarks/v080-local-science-extended.json) 5–10k/30+365 repeats and 100k/30 repeat; 100k/365 explicit day322 Capacity remains. No complete general transport/research/warfare milestone or physical Android claim.

## v0.9 ecological resilience and reliability candidate

Actual sparse harvest-driven habitat and carrying quality, lazy bounded wet-day regeneration with unchanged prior historical resources and canonical Great Renewal. Human-only fictional contact/environment illness, actual water/treatment and recovery, indexed cases/events and conservation. Voluntary real potable-water cleanup with local fictional environmental effect (not medical model), correct spending/cancellation/expiry. Explicit v9 boundary migration and independent C ABI. Two-generation version9 atomic file checkpoint (durable existing caller directory, cooperative lock, explicit unlock fix, validated fallback and no invented state), diagnostic footprint and compressed vs raw preflight. Real v9 full host 158 Rust, 3 native tests, strict Clippy/format, exact exports/all old C, three actual v9 C hashes in testing docs, actual Linux sanitizer success; hosted pending. Local full 30-day actual 5/100/1k/10k same-world ecological and disease workload exact repeated hashes/save-load. 10k 317 modified ecology cells, 9774 alive, 1539 environmental/1028 local contact exposure events, 2824 treatment events; sim2.626s, peak61396KiB, compact4641120, hash2e4ab79d33df41d49c6cf6b8be42f36530acc844be06bcfc7580a0a93f6e7653. No species calibration or complete ecology/health claims. Exact 90k/365 full simulation reached day365, 90000 records, 1995 living, raw518207880 <512MiB, preflight actual compressed limit 64MiB; entity map433060912 and historical values421915339. [Report](docs/benchmarks/v090-90k-capacity-preflight.json) explicit failed preflight, no save/load result. Need measured stronger compact compression or segmented/history architecture, not record loss or arbitrary limits. v9 CI/nightly/private artifact gate updates enable real branch verification without Git tag/public release. Physical Android unverified; standalone APK harness being prepared separately. All canon unresolved blocks remain. No OriginFall integration, no v1.0 readiness claim.

Standalone phone-installable ABI9 benchmark APK separate test application added after core checks. Actual host C boundary suite and raw code fixture passed (1,000 two days, budgets4096/256 1/16 calls identical 4084 work and save/load, 343887 bytes, hash aec8f4f984ee70381e51658aa9ff73f1a058df256b853a55218b20823e8a6cc7). Local Java/NDK unavailable, CI builds signed private universal/individual APKs and native test autorun verifies against independently generated host output on API24 and API30 supported emulated/translated ABIs. No user data sent automatically. [APK instructions](docs/android-benchmark-apk.md). Hosted package and runtime evidence pending, do not claim installable artifact until verified.

## v0.9 hosted evidence and v0.10 candidate
Exact v9 commit 60e83cba82ae7d2a39279014e92007e028f3adab, [CI](https://github.com/MrRedhood/OriginAI/actions/runs/51988559965), [nightly](https://github.com/MrRedhood/OriginAI/actions/runs/51988559951), [private candidate](https://github.com/MrRedhood/OriginAI/actions/runs/51988559944). Host CI/nightly extended PASS, Android compile/native API24 PASS; API30 APK gate failed stale previous launch log after actual x86 and translated ARM64 reports passed (nightly stale earlier); no all-green v9. Eight actual hosted reports archived. Fresh nonce+PID fail-closed fix and 12 parser regressions. ABI10 harness real library host1000/2d work4084, compact201774, exact two-budget/save-load hash a78bff9ce13838c7f287d951fad8d34421d1f99f6b149393459c779b0d94e746.

v0.10 candidate: actual owned physically carried gift cargo, independent carrier and receipt, local contact-derived optional offers, bounded reservation/conservation/expiry, explicit synthetic lifetime reserve up to110000 (default and canonical100000), no identity deletion. New v10 compact level6 and separate validated checkpoint slots, additive ABI, explicit v9 completed-boundary migration. Local 171 normal Rust, one separate large cap test, three CTests, four native ABI10 digests, historical C preserved, actual repeated cargo benchmarks. Actual v10 100k/365 reserve scenario reached day365 but raw575964687 >512MiB, 100000 records/2274 alive, no ready births; host71.779s, peak332880KiB, hash88bc3000277f7e3b2dd496be99cb17aae7bed894b9cfbf014a0ee5d47bc6d8ef. Isolated level6 90k year save-load actual, 100k/year persistence still blocked. Need bounded lossless representation without cap bypass/deleted history. No v1.0, million-person or physical device claim; standalone engine only.

## Verified v0.10 and format11 candidate
Exact v0.10 commit 8ff48f9f65a0ecaa678e5014b69ca31c01ba2156 all four [CI](https://github.com/MrRedhood/OriginAI/actions/runs/51991493649) jobs passed, native API24 and API30 x86 plus translated ARM64/ARMv7, actual ABI10 APK all four passed, same 1000/2d hash; previous stale PID bug fixed. Artifact17929471705. Raw hosted APK reports archived. Nightly/private release candidate extended jobs pending. 

v0.11 format-only codec OAI11D has frozen typed field aliases, arbitrary map keys/values preserved, exact canonical spatial10 state hash. Direct typed decoder collection guards and original512MiB/64MiB caps unchanged. Actual exact 100k/365 predecessor hash88bc3000277f7e3b2dd496be99cb17aae7bed894b9cfbf014a0ee5d47bc6d8ef preserved, raw575964687→wire383935890 (-33.34%), compact39312653, actual validated save/load matched, host sim72.325s/save17.496s/load14.855s/peak652528KiB. Seven focused tests incl corruption, limits, old format isolation, actual checkpoint fallback. Additive ABI10 eight format11 methods, own checkpoint slots, C fixture hash e3282753... . Actual dual-format APK host1000/2d same hash; dictionary193968 vs legacy201774 bytes, 15 parser tests. No physical phone claims or production-complete milestone. Source remains one authoritative world and all older formats preserved.
Second actual 100k/365 independent run used atomic single-file save/load (not buffer), identical previous hash and size, sim86.956s/save21.805s/load15.458s/whole peak652656KiB. 178 normal Rust and separate optimized reserve fixture (179 actual total), prior C hashes preserved, 3 CTests. Do not confuse this Linux memory high-water with physical Android.
Exact v0.10 nightly 51991493643 also passed all four jobs including extended 100k scenarios and Android runtime. Private candidate 51991493798 Android jobs passed; candidate artifact generation still pending at writing. Local v11 full tools/check.sh passed including all older native consumers, actual dual-format APK host, dictionary smoke and shared workloads. Local instrumented ASan/UBSan passed 3/3 only with leak detection disabled due sandbox ptrace; strict hosted LSan remains required.

## Package v0.12 spatial11 candidate
Four actual settlement lifecycle tests passed. Optional automatic choices off by default; real local resource knowledge and owned supply, actual terrain/time and personality-based choice for founding; physically co-located adult host + visitor independent choice for occupied local join. Real actual vacancy from departure/death, existing settlement tick 30 empty days, reoccupation preserves same site stock/name/history, inherited dates unknown. No new humans, forced participation or destroyed settlement records. New OAI12D dictionary spatial11, explicit migration from OAI10Z and OAI11D spatial10, independent checkpoint slots, ABI11/4 new lifecycle queries. Local 185 normal Rust, separate reserve retained, native ABI11 C actual hash a60540a4e71970858e5bdc26da02ff38d53a99ba53d713ab765349cf9c6efbb6. Repeated actual shared 100/1000/10k over30/90 days, 1000/30 14 actual founded/31 members; 10000/30 143/349, at90 143/254; exact save/load. No abandoned in benchmark but targeted 29/30/31 actual tested. No claims of full urban planning or physical phone. New harness uses true ABI11/OAI12D and optional settlement mode, host verified and exact hosted pending. No integration, no public release.

Exact v0.11 commit0bba2b68cf13519c85964d11f1a5261965d8f033 [CI 51993716317](https://github.com/MrRedhood/OriginAI/actions/runs/51993716317) all four jobs passed including native API24 and API30 x86 + translated ARM64/ARMv7, actual dictionary APK verified, nightly/private candidate extended still running. Exact v0.10 private release candidate 51991493798 also fully passed (Linux suite, Android NDK all three, archive/checksums and private artifact), artifact17930241572 SHA256 zip95bb8ad3b48ff3ed271a3be6b27a76c150957fb917a3ef4ead0f1c417f2597e6. No public releases.
v0.12 actual independent ABI11 APK host1000/2d mode off, 4084 work, save194008, raw2506139, hash8e1db27428e5ec6c6b28a1056a779303af7f1350c99b96bdfe651f9885fad670, exact 1/16 call replay/save-load; optional mode on 100/30 persisted, no founding occurred in that fixture, actual zero. 17 parser regressions. Local full check exit0 with previous APK then replaced harness only and actual new C host tests/17 parser verified; full 186 actual Rust (normal185+one separate reserve), 3 CTests, strict Clippy/format, ASan/UBSan3/3 (local LSan sandbox restricted, strict hosted unchanged). Actual 100k30 new shared spatial11 optional autonomous sample 151 founded/361 members,90139 alive,19.221s, compact26552192 hash ee1b4f6d3b94386080e81fbc98a48146124820fddb3c7e8409e4ebeef1fc0e2a, exact save-load and no physical claim.

## v0.13 measured behavior-preserving optimization
Paired metered reference/optimized spatial11 worlds, 100k/365: 97726 historical records, exact hash8bc6f509be784ac6ec26bcb33eefe3b895864d7f32c57c11ec6ad331d56d1783, same used bytes, work20612970, raw383958514 and compact39314202, exact save-load. Historical spare41272063→0, live requested Rust bytes304413524→263141461, whole requested peak673072244→631800181; actual process high water652616→619700KiB. Measured CPU sim72.06→76.41s; save15.39→18.06s load14.29→16.12s under concurrent host activity. Do not claim speedup. 100k/30 pair same hash4dee8c9d25f52d1dc0444dd28c8228c7090fa06cf5b6ce45713a27db06d66346, spare4005193→0, actual high-water566828→563544KiB, simCPU21.31→20.66s. Retain only memory capacity reclamation and allocation-free validation if full tests pass; no new domain/ABI state or changed save format. Three focused tests passed. [Pair raw report](docs/benchmarks/v0130-local-historical-buffer-pair.json). No physical claims. Optional weather cache evaluated separately, only incorporate if measured useful. Next independent local inundation hazards after this, no unapproved canon.
Optional weather cache rejected after genuine experiment; exact same hash/work/wire/compact, two focused cache tests passed, but 100k/30 simCPU20.660→18.620s and 100k/365 76.410→82.730s under host load. Keep memory-only optimization. Actual experiment reports archived; no cache source in candidate.
Actual v13 full tools/check.sh passed (188 normal Rust, three added capacity tests; separate reserve test retained), exact prior C/ABI/hashes preserved, actual host ABI11 APK benchmark unchanged. v12 exact nightly 51995920979 all four jobs green incl API24 + API30, host CI and API30 green; standalone CI API24 job still running at writing, release candidate Android all green. Exact v11 private release candidate 51993716412 all jobs green. No public release.
Actual v13 local 188 normal Rust and separate optimized 100k reserve (189 total), three CTests/strict lint/full check actual exit0, prior C/API and current ABI11 APK host exact. Local ASan/UBSan3/3 (local LeakSanitizer unavailable under ptrace; hosted strict unchanged). Prior v12 exact nightly/CI API30/native probe evidence and actual four APK benchmark results archived. Current v13 exact hosted pending.

### v0.14 candidate
Local storm inundation implemented in the new explicit spatial12 domain and ABI12, including actual offscreen ownership, crop, structure and survival effects with deterministic records. The four real shared-world benchmark repeats and exactly matching compact restore reports are under docs/benchmarks/v0140-local-inundation.json. The independent C probe observed real seeded coastal inundation and save replay (hash d043b1bb7720c113463334120ced9c7880c672424283a925414784f94c9bdda8). Prior worlds retain behavior. Next: modern headless spatial CLI and voluntary local medical aid; keep broad canon blockers, physical device validation and million-person scale explicit.

v0.13 exact CI all four jobs passed (51998717693): actual ABI11 APKs on API24 x86 and API30 x86/translated ARM64/ARMv7 all state hash 8e1db27428e5ec6c6b28a1056a779303af7f1350c99b96bdfe651f9885fad670; machine-readable report archived under docs/benchmarks/v0130-hosted-android-apk.json. v0.12 exact nightly 51995920979 and private candidate 51995921014 passed all jobs; standalone CI's API24 emulator was cancelled. v0.14 root's actual coastal fixture: 70 food units = 43 retained + 27 total spoiled, 10 specifically due to inundation, exact restored hash 811dfd86a82ce11d76e9a00270a257494e845d7e1aef895c9595b59c661a4053. Explicit domain activation now rejects pending queued days even before cursor creation; source preserved. No physical-device validation.

### v0.15 CLI candidate
Five actual independent process tests passed for spatial domain selection and serialization, bounded work and cursor resume, invalid input protection, old commands and explicit synthetic-only flags. No new world state or ABI changes. Host tests do not imply physical-device performance.

### v0.16 candidate
Spatial13 actual voluntary local adult assistance, exclusive ABI13/OAI14D with separate checkpoint slots, hardened queue and malformed-save validation, preserved historical domains. Initial local 10k/30 1,003 actual aid events/620 donors, hash 478b16b0fc1997236024a3b01a952d6fc6cbc2a32401a098b96e3046b9259454; 100k/30 15,104 actual events/9337 donors, hash 2cef5cd6136f7e3e4e94aa898a56d872ae18b67b30b0bf0b4aa82c5db1fcdf92. Both exact save/load. Native ABI13 and separate Android harness host actual positive day13 passed. Existing minor mechanisms untouched. Next optional autonomous local reciprocal barter initiation, preserving existing manual exchanges and no market/price claim. Full health/disease, maternal care, multispecies and physical Android remain partial or blocked.

### v0.17 candidate
Spatial14 optional real autonomous barter uses existing manual ownership ledger. Actual 10k30 9,897 proposals/9,895 accepted/2 closed, 100k30 10k proposals cap/9,961 accepted/39 closed, exact save/load. Native ABI14 positive independent exchange hash312048f1e455c539dac3a8ac36048dc5b01065f2da469fd5cfc9d5dbbad79705. Explicit cap and highly pre-balanced synthetic resource case, not calibrated market. v0.15 exact CI 52001320711 all jobs green including six actual ABI12 APK reports archived in docs/benchmarks/v0150-hosted-android-apk.json; old v0.14 standalone API30 stale-log failure rerun, exact nightly/release Android jobs successful. Next local communal subsistence distribution must conserve actual stock and respect membership/reservations. Physical Android and full 1m aggregation unverified.
Exact v0.14 CI 52000684220 rerun passed all four jobs after the independent stale-log failure. v0.16 full source verification and actual repeat medical evidence committed a2545c4eae5af52b81acb97471e9c6c9b7ecaa12, workflows 52002953802/52002953844/52002953820 running at this note. v0.17 local repeated barter reports (1k/30,10k/30,10k/90,100k/30) exact deterministic restore pass; actual acceptance figures are from explicit complementary inventory preparation and not general market behavior.

### v0.18 candidate
Optional real adult onsite communal stock rationing, explicit spatial15/ABI15/OAI16D, own supplies prior, exact membership and unreserved inventory, real consumed units, not a welfare system. C raw and processed positive fixtures passed. Actual 10k30/100k30 produced 1071 food and 1035 raw water issued/consumed, exact restore; 100k30 hash8ec1cc16a4a07e888d120981a4bc1c81a5bc8605cfb2ca5dc785733b794c0eee. Next finite daily actual shelter access (optional) without reproductive rules change. Keep physical-device/million-person limitations explicit.
v0.16 exact CI52002953802 passed all four: API24 and API30 default applicant, coast and real medical fixture, and API30 translated ARM64/ARMv7 default, eight real APK reports same host hashes as expected. Archived docs/benchmarks/v0160-hosted-android-apk.json. v0.17 exact commit 98bf909e7fa339efee10a4d04ef5a4ef24006ea0, three hosted runs active. v0.18 local full release suite 231 normal tests passed; actual repeated ration scenarios 1k30,10k30/90,100k30 exact deterministic restore. No physical phone result.

### v0.19 candidate
Explicit finite adult daily health shelter from actually built and usable structure; occupancy claims are capacity-limited (provisional 1–4, not housing law or permanent residence). Actual public setup and 3 measured days 4 latest unique claims, total12 protected-days, native/host exact hash d9b9379b846be6380c52b250101a1d94fc05139e9d0c266cd6a8a797a7b2a81c. Actual repeated 1k/10k/100k scenario 128 real camp proposals,68 built,1513 protected person-days, exact hashes. Earlier family/reproduction unchanged; cognition sees potential capacity, no promise of slot. Next optional validated technical diffusion, actual research/migration/contact and material spend. v0.18 exact a7762c91f60174a87e73fc7e5560b262e4753b53 committed and three hosted runs started 52005944323/52005944316/52005944315. No physical hardware or full1.0 claim.

### v0.20 candidate
Spatial17 optional validated survey-method diffusion. Actual source research day21, carrier2 migration arrival22, actual local demonstration24, independent learner14 adoption25, effective26, real owned communal1 Stone+1 Fiber consumed. Native hash700b6c6e079b8afa7518902a3058a92536f8e831ec51c3ff7f709c63d6a92a20. Actual independently repeated 21-person two-settlement benchmark adoption hash98bb95925ede1000a3e2e2858c736d8c144a7b84b92e0618ac2d82b601ffeaad and real completed future survey one day. Next optional observed-demand cargo through existing actual supply jobs, no remote information beyond observed record. No full tech network or physical phone claim.

### v0.21 candidate
Observed actual task demand from physical contact, later voluntary own Wood4 cargo credit to actual still-open task/inventory once, cancellation/refusal preserved. Native actual credited4 hash167a979af1951259af45aca5a0c62e8c14e0e01bb484bcec68192dc4c39604b9; actual repeated small shared-world benchmark hash0ace403f56c42cfca31f337dc9536fa7e330036be3fd38db5e0962ea894e4c8d with real cancellation/refusal as above. ABI18/OAI19D explicit off default, earlier behavior retained. Android report chunk delivery hardened. Next optional actual processing-domain proficiency. No prices, warfare or universal transport. v0.20 exact 5c43deebf7dad3cbb632ef5defb945770ce3a99c on main, hosted CI52007766586/nightly52007766507/candidate52007766520 in progress. No full1.0 claim.

### v0.22 candidate
Actual local v0.21 full check passed and exact main 73f9c02a5ee04f5292c8559eca37480e2b2420cd. Spatial19 actual same-domain six workdays earned through three existing tool jobs; same SplitTimber job completed by trained adult in 1 day /11 scheduler work vs generic 2 days /22 work, consuming Wood2 and yielding one output, identical tool wear24→23. Paired native hash cc70350b4ca2f6f75e5d904c699fe75c1201286abb742127a6de0cf5e4de0127; exact split and compact replay. New nine host APK fixtures, default-off policy preserves old behavior. Next soil fertility and real Compost incorporation. No full professions, wage, educational credentials, million-person or physical phone claim.

### v0.23 candidate
Actual three focused soil tests pass after real material conservation repair. First crop yield14 both, second depleted13 vs default14 (same health97/day30); fertility85→79→73, actual OrganicWaste2→Compost2 and one used by independently willing onsite adult in one day, fertility73→79. Actual native and repeated paired benchmark hash ff01cca82bd3216836914415a273412d64924f441657b378002d8bf98c5945cf. Saved compact5509, exact split replay. Explicit optional spatial20/ABI20, default off. Next actual owned waste pressure on local existing habitat ledger. No real agronomic claims or full ecology. v0.19/v0.20 hosted all four CI passed; raw actual reports archived.

Exact verified-local v0.22 committed 9ee27feedb06abc16c96c73f4d47602035f64170. Final full gate 248 regular Rust tests plus actual 100k reserve, all old/new C and three CTests, nine host APK and 35 parser. Hosted CI 52010561223, nightly 52010561165, private verification 52010561632 pending at this record.

### Citizen presentation and unified magic compatibility (post 5700690)
Actual exact baseline: 279 regular Rust library tests passed, 2 existing
ignored. Unified-mode compatibility fixes: known old Start modes map to the
same new session; invalid legacy magic states are rejected before any
mode clearing, research widening or post remapping. Added a bounded,
read-only ABI20 citizen page with actual names, stable IDs, appearance seeds,
life stages and canonical founder presentation bindings. The existing ABI20
view remains unchanged. Nonfounder body options are visual-only, never
computed from reproductive roles. No OriginFall integration or canonical
nonhuman biology is introduced. Coordinate/world/resource authority mapping
and physical Android verification remain required.

Host verification: 311 ordinary Rust tests (281 library + 30 integration),
zero failures, two pre-existing ignored long-duration tests. Strict Clippy,
rustfmt, all standalone C++20 public-header checks, native CTest 3/3,
release build and exact exported-symbol comparison passed. 22 independent
C executables covering ABI1–20, dictionary and transaction probes passed;
transaction stress reported 865 accepted, 2335 rejected unchanged, 2560
mutations. Native ASan/UBSan 3/3 passed with local leak checking disabled
because this sandbox prevents LeakSanitizer operation (all three LSan
runs failed with the ptrace environment error, not a detected leak).
Hosted leak checking was not weakened. The compiled citizen JSON fixture
produced actual pages for five canonical humans and 32 synthetic residents;
no world state changed for view queries. Previous hosted CI was a runner
pre-step failure; new hosted results and Android execution are pending.

Follow-up on exact 88001c2: complete existing tools/check.sh host gate exited
0, including all benchmark smoke and the 200-module traceability audit.
Official Android NDK r28c download matched Google's package SHA1. All three
API24 native ABI release builds and exact exported symbols passed. Actual
API24 x86_64 TCG shell runtime passed the v20 probe, transaction stress,
exact cross-platform citizen fixture and 1,000-person/10-day benchmark
including exact save/load and Linux host hash. See dated machine-readable
report; physical Android, ARM runtime and API30 are still unverified for
this candidate. Hosted CI failed before any step both attempts. Neither
host nor emulator success resolves the separate coordinate/resource/time
authority contracts, incomplete 200-module implementations, canonical
blockers, missing visual age stages, or native game integration. Do not
interpret this milestone as production v1.0.

### 2026-12-28 native integration-readiness follow-up (Godot host)

OriginAI native source unchanged from verified ad740b2; exact 146 source/build
files recovered and rebuilt as a Linux release using Rust 1.101.0/CMake
3.31.10. New verified private OriginFall main
`bf4f477cd46f24b839a0ffa440240325940d8e1d`.

- 126 original checked citizen visual primaries, including four human elders.
  Previous 122 rows and five founder bindings unchanged. Actual Godot visual
  gate 2,382 checks/0 failures; actual native 37-human fixture resolves all
  37 including elder; 132 checks/0 failures. No biological or canonical
  species mapping invented.
- Local geographic presentation frame: actual 100 m integer native cell
  centres mapped via OriginFall spherical geodesic in a bounded 128 km frame.
  4,653 checks/0 failures; generated actual globe/atlas identity and camera
  rebase tests, exact inverse. This is not a global native coordinate
  reinterpretation or common terrain.
- Real host v20 chunk/stock fixture: 25 actual native chunks selected from
  103 bounded queries, 125 real spherical cell-centre samples. Same numeric
  seed and dry anchor still mismatch wet/dry for 12 deliberately selected
  native chunk observations (not a representative mismatch rate).
  Actual native owned gather3/deposit2 preserved entity wood1/settlement
  wood2, read-only receipt hash unchanged
  37dcf7d67db03163ca3853cbbd50c79d939a829ca802c5ed3ac181f48a4aaf90.
  Godot 103 checks/0 failures. Native 21-slot read-only resource projection
  tested against actual 2,368-resource/476-recipe catalog (180 checks).
  No conversion or stock cross-credit is authorized.
- Existing **synthetic** district workforce (not canonical-world integration)
  now binds explicit relative local/native days and owner revision, one
  owner-only tick, checkpoint v3 chronology, late-start/foreign stale
  rejection. Real Linux native GDExtension tests: workforce 717 professions,
  magic 216 spells, complete session save/restore 18 checks/0 failures,
  repeated exit0. Also 97 controlled chronology assertions, existing
  save recovery55, live independent scene32, 365-day calendar replay,
  strict runner selected four tests passed. Standalone v1/v2 saves remain
  compatible; verifiable zero-offset attached legacy accepted; unprovable
  late-start offsets rejected without reset.
- Evidence lives in OriginFall docs/production and
  world_generation/verification/integration, not copied native libraries.
  Existing 200-module ledger is unchanged: these are integration boundaries,
  not completion of every simulation module. Native engine code/ABI not
  changed. Hosted CI still fails before steps; Linux/previous API24 shell
  evidence distinct from a physical Android game or actual full integration.

Next: design an explicit terrain authority shared by both runtimes (native
chunk-only terrain cannot represent 100 m-scale narrow rivers), exact
resource ID/unit authority and atomic transactions, canonical species/stages,
clock and save ownership; continue dependency-ready implementation rather
than silently equating native/separate world state. No founder canon changes.

## 2026-12-29 — bounded local terrain authority (experimental additive v20)
Baseline verified on main 755e27c80d099bd76c646f42335fc87c7633245d.
An opt-in v20 constructor accepts one immutable trusted sampled OriginFall
source receipt; 100 m native cells, 32×32 centres per chunk, at most nine
chunks. Procedural canonical default and legacy save/ABI paths unchanged.
All terrain-dependent native movement, stock, ecology and weather sites use
the same selected source; unmapped/mixed/unsupported/saline/ocean chunks
are blocked and create no resources, freshwater remains impassable. Native
stock and climate are native balancing models, not spherical physical
quantities. Actual fixed OriginFall seed 42891 sampling and native seed
20261227: 9,216 Forest centres, real native Om voluntarily crossed into
the adjacent mapped chunk; save/replay and nonmapped rejection verified.
Ordinary canonical calibrated seed day30 hash
cf54057880b9eecdd8309d5bb32d5ff70582cf2911eddf0d2a15c5c576d720a5 unchanged.
The approved single-source experiment is not a full shared globe, an
independent/native stock conversion, or authorization to merge saves.

Exact final hardened host tools/check.sh completed exit 0: 318 Rust tests
passed, two pre-existing ignored, C++ 3/3, strict formatting/Clippy,
all existing C consumers and new local terrain C consumer, exact public
export list, complete prescribed release benchmark gate and 200-module
traceability audit. Android CI is separate; do not claim physical-device
validation. See [source contract](docs/local-terrain-contract-v1.md).
OriginFall prepares a separate, explicit bounded mapped prototype pinned to
the exact verified native dependency; ordinary five-founder and independent
world paths remain separate. Generalized seed-selected mapping and physical
mobile startup latency remain open. No founder-loss/genetics canon changes.

## 2026-12-29 — additive v20 planned route receipt
Base 233b8c8 terrain-source API verified all four CI jobs incl API24/API30.
New read-only planned-route receipt exposes exactly the existing validated
Rust queued cardinal route for one public NPC, at most 96 cells, caller-owned
808-byte versioned C structure. Invalid or incomplete-day query leaves
output unchanged, no recomputed route, no new state fields/serialized
history, no simulated position or resource changes, no private goal exposure.
The receipt is a future plan, NOT a traveled route or guarantee of arrival.
Native default state hashes, old ABI and save compatibility remain unchanged.
Actual independent native C consumer: Om accepted exact 20-cell plan; day1 at
(-11,0) with 9 remaining cells, repeated 128 queries unchanged native hash,
work budgets1/512 and compact checkpoint exact. Actual native host official
tools/check.sh gate exit0: 319 Rust passed, 2 prior ignored, C++3/3, formatting/
strict Clippy/public headers, all C consumers and exact 2,062 exports, complete
release benchmark and 200-module traceability assertions. Android CI separate.
See docs/planned-route-v1.md. A future separate optional transient observer
may report actual committed positions, but queued route receipt must never
be repurposed as traveled animation history.

### 2026-12-29 OriginFall committed-movement presentation contract
The optional additive ABI20 actual-movement observer records one living
selected actor's latest completed-day sequence (start plus up to 12 actual
cardinal movement assignments), not a planned route or inferred history.
Existing Rust authoritative state, ABI layouts, exact compact saves and
hashes remain unchanged. Pending reads return BUSY; save/load, selection
change, disarm and death discard ephemeral observation. The actual C
consumer observed Om day1 12 occupied cells including start, endpoint
(-11,0), identical hash/save bytes observer off/on and work budgets1/512.
Rust death and overflow regressions preserve authoritative state. The
host frontend may animate actual sequential points only in a retained
selected rig and only one visible completed-day transition; no simulation
subcell movement, physical travel speed or private motivations exposed.
See docs/committed-movement-v1.md. OriginFall remains a separately pinned
consumer; native API compatibility and physical Android validation must
not be overstated.
Verified official host gate exit0: 321 Rust passed (291 library plus 30
integration), two existing ignored, C++3/3, strict formatting/Clippy,
all public header and C consumers, complete release benchmarks and
200-module traceability. Exact host release SHA256
29638bdc5457bd45c5d397815ac1622456893441a64c4a41d7e66f56b85ab3a7.
New exported functions are additive; Android CI and actual consumer
APK validation remain separate.

### 2026-12-29 guarded local chart extension
Additive v20 terrain schema2 accepts one explicit idle 3×3→5×5 source
extension. Parent receipt reconstructed and exact hash checked on every
new receipt/load; all existing central classes/samples/anchor/revisions
unchanged. New valid dry classes use existing lazy native capacities
only; existing owned stock, routes, day, settlements, pending work and
Great Renewal status preserved. Mixed/unmapped/saline chunks are blocked,
no fabricated subcell path or resource. Actual seed42891 fixed outer16
forest receipt f2d388… and actual shoreline fixture five mixed chunks
blocked (2,293 freshwater samples), eleven forest. Prior original v1
compact byte identity independently reverified (2670 bytes, SHA
cc645e837e6af9367a04928bc8300471869d43ac3b674415e81b2bed777bcfc5);
old capable observer binary reads v1 and rejects schema2 explicitly.
Actual new release SHA e0c5a897a6d6c2b35a0ef01e92a79cfed4b6fe5a85487fe3070dcd1326b660c4.
Separate OriginFall mapped v2 checkpoint is required; no physical
Android/full planet alignment claim. See docs/native-local-terrain-expansion-v2.md.
Final official host gate exit0: 324 Rust passed (294 library, 30 integration),
2 prior ignored, C++3/3, strict fmt/Clippy, exact 2065 exports and public
headers, all native C consumers including real expansion, Python37, full
release benchmarks and 200-module audit. Actual independent extension
frontend 37/37 host checks is separate OriginFall evidence; Android
native CI and game APK validation remain pending for this exact commit.
