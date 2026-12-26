"""Measured one-world benchmarks, with explicit conservation/replay gates."""
import json
import pathlib
import subprocess

REPORTS = pathlib.Path("reports")
BINARY = pathlib.Path("target/release/examples/shared_world").resolve()


def run(n, days=30, seed=12345, model=3):
    args = [str(BINARY), str(n), str(days), str(seed)]
    if model == 4:
        args.append("v4")
    result = subprocess.run(args,
                            capture_output=True, text=True, check=True, timeout=300)
    row = json.loads(result.stdout)
    assert row["world_count"] == 1 and row["spatial_version"] == model
    assert row["requested_population"] == n and row["requested_days"] == days
    assert row["completed_days"] == days and row["pending_days"] == 0
    assert row["save_load_hash_equal"]
    assert row["loaded_chunk_cache"] <= 128
    assert row["living_humans"] <= n
    assert row["active_detailed_s0"] + row["local_reduced_cognition_s1"] == row["living_entities"]
    assert len(row["state_hash"]) == 64
    assert row["actor_updates"] > 0 and row["elapsed_simulation_seconds"] > 0
    print(f"v{model} shared world {n}: {row['elapsed_simulation_seconds']:.3f}s, "
          f"peak {row['whole_process_peak_rss_kib']} KiB, hash {row['state_hash']}")
    return row


if __name__ == "__main__":
    REPORTS.mkdir(exist_ok=True)
    rows = [run(n) for n in (5, 100, 1000, 10000)]
    for row in rows:
        repeat = run(row["requested_population"])
        assert row["state_hash"] == repeat["state_hash"], "non-deterministic replay"
    (REPORTS / "v3-shared-world.json").write_text(json.dumps(rows, indent=2) + "\n")

    # Initial v4 cognition smoke, before full hierarchical benchmark milestone.
    v4_rows = [run(n, days=10, model=4) for n in (5, 100, 1000)]
    for row in v4_rows:
        repeat = run(row["requested_population"], days=10, model=4)
        assert row["state_hash"] == repeat["state_hash"], "v4 nondeterministic replay"
    (REPORTS / "v4-shared-world-smoke.json").write_text(json.dumps(v4_rows, indent=2) + "\n")
