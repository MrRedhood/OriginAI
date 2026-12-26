# Contract v1

## Public C ABI

Include originai.h and link liboriginai.so. The header uses fixed-width integers, C linkage and a by-value result. Check originai_abi_version() == 1. originai_simulate_v1(seed, days, directive_day, founder, action) runs a fresh five_founders world for 0–11,680 days. Seed is any uint64_t. All remaining arguments are uint32_t. Pass three trailing zeros for no request. Otherwise specify one day in 1–11,679 within the run, ID 1–5 and action 1 (gather) or 2 (rest).

OriginAIResultV1 contains five consecutive uint32_t fields (status, day, living, accepted, refused) then 32 raw SHA-256 bytes at offset 20. Total size is 52 bytes. Status 0 means success, 1 invalid input and 2 internal failure. Ignore payload on failure. Rust catches unwinding panics around simulation. Allocation aborts and process faults are outside this guarantee. No callback, memory transfer, raw pointer or handle is involved. Each call is independent. This batch ABI does not expose incremental world handles or persistence. Use the Rust API or CLI for those.

The internal C++ function takes reserve 0–10, need 0–6, initiative 0–100, roll 0–99 and request 0–2. Invalid input returns 0. Valid results are 1 or 2. It is noexcept and compiled without exceptions. Existing v1 symbols and layout must stay compatible. Add a new version for incompatible contracts.

## Snapshots and CLI

A v1 result has version, state, directives, living_humans, extinct, state_hash and validation. The state contains scenario, seed, rng, day, founders, food, water and event_counts. Parse u64 numbers losslessly. Snapshots and command inputs are capped at 128 KiB each. Commands use an array of objects with day, founder and action (gather or rest). At most 512 distinct (day, founder) keys across a run. Future orders remain scheduled across checkpoints. Orders after extinction never execute.

Rust World::step returns one day's events. World::advance stops on extinction. Requests beyond the horizon fail. World::save writes and syncs a create-new sibling temporary file before rename and directory sync on Linux. Use one writer per save destination. If interrupted, reopen the last completed file. Directory sync failure can occur after rename. Keep independent backups where needed.

The digest is SHA-256 of compact serde_json encoding of [1, state, directives] in v1 struct field order with sorted directives. Display uses lowercase hex. Redundant summaries are independently checked. This is a reproducibility check, not authentication. Unknown fields, unsupported versions, invalid orders, mismatched snapshots and truncated JSON are rejected. Load verifies a full reconstruction from seed before returning saved state. Replay returns the reconstructed world after the same comparison. Validation cost grows with simulated days. The v1 horizon bounds this cost. No migration from future formats is implicit.
