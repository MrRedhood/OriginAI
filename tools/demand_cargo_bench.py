#!/usr/bin/env python3
"""Actual voluntary observed-demand cargo and exact supply credit replay."""
import argparse,json,pathlib,platform,subprocess
p=argparse.ArgumentParser();p.add_argument('--out',default='reports/v21-demand-cargo.json');a=p.parse_args()
rows=[json.loads(subprocess.check_output(['target/release/examples/demand_cargo_world'],text=True,timeout=180)) for _ in range(2)]
for r in rows:
 assert r['actual_task_credit']==r['actual_cargo_delivered_delta']==r['cargo_amount']
 assert r['task_progress_after']-r['task_progress_before']==r['actual_task_credit']
 assert r['destination_stock_after']-r['destination_stock_before']==r['cargo_amount']
 assert r['canceled_cargo_credited']==0 and r['canceled_cargo_owned_restored']==r['cargo_amount']
 assert r['split_budget_replay_equal'] and r['save_load_hash_equal']
 if r.get('canceled_task_path'):assert r['canceled_task_path']['credited']==0
 if r.get('actual_refusal_fixture_if_observed'):assert r['actual_refusal_fixture_if_observed']['credited']==0
assert rows[0]['state_hash']==rows[1]['state_hash']
out=pathlib.Path(a.out);out.parent.mkdir(parents=True,exist_ok=True);out.write_text(json.dumps({'host':platform.platform(),'physical_device':False,'rows':rows},indent=2)+'\n')
print('Actual demand cargo repeat:',out)
