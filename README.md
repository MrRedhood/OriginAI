# OriginAI v0.24.0

Private development build on main. The [requirements matrix](docs/requirements-traceability.csv) tracks the approved 200 simulations. Five narrow requirements have verified implementations, 116 have partial coverage and 79 are unimplemented. These counts do not measure integration readiness. See [current evidence and blockers](continuity.md) and the [API contract](docs/api-contract.md).

Use `originai-cli spatial-create --version 20 --seed 1 --scenario canonical --waste-pressure 1 --output arrival.json` to opt into local organic waste effects. A new arrival has no settlement or provisions. The [C test](tests/session_v20.c) shows how to establish a camp, deposit real gathered food, step, reload and inspect exposure. Older modes retain their existing behavior. Use `--settlement-autonomy 1 --camp-reserves 1` to permit unassisted camp provisioning through the existing Supplies goal.


**Mission — SURVIVE.** OriginAI is a private, offline, headless simulation engine for later integration with OriginFall. Model 2 gives the five founders persistent personalities, emotions, local communication, relationships, learned resource locations and independent goals. It has no UI or network service.

## Model 6 conserved economy
Actual optional v6 adds a small primitive production and storage ledger, voluntary local work with reservations and tool wear, exact processed-goods ownership, mass-preserved waste and salvage, building condition/repair/demolition, generic seed selection/crop growth and harvest with moisture/terrain/weather, owned water treatment and heat service, and voluntary local reciprocal barter. Existing spatial and family simulation is preserved. No full market, banking, industrial production chain, sanitation network or electricity grid claim. New additive versioned ABI and compact persistence, explicit safe v5 boundary upgrade. Earlier schema behavior/digests unchanged; verify exact v6 hosted CI before claiming Android runtime. Physical Android performance remains not verified.

## Model 5 family and lifecycle candidate
New explicit v5 schema extends the same Rust-owned spatial world: adult-only directed attraction, independent consent and parenthood intentions, optional mutual commitment, kinship/health/physical proximity gate, actual probabilistic abstract conception, gestation, nutrition and loss, budgeted newborn transactions, persistent IDs and parents, guardianship, care, age stages and death, neutral procedural inherited appearance and weak temperament predisposition. No predetermined pairings, consent setter, guaranteed reproduction, or underage romantic/reproductive interactions. The canonical five-founder start remains five; only actual validated births add descendants. Intact founders ascend together at Year32, descendants continue; early-founder loss and the genetic-diversity mechanism are deliberately unresolved. New additive C ABI `include/originai_v5.h` and explicit v4→v5 completed-boundary migration, legacy readers/digests retained. This is a development candidate, not a claim that every human, family, social or species system is complete.

## Model 4 unified spatial cognition — initial development phase
Model 4 extends the same authoritative spatial world with Rust-owned personal plans, goals, directed sparse relationships, bounded event memory and voluntary settlement task coordination. It calls a pure C++20 integer utility evaluator using copied traits, feelings and local conditions; Rust validates every returned score and owns movement, task reservations, health and transactions. Model 3 remains byte-compatible and a boundary upgrade explicitly enables model 4. The initial model 4 phase was followed by real S0–S4 aggregate responsibilities and actual 100,000-person single-world 30/365-day tests. Exact v0.4 CI 51974466501 passed all four jobs; physical Android and million-person scale remain unverified.

## Model 3 spatial foundation
The separate `WorldV3` Rust engine and `include/originai_v3.h` expose dynamic identities, a shared lazy procedural world, movement, owned inventories, weather and injury, individual knowledge and teaching, basic settlement construction, and two working levels of individual simulation. The original model 1/2 engine, CLI, save readers and public C ABI remain available with their historical replay hashes. Model 3 is not an automatic replay conversion of a progressed historical save.

```sh
cargo test --locked
cargo build --release --locked --example shared_world
target/release/examples/shared_world 10000 30 12345
python3 tools/shared_world_bench.py
```

The 5-person benchmark is canonical; larger populations are explicitly synthetic and share one world. Model 3 itself has no births, governments, markets, warfare, cloud model, or full S2–S4 aggregate simulation. Later schemas add hierarchical state and adult human lifecycle while preserving that behavior. See the new sections in the architecture, API contract, performance and testing documents before integrating. The version is a candidate until the exact commit passes hosted CI and Android runtime checks. Physical low-end Android validation remains outstanding.

## Build and run on Linux

