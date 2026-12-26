# Roadmap from the v0.3.0 spatial foundation

The candidate implements shared-world population, deterministic coarse terrain, bounded movement/ownership, weather, health, knowledge, basic settlement and S0/S1. Status and evidence are in continuity.md; the version is not declared fully verified until its exact current CI/runtime succeeds.

1. Establish physical Android 7/API 24 and 3 GB ARM performance, including process death, save recovery, memory, thermal and latency.
2. Integrate richer autonomous utility planning and social behavior with the spatial state without removing existing v1/v2 behavior. Improve autonomous settlement founding and decision evaluation. Model 3 basic local decisions do not yet reproduce all C++ model 2 long-horizon outcomes.
3. Design meaningful S2 settlement, S3 region, S4 planetary aggregate scheduling including resource/population conservation and tested reversible promotion. Do not fabricate people or discard inventories.
4. Develop an explicit non-lossy migration specification for progressed legacy worlds, including old shared stock, discrete geographic knowledge and relationships. Existing legacy saves continue through their own engine.
5. Incremental/chunked snapshots and bounded durable event journal; expand regional terrain continuity and transport/logistics.
6. Expand ecology/settlement production and trade only when the foundational state is verified.

Founder partial-loss and genetic bottleneck remain unresolved canon. No reproduction, governments, taxation, advanced markets, warfare, cloud AI, or OriginFall modifications in this milestone.
