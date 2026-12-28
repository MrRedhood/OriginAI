# Actual completed-day weather receipt (additive v20 API)

`originai_v20_completed_weather_v1(world, chunk_x, chunk_y, out)` exposes a
fixed 44-byte, caller-owned `OriginAICompletedWeatherV20V1` receipt (schema=1).
The caller must provide the live exclusive v20 handle and writable aligned
disjoint output. The feature macro is `ORIGINAI_COMPLETED_WEATHER_V1`.
Existing ABI versions and signatures remain unchanged.

Coordinates are native **chunks**, not native cells. Valid coordinates use the
existing native world bounds. At a completed simulation boundary, the getter
uses the engine's existing `weather_at` model exactly at the current
completed day (including initial day 0). It honors actual checked mapped
terrain classes, including expanded schema-2 source chunks. Unmapped,
unsupported/outside chart terrain and invalid coordinates return INVALID.
During pending native work it returns BUSY. Failure does not write the receipt.

Output fields:
- schema, completed day, requested chunk x/y
- signed temperature in tenths °C
- integer daily rainfall in mm, wind magnitude in km/h
- drought/storm flags (0/1)
- heat/cold exposure indicators (0–100 game-balancing risk scale)

No state, resource, terrain, cache, discovery, simulation time or save mutation
occurs; the getter does not perform a world scan or state hash. It simply
reads the actual deterministic environment model used by native survival and
movement. It does not expose an inferred wind direction, precipitation phase
(snow), cloud cover, daylight, physical climate prediction or independent
OriginFall sphere weather. Clients must not create an alternative authority
or infer undocumented environmental fields from this receipt.

Rust and independent native C tests verify exact existing model values,
positive/negative/world-limit coordinates, unchanged state/compact bytes/cache,
ordinary actual weather regimes, mapped Forest versus procedural Plains,
newly checked actual expanded territory, mixed freshwater blocked source,
pending-day refusal, save/restore and deterministic continuation.
