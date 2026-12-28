# Interface contracts

## Public C ABI v1

Include originai.h and link liboriginai.so. The header uses fixed-width integers, C linkage and a by-value result. Check originai_abi_version() == 1. originai_simulate_v1(seed, days, directive_day, founder, action) runs a fresh five_founders world for 0–11,680 days. Seed is any uint64_t. All remaining arguments are uint32_t. Pass three trailing zeros for no request. Otherwise specify one day in 1–11,679 within the run, ID 1–5 and action 1 (gather) or 2 (rest).

OriginAIResultV1 contains five consecutive uint32_t fields (status, day, living, accepted, refused) then 32 raw SHA-256 bytes at offset 20. Total size is 52 bytes. Status 0 means success, 1 invalid input and 2 internal failure. Ignore payload on failure. Rust catches unwinding panics around simulation. Allocation aborts and process faults are outside this guarantee. No callback, memory transfer, raw pointer or handle is involved. Each call is independent. This batch ABI does not expose incremental world handles or persistence. Use v2 sessions or the Rust API for those.

The internal C++ function takes reserve 0–10, need 0–6, initiative 0–100, roll 0–99 and request 0–2. Invalid input returns 0. Valid results are 1 or 2. It is noexcept and compiled without exceptions. Existing v1 symbols and layout must stay compatible. Add a new version for incompatible contracts.

## Snapshots and CLI

A v1 result has version, state, directives, living_humans, extinct, state_hash and validation. The state contains scenario, seed, rng, day, founders, food, water and event_counts. Parse u64 numbers losslessly. Snapshots and command inputs are capped at 128 KiB each. Commands use an array of objects with day, founder and action (gather or rest). At most 512 distinct (day, founder) keys across a run. Future orders remain scheduled across checkpoints. Orders after extinction never execute.

Rust World::step returns one day's events. World::advance stops on extinction. Requests beyond the horizon fail. World::save writes and syncs a create-new sibling temporary file before rename and directory sync on Linux. Use one writer per save destination. If interrupted, reopen the last completed file. Directory sync failure can occur after rename. Keep independent backups where needed.

The digest is SHA-256 of compact serde_json encoding of [1, state, directives] in v1 struct field order with sorted directives. Display uses lowercase hex. Redundant summaries are independently checked. This is a reproducibility check, not authentication. Unknown fields, unsupported versions, invalid orders, mismatched snapshots and truncated JSON are rejected. Load verifies a full reconstruction from seed before returning saved state. Replay returns the reconstructed world after the same comparison. Validation cost grows with simulated days. The v1 horizon bounds this cost. No migration from future formats is implicit.

## V2 sessions

The original ABI probe remains 1 for existing binaries. Version 2 adds six independent symbols and ORIGINAI_SESSION_VERSION. OriginAISessionV2 is opaque caller-owned storage with 1,024 bytes and uint64_t alignment. Rust constructs and owns the internal World. Never inspect, copy, serialize or concurrently access the storage. Pass fresh storage to init or load. After success, close exactly once before reuse or deallocation. Calls borrow addresses only for their duration. Passing invalid, aliased, uninitialized or already closed storage violates the C contract.

| Symbol | Operation |
| --- | --- |
| originai_init_v2 | Create a five-founder world for the given seed. |
| originai_order_v2 | Schedule gather (1) or rest (2) by future day and founder. |
| originai_advance_v2 | Queue additional days and execute at most budget whole days. |
| originai_save_v2 | Copy compact snapshot bytes to a disjoint writable buffer. Capacity 131,072 is sufficient. Use the returned length, no terminator. |
| originai_load_v2 | Validate disjoint input through complete replay before constructing a session. Only v2 snapshots qualify. |
| originai_close_v2 | Drop live Rust state and return a status code. |

OriginAIResultV2 is 56 bytes. Six u32 fields give status, day, advanced, pending, living and written, followed by 32 SHA-256 bytes. Status codes match v1. Only use payload fields after success. The hash includes pending days, all minds, recent messages, counters, RNG and sorted commands. Hash input is compact JSON for [2, state, directives]. This layout intentionally differs from model 1. Save and load support both models through the CLI without converting past trajectories.

