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
