# Experimental bounded OriginFall terrain contract, schema 1

This is an opt-in v20 native spatial-source configuration, not a replacement
planet generator, gameplay integration, or a claim that the two planets align.
The normal v20 constructor and its procedural 16-trillion-km² address domain
remain unchanged. Existing snapshots omit the new optional field and retain their
old state hashes. Local snapshots require a reader supporting this new schema.

## Source, classification and authority

A trusted local OriginFall sampler binds the real generated planet through its
existing immutable geodesic coordinate frame: actual planet seed, atlas and
environment SHA-256, revisions and fixed anchor (picoradians). Native seed is
bound separately. Native origin (0,0) is the frame's centre; it remains the
canonical founder arrival. The sampler supplies all 1,024 native cell-centre
observations in each of at most nine 32×32 chunks. Chunk order is lexicographic
(x,y), each sample row order is south/native-y then east/native-x. Each byte is
`water_enum*16 + biome_enum`; exact OriginFall water order is none, river,
freshwater lake, saline lake, ocean. The receipt carries no quantities,
inventories, species IDs, resource IDs, elevations, or stock transfers.

Rust independently validates complete sample counts, enum bounds, source
identity format, current generator/environment revision 1, version, seed, radius (at most 128 km), sorted unique chunk
coordinates and a conservative deterministic class crosswalk:

| Actual sampled classes | Native coarse balancing class |
|---|---|
| Dry rainforest / temperate / boreal forest (1–3) | Forest |
| Dry grassland (4) | Plains |
| Dry desert (6) | Desert |
| Dry mountains (9) | Mountains |
| Dry wetland (11) | Wetlands |
| Dry beach (12) | Coast |
| River water (1) | Rivers (impassable) |
| Freshwater lake water (2), lake biome 14 | Lakes (impassable) |
| Ocean, saline, any unsupported biome, heterogeneous native class, absent chunk | Unmapped |

All 1,024 centres must agree on one native class. A mixed chunk is deliberately
blocked, even when it contains some dry land; no interpolation or invented
freshwater stock is permitted. This is a **discrete sample-centre contract**:
native traversal over homogeneous classes does not certify continuous 100 m
segments, actual slope, or narrow channels between samples. The native class
capacity and resource transactions are the single owner; quantities remain
native balancing units, not measured spherical biomass or ore.

The optional contract is immutable after creation and included in ordinary
native state and compact save hashes. Unknown chunks reject public chunk, weather and inundation
queries and travel offers, are blocked in pathfinding, and create no stock.
Known freshwater classes may have native freshwater balancing capacities,
but remain impassable. Native weather/drought algorithms use the same selected
terrain class, while climate and latitude remain the existing native model:
OriginFall physical climate is not imported. Native ecological/harvest/renewal
accounting uses class-specific original capacities. Independent landscape
plot/species imports are disabled for local mode until a proper habitat and
species contract exists.

The sample record is not an authentication signature. Rust validates its
declared identity and internal consistency, not the original Godot atlas
geometry. A game frontend must construct the record from its real,
previously validated planet (not arbitrary user JSON), match the source digest
when restoring, and separately bind native cell centres to geographic
presentation. The existing planar preview should not load or claim to render
this opt-in world as sphere-aligned until that frontend is implemented.

## Additive ABI

`originai_v20_create_local_terrain_v1(native_seed, json_bytes, len, out)`:
accepts trusted schema-1 receipt, <=256 KiB, returns a normal opaque v20
world with the bounded immutable source. Normal create, other ABI layouts,
legacy saves, and existing call semantics are unchanged. A new local world
uses the existing v20 resource ledger, population and cognition. No callback,
network access, or duplicated resource owner is installed.

`originai_v20_local_terrain_hash_v1(world, out64)` returns 64 ASCII hexadecimal
bytes identifying the immutable source, or Invalid if the world is a normal
procedural world. Snapshot state hash additionally covers actual simulation
state. Save/load preserves the exact contract, not just its digest.

## Source evidence

The checked-in fixtures in `tests/fixtures/local_terrain_actual_*.json` were
obtained from actual Godot 4.8 OriginFall generated planet seed 42891. The real
atlas SHA-256 is `d367c045b1cbddc4d29b1e11e05c886e7873b050eb069c6c920ffa8f8931f954`
and environment SHA-256 is
`90fce78898813f07913cb3996ebba54bb4a4bd626aa09c6f2413fb1fe15bc30f`.
The dry receipt contains 9,216 actual sampled centres, nine Forest chunks;
the ocean receipt contains 1,024 actual centres and no allowed origin;
the freshwater shoreline receipt contains 3,072 actual centres:
Lakes, mixed Unmapped shoreline, Forest. No actual resource quantity was
copied from OriginFall. These are bounded source prototypes, not whole-planet
alignment or Android performance measurements.
