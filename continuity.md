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
