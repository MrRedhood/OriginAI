#!/usr/bin/env python3
"""Actual paired crop harvest and incorporated Compost repeat; not mass throughput."""
import argparse,json,pathlib,platform,subprocess
p=argparse.ArgumentParser();p.add_argument('--out',default='reports/v23-soil.json');a=p.parse_args()
rows=[json.loads(subprocess.check_output(['target/release/examples/soil_world'],text=True,timeout=180)) for _ in range(2)]
for r in rows:
 assert r['save_load_hash_equal'] and r['split_budget_replay_equal']
 assert r['second_depleted_actual_yield']<r['second_default_off_actual_yield']
 assert r['second_depleted_fertility']<r['second_default_off_fertility']
 assert r['actual_organic_waste_used']==r['actual_compost_manufactured']==2
 assert 0<r['actual_compost_consumed']<=r['actual_compost_manufactured']
 assert r['actual_compost_recovery']>0 and r['fertility_after']>r['fertility_before_amend']
assert rows[0]['state_hash']==rows[1]['state_hash']
out=pathlib.Path(a.out);out.parent.mkdir(parents=True,exist_ok=True);out.write_text(json.dumps({'host':platform.platform(),'physical_device':False,'rows':rows},indent=2)+'\n')
print('Actual soil fertility and Compost repeat:',out)