One work unit is one atomic five-person region-day. Zero budget queues work without running it. Zero additional days drains the queue up to budget. The horizon check includes pending work. Extinction clears unexecutable work. A failed day never commits. A failure after earlier days leaves completed days committed. Rust returns Progress on success. The CLI writes progress to stderr and the snapshot to stdout or the selected file. This budget does not limit explicit save validation, which replays from arrival.

## Version 3 — independent opaque spatial session
Include `originai_v3.h` (shipped alongside the unchanged v1/v2 header). The v3 interface has new prefixed symbols; legacy `originai_abi_version()` and v2 functions remain unchanged. `originai_v3_version()` returns 3. All mutable world state is behind an exclusive Rust-owned opaque pointer; call create/load with fresh caller-owned handle storage, do not copy or share handles concurrently, close exactly once, and never pass a forged, stale or freed pointer. Outputs are disjoint caller-owned copies; no C++ exception or Rust panic is allowed to cross the C ABI.

* `population`, `entity` and `next_entity_id` in the population snapshot support enumeration via the stable ID interval [1,next_entity_id), including dead and retired tombstones. Names use UTF-8 bytes and an explicit length. `spawn_synthetic` and `retire_synthetic` cannot mutate canonical founder count.
* `chunk`, `weather`, `destination`, `gather`, `transfer`, health and knowledge queries use signed integer cell/chunk coordinates and copied snapshots. Resource enum order is food, water, wood, stone, fiber, medicine. Health is 0–100; weather temperature is tenths of °C. Invalid indexes fail. No mutable state pointer is exposed.
* Establish/invite/settlement/deposit/withdraw/propose_structure and LOD configuration expose the bounded model 3 operations. A construction proposal is not an immediate completion or forced citizen compliance. Mutating directives during partial work return BUSY.
* Advance accepts additional days and a work-unit budget; pass 0 days to drain queued days. An in-progress day is exported separately from the last completed day. Budget exhaustion is success with outstanding work, never a skipped day.
* Hash is exactly 64 ASCII hexadecimal bytes without a terminator. Save first queries required size via NULL buffer and zero capacity; allocate that length, then save, or receive required length with CAPACITY. Invalid or corrupted save fails closed. Load only accepts schema 3; preserve old handles via their original Load ABI. Pristine canonical v1/v2 arrival can be explicitly migrated using `originai_v3_migrate_arrival` and receipt; it refuses progressed/fixture snapshots without destroying input. All lengths are bounded; no implicit truncation. The Rust file API additionally provides atomic disk save and compatibility routing.

Status | Meaning
---|---
0 | OK
1 | Invalid argument or state
2 | Internal error trapped at boundary
3 | Busy (partial work in progress)
4 | Capacity or arithmetic limit
5 | No finite valid route
6 | Insufficient owned or available resource
7 | Unresolved canonical transition
8 | Bad save / validation failed
9 | Explicit migration not applicable

See header for fixed-width struct members and `tests/session_v3.c` for executable host and Android examples. ARM alignment can differ; callers must compile the provided header rather than assume Rust, C++ or platform-specific layouts.

`originai_v3_offer_destination` assesses a player strategic travel proposal: status OK means the offer was evaluated, not necessarily accepted. `originai_v3_travel_decision` copies the latest response (present=0 if none), with target, day and reply. Refusal leaves the earlier route intact. Invalid output or partial scheduler state does not mutate; independent underlying destination API remains documented as an already accepted low-level routing operation.

## ABI v4 candidate

Include `originai_v4.h`; check `originai_v4_version()`. The v4 handle is opaque, allocated by create/load/migrate, exclusive to one owner/caller at a time, and released exactly once with close. No internal mutable pointers or callbacks. All snapshots, arrays and SHA-256 (64 ASCII hex bytes, not NUL-terminated) are caller-owned copies. Use the precise fixed-width layouts documented in the header. Existing v1, v2 and v3 symbols remain compatible, and v3 cannot accidentally accept new v4 handles/envelopes.

