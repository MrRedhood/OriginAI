# Architecture and invariants

## Ownership

A Rust World owns all mutable data. Callers can inspect founders and counts by shared reference. Mutation requires exclusive access. Each independent world has a private RNG and command history. No background executor, global registry, clock service, filesystem randomness or network is involved. Python drives external checks only.

Cargo builds the Rust library and CLI. The build script builds one position-independent C++20 static library with CMake. Unsafe code is confined to value-based planner calls and the documented native storage and buffer boundaries. C++ cannot mutate a world or originate a transaction. Rust checks the action code and enforces the minimum reserve and need rules before committing a rest.

## Shared kernel and original model

1. Find scheduled requests for the next day in sorted (day, founder ID) order. Reject duplicate keys at submission. Keep at most 512 commands, including past and pending requests.
2. Clone the current five-person state into a transaction. Advance the day and update living ages on anniversaries. At the Year 32 boundary apply the special transition instead of regular actions.
3. Process living founders by permanent ID. Model 1 chooses an action using current group reserves, unmet needs, a per-founder initiative parameter, the request and a seeded draw. Earlier contributions are visible to later decisions. Gather moves 1–3 available units per resource from the wild pool to stock. Drought prevents water collection.
4. Consume one available unit per person per resource in ID order. A successful ration clears that need. Three consecutive water misses or seven food misses cause death. These are tunable simulation parameters, not medical claims.
5. Emit extinction once if nobody lives. Verify both ledgers, then replace the state. A rejected tick leaves the state and RNG untouched. A multi-day call commits each successful day independently.

The event vector lasts one tick. A regular day emits at most 16 events (five directive responses, five actions, five deaths and extinction). Ascension emits 12. The CLI stores only aggregate counts. Rust callers can inspect the returned daily events. No permanent queue grows with elapsed time.

Each ledger starts with 100,000 wild units and zero carried stock. Transfers conserve units. **wild + stock + consumed = original + regenerated** and **wild + stock ≤ capacity**. Renewal doubles original capacity once and adds the first bounded unit per ledger. The larger capacity alone grants no inventory.

## Determinism and extension

For model 1, seed and SplitMix64 state are u64. Each living decision uses the high 32 bits of one draw modulo 100. Gathering uses two more draws modulo 3. All other arithmetic is integral with overflow checks. Founder IDs 1–5 persist through death and guardianship. No IDs are recycled. A fixed horizon bounds counters. Order and RNG changes require a format and replay compatibility review.

New modules should consume a bounded snapshot, emit a typed proposal and have a Rust validation and commit phase. Give each new system deterministic ordering and tests before adding parallel scheduling. Replace the tiny transaction clone with changed-chunk transactions before scaling beyond this slice. Only modeled state is allocated.

## Autonomous model 2

World::autonomous adds a Society to the same transaction, clock, ledger, event counters, founder records and Year 32 transition. The optional field is absent from model 1 serialization. Model 2 replaces only the regular action phase. It draws one daily hazard and one utility tie variation per living actor from the saved world stream. Personality initialization uses a separate seed and entity stream.

### Personality and emotions

The 12 traits are curiosity, courage, sociability, empathy, cooperation, independence, ambition, patience, adaptability, risk tolerance, sensitivity and trust disposition. Each founder has a canonical archetype with integer variation of up to five points. Only cooperation can evolve. Five similar interactions with the same peer can move it one point, at most once per 90 days.

Happiness, sadness, fear, anger, stress, hope, trust, loneliness, confidence and grief stay in 0–100. Every morning each moves one point toward its personal baseline. Shortages and isolation add pressure. Harvest, failure, warnings, aid, lessons, refusals and loss produce bounded changes. Grief requires friendship of at least 30. Emotional responses influence scores and willingness to help. There are no harm actions. Current calibration can saturate positive emotions and skills during long runs.

### Memory and communication

Each mind keeps 24 entries. A stable ID combines founder ID and a monotonically increasing local serial. Repeated events of the same kind, peer and site update the count, timestamp and confidence. Ordinary confidence decays two points daily. Eviction ranks ordinary memories by confidence plus absolute significance, oldest timestamp, then ID. Site discoveries and close losses are protected. At most two sites and four peers can produce these permanent entries.

Each day starts a fresh contact round. Only living co-located actors qualify. Camp, orchard and spring are discrete locations. A rotating deterministic order selects one peer per sender. A request or offer can produce one immediate reply, giving at most ten messages per round. Warnings affect perceived danger, tips change route selection, lessons improve skill and accepted help shifts exertion and raises gathering yield. A declined request creates a negative memory. A shared stockpile distributes rations in stable ID order. Knowledge remains individual.