Use stable Rust with Cargo, CMake 3.22+, Make, a C compiler and a C++20 compiler. Cargo invokes CMake for the native decision library. Initial dependency fetch needs a populated Cargo cache or registry access. Once cached, builds can use --offline.

```sh
cargo build --release --locked
cli=target/release/originai-cli
"$cli" simulate --model 2 --scenario five_founders --seed 12345 --days 365 --output results.json
"$cli" validate --input results.json
"$cli" replay --input results.json
"$cli" resume --input results.json --days 30 --output day395.json
```

Results double as versioned snapshots. Omit --output for JSON on stdout. Invalid input exits nonzero. Simulate accepts five_founders and the drought extinction fixture. Day zero is arrival. A year has 365 simulation days. The horizon is 11,680 days. Resume takes additional days.

## Incremental execution

Use `--model 2` for autonomous NPCs. Omitting the flag retains model 1 for existing scripts. Replay and resume select the saved model. The two modes have separate hash vectors.

```sh
"$cli" simulate --model 2 --scenario five_founders --seed 12345 --days 365 --budget 31 --output paused.json
"$cli" resume --input paused.json --days 0 --budget 334 --output resumed.json
cmp results.json resumed.json
```

The second command drains pending work without adding more days. Each budget unit covers one five-person day. Inspect state.society.minds for the latest decision, its reason, competing goal, priority, current purpose, memories and social ties. The most recent communication round appears in state.society.messages. The headless engine requires no Android components. A separate Android test APK is used only by the test harness.

## Strategic directives

```sh
printf '%s\n' '[{"day":1,"founder":1,"action":"rest"},{"day":1,"founder":2,"action":"gather"}]' > orders.json
target/release/originai-cli simulate --model 2 --scenario five_founders --seed 7 --days 10 --commands orders.json
```

Om refuses the first request because the group has no reserves. Commands are optional, use absolute future days and can also be supplied to resume. A founder makes the final decision.

## Verification

Run `bash tools/check.sh` with rustfmt, Clippy, binutils and Python 3.11+ installed. See [testing](docs/testing.md) for extended runs, sanitizers and release checks.

Read [architecture](docs/architecture.md), [canon](docs/canon.md), [API contract](docs/api-contract.md), [Android performance](docs/android-performance.md), [roadmap](docs/roadmap.md) and [current status](continuity.md). Only main is used. There is no published release or OriginFall dependency.

## Development candidate: unified spatial engine v0.4.0

The optional v4 spatial schema runs on the same authoritative Rust world as v3. Native C++20 evaluates copied bounded context; the Rust engine chooses, validates and commits all effects. The stable legacy APIs remain usable. V4 adds individual preferences, affect, sparse local relationships, bounded plans and consensual work, physical migration, real S0–S4 aggregation, checksummed compressed snapshots and an additive C API in `include/originai_v4.h`. The v4 candidate is not a public release, and it is not a completed civilization simulator. See [continuity](continuity.md), [the precise API contract](docs/api-contract.md), [benchmarks](docs/android-performance.md) and the [200-module traceability matrix](docs/requirements-traceability.csv).

The actual local 100,000-person shared-world scenario completes 30 and 365 simulated days; this is Linux x86-64 single-worker evidence, not physical Android testing. Final hosted CI and API24 runtime evidence must be recorded separately. Work continues through the authorized master roadmap.

## Current development candidate: v0.7.0

The verified prior v0.6 slice preserves autonomous families, resource ownership, primitive production, maintenance, farming, utilities and voluntary barter. Optional v7 adds real local councils, autonomous organization under scarcity, independent elections, enacted resource reserve policies, two learned social practices, and a narrow reciprocal welcome agreement ratified by two councils. The agreement affects voluntary migration preference, not authority over people or ownership.

Use `include/originai_v7.h`, v7 JSON/OAI7Z snapshots and explicit completed-day v6 migration. See the current [continuity](continuity.md), [API contract](docs/api-contract.md), [governance evidence](docs/benchmarks/v070-local-governance-smoke.json), and [canonical traceability](docs/requirements-traceability.csv). This is still a development candidate, not a complete culture/politics/diplomacy simulator, not v1.0, and not a public release.

## v0.8 development candidate

