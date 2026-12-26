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