Social edges are sorted by the other ID and created on interaction. Each direction tracks familiarity, trust, respect, friendship, rivalry, cooperation and conflict counts and derived affinity. A tip can create just a receiver's edge. Successful aid updates both views with individual dispositions. A single disagreement does not imply enmity.

### Goal evaluation

C++ receives 40 copied bytes. It scores 15 candidates once, chooses a long-term purpose from the last five and returns five signed integers. Rust validates indices, utility ranges, survival and contact constraints. There is no recursive planning. A short persistence bonus discourages daily changes and a tenure penalty discourages fixation. A 30-day purpose survives emergency interruptions and can retire earlier when its project is finished or unavailable.

| Horizon | Actions and outcomes |
| --- | --- |
| Immediate | Seek food or water, rest, recover or avoid danger. Critical shortages outrank ordinary requests. |
| Short | Gather, improve shelter, cooperate, explore and learn. Discoveries and tips enable site visits. |
| Long | Prepare reserves, train a skill, build a bond, contribute to communal shelter or pursue a personal project. |

A focused trip gathers both resources with a preference for one. Local danger reduces remote yields. Skill, remembered sites and assistance increase the requested transfer, always limited by the wild ledger. Drought blocks water. Shelter is a bounded recovery modifier. Projects increment progress, skill and mood. Bonding or collaboration can prompt an offer on the next contact round. There is no construction inventory, detailed map or full economy.

A Decision records the actor, day, goal, alternative, score, margin, tenure, purpose, review day, destination, reason, request and reply. Acceptance, refusal, negotiation and postponement are observable. Negotiation records a chosen alternative. A postponed request gets one next-day reconsideration unless superseded. The original request is counted once. Requests never assign temperament, feelings or consent.

## Model 3 spatial world (separate versioned engine)

Rust's `WorldV3` is authoritative for state and transactions. There is no extra runtime dependency or networking. C++20's existing value-based utility planner remains used in models 1/2; v3's bounded local behavior is Rust code sharing the legacy personality, emotion and history types. It does not claim to reproduce all model 2 planner decisions. Python invokes tests and benchmarks, not gameplay.

### Population, world coordinates and movement
* Explicit canonical initialization creates exactly Om 18, Mira 28, Ananya 23, Kavya 25 and Ishita 30. Additional entities can be created/retired only in clearly labeled synthetic scenarios. Stable one-based u64 IDs are monotonic; dead and retired records remain tombstones. The cap is 100,000 retained records. A separate index of living IDs and a local position index avoid a full population scan for each actor. Species detail and biological-human counts are distinct.
* One integer cell is 100 m, one chunk is 32 × 32 cells (3.2 km square). Coordinates are signed, valid in [-20,000,000, 20,000,000), with Euclidean floor division for negatives. The square represents 16 trillion km² of addressable area, not a generated spherical planet. Out-of-range requests fail; no wrap. Terrain is generated deterministically from seed and chunk coordinate, with region-correlated variation and a safe origin, across plains, forest, hills, mountains, rivers, lakes, wetlands, desert and coast.
* Untouched terrain generation is pure. A derived bounded cache holds at most 128 entries, can be unloaded, and is not in deterministic hashes. Modified material stock is stored separately with a maximum of 100,000 chunks. Drought regeneration can jump over inactive days arithmetically. Here chunks have coarse homogeneous terrain; no per-cell elevation, riverscape continuity or physically realistic climate yet.
* Movement uses a bounded deterministic search (4,096 visited nodes, 96-cell route limit), neighbor validation, terrain cost, weather penalties, injuries, fatigue and time. Impassable lake and river chunks are avoided. Route, destination and position persist and cannot teleport. Unroutable targets return an error; local exploration and known resource targets use individual facts. No global path replanning each tick.

### Owned resources, environmental survival and knowledge
Six integer resource categories have capped personal inventory, chunk supply, ownership-preserving local transfers, settlement stock, reservations, consumption and explicit bounded natural regeneration. Gather, transfer and reserved construction validate preconditions before applying changes; exhausted or unauthorized requests fail. Consumption and gathered totals reconcile owned inventories, settlement inventories and reservations. Nonliving records retain ownership rather than duplicating or dropping material. Quantities are abstract balancing units, not validated resource yields.

Temperature, rainfall, wind, seasonal phase, drought and storm are integer seed/region/day calculations. Weather affects travel, exposure, health and regeneration. Individual medical state records injuries, illness, causes, recovery and medicine use. Recovery uses time, relief from exposure and resources; injuries/illness reduce mobility and labor. There is no detailed medicine or worldwide stored climate grid.