The additive interface covers population/entity/health/knowledge, personality/moods and goal/plan receipts, directed relationships, known settlements, task and worker leases, settlement inventory and construction, voluntary migration or travel offers, chunk/weather, explicit five-tier interest configuration, aggregate settlement/region/planet snapshots and four cumulative event counts. Return 0 on valid assessment (including explicit refusal as response data); nonzero status codes distinguish invalid input, internal failure, busy, capacity, route/stock errors, unresolved canon and malformed saves. The migration receipt records old/new versions and hashes, days, preserved entity records and newly initialized positions; reason codes identify unsupported historical or partial-day semantics. No private relationship details should be directly shown by a future player-facing adapter without appropriate visibility rules.

`advance` accepts additional days and a deterministic work-unit budget, with pending days and in-progress day returned; subsequent calls with days=0 resume without double-processing. `advance_constrained` accepts host-supplied resource pressure bits, clamps to the minimum requested/battery/thermal/memory budget and evicts derived caches for low memory. It does not read unpredictable platform wall time into state. The worker API only accepts 1; 2/4 are explicit unsupported input rather than decorative Settings. Current region, path and chunk cache sizes available through existing summary/execution queries.

Save format 0 is compact checksummed v4, 1 is JSON; query size with NULL and capacity=0, then provide at least the reported writable bytes. State must not change between size query and copy if the caller wants identical length. Load validates data and envelope; no borrowed pointer persists. The Rust file API supports atomic save; the caller of copied C buffers handles file write atomicity itself. V4's development-snapshot format changed during this milestone; only final schema and previously supported v1–v3 formats are promised, not transient intermediate v4 development fixtures. Early founder loss and progressed legacy nonspatial ownership reconstruction remain explicit blockers.

## v5 additive C ABI

See `include/originai_v5.h`. Unique opaque v5 handle, one exclusive caller, version 5; v1–v4 contracts retain exact existing layouts and behavior, and older APIs reject newer snapshots/handles. Fixed-width copied human records include age/stage, parent IDs, active/former guardian queries, neutral visual genome and founder lineage marker, directed relationship/commitment/parenthood intent receipts, eligibility query, pregnancy status/consent-day/age receipt, bounded retained family events and cumulative counts, population and birth progress, local operations, exact replay and hash. No direct setters for consent, love, conception, pregnancy or parentage. Refusal is a meaningful simulation outcome. Recent abuse records and safety gate do not rewrite independent choices. Treat private NPC records as debug/integration information; an authorized future game adapter must restrict player-visible information.

Save compact v5 format=0 or plain JSON format=1. Buffer length negotiation is explicit, insufficient buffer left unchanged with required length reported. V5 uses distinct compact magic and checksummed typed data; existing v4 representation unchanged. Explicit migration from verified safe v4 completed boundary (pending future days supported), older sources only via prior safe migration; reject progressed nonspatial and unsafe active-partial history rather than dropping information. No physical-device or ABI-v5 hosted claims until the exact candidate CI passes.

## v6 additive C ABI candidate

See include/originai_v6.h. Opaque exclusive-owner version 6; v1–v5 abi/valid snapshot behavior unchanged. Copied query records for stable processed goods, recipe input/output/required labor, shared/personal stock, capacity/ledger totals, processing jobs and worker leases, building condition, farm plot and utilities. Offer/cancel processing and real property transfer/withdraw/deposit use authoritative validations. New bounded barter offer/query/cancel APIs expose actual state and never force acceptance. Inherited v5 profile/relationship/lifecycle queries remain available with appropriate future game visibility rules. Distinct v6 plain and compact save/load, checked explicit v5 safe boundary migration and rejection of incompatible inputs. Exact exported symbol list and independent C probes required. No fictional market/currency or broad economy claim beyond implemented kernel.

## ABI v7: community governance, learned practices, reciprocal welcome agreement

