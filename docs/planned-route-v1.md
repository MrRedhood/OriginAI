# ABI20 additive planned route receipt v1

`originai_v20_planned_route_v1` is a completed-day, caller-owned fixed-size
presentation query for a living entity. It exposes precisely the already
persisted local `Entity.route` queue (at most 96 cardinally adjacent cells),
the current cell, and the existing local destination. It never calls the
pathfinder, changes stock/state/relationships, subscribes to events or keeps
new simulation history. A zero count means no local route currently queued;
unused cells and absent destination are zero. Pending-day calls return BUSY,
invalid/nonliving actor or null output returns INVALID, and errors leave
output unchanged. Existing ABI versions and checkpoint schema remain intact.

The result is a **planned** local leg, not proof that a citizen walked along
it. Cognition, route reconsideration, hazards, fatigue or arrival can change it.
Long-range migration has separate coarse legs, not expanded by this query.
No retrospective movement reconstruction, private motivation, or new
authoritative state is exposed. The engine's actual committed actor positions
remain the only source for observed movement. A renderer may draw an explicitly
labelled planned-route overlay; it must not replay future queued cells as
occupied history.

The C consumer `tests/c_planned_route_v1.c` verifies actual voluntary travel,
cardinal adjacency, endpoint consistency, bounded and zero-tail layout, repeated
query hash invariance, pending-day refusal, exact compact save/load, and
equal completed state across different work budgets.
