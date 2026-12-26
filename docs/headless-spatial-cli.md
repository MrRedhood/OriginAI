# Headless spatial CLI

The existing `simulate`, `resume`, `validate` and `replay` commands still operate on their original models 1 and 2 and preserve the legacy JSON output. New commands beginning with `spatial-` use the authoritative `WorldV3` spatial simulation (state schema versions 3 through 18), not a separate simplified simulator. Package releases and spatial state versions are distinct: choose the explicit spatial version, not the package semver.

```sh
cargo build --locked --release --bin originai-cli
cli=target/release/originai-cli
"$cli" spatial-help
"$cli" spatial-create --version 12 --seed 7 --scenario canonical --output world.oai --format compact
"$cli" spatial-advance --version 12 --input world.oai --days 10 --budget 1000 --output world.oai --format compact
"$cli" spatial-validate --version 12 --input world.oai
"$cli" spatial-hash --version 12 --input world.oai
```

Every create/advance/snapshot writes an explicit output path with the existing atomic same-filesystem save API, then emits a JSON summary. Existing file paths may be replaced, including an input path when explicitly selected as output. Use distinct files if earlier snapshots must be retained. The atomic API reports an error if flushing or directory synchronization fails; if the error occurred after rename, the newer file may already be visible. It is not a two-generation backup; use the library's separately versioned checkpoint API for previous-generation recovery. On ordinary validation, option, capacity or simulation errors before replacement, the destination is not changed.

## Commands

| Command | Required options | Optional options |
| --- | --- | --- |
| `spatial-create` | `--version 3..18 --seed U64 --scenario canonical\|synthetic_region --output PATH` | `--count N` (required for synthetic_region), `--reserve N` (synthetic only; 10–18), `--settlement-autonomy 0\|1` (11–18), `--format json\|compact\|dictionary` |
| `spatial-advance` | `--version N --input PATH --days N --budget N --output PATH` | `--format ...` |
| `spatial-snapshot` | `--version N --input PATH --output PATH` | `--format ...` |
| `spatial-validate` | `--version N --input PATH` | none |
| `spatial-hash` | `--version N --input PATH` | none |

The canonical scenario always starts with the five original founders, and rejects `--count` and `--reserve`. A synthetic shared-region scenario requires its explicit population, within the existing initial/live cap of 100,000. The optional reserve is subject to the existing bounded lifetime-record policy, e.g. 110,000 allowed for the appropriate synthetic version; no history is removed. Neither reserve nor automatic settlement founding is silently enabled.

```sh
"$cli" spatial-create --version 12 --seed 12345 --scenario synthetic_region --count 1000 --reserve 110000 --settlement-autonomy 1 --format compact --output shared.oai
"$cli" spatial-advance --version 12 --input shared.oai --days 30 --budget 4096 --format compact --output shared.oai
```

The advance command invokes the real engine once. The budget must be a positive U32; it bounds engine work items, not wall time. If the result's `status` is `pending`, the output is a valid partially completed snapshot with its actual cursor and pending days. Resume without queuing more work:

```sh
"$cli" spatial-advance --version 12 --input shared.oai --days 0 --budget 4096 --format compact --output shared.oai
```

Repeat explicitly until pending days become zero, or the engine reports an error. Do not pass the original day count again unless additional days are intended. A canonical unresolved-boundary or capacity error is not silently repaired, and the prior input remains untouched unless an explicit successful atomic save replaces it. There is no hidden infinite work loop or new background process.

## Format and validation

The default output format is JSON for interoperability. Spatial 3 has JSON only; spatial 4–10 support their original OAI*Z compact formats. Spatial 10 additionally supports the lossless `dictionary` option (OAI11D marker). Spatial 11 uses its OAI12D compact format, and spatial 12 uses OAI13D. The `compact` option selects the format appropriate to the exact state version. A file extension is not a format selector. Input dispatch checks exact eight-byte header magic and validates all state, schema, checksum/hash and consistency using the existing APIs, including size bounds (96 MiB JSON; 64 MiB compact container and 512 MiB decoded wire bound). Large worlds may exceed the JSON cap even when compact save is supported; select compact explicitly.

```sh
"$cli" spatial-snapshot --version 10 --input old10.oai --format dictionary --output dictionary10.oai
"$cli" spatial-snapshot --version 12 --input world.oai --format json --output world.json
```

Format conversion does not advance or migrate state. Incorrect explicit versions or unsupported formats fail. Older or newer states require their explicitly supported library migration path; this CLI does not implicitly migrate or accept v1/v2 as spatial state. It also does not run arbitrary shell commands or accept legacy directives as modern spatial mutations. Actual world interactions use the versioned C/Rust APIs.

Validate outputs one JSON summary with real state hash, completed/pending days, stored/living entity counts, human count and game-over status. Hash prints only the canonical 64-hex digest plus newline, after loading and validating the entire snapshot. Create/advance/snapshot also print output format and, for advance, actual actor steps, work used and in-progress day. These summaries are not evidence of physical Android performance. Process tests exercise the executable and compare exact hashes and bytes with direct engine calls and old-CLI scenarios.


Actual local process benchmark: one 1,000-population shared domain12 world advanced 30 days in one call versus 15 bounded calls of up to 4096 work units with durable snapshot reload each time. Both completed 30,000 actor steps and 61,329 total work items; compact snapshots were **byte-for-byte identical**, 267,689 bytes, state hash `6a69a04d789036cd65fc19a0a3459c511d1605cbefa135236f47aed22009784d`. Measured process wall time was 0.380 s and 3.770 s respectively on this host. Repeated process start/serialization is expected overhead; an Android integration should use the in-memory budgeted C ABI rather than restart CLI processes. This is host evidence only. See [raw repeat report](benchmarks/v0150-local-spatial-cli.json).

Spatial13 uses exclusive OAI14D compact format and explicit constructors with the existing optional settlement settings; no old snapshot is silently migrated.

Spatial14 uses exclusive OAI15D. Optional create-only --auto-barter 0|1 applies only to explicit spatial14; default false. It enables independent bounded local initiation of existing barter, not a forced offer or trade. No prior snapshot is silently migrated.

Spatial15 exclusive OAI16D. Explicit create-only --rationing 0|1 (version15 only) enables actual onsite adult communal subsistence; default false. --auto-barter available spatial14 or later. No implicit save migration.

Spatial16 exclusive OAI17D. Explicit create-only --finite-shelter 0|1 only spatial16, off by default. --rationing from spatial15, --auto-barter from spatial14. Actual daily health claims, not guaranteed housing. No implicit migration.

Spatial17 exclusive OAI18D. Create-only --survey-diffusion 0|1 enables optional validated method diffusion in specific later local circumstances, default false. Other explicit flags remain supported from their original versions. No implicit migration.

Spatial18 exclusive OAI19D, create-only --demand-cargo 0|1 default off. Real observed open supply task and actual voluntary cargo, no silent earlier migration.