`include/originai_v7.h` uses the independent versioned opaque world handle, inherited spatial/family/economy methods, sized snapshots and unchanged explicit buffer ownership rules. `originai_v7_version()` returns 7; the old ABI versions are retained. `originai_v7_form_council`, `propose_policy`, `request_council_exit` are validated proposals, not forced obedience. `council`, `council_member`, `election_vote`, `policy_vote`, `council_events`, `council_event`, `person_culture`, `community_culture` return bounded snapshots of actual recorded state. Missing councils are represented by the documented present flag; no direct setter can insert votes or learned practice. The C enum provides explicit supported reserve policies and event kinds.

`originai_v7_propose_welcome_treaty` requires a same-cell encounter between different elected leaders; independence/refusal remains in results. `treaty_count`, `treaty`, `treaty_vote` report actual separate electorates, vote records, bounded status, contact location, ratification/expiry and derived active state. A successful call means a proposal recorded, not a guaranteed ratification. Existing opaque handle locking, validation and error-code conventions apply.

Use explicit model-7 JSON or checksummed OAI7Z compact. Version-specific readers reject incompatible schema; completed-day v6 migration preserves spatial/economy/individual state and initializes optional governance as absent (never invents councils). Original input remains caller-owned and unchanged. Old v1-v6 snapshots retain old readers. No raw internal pointer or unversioned binary layout is exposed. See independent C fixture `tests/session_v7.c`.

## ABI v8: exploration, comparative research and optional footpaths

`originai_v8_version()` returns 8, with separate opaque handle and v1–v7 readers/symbols preserved. `offer_expedition` is a validated voluntary travel request; outputs include actual consent outcome, location, progress, owned supply requirements and consumptions, terminal reason and observation provenance. Only physically returned completed observations qualify for settlement `archive_observation`. `propose_survey_research`, `cancel_survey_research`, `research` expose independent observer IDs, real trial consumption/outputs, genuine validator identity, success/failure, reservation and status. `survey_technology` explicitly exposes absence or verified survey-day reduction. `configure_science_agenda`, `clear_science_agenda` set or clear a local strategic priority, not forced behavior or inaccessible resource information. C snapshots use caller-owned explicit typed structures, no internal mutable pointer. No direct set-consent or set-technology API.

Optional footpaths: `enable_footpaths` activates empty authoritative observation ledger at a complete boundary, not a built path; prior versions/default v8 remain unchanged. `footpath_summary` reports enabled, actual tracked/established edge count, total actual traversals and omitted-at-cap count. `footpath` uses unordered adjacent valid endpoints and returns presence, stable ordered coordinates, actual traversals/last use and current effective wear. `footpath_cost` exposes the terrain cost for valid adjacent passable positions, excluding dynamic weather penalty; invalid/nonadjacent locations fail. No manual path-formation setter. Existing concurrency, ownership and FFI error guarantees retained.

Checksummed OAI8Z snapshots, v8 JSON and explicit completed-day v7 upgrade initialize no research, agenda or footpaths. Prior readers reject incompatible schema; source input remains unchanged; actual pending work resume tested.

## ABI v9: ecological state, fictional human disease, sanitation, robust file recovery

`include/originai_v9.h` is the independent versioned handle/API9; earlier symbols/readers preserved. Ecology query returns known/unknown projection, two habitat-support proxies, effective/available resource capacities, actual harvest and pressure/recovery ledgers without mutating the world. Disease population, case and history report abstract actual human game stages/exposure events with bounded data; no setters for infection, real pathogen or human medical advice. Sanitation proposal, cancel, job, service and actual water reservation/spent query follow local validation, real potable ownership and voluntary work; successful proposal is not guaranteed completion. Unsupported species biology remains explicit rather than applying human assumptions.

