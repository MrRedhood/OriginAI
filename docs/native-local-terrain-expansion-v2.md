# Guarded local terrain extension, schema 2 (additive ABI v20)

The existing canonical schema-1 world may explicitly extend its exact, fully
sampled dry 3×3 chart (9.6 km square) to a 5×5 chart (16 km square). This does
not change ordinary canonical or synthetic initialization. It is not a complete
spherical geography binding.

Call `originai_v20_extend_local_terrain_v2(world, prior, bytes, len)` on the same
exclusive live v20 handle at an idle completed-day boundary. The prior buffer is
exactly 64 lowercase hex ASCII bytes, not NUL-terminated. The receipt is bounded
to 256 KiB. Existing source digest API `originai_v20_local_terrain_hash_v1`
returns the current source digest. Schema 1 creation remains unchanged and
rejects schema 2. Callers compile capability checks with
`ORIGINAI_V20_HAS_LOCAL_TERRAIN_EXPANSION_V2`.

Schema 2 keeps the original fields in order, specifies schema=2 and
radius_cells=192, and appends parent_sha256 after chunks. Chunks are exactly
(-2,-2), (-2,-1)…(2,2), sorted x then y. Each has 1,024 actual raw source
centre samples with validated class. The original nine central chunks, actual
source identity, seed, revisions, anchor and samples must be identical to a
reconstructed schema-1 receipt (radius=128, no parent). Its canonical hash must
equal parent_sha256, including after save/load; the input prior digest must
also equal the actual world source digest. At least one additional adjoining
traversable chunk is required. No repeated expansion is accepted.

The engine cannot attest an independent planetary sampler's provenance beyond
receipt integrity and semantic validation; the trusted client must verify
actual samples/atlas/environment. Mixed, unsupported or salt/ocean classes
are Unmapped, inaccessible and have no native resource stock. Homogeneous
freshwater remains impassable. No subcell crossing, slopes or physical resource
imports are inferred. New valid classes use the existing native lazy capacity
rules and bounded regeneration, not actual kilograms; no pre-existing stock,
position, ownership, settlement, pending event or time changes. Only derived
route/chunk caches are invalidated after successful validation; errors restore
the previous source. Old schema-1 bytes/hashes remain identical. New schema-2
saves require a capable reader; preserve previous checkpoint separately.

Actual sphere seed 42891, generator/environment rev1, flora rev0:
- Forest parent 512d384e9eacafe5633a82dbec17270d31c2ee7f8e1dfc5462c217b121b27342
  to f2d388323c922940ab6fcbba16f82e3c8ad9dacfc1490461faa14b1bd0155d94.
  All 16 outer chunks are Forest.
- Actual freshwater shoreline parent 95da40314a1d3c5165f6404c5344fbd77c92756627afd976d6b563759bb46b85
  to 80af09002e1742ec5375476ddf763f33f58c049894b2b76e59c31d9bfab2e96f.
  Five outer chunks contain 2,293 freshwater centres mixed with dry centres;
  all five are blocked, with no allocated native stock. Eleven are Forest.
Tests include actual fixtures, failed extension state restoration, prior v1
hash, compact and JSON restore, completed-state replay with different budgets,
source lineage/shape rejection and independent C caller.