On the verified v0.7 institutions slice: actual voluntary expeditions carry individually owned supplies, physically travel, observe real local procedural resource stock, and physically return before reports enter a bounded settlement archive. Two independent returned observations and actual communal materials support comparative research, independent validation, or a real failed experiment; a verified survey technique cuts later station work from two days to one. An optional local strategic agenda enables autonomous supply preparation and research without controlling NPC consent. Optional sparse footpaths emerge from real traversals and reduce terrain travel cost; not built roads, bridges or a cargo network. No general technology tree or military system claim. See [v0.8 ABI](include/originai_v8.h), [benchmarks](docs/android-performance.md) and [continuity](continuity.md).

## v0.9 development candidate

Verified previous v0.8 CI includes real manual and independently autonomous local exploration/research and emergent footpaths. v0.9 adds actual harvest-driven habitat quality/effective capacity and bounded regeneration; fictional human-only local exposure, recovery and treatment with actual owned water/medicine, and voluntary sanitation using real communal potable stock. These are game simulation proxies, not real-world pathogen/clinical models or complete 15-species ecology. Version 9 adds checked two-generation atomic file checkpoint recovery (no silent resets), explicit capacity diagnostics and compatible independent C API. See current [continuity](continuity.md), [benchmarks](docs/android-performance.md) and [limitations](docs/roadmap.md). Remains private integration-preparation candidate, not production-complete v1.0.

## v0.10 current candidate
One Rust-authoritative offline world supports the progressively verified spatial cognition, human lifecycle, primitive economy, governance, exploration, ecological and fictional health slices. Model 10 adds real personal gift cargo: independent carrier consent, reserved owned wood/stone/fiber, timed travel, actual local recipient consent and transactional destination storage, distinct refusal/full/cancel/lifecycle outcomes. Optional autonomous offers require genuine observed earlier local contact, known settlement and actual owned surplus; disabled by default. Explicit synthetic-only lifetime-record reserve 100001–110000, initial/live limits remain 100k, version-isolated checkpoints and stronger compact compression. No commercial freight, million-person or v1.0 claim.
[200 canonical requirements](docs/requirements-traceability.csv) · [ABI](docs/api-contract.md) · [Testing](docs/testing.md) · [Android benchmark APK](docs/android-benchmark-apk.md).

## v0.11 current format-only improvement
OAI11D is a new optional lossless bounded save container, retaining the exact spatial10 authoritative state and canonical JSON hash. Only typed struct keys have short frozen aliases; ordinary map keys, values, identities, relationships and history untouched. Existing OAI10Z and ABI10 remain usable. Actual 100000-person single shared world/365-day state that exceeded raw save capacity now saved and loaded exactly: wire383935890 vs original575964687 bytes, compact39312653, hash matched. [Format and measured proof](docs/dictionary-save-format.md). Not a million-person or physical Android guarantee; integration not authorized.

## v0.12 spatial11 candidate: autonomous local settlement choice
Optional, disabled-by-default founding and joining, with actual existing local resource knowledge, owned food/water, terrain/weather, bounded site spacing and personality-based independent choice. A visitor and physically co-located host independently consent to occupied-site membership; real empty membership triggers vacancy, 30 observed days empty marks abandonment. Same historical settlement ID, stock and structures remain and may be reoccupied voluntarily. No forced movement, instant resources, automatic births or erased site. New ABI11 and OAI12D carry spatial11; old OAI11D remains exclusively spatial10. Verified 100/1000/10000 real shared worlds 30/90 days, exact repeats and save/load. [Actual report](docs/benchmarks/v0120-local-settlement-autonomy.json). Broad urban planning/government/economy remain partial.

## v0.13 behavior-preserving memory improvements
Spatial11/ABI11/OAI12D unchanged. Releases only unused buffer capacity when an actor reaches nonliving state or after validated load, retaining every actual memory, relationship, name, identity, inventory, event and historical value. Allocation-free living index validation checks same ordered IDs and human count. Paired 100k/365 host benchmark retained exact hash and save bytes; historical spare capacity 41,272,063→0, actual live Rust requested bytes down 41.27 MB, process high-water down ~32.1 MiB. CPU tradeoff measured [report](docs/benchmarks/v0130-local-historical-buffer-pair.json); this is not proof of low-end physical phone memory or million-person support.

## v0.14 development candidate — local storm inundation
Explicit spatial12/ABI12 preserves earlier world domains. Local seeded storm/terrain exposure affects actual health/movement and settlement stocks, crops and structure wear. Food losses become existing organic-waste ledger entries, not disappearing inventory. See [bounded hazard scope](docs/local-inundation.md) and [measured shared-world cases](docs/benchmarks/v0140-local-inundation.json). No hydraulic or physical-device claim.