File checkpoint functions `originai_v9_checkpoint_save`, `checkpoint_load`, `checkpoint_inspect` are additive, accept caller-owned UTF-8 directory bytes (bounded 1–4096, no NUL), caller precreates private persistent writable directory. Cooperating callers may receive Busy if concurrent. Explicit report has selected generation/slot, state hash, checked peers, invalid reason and durability uncertainty. Existing versioned buffer APIs unchanged; distinct errors 13 no valid generation, 14 divergent same-generation conflict, 15 I/O, 16 rename succeeded but directory durability uncertain (inspect to resolve; not a confirmed durable save), 17 unsafe path type. Missing directory isn't created. Corrupt or absent slots never invent inhabitants/resources/history; fully invalid store preserved for diagnosis. Caller owns pointer buffers, successful new handle closed by API. Scope is private cooperative directory, checksums not authenticity. Old v1–v8 unchanged; v8→v9 explicit safe completed-boundary migration initializes no invented diseases or habitat historical damage.

Read-only Rust developer `footprint_v9`/ `compact_preflight_v9` are bounded serialization diagnostics, not promised production game API or heap measurement.

## ABI10 development candidate
See include/originai_v10.h. Exclusive opaque version10 handle; v1–v9 existing headers, exported symbols, readers and historical digests preserved. Explicit completed-boundary v9 migration; canonical/default reserve disabled. Cargo offer/cancel/query, immutable totals, optional autonomy/contact/origin queries and synthetic-only record reserve are exposed using typed validated structures. Caller cannot directly set consent or acceptance, or inject materials. Version10 checkpoint-a/b.oai10c independently from v9, shared cooperative lock. OAI10Z stronger codec uses existing bounds and rejects malformed or over-capacity saves without truncation.

## Additive dictionary persistence format 11
include/originai_dictionary_v11.h exposes eight new explicitly named functions for format identity, wire raw count, bounded preflight, dictionary save/load and the independent two-generation checkpoint methods. Handles remain ABI10 spatial10; old ordinary OAI10Z methods retain exact behavior. Size-only save streams to discard sink; caller-owned buffers and explicit bounded capacities, short buffer untouched. Checkpoint-a/b.oai11d independent of plain slots; see [format](dictionary-save-format.md).

## ABI11/spatial11 (package v0.12)
Separate include/originai_v11.h, opaque world11, prior ABI1–10 and format11 spatial10 APIs unchanged. Explicit optional domain state enabled by new constructor/migration; compact magic OAI12D, independent checkpoint-a/b.oai12d. New public settlement autonomy switch/query, lifecycle snapshot with optional dates and counts, stable IDs. Source migration preserves old records and stores only actual observed empty date, no invented prior history. Prior OAI11D remains exclusive spatial10, explicit migration to new state. Four new lifecycle interfaces with checked existing handle ownership, no mutable internal pointer or forced worker/consent. Canonical scenario still exactly five founders.

## ABI12/spatial12 (v0.14)
See include/originai_v12.h. Separate opaque world12 handle; old ABI and formats still supported. Explicit boundary migration from spatial11 preserves all earlier state; new record ledger starts with no invented historical event. OAI13D compact save format and independent OAI13CK checkpoints. Queries copy severity and actual settlement loss/affected-day records into caller-owned bounded structs; no arbitrary hazard, resource or health setters. Local severity is fictional game balancing, not measured water depth.

Package v0.15 adds a headless process interface without changing public C ABI. See [CLI contract](headless-spatial-cli.md). Explicit domain is mandatory for spatial create/advance; format defaults to JSON unless selected; callers control work and continuation.

## ABI13/spatial13 (package v0.16)
Exclusive version13 handle via include/originai_v13.h, OAI14D compact persistence and independent checkpoint slots. Prior ABI1–12 and historical formats remain available. Explicit completed-boundary migration rejects queued unfinished time, preserves all earlier state and initializes no fictitious aid history. Read-only copied medical aid summary/event/donor/vitals queries report realized fictional aid; no pointer to state or setters for medical need/consent. Event storage retains 256 newest observations and exact lifetime donor totals. CLI now supports explicit spatial13 without silently migrating older saves.

