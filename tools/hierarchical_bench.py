"""Real v4 shared-world benchmark orchestration; Python only in development."""
import argparse
import json
import pathlib
import resource
import subprocess
import time

BINARY=pathlib.Path("target/release/examples/hierarchical_world").resolve()

def run(n, days, seed=12345, timeout=300):
    before=resource.getrusage(resource.RUSAGE_CHILDREN)
    started=time.monotonic()
    try:
        p=subprocess.run([str(BINARY),str(n),str(days),str(seed)],capture_output=True,text=True,timeout=timeout)
    except subprocess.TimeoutExpired:
        return {"population_initial":n,"requested_days":days,"seed":seed,"status":"timeout","timeout_seconds":timeout}
    after=resource.getrusage(resource.RUSAGE_CHILDREN)
    if p.returncode:
        return {"population_initial":n,"requested_days":days,"seed":seed,"status":"failed","exit_code":p.returncode,"stderr":p.stderr[-3000:]}
    row=json.loads(p.stdout)
    assert row['world_count']==1 and row['population_initial']==n and row['spatial_version']==4
    assert row['save_load_hash_equal'] and row['pending_days']==0
    assert sum(row[f's{i}'] for i in range(5))==row['living_final']
    assert row['loaded_chunks']<=128 and row['path_cache_size']<=128
    assert row['aggregate_work_items']>0 and row['work_units']>=row['actor_updates']
    assert row['raw_save_bytes']>=row['compressed_bytes']
    row['cpu_user_seconds']=after.ru_utime-before.ru_utime
    row['cpu_system_seconds']=after.ru_stime-before.ru_stime
    row['whole_process_seconds']=time.monotonic()-started
    row['status']='passed'
    print(f"n={n} days={row['completed_days']}/{days} simulation={row['simulation_seconds']:.3f}s peak={row['whole_process_peak_rss_kib']} KiB",flush=True)
    return row

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("--extended",action="store_true")
    parser.add_argument("--smoke",action="store_true")
    parser.add_argument("--out",default="reports/v4-hierarchical.json")
    args=parser.parse_args()
    sizes=(5,100,1000,10000) if args.smoke else (5,100,1000,10000,100000)
    rows=[]
    for n in sizes:
        first=run(n,10 if args.smoke else 30)
        repeat=run(n,10 if args.smoke else 30)
        assert first['status']==repeat['status']=='passed',(first,repeat)
        assert first['hash']==repeat['hash'],(n,first['hash'],repeat['hash'])
        first['repeat_hash_match']=True
        rows.append(first)
    extended=[]
    stretch=[]
    if args.extended:
        for n in (5,100,1000,10000,100000):
            result=run(n,365)
            extended.append(result)
        outcome=run(1000000,30)
        stretch.append(outcome)
    out=pathlib.Path(args.out);out.parent.mkdir(parents=True,exist_ok=True)
    out.write_text(json.dumps({"mandatory":rows,"extended":extended,"stretch":stretch},indent=2)+"\n")
    # Preserve diagnostics before failing mandatory runs. A process failure
    # or timeout must not look like a completed year in nightly/release.
    for result in rows + extended:
        if result["status"] != "passed" or result["completed_days"] != result["requested_days"]:
            raise SystemExit(f"Incomplete shared-world benchmark {result}")
    for result in stretch:
        if result["status"] != "passed" and not (
            result["status"] == "failed" and result["exit_code"] == 1
            and result["stderr"].strip() == 'Error: "Invalid"'
        ):
            raise SystemExit(f"Unexpected million-person failure {result}")


if __name__ == "__main__":
    main()