Each actor's location/resource facts are capped at 24; discovered and taught information has timestamp, confidence and provenance. Teaching is limited to valid local contact. Skills, history and emotions are bounded; knowledge is not shared universally. Local behavior is intentionally a small independent decision model and further integration with model 2's full social/planner semantics remains open.

### Settlements, budget and detail
Settlement IDs are stable; founding, membership consent, resource deposits/withdrawals and construction proposals are validated. One basic shelter or storage construction project reserves recipe inputs, advances with accepted labor (health/skills affect work), and consumes materials on completion. Shelter reduces exposure; built storage increases capacity. Membership does not transfer private stock. No advanced government, market, or warfare.

S0 performs detailed daily cognition; S1 reduces cognition to a four-day cadence while daily survival and resource changes still occur for every living actor. The focus and configurable radius select tiers deterministically; promotion/demotion retain the same persistent entity records. S2 settlement aggregation, S3 regional abstraction and S4 planetary aggregates are not implemented. The scheduler uses ordered living IDs and a persisted day/cursor, processes one actor or one day boundary per work unit, and stops at the budget. The local terrain/path and interaction work per actor is bounded; a work unit is not a wall-time guarantee. No separate unbounded task/event queue; pending days and cursor are the queued work. The same completed trajectory is tested across split budgets, including save/resume.

### Persistence and canon
Schema 3 uses bounded deterministic JSON, explicit version, SHA-256 over canonical state, validated references, routes, life/age, chunk accounting, knowledge and scheduler invariants. The derived cache/index rebuild after load. File saves write and flush a unique same-directory temporary file then rename and sync the directory; interruption before rename preserves the old save. Old model 1/2 snapshots route through their exact replay validators. Pristine canonical arrival snapshots alone may explicitly migrate to spatial v3 after exact legacy hash verification; progressed snapshots remain usable in the legacy engine, because there is no established way to map discrete sites and shared ledgers into spatial ownership without inventing history.

Year 32 special transition applies atomically for the five surviving founder records, excludes their Guardian lives from biological population and doubles natural resource capacity without instantly filling it. Partial founder loss at the boundary is rejected as unresolved canon, not silently decided. Extinction alone halts biological gameplay. No reproduction was added. All other planetary geometry, historical civilization policy and rendering belong to later work.

### Strategic travel consent and shelter return
Model 3 has an explicit strategic travel offer. Health/injury, needs, weather, personality and deterministic preference may produce refusals; only acceptance sets a bounded valid route, and a refusal preserves any prior route. The last response persists, including proposed target and day. The existing destination API is a lower-level already accepted routing primitive, not consent. During due cognition, an injured or exposed member reconsiders travel toward a real completed settlement shelter without teleporting; a shelter member already home can cancel a risky route. This is a small travel directive system, not a complete multi-domain civilization policy.

## Model 4 development phase: unified cognition and coordinated tasks
Model 4 is an explicit versioned extension of the same `WorldV3` spatial storage, not a second authoritative modern world. The v3 marker and bytes stay unchanged when the v4 flag and optional state are absent. A boundary-only upgrade retains current identities, positions, stock, old spatial memories, health and pending completed records; no automatic reset of an older world. Model 4 uses a distinct schema/hash domain and loader validation. Historical v1/v2/v3 APIs and regression fixtures remain supported.

Each actor's v4 state integrates all legacy personality and emotion values with individual route/context facts, bounded memories, directed sparse links (at most eight), local relationship/aid interactions and a 30-day long purpose. Contact uses the existing local position index; absent peers are not fabricated. The 53-byte copied C++ context scores 12 candidate goals deterministically. Rust validates ranges, eligibility, runner-up and margin, and commits actual resource operations rather than letting C++ mutate state. Survival needs override ordinary preferences; route plans persist through real movement to physical arrival. A resource goal is not complete at arrival: observed owned stock after valid gathering is required. Plans preserve last completed/interrupted receipts, bounded steps and re-evaluation cooldown. Exposure, injury, shortage, recovery and real social/task experiences update feelings. Different outcomes and long-term calibration still need extended benchmarking.

Model 4 settlement task boards persist indexed proposals (max eight per settlement, global bounded board), priority, worker leases (max four per task, one per actor), explicit consent/refusal and cancellation/reassignment. A completed action updates actual authoritative project labor or transfers actually owned supply, and validity checks enforce membership, living workers, exclusive leases, capacity, recipe reservations and completion. No aggregate labor consent is invented. Death/retirement, departure, lease expiry and severe emergency release leases. Upgrade of a v3 existing construction project preserves completed progress and its reserved material ledger. Future versions continue to develop scalable migration/route caches, S2–S4 reconciliation and event scheduling, not decorative tier labels.
