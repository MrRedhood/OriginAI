"""Generate repeatable command streams and independently check CLI results."""
import argparse
import hashlib
import json
from pathlib import Path
import random
import statistics
import subprocess
import tempfile
import time

CLI = Path("target/release/originai-cli").resolve()
HORIZON = 365 * 32


def check(condition, message):
    if not condition:
        raise ValueError(message)


def run(*args, reject=False):
    process = subprocess.run([CLI, *map(str, args)], capture_output=True, timeout=30)
    if reject:
        check(process.returncode == 1, f"unexpected exit {process.returncode} for {args}")
        return
    process.check_returncode()
    if process.stdout:
        return json.loads(process.stdout)


def validate(data, seed, day, scenario):
    state = data["state"]
    check(data["validation"] == "valid" and data["version"] == 1, "format")
    check((state["seed"], state["day"], state["scenario"]) == (seed, day, scenario), "input")
    raw = json.dumps([1, state, data["directives"]], separators=(",", ":")).encode()
    check(hashlib.sha256(raw).hexdigest() == data["state_hash"], "digest")
    people = state["founders"]
    check([p["id"] for p in people] == list(range(1, 6)), "identity")
    alive = sum(p["alive"] for p in people)
    check(data["living_humans"] == alive and data["extinct"] == (alive == 0), "extinction")
    counts = state["event_counts"]
    check(counts["deaths"] == 5 - alive, "death accounting")
    check(counts["extinctions"] == int(alive == 0), "terminal event")
    check(counts["renewals"] == int(day == HORIZON), "renewal")
    check(counts["ascensions"] == sum(p["guardian"] for p in people), "guardians")
    for resource in ("food", "water"):
        ledger = state[resource]
        total = ledger["stock"] + ledger["wild"]
        check(0 <= total <= ledger["capacity"], "capacity")
        check(total + ledger["consumed"] == ledger["original"] + ledger["regenerated"],
              "conservation")


def exercise(directory, seed, days, commands, checkpoints):
    orders = directory / "commands.json"
    orders.write_text(json.dumps(commands))
    base = ["simulate", "--scenario", "five_founders", "--seed", seed, "--commands", orders]
    before = time.perf_counter_ns()
    full = run(*base, "--days", days)
    elapsed = time.perf_counter_ns() - before
    validate(full, seed, days, "five_founders")
    check(full["living_humans"] == (0 if days == HORIZON else 5), "unexpected loss")
    check(full["directives"] == sorted(commands, key=lambda d: (d["day"], d["founder"])), "order")
    counts = full["state"]["event_counts"]
    check(counts["accepted"] + counts["refused"] == len(commands), "command accounting")
    check(run(*base, "--days", days) == full, "repeat")
    save = directory / "world.json"
    run(*base, "--days", 0, "--output", save)
    for index in range(1, checkpoints + 1):
        previous = (index - 1) * days // checkpoints
        end = index * days // checkpoints
        run("resume", "--input", save, "--days", end - previous, "--output", save)
        validate(json.loads(save.read_bytes()), seed, end, "five_founders")
    check(json.loads(save.read_bytes()) == full, "resume")
    check(run("replay", "--input", save) == full, "replay")
    check(run("validate", "--input", save) == full, "validate")
    full["state"]["rng"] ^= 1
    save.write_text(json.dumps(full))
    run("validate", "--input", save, reject=True)
    return {"seed": seed, "days": days, "commands": len(commands),
            "checkpoints": checkpoints, "simulation_process_ns": elapsed,
            "hash": full["state_hash"]}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--extended", action="store_true")
    args = parser.parse_args()
    report = {"passed": False, "runs": []}
    path = Path("reports") / ("extended.json" if args.extended else "smoke.json")
    path.parent.mkdir(exist_ok=True)
    try:
        drought = run("simulate", "--scenario", "drought", "--seed", 0, "--days", 365)
        validate(drought, 0, 3, "drought")
        check(drought["extinct"], "drought survivors")
        run("simulate", "--scenario", "other", "--days", 1, "--seed", 0, reject=True)
        run("simulate", "--scenario", "five_founders", "--seed", 1,
            "--days", HORIZON + 1, reject=True)
        rng = random.Random(4486)
        with tempfile.TemporaryDirectory() as tmp:
            directory = Path(tmp)
            runs = report["runs"]
            runs.append(exercise(directory, 12345, 365, [], 2))
            if args.extended:
                for seed in [0, 1, 2**64 - 1] + [rng.getrandbits(64) for _ in range(13)]:
                    orders = [{"day": slot // 5 + 1, "founder": slot % 5 + 1,
                               "action": rng.choice(["gather", "rest"])}
                              for slot in rng.sample(range((HORIZON - 1) * 5), 256)]
                    runs.append(exercise(directory, seed, HORIZON, orders, 24))
                times = [r["simulation_process_ns"] for r in runs if r["days"] == HORIZON]
                report["full_horizon_median_process_ns"] = statistics.median(times)
            report["passed"] = True
    finally:
        path.write_text(json.dumps(report, indent=2) + "\n")
    print(f"{path}: {len(report['runs'])} scenarios plus drought passed")


if __name__ == "__main__":
    main()
