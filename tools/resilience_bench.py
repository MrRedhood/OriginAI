#!/usr/bin/env python3
"""Reproducible actual shared-world v9 resilience measurements (dev-time only)."""
import argparse,json,pathlib,subprocess
p=argparse.ArgumentParser();p.add_argument("--extended",action="store_true");p.add_argument("--out",default="reports/v9-resilience.json");args=p.parse_args()
sizes=(5,100,1000,10000)
rows=[]
def run(n,days):
 cmd=["target/release/examples/resilience_world",str(n),str(days),"12345"]
 try:
  done=subprocess.run(cmd,capture_output=True,text=True,check=False,timeout=300)
 except subprocess.TimeoutExpired:
  return {"population_initial":n,"days_requested":days,"status":"timeout"}
 if done.returncode:
  return {"population_initial":n,"days_requested":days,"status":"failed","exit":done.returncode,"error":done.stderr[-1000:]}
 try:return json.loads(done.stdout)
 except json.JSONDecodeError:return {"population_initial":n,"days_requested":days,"status":"invalid_output","stdout":done.stdout[-1000:]}
for n in sizes:
 for days in ((30,365) if args.extended else (30,)):
  a,b=run(n,days),run(n,days)
  assert "state_hash" in a and "state_hash" in b,(a,b)
  assert a["state_hash"]==b["state_hash"] and a["save_load_hash_equal"] and b["save_load_hash_equal"]
  if n>=1000: assert a["ecology_sampled_degraded_cells"]>0 and a["disease_event_counts"] is not None and sum(a["disease_event_counts"][:2])>0,a
  rows.append({"population_initial":n,"days_requested":days,"first":a,"repeat":b,"repeat_equal":True})
if args.extended:
 for days in (30,365):
  a=run(100000,days)
  b=run(100000,days) if "state_hash" in a else None
  ok=bool(b and b.get("state_hash")==a.get("state_hash") and a.get("save_load_hash_equal") and b.get("save_load_hash_equal"))
  rows.append({"population_initial":100000,"days_requested":days,"first":a,"repeat":b,"repeat_equal":ok,"stretch":True})
out=pathlib.Path(args.out);out.parent.mkdir(parents=True,exist_ok=True);out.write_text(json.dumps({"host":"Linux x86_64; no physical device","rows":rows},indent=2)+"\n")
print(f"v9 resilience bench {len(rows)} sizes/horizons measured; details {out}")