## ABI14/spatial14 (v0.17)
Exclusive include/originai_v14.h handle, OAI15D compact and independent checkpoint generation slots. Explicit migration preserves existing manual pending reservations and rejects queued work. Policy toggle deliberately disabled by default; bounded copied summary/maker/provenance queries, no forced actor consent or material injection. Existing ABI1–13 preserved. Headless CLI --auto-barter 0|1 accepted only for new spatial14 create; existing commands retain behavior.

## ABI15/spatial15 (package v0.18)
Exclusive include/originai_v15.h handle, OAI16D compact format and independent OAI16CK generations. Earlier ABI1–14 preserved. Explicit policy toggle off by default and completed/no-queued boundary. Copied ration summary/site/event queries preserve exact actual ownership/consumption distinction and bounded newest256 window. Source migration preserves earlier stocks and historical state without inventing assistance events. Modern CLI supports explicit spatial15 and create-only --rationing 0|1; optional --auto-barter retained for spatial14 and later.

## ABI16/spatial16 (v0.19 candidate)
Exclusive include/originai_v16.h, OAI17D compact and independently versioned checkpoints. Explicit completed-boundary upgrade; policy off by default. Copies summary, actual availability and daily claim records without mutable pointers or forcing a person's choice. Modern CLI explicit spatial16 and create-only --finite-shelter 0|1; earlier optional policies remain available in supported later domains.

## ABI17/spatial17 (v0.20 candidate)
Separate include/originai_v17.h and OAI18D compact/checkpoint format. Earlier ABI1–16 and save formats retained. Explicit optional survey diffusion flag, read-only copied adoption/demonstration summaries and effective survey duration; no direct setter for validated method or actor consent. CLI explicit domain17 and --survey-diffusion create-only flag.

## ABI18/spatial18 (v0.21 candidate)
Exclusive include/originai_v18.h and OAI19D compact/checkpoint. Explicit policy default off. Copied actual demand/contact/proposal link, credited amount and task progress/worker count; no setter for false observations or recipient agreement. Earlier ABI1–17 and legacy manual cargo remain unchanged. Explicit CLI domain18 and create-only --demand-cargo 0|1. Bounded Android benchmark report chunks retain fresh run/PID and checksum validation; not authentication.

### ABI19/spatial19 (v0.22 candidate)
New include/originai_v19.h, OAI20D/CK, explicit create-only CLI domain19 and --work-proficiency 0|1. Copied per-worker profile, job-domain and aggregate accounting; default disabled. Existing ABI1–18 and prior compact snapshots continue unchanged; explicit upgrade creates zero training records. Disable retains records, stops new benefits.

### ABI20/spatial20
Include/originai_v20.h, OAI21D/CK. Copied soil state, summary and recorded harvested fertility. CLI explicit --soil-care 0|1 with domain20, default off; older formats and ABI versions unchanged. No invented past fertility loss on migration.

## v0.24 optional extension to spatial 20

The existing opaque handle and copy-out ownership rules apply. No struct layout or prior symbol changed. The two additional functions are declared in `originai_v20.h`.

- `originai_v20_set_waste_pressure(world, enabled)` accepts 0 or 1 at a completed boundary without pending work. Invalid values return 1 and busy worlds return 3.
- `originai_v20_waste_exposure(world, settlement, out)` reports enabled state, current onsite organic units including reservations, exposure days, last exposure day, capped load summed across days and cumulative damage in vegetation then wildlife order. Unknown sites and null output return 1. A valid unexposed site has zero history. Use the ecology query for current support after recovery.

The CLI flag `--waste-pressure 0|1` applies at spatial20 creation. JSON and OAI21D retain the optional `waste_v1` record once enabled. Never-enabled worlds omit it and preserve historical hashes. Readers predating v0.24 reject the extra field. Keep an earlier save for downgrade. No migration fabricates exposure before opt-in.

### ABI20 camp provisioning

`originai_v20_set_camp_reserves(world, enabled)` accepts 0 or 1 with no pending days. Enabling requires settlement autonomy. `originai_v20_camp_reserves(world, out)` copies the setting. Disabling settlement autonomy also clears provisioning. Older saves default to off. The optional serialized field is omitted when off. Builds predating the extension cannot read enabled saves.

