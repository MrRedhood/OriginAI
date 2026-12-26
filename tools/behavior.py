"""Reproducible behavioral validation and Linux process measurements for v2."""
import argparse
import hashlib
import json
from pathlib import Path
import random
import statistics
import subprocess
import tempfile
from scenarios import HORIZON, run, check


def verify(result, day):
    state = result["state"]
    society = state["society"]
    canonical = json.dumps([2, state, result["directives"]], separators=(",", ":")).encode()
    check(hashlib.sha256(canonical).hexdigest() == result["state_hash"], "v2 digest")
    check(result["version"] == 2 and state["day"] == day, "clock")
    check(len(society["messages"]) <= 10, "message budget")
    check(len({tuple(m["personality"].values()) for m in society["minds"]}) == 5, "traits")
    for m in society["minds"]:
        check(len(m["history"]["entries"]) <= 24 and len(m["links"]) <= 4, "retention")
        check(all(0 <= x <= 100 for x in m["emotions"].values()), "emotion range")
        check(m["decision"]["actor"] == m["id"], "actor")
    for key in ("food", "water"):
        r = state[key]
        check(r["wild"] + r["stock"] + r["consumed"] == r["original"] + r["regenerated"],
              "ledger")
    return society


def scenario(root, seed, days, rng, steps):
    orders = [{"day": i // 5 + 1, "founder": i % 5 + 1, "action": rng.choice(["gather", "rest"])}
              for i in rng.sample(range((days - 1) * 5), 128)]
    commands, save = root / "orders.json", root / "save.json"
    commands.write_text(json.dumps(orders))
    args = ["simulate", "--model", 2, "--scenario", "five_founders", "--seed", seed,
            "--days", days, "--commands", commands]
    expected = run(*args)
    society = verify(expected, days)
    check(society["message_count"] > 0, "communication")
    counts = expected["state"]["event_counts"]
    check(counts["accepted"] + counts["refused"] + society["negotiated"] +
          society["postponed"] == len(orders), "responses")
    run(*args, "--budget", 0, "--output", save)
    current = 0
    for i in range(1, steps + 1):
        end = i * days // steps
        run("resume", "--input", save, "--days", 0, "--budget", end - current, "--output", save)
        current = end
        check(verify(json.loads(save.read_bytes()), end)["pending"] == days - end, "lost work")
    check(json.loads(save.read_bytes()) == expected, "budget mismatch")
    check(run("replay", "--input", save) == expected, "replay mismatch")
    return {"seed": seed, "days": days, "hash": expected["state_hash"],
            "messages": society["message_count"], "accepted": counts["accepted"],
            "refused": counts["refused"]}


def measure(n, days):
    samples = []
    for _ in range(3):
        sample = json.loads(subprocess.check_output(
            ["target/release/examples/cohorts", str(n), str(days)], timeout=120))
        check(sample["end_rss_kib"] - sample["warm_rss_kib"] < 4096 + n,
              "excessive RSS growth after warmup")
        samples.append(sample)
    return {"npcs": n, "days": days, "median_ms": statistics.median(
        s["elapsed_ns"] for s in samples) / 1e6,
        "peak_kib": max(s["peak_rss_kib"] for s in samples), "samples": samples}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--extended", action="store_true")
    extended = parser.parse_args().extended
    rng = random.Random(8032)
    report = {"passed": False, "runs": [], "cohorts": []}
    out = Path("reports") / ("behavior-stress.json" if extended else "behavior.json")
    out.parent.mkdir(exist_ok=True)
    try:
        with tempfile.TemporaryDirectory() as tmp:
            for _ in range(8 if extended else 3):
                report["runs"].append(scenario(Path(tmp), rng.getrandbits(64),
                                               HORIZON if extended else 365, rng, 12 if extended else 4))
        for n in (5, 100, 1000, 10000):
            stats = measure(n, 365 if extended else 30)
            report["cohorts"].append(stats)
            print(n, stats["days"], stats["median_ms"], stats["peak_kib"], flush=True)
        report["passed"] = True
    finally:
        out.write_text(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
