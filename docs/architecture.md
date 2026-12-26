# Architecture and invariants

## Ownership

A Rust World owns all mutable data. Callers can inspect founders and counts by shared reference. Mutation requires exclusive access. Each independent world has a private RNG and command history. No background executor, global registry, clock service, filesystem randomness or network is involved. Python drives external checks only.

Cargo builds the Rust library and CLI. The build script builds one position-independent C++20 static library with CMake. The only unsafe operation calls a scalar C function. C++ cannot mutate a world or originate a transaction. Rust checks the action code and enforces the minimum reserve and need rules before committing a rest.

## One tick

1. Find scheduled requests for the next day in sorted (day, founder ID) order. Reject duplicate keys at submission. Keep at most 512 commands, including past and pending requests.
2. Clone the current five-person state into a transaction. Advance the day and update living ages on anniversaries. At the Year 32 boundary apply the special transition instead of regular actions.
3. Process living founders by permanent ID. Choose an action using current group reserves, unmet needs, a per-founder initiative parameter, the request and a seeded draw. Earlier contributions are visible to later decisions. Gather moves 1–3 available units per resource from the wild pool to stock. Drought prevents water collection.
4. Consume one available unit per person per resource in ID order. A successful ration clears that need. Three consecutive water misses or seven food misses cause death. These are tunable simulation parameters, not medical claims.
5. Emit extinction once if nobody lives. Verify both ledgers, then replace the state. A rejected tick leaves the state and RNG untouched. A multi-day call commits each successful day independently.

The event vector lasts one tick. A regular day emits at most 16 events (five directive responses, five actions, five deaths and extinction). Ascension emits 12. The CLI stores only aggregate counts. Rust callers can inspect the returned daily events. No permanent queue grows with elapsed time.

Each ledger starts with 100,000 wild units and zero carried stock. Transfers conserve units. **wild + stock + consumed = original + regenerated** and **wild + stock ≤ capacity**. Renewal doubles original capacity once and adds the first bounded unit per ledger. The larger capacity alone grants no inventory.

## Determinism and extension

Seed and SplitMix64 state are u64. Each living decision uses the high 32 bits of one draw modulo 100. Gathering uses two more draws modulo 3. All other arithmetic is integral with overflow checks. Founder IDs 1–5 persist through death and guardianship. No IDs are recycled. A fixed horizon bounds counters. Order and RNG changes require a format and replay compatibility review.

New modules should consume a bounded snapshot, emit a typed proposal and have a Rust validation and commit phase. Give each new system deterministic ordering and tests before adding parallel scheduling. Replace the tiny transaction clone with changed-chunk transactions before scaling beyond this slice. Only modeled state is allocated.
