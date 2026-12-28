# ABI20 optional actual completed movement observer v1

The additive `originai_v20_observe_movement_v1` subscription arms one living
entity only at an idle completed-day boundary; selecting another replaces it.
ID zero disarms and discards, including during a pending day. Re-arming the same
ID is idempotent. There is no movement command, no consent override, no route
calculation and no hidden motivation in this interface.

The engine records a start cell and each actual cardinal position assignment
that commits in the observed actor's normal movement loop. The allowance is
at most 12 actual moves per actor day, so a fixed 13-cell receipt suffices. An
unexpected observation overflow or malformed edge discards the presentation
trace, never fails or changes the authoritative movement step. After the full
actor step succeeds, only its most recent receipt is retained. A life-ending
transition discards the subscription. Query `originai_v20_committed_movement_v1`
requires an idle completed day, the matching living actor and its current
completed-day observation. The last observed cell must match the authoritative
current position. Count 1 means that an observed actor did not move. Pending
queries return BUSY, missing/stale/nonliving/invalid queries return INVALID;
errors leave the caller-owned fixed output unchanged. Unused cells are zero.

The observer field uses a serde-skipped default cache, like the existing derived
spatial/route caches. It is not authoritative state, not serialized, not part of
the state hash, and is never recovered or inferred from queued routes or save
files. Save/resume while an actor or day is pending preserves all authoritative
work but loses this optional presentation observation. Disabling the observer
or changing selection has no simulation effect. Equivalent worlds with and
without observation must have identical state hashes and compact bytes,
including different permitted budgets. The interface stores only one latest
13-cell trace; there is no unbounded path history or global NPC scan.

A frontend may perform time-compressed visual interpolation **only between the
consecutive actual occupied cell centres** of that receipt, and only if its
previous visible state is the immediately preceding day. Current native markers,
inspectors, positions, commands and camera focus remain the final authoritative
cell. The animation must not create subcell simulation state or imply actual
travel speed. If a visual is not retained, the receipt was unavailable, time
was coalesced, or the world/selection changed, there is no reconstructed replay.

The independent C consumer tests actual voluntary travel (including the exact
11 occupied adjacent steps), pending-day BUSY, selection/disarm, one latest
receipt, native current endpoint, disabled/enabled hash and byte equality,
budget split equivalence and partial/completed checkpoint loss of presentation
history. Internal Rust tests verify overflow cannot affect simulation and
actual death discards the observer.