## v0.15 development candidate — modern spatial CLI
The standalone CLI now supports explicit spatial domains 3–12 through bounded create/advance/validate/summary commands, atomic snapshot files, explicit formats and no implicit migration. Previous legacy commands remain compatible. See [headless spatial CLI](docs/headless-spatial-cli.md).

## v0.16 development candidate — voluntary local medical aid
Explicit spatial13/ABI13 adds a missing autonomous social-care action using the existing fictional Medicine ledger and actual treatment effects. Independent adult consent, genuine owned surplus, same-cell interaction and one donation/day; no forced care, medical formulas for real people, free resources or child mechanism. See [bounded scope](docs/local-medical-aid.md).

## v0.17 development candidate — autonomous local barter
Explicit spatial14/ABI14 adds optional independent initiation of the existing real reciprocal barter system, disabled by default. Complementary owned stocks, bounded local search, maker consent before reservation and receiver consent on the next day. No forced exchanges or invented trade resources, no price/currency/market claim. See [autonomous local barter](docs/local-autonomous-barter.md).

## v0.18 development candidate — voluntary communal subsistence
Explicit spatial15/ABI15 adds optional adult local distribution of already owned, unreserved communal food/water. Personal supplies and existing care take priority; no confiscation, remote access, forced labor or free resources. Actual issuance/consumption reconciles with existing ledgers and reserved sanitation units. Fictional water categories are not real safety guidance. See [communal rations](docs/communal-rations.md).

## v0.19 development candidate — finite health shelter allocation
Explicit spatial16 domain/ABI16 adds optional actual daily protection limited by the durability of a real built local communal shelter, off by default. Independent onsite health request and finite capacity, not permanent housing ownership, teleportation, or guaranteed access. Old family/pregnancy behavior remains unchanged. See [finite shelter](docs/finite-shelter.md).

## v0.20 development candidate — voluntary survey-method diffusion
Explicit spatial17/ABI17 adds optional local diffusion of an actual validated survey method. A genuine former research participant must actually migrate, voluntarily demonstrate to a locally willing independent learner, and use real shared materials. Only the real adoption affects future survey work, no remote automatic unlock, fabricated research or global technology network.

## v0.21 development candidate — observed-demand cargo
Explicit spatial18/ABI18 adds optional actual local observation of an existing foreign supply task and later real voluntary cargo. No remote knowledge beyond the recorded contact; accepted delivery credits the matching still-open authoritative supply task without creating duplicate stock. Canceled/closed or refused cases retain existing resource and consent rules.

## v0.22 development candidate — work-proven specialization
Explicit spatial19/ABI19 adds optional processing experience in five real recipe domains. Only independently accepted successful labor contributes, and bounded additional useful progress after six actual same-domain workdays never creates extra output or bypasses materials or tool wear. Old behavior remains default off.

## v0.23 development candidate — soil fertility
Explicit spatial20/ABI20 optional bounded soil history makes subsequent harvests respond to actual past crop removal. Existing fallow recovery is gradual; actual independently accepted amendment consumes privately accounted free manufactured Compost. The provisional fictional rates are not real agricultural advice.

### Experimental OriginFall local terrain source (additive ABI v20)
The optional bounded immutable sampled terrain constructor is documented in
[local-terrain-contract-v1](docs/local-terrain-contract-v1.md). The default
canonical simulation and legacy ABI are preserved. The implementation
supports only a trusted bounded local class receipt, not an allocated
planet, actual geophysical slope, shared resource ledger or physical
Android performance guarantee.

### Additive planned route receipt (v20)
See [native planned-route v1](docs/planned-route-v1.md): exact bounded
existing queued route for a public NPC, read-only, no new saved state or
movement authority. Planned cells are never a record of past travel.

### Additive actual movement observer (v20)
See [committed movement v1](docs/committed-movement-v1.md). One explicitly
selected living resident's latest completed-day trace records only actual
committed cardinal cell assignments (at most 13 cells including start).
This transient presentation observation does not change save bytes, state
hashes, queued plans, native authority or elapsed simulation time.

### Guarded mapped local expansion (additive ABI20)
An explicitly initialized, fully verified dry 3×3 native chart can extend
once at an idle completed-day boundary to a matching 5×5 receipt. The
central nine source records and old receipt digest remain exact, absent
or unsupported chunks remain inaccessible, and existing ownership and
simulation work cannot change during extension. This is bounded local
source integration, not whole-planet allocation. See
[the schema-2 terrain contract](docs/native-local-terrain-expansion-v2.md).