Use `--settlement-autonomy 1 --camp-reserves 1` on spatial20 creation. The command permits larger voluntary Supplies batches. When a healthy, nontravelling, unaffiliated adult has recent local food and water observations, sufficient reachable stock and inventory room, the native utility scorer considers the bounded deficit of the scarcer personal reserve. This motivates meaningful reserves before daily consumption; the existing emergency, personality, skill and activity scores remain authoritative. The existing site conditions, individual traits and deterministic voluntary founding decision are unchanged. The option never instructs a specific person to found a settlement, changes starting supplies, or promises that a camp will be founded. The public ABI and save representation are unchanged; enabled worlds may make different future decisions under the corrected preference policy.

### ABI20 citizen presentation page

The additive `originai_v20_citizen_view` consumes the existing bounded
`OriginAIViewRequestV20` and produces caller-owned `OriginAICitizenViewRowV20`
records with the same cursor, completed-day, shape and capacity constraints as
`originai_v20_view`. No existing record or symbol is changed. Each row adds
the actual stable display name (UTF-8, at most 80 bytes plus NUL), human genome
appearance seed, human life stage, canonical founder ordinal (zero otherwise),
and a presentation-only body archetype. For the canonical founders use the
established Om male-shaped and four female-shaped archetypes. Other human
appearance selection is deterministic from the stored appearance seed, not
reproductive role, gender or a new biological attribute. No inferred
cross-species mapping: synthetic nonhuman IDs remain unbound. Plots have zero
additional fields. Entity ID, not display name, is identity. No private
memories or relationship details are exported. No state mutation occurs.

The workforce Start JSON continues to accept previously valid
`realistic`, `low_fantasy`, and `high_fantasy` values in the legacy
`mode` field, but all sessions now use the single unified ruleset.
Unknown values remain invalid. Legacy district magic migration validates
old mode-specific capacities and prerequisites before clearing the mode and
widening the rules; malformed legacy data is rejected.

### Verified prospective game-side use

OriginFall private main bf4f477cd46f24b839a0ffa440240325940d8e1d
uses actual copied v20 citizen and resource snapshots in its tested
**local presentation** adapter. The exact native host release executed
in its existing synthetic workforce extension, including full-session
attached calendar checkpoint v3 tests. This does not integrate the canonical
native WorldV20 with the OriginFall planetary simulation. No public ABI
layout or exports changed in this documentation-only follow-up.
The host must maintain stable native world identity and pinned actual
geography metadata. Native 100 m x/y cell centres can be projected locally;
neither generator's terrain/area may be silently substituted. The actual
25-chunk diagnostic found 12 wet/dry mismatches despite matching seed and
dry local anchor. Native 6 raw +15 processed counts have no proven
conversion to OriginFall's canonical named stock ledger. Keep explicit
read-only namespaces and ownership, not automatic transfers. Evidence
is in OriginFall docs/production/originai_local_coordinate_contract.md,
originai_resource_view_contract.md and originai_district_calendar_contract.md.

### ABI20 optional committed movement observation
See [committed movement v1](committed-movement-v1.md). The subscription is
one explicit living resident at an idle completed-day boundary; ID zero
disarms. A caller-owned bounded versioned output reports the latest
completed-day actual occupied sequence only, never acquired/inferred
history or hidden motivation. Invalid/stale/pending queries leave the
output unchanged. The observer is deliberately not serialized or hashed,
and cannot alter movement, resource transfers, decisions or pending work.
The UI may render time-compressed interpolation along consecutive
observed centres only; the final authoritative endpoint remains exact.

See [guarded local terrain expansion schema 2](native-local-terrain-expansion-v2.md)
for the additive v20 idle-only 3×3→5×5 receipt contract. The matching actual
central nine source rows and prior digest must remain exact; no whole-planet
allocation or native import of independent game stock is implied.
